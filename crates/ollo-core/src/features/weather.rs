use serde::{Deserialize, Serialize};

/// Coarse local weather condition for ambient pill summary.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum WeatherCondition {
    #[default]
    Clear,
    Cloudy,
    Rain,
    Storm,
    Fog,
}

/// Minimal cached weather reading (populated optionally from Open-Meteo).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WeatherSnapshot {
    pub temp_celsius: f32,
    pub condition: WeatherCondition,
    pub location_label: String,
    pub updated_at_ms: u64,
}
