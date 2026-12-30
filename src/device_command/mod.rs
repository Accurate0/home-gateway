mod command_origin;
mod command_outcome;
mod command_targets;
mod device_command_error;
mod outbound;

pub use command_origin::CommandOrigin;
pub use command_outcome::CommandOutcome;
pub use command_targets::CommandTargets;
pub use device_command_error::DeviceCommandError;
pub use outbound::Outbound;

use serde::Deserialize;
use serde_json::{Map, Value};

use crate::decoding::DeviceRoleName;
use crate::device_registry::{DeviceRegistry, Transport};
use crate::integrations::esphome::EsphomeDomain;
use crate::integrations::home_assistant::HomeAssistantError;
use crate::integrations::mqtt::{MqttProtocol, TopicVars};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ServiceCall {
    service: String,
    #[serde(default)]
    data: Map<String, Value>,
}

pub async fn send(
    targets: &CommandTargets<'_>,
    address: &str,
    role: DeviceRoleName,
    outbound: Outbound,
) -> Result<(), DeviceCommandError> {
    let device = targets
        .devices
        .device(address)
        .ok_or_else(|| DeviceCommandError::UnknownDevice(address.to_owned()))?;

    match device.transport {
        Transport::Mqtt => {
            let vars = topic_vars(targets.devices, address, role)?;

            let topic = targets
                .devices
                .mqtt_command_topic(address, vars)
                .await
                .map_err(DeviceCommandError::CommandTopic)?;

            match outbound {
                Outbound::Json(payload) => targets.mqtt.send_event(topic, payload).await?,
                Outbound::Text(payload) => {
                    targets.mqtt.send_event_raw(topic, &payload, false).await?
                }
            }
        }
        Transport::EsphomeNativeApi => {
            let Outbound::Json(payload) = outbound else {
                return Err(DeviceCommandError::ServiceForPayload(address.to_owned()));
            };

            let esphome_native_api = targets
                .esphome_native_api
                .ok_or(DeviceCommandError::EsphomeNativeApiNotConfigured)?;

            match role {
                DeviceRoleName::Light => esphome_native_api.light(address, payload).await?,
                DeviceRoleName::AirPurifier => esphome_native_api.fan(address, payload).await?,
                _ => {
                    return Err(DeviceCommandError::Unsupported {
                        address: address.to_owned(),
                        transport: device.transport,
                        role,
                    });
                }
            }
        }
        Transport::HomeAssistant => {
            let home_assistant = targets
                .home_assistant
                .ok_or(DeviceCommandError::HomeAssistantNotConfigured)?;

            let call = match outbound {
                Outbound::Text(service) => ServiceCall {
                    service,
                    data: Map::new(),
                },
                Outbound::Json(payload) => serde_json::from_value(payload).map_err(|e| {
                    DeviceCommandError::InvalidServiceCall(address.to_owned(), e)
                })?,
            };

            let Some((domain, service)) = call.service.split_once('.') else {
                return Err(HomeAssistantError::InvalidService(call.service).into());
            };

            let mut data = call.data;
            data.insert("entity_id".to_owned(), Value::String(address.to_owned()));

            home_assistant
                .call_service(domain, service, Value::Object(data))
                .await?;
        }
        Transport::Tuya => {
            let Outbound::Json(payload) = outbound else {
                return Err(DeviceCommandError::ServiceForPayload(address.to_owned()));
            };

            targets
                .tuya
                .ok_or(DeviceCommandError::TuyaNotConfigured)?
                .set_dps(address, payload)
                .await?;
        }
        Transport::EinkDisplayFirmware | Transport::Trmnl => {
            return Err(DeviceCommandError::Unsupported {
                address: address.to_owned(),
                transport: device.transport,
                role,
            });
        }
    }

    Ok(())
}

fn topic_vars(
    devices: &DeviceRegistry,
    address: &str,
    role: DeviceRoleName,
) -> Result<TopicVars, DeviceCommandError> {
    let protocol = devices
        .device(address)
        .and_then(|device| device.profile.as_ref()?.protocol);

    match (protocol, role) {
        (Some(MqttProtocol::Esphome), DeviceRoleName::Light) => {
            let object_id = devices.esphome_light(address).ok_or_else(|| {
                DeviceCommandError::CommandTopic(format!("{address} has no esphome light entity"))
            })?;

            Ok(TopicVars::from([
                ("domain".to_owned(), EsphomeDomain::Light.to_string()),
                ("object_id".to_owned(), object_id.to_owned()),
            ]))
        }
        (Some(MqttProtocol::Esphome), _) => Err(DeviceCommandError::Unsupported {
            address: address.to_owned(),
            transport: Transport::Mqtt,
            role,
        }),
        (Some(MqttProtocol::Zigbee | MqttProtocol::Valetudo) | None, _) => Ok(TopicVars::new()),
    }
}
