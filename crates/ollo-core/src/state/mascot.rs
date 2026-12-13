use serde::{Deserialize, Serialize};

use crate::generated_tokens::mascot_bounds;

/// Semantic emotional state for the Tamagotchi companion (format-agnostic).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum MascotMood {
    #[default]
    Calm,
    Curious,
    Focused,
    Sleepy,
    Playful,
    Alert,
    Proud,
}

impl MascotMood {
    /// Returns the Fluent localization key for this mood's display label.
    #[must_use]
    pub const fn label_key(self) -> &'static str {
        match self {
            Self::Calm => "ollo-mascot-mood-calm",
            Self::Curious => "ollo-mascot-mood-curious",
            Self::Focused => "ollo-mascot-mood-focused",
            Self::Sleepy => "ollo-mascot-mood-sleepy",
            Self::Playful => "ollo-mascot-mood-playful",
            Self::Alert => "ollo-mascot-mood-alert",
            Self::Proud => "ollo-mascot-mood-proud",
        }
    }
}

/// Two-tier companion petting intensity (`Tap` quick click vs `Rub` gentle rub / 3-tap combo).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PetIntensity {
    Tap,
    Rub,
}

/// Current companion behavioral context.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum MascotActivity {
    #[default]
    Idle,
    ListeningMusic,
    WorkingFocus,
    Greeting,
    HoldingFile,
    Thinking,
}

/// Persistent Tamagotchi state in Layer 3.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MascotState {
    pub mood: MascotMood,
    pub activity: MascotActivity,
    pub energy: u8,
    pub affection: u8,
    pub focus_streak: u32,
}

impl Default for MascotState {
    fn default() -> Self {
        Self {
            mood: MascotMood::Calm,
            activity: MascotActivity::Idle,
            energy: 80,
            affection: 50,
            focus_streak: 0,
        }
    }
}

impl MascotState {
    pub fn reward_focus_session(&mut self) {
        let max_lvl = mascot_bounds::TELEMETRY_MAX_LEVEL.min(u32::from(u8::MAX)) as u8;
        self.focus_streak = self.focus_streak.saturating_add(1);
        self.affection = self.affection.saturating_add(8).min(max_lvl);
        self.energy = self.energy.saturating_sub(5);
        self.mood = MascotMood::Proud;
    }

    pub fn pet_interaction(&mut self) {
        self.pet_interaction_with(PetIntensity::Tap);
    }

    pub fn pet_interaction_with(&mut self, intensity: PetIntensity) {
        let max_lvl = mascot_bounds::TELEMETRY_MAX_LEVEL.min(u32::from(u8::MAX)) as u8;
        let boost = match intensity {
            PetIntensity::Tap => 3,
            PetIntensity::Rub => 6,
        };
        self.affection = self.affection.saturating_add(boost).min(max_lvl);
        self.mood = MascotMood::Playful;
    }
}

/// Visual-format-agnostic output intent consumed by any future renderer (vector, Rive, sprite, Compose).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MascotFrameIntent {
    pub mood: MascotMood,
    pub activity: MascotActivity,
    pub gaze_x_norm: f32,
    pub gaze_y_norm: f32,
    pub bounce_dp: f32,
    pub scale_pulse: f32,
    pub blink_progress: f32,
    pub pet_boost: f32,
    pub next_wake_ms: Option<u64>,
    pub mood_tint_monochrome: bool,
    pub focus_streak: u32,
    pub speech_key: Option<String>,
}

/// Contract separating semantic Tamagotchi state from concrete visual representation.
pub trait MascotAdapter: Send + Sync {
    fn evaluate_frame(
        &self,
        state: &MascotState,
        elapsed_ms: u64,
        audio_energy: f32,
    ) -> MascotFrameIntent;
}

/// Default procedural intent mapper honoring `tokens/mascot-spec.json` bounds.
#[derive(Debug, Default)]
pub struct DefaultTamagotchiAdapter;

