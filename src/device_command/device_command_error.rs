use crate::decoding::DeviceRoleName;
use crate::device_registry::Transport;
use crate::integrations::esphome_native_api::EsphomeNativeApiError;
use crate::integrations::home_assistant::HomeAssistantError;
use crate::integrations::mqtt::MqttError;
use crate::integrations::tuya::TuyaError;

#[derive(Debug, thiserror::Error)]
pub enum DeviceCommandError {
    #[error("{0} is not a registered device")]
    UnknownDevice(String),
    #[error("{address}: a `{transport}` device can't take `{role}` commands")]
    Unsupported {
        address: String,
        transport: Transport,
        role: DeviceRoleName,
    },
    #[error(
        "{0}: a home assistant command is a `domain.service` name or `{{ service, data }}`: {1}"
    )]
    InvalidServiceCall(String, serde_json::Error),
    #[error("home assistant is not configured")]
    HomeAssistantNotConfigured,
    #[error("the esphome native api is not configured")]
    EsphomeNativeApiNotConfigured,
    #[error("{0}: esphome native api and tuya commands are json payloads, not service names")]
    ServiceForPayload(String),
    #[error("tuya is not configured")]
    TuyaNotConfigured,
    #[error(transparent)]
    Tuya(#[from] TuyaError),
    #[error(transparent)]
    HomeAssistant(#[from] HomeAssistantError),
    #[error(transparent)]
    EsphomeNativeApi(#[from] EsphomeNativeApiError),
    #[error(transparent)]
    Mqtt(#[from] MqttError),
    #[error("no mqtt command topic: {0}")]
    CommandTopic(String),
}
