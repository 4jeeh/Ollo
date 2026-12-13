use serde::{Deserialize, Serialize};

use crate::OlloError;

/// Supported built-in locales with `en-US` as fallback.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum LocaleId {
    #[default]
    EnUs,
    IdId,
}

impl LocaleId {
    /// Returns the BCP-47 string tag for this locale.
    #[must_use]
    pub const fn as_tag(self) -> &'static str {
        match self {
            Self::EnUs => "en-US",
            Self::IdId => "id-ID",
        }
    }

    /// Parses a BCP-47 string tag case-insensitively with language-prefix fallback.
    pub fn from_tag(tag: &str) -> Result<Self, OlloError> {
        let normalized = tag.trim().to_ascii_lowercase();
        match normalized.as_str() {
            "en" | "en-us" | "en_us" => Ok(Self::EnUs),
            "id" | "id-id" | "id_id" | "in" | "in-id" => Ok(Self::IdId),
            _ => Err(OlloError::InvalidLocale(tag.to_owned())),
        }
    }
}

/// Visual attachment style for the Island shell on the active monitor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ShellPlacement {
    /// Attached cleanly to the top edge with concave top ears.
    #[default]
    NotchAttached,
    /// Floating pill with top margin (ideal for non-notch monitors and GNOME/X11).
    FloatingCapsule,
    /// Split left/right pill wrapping a physical camera notch or display cutout.
    NotchSplit,
}

/// Feature toggle identifier for Settings controls and actions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FeatureFlagKind {
    MediaLyrics,
    AudioVisualizer,
    TransientHuds,
    SmartNotifications,
    FileShelf,
    Pomodoro,
    MascotCompanion,
    PrivacyRedaction,
}

/// Feature toggles persisted cleanly in local JSON config.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct FeatureFlags {
    pub media_lyrics: bool,
    pub audio_visualizer: bool,
    pub transient_huds: bool,
    pub smart_notifications: bool,
    pub file_shelf: bool,
    pub pomodoro: bool,
    pub mascot_companion: bool,
    pub privacy_redaction: bool,
}

impl FeatureFlags {
    /// Reads the current boolean value for a feature toggle.
    #[must_use]
    pub const fn get(&self, flag: FeatureFlagKind) -> bool {
        match flag {
            FeatureFlagKind::MediaLyrics => self.media_lyrics,
            FeatureFlagKind::AudioVisualizer => self.audio_visualizer,
            FeatureFlagKind::TransientHuds => self.transient_huds,
            FeatureFlagKind::SmartNotifications => self.smart_notifications,
            FeatureFlagKind::FileShelf => self.file_shelf,
            FeatureFlagKind::Pomodoro => self.pomodoro,
            FeatureFlagKind::MascotCompanion => self.mascot_companion,
            FeatureFlagKind::PrivacyRedaction => self.privacy_redaction,
        }
    }

    /// Updates a feature toggle and returns `true` if its value changed.
    pub fn set(&mut self, flag: FeatureFlagKind, enabled: bool) -> bool {
        let slot = match flag {
            FeatureFlagKind::MediaLyrics => &mut self.media_lyrics,
            FeatureFlagKind::AudioVisualizer => &mut self.audio_visualizer,
            FeatureFlagKind::TransientHuds => &mut self.transient_huds,
            FeatureFlagKind::SmartNotifications => &mut self.smart_notifications,
            FeatureFlagKind::FileShelf => &mut self.file_shelf,
            FeatureFlagKind::Pomodoro => &mut self.pomodoro,
            FeatureFlagKind::MascotCompanion => &mut self.mascot_companion,
            FeatureFlagKind::PrivacyRedaction => &mut self.privacy_redaction,
        };
        if *slot == enabled {
            return false;
        }
        *slot = enabled;
        true
    }
}

impl Default for FeatureFlags {
    fn default() -> Self {
        Self {
            media_lyrics: true,
            audio_visualizer: true,
            transient_huds: true,
            smart_notifications: true,
            file_shelf: true,
            pomodoro: true,
            mascot_companion: true,
            privacy_redaction: false,
        }
    }
}

/// Color tinting mode for the procedural `O ll o` mascot face.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum MascotTintMode {
    #[default]
    OrganicMood,
    Monochrome,
}

/// Top-level user configuration shared across all 4 platforms.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct OlloConfig {
    pub locale: LocaleId,
    pub placement: ShellPlacement,
    pub auto_shrink_fullscreen: bool,
    pub lyrics_latency_comp_ms: i32,
    pub mascot_tint_mode: MascotTintMode,
    pub features: FeatureFlags,
}

impl Default for OlloConfig {
    fn default() -> Self {
        Self {
            locale: LocaleId::EnUs,
            placement: ShellPlacement::NotchAttached,
            auto_shrink_fullscreen: true,
            lyrics_latency_comp_ms: 250,
            mascot_tint_mode: MascotTintMode::OrganicMood,
            features: FeatureFlags::default(),
        }
    }
}

impl OlloConfig {
    /// Serializes config to deterministic pretty JSON.
    pub fn to_json_pretty(&self) -> Result<String, OlloError> {
        Ok(serde_json::to_string_pretty(self)?)
    }

    /// Parses config from JSON, applying defaults for missing fields.
    pub fn from_json(raw: &str) -> Result<Self, OlloError> {
        Ok(serde_json::from_str(raw)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_roundtrip_and_defaults() {
        let cfg = OlloConfig {
            locale: LocaleId::IdId,
            ..OlloConfig::default()
        };
        let json = cfg.to_json_pretty().expect("serialize");
        let parsed = OlloConfig::from_json(&json).expect("deserialize");
        assert_eq!(parsed, cfg);

        let partial = OlloConfig::from_json("{}").expect("empty json uses defaults");
        assert_eq!(partial.locale, LocaleId::EnUs);
        assert_eq!(partial.mascot_tint_mode, MascotTintMode::OrganicMood);
        assert!(partial.features.mascot_companion);
    }
}
