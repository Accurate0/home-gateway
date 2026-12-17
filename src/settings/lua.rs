use std::path::PathBuf;
use std::time::Duration;

use chrono::TimeDelta;
use schemars::JsonSchema;
use serde::Deserialize;

use crate::timedelta_format::time_delta_from_str;

#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct LuaSettings {
    #[serde(with = "time_delta_from_str")]
    #[schemars(with = "String")]
    pub timeout: TimeDelta,
    pub max_instructions: u32,
    pub max_memory: usize,
    #[serde(with = "time_delta_from_str")]
    #[schemars(with = "String")]
    pub max_delay: TimeDelta,
    pub max_http_response_bytes: usize,
    #[serde(default)]
    pub library: Option<PathBuf>,
    #[serde(default)]
    pub workflows: Option<PathBuf>,
    #[serde(default)]
    pub integrations: Option<PathBuf>,
    #[serde(default)]
    pub endpoints: Option<PathBuf>,
    #[serde(default)]
    pub model_library: Option<PathBuf>,
}

impl LuaSettings {
    pub fn timeout(&self) -> Duration {
        self.timeout.to_std().unwrap_or_default()
    }

    pub fn max_delay(&self) -> Duration {
        self.max_delay.to_std().unwrap_or_default()
    }
}

impl Default for LuaSettings {
    fn default() -> Self {
        LuaSettings {
            timeout: TimeDelta::seconds(5),
            max_instructions: 5_000_000,
            max_memory: 64 * 1024 * 1024,
            max_delay: TimeDelta::hours(1),
            max_http_response_bytes: 8 * 1024 * 1024,
            library: None,
            workflows: None,
            integrations: None,
            endpoints: None,
            model_library: None,
        }
    }
}