impl MascotAdapter for DefaultTamagotchiAdapter {
    fn evaluate_frame(
        &self,
        state: &MascotState,
        elapsed_ms: u64,
        audio_energy: f32,
    ) -> MascotFrameIntent {
        let max_eye = mascot_bounds::MAX_EYE_OFFSET_NORM;
        let max_pulse = mascot_bounds::MAX_SCALE_PULSE;

        let phase = (elapsed_ms as f32) * 0.004;
        let bounce_amp = match state.mood {
            MascotMood::Playful => 3.5,
            MascotMood::Alert => 2.5,
            MascotMood::Calm | MascotMood::Curious => 1.5,
            MascotMood::Focused | MascotMood::Proud => 1.0,
            MascotMood::Sleepy => 0.4,
        };
        let bounce_dp =
            if state.activity == MascotActivity::Idle && state.mood == MascotMood::Sleepy {
                0.0
            } else {
                phase.sin() * bounce_amp
            };

        let clamped_energy = audio_energy.clamp(0.0, 1.0);
        let scale_pulse = 1.0 + (clamped_energy * max_pulse);

        let speech_key = match state.activity {
            MascotActivity::Greeting => Some("ollo-mascot-greeting".to_owned()),
            MascotActivity::WorkingFocus => Some("ollo-mascot-focus".to_owned()),
            MascotActivity::ListeningMusic => Some("ollo-mascot-music".to_owned()),
            MascotActivity::Idle | MascotActivity::HoldingFile | MascotActivity::Thinking => None,
        };

        MascotFrameIntent {
            mood: state.mood,
            activity: state.activity,
            gaze_x_norm: (phase * 0.5).cos().clamp(-max_eye, max_eye) * 0.35,
            gaze_y_norm: 0.0_f32.clamp(-max_eye, max_eye),
            bounce_dp,
            scale_pulse,
            blink_progress: 0.0,
            pet_boost: 0.0,
            next_wake_ms: None,
            mood_tint_monochrome: false,
            focus_streak: state.focus_streak,
            speech_key,
        }
    }
}

/// Assistant query input passed to a pluggable engine.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AssistantRequest {
    pub prompt: String,
    pub active_app: Option<String>,
}

/// Assistant response payload returned to UI slots.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AssistantResponse {
    pub summary: String,
    pub suggested_action: Option<String>,
}

/// Format- and vendor-agnostic assistant trait for v0.1 quick actions & future providers.
pub trait AssistantEngine: Send + Sync {
    fn id(&self) -> &'static str;
    fn handle_sync(&self, request: &AssistantRequest) -> AssistantResponse;
}

/// Built-in zero-network quick assistant for status/timer/shelf intents.
#[derive(Debug, Default)]
pub struct LocalAssistantEngine;

impl AssistantEngine for LocalAssistantEngine {
    fn id(&self) -> &'static str {
        "local-v0.1"
    }

    fn handle_sync(&self, request: &AssistantRequest) -> AssistantResponse {
        let prompt = crate::features::sanitize_assistant_prompt(&request.prompt);
        let intent = crate::features::classify_intent(&prompt);
        let ctx = crate::features::AssistantContext {
            mood: MascotMood::Calm,
            focus_streak: 0,
            pomodoro_running: false,
            pomodoro_remaining_secs: 25 * 60,
            shelf_count: 0,
        };
        if let Some(i18n) = crate::i18n::I18nCatalog::shared() {
            crate::features::build_localized_reply(
                crate::config::LocaleId::EnUs,
                i18n,
                &prompt,
                intent,
                ctx,
            )
        } else {
            AssistantResponse {
                summary: "Local assistant ready.".to_owned(),
                suggested_action: None,
            }
        }
    }
}

/// Reserved metadata for opt-in Wi-Fi QR local transfer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QrShareMetadata {
    pub endpoint_url: String,
    pub session_token: String,
    pub expires_in_secs: u32,
}

/// Future opt-in Desktop <-> Android sync boundary (no-op in v0.1 local-first mode).
pub trait SyncBridge: Send + Sync {
    fn is_paired(&self) -> bool;
    fn describe_qr_session(&self) -> Option<QrShareMetadata>;
}

/// Default offline v0.1 implementation keeping desktop and mobile independent.
#[derive(Debug, Default)]
pub struct NoopSyncBridge;

impl SyncBridge for NoopSyncBridge {
    fn is_paired(&self) -> bool {
        false
    }

    fn describe_qr_session(&self) -> Option<QrShareMetadata> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mascot_adapter_respects_bounds() {
        let state = MascotState {
            mood: MascotMood::Playful,
            activity: MascotActivity::ListeningMusic,
            ..MascotState::default()
        };
        let adapter = DefaultTamagotchiAdapter;
        let frame = adapter.evaluate_frame(&state, 1250, 2.5);
        assert!(frame.gaze_x_norm.abs() <= mascot_bounds::MAX_EYE_OFFSET_NORM);
        assert!(frame.scale_pulse <= 1.0 + mascot_bounds::MAX_SCALE_PULSE + f32::EPSILON);
        assert_eq!(frame.speech_key.as_deref(), Some("ollo-mascot-music"));
    }
}
