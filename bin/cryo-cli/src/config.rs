use std::time::Duration;
use serde::{Deserialize, Deserializer};
use cryo::{Result, Strategy};
use cryo_strats::{
    easy_dead_ahead_gso,
    easy_dead_ahead_gso_crook_boss,
};

/// Configuration for running a Cryo session.
#[derive(Debug, Deserialize)]
pub struct Config {
    #[serde(deserialize_with = "deserialize_strategy")]
    pub strategy: Strategy,
    pub monitor: MonitorKind,
    #[serde(deserialize_with = "deserialize_secs")]
    pub load_timeout: Duration,
    pub max_join_attempts: u32,
}

impl Config {
    /// Loads the configuration from `config.json`.
    pub fn load() -> Result<Self> {
        let config = std::fs::read_to_string("config.json")?;
        let config = serde_json::from_str(&config)?;
        Ok(config)
    }
}

/// Specifies which monitor Cryo should use for automation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum MonitorKind {
    Primary,
    Index { index: usize },
}

fn deserialize_strategy<'de, D>(deserializer: D) -> Result<Strategy, D::Error>
where
    D: Deserializer<'de>,
{
    let name = String::deserialize(deserializer)?;
    match name.as_str() {
        "easy_dead_ahead_gso" => Ok(easy_dead_ahead_gso::STRATEGY),
        "easy_dead_ahead_gso_crook_boss" => Ok(easy_dead_ahead_gso_crook_boss::STRATEGY),
        other => Err(serde::de::Error::custom(format!("unknown strategy `{other}`"))),
    }
}

fn deserialize_secs<'de, D>(deserializer: D) -> Result<Duration, D::Error>
where
    D: Deserializer<'de>,
{
    let secs = u64::deserialize(deserializer)?;
    Ok(Duration::from_secs(secs))
}