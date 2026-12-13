use serde::{Deserialize, Serialize};

use crate::config::{FeatureFlagKind, LocaleId, MascotTintMode, OlloConfig, ShellPlacement};
use crate::features::{ClipboardEntry, PomodoroState, ShelfEntry, WeatherSnapshot};
use crate::state::geometry::ShellMode;
use crate::state::mascot::{AssistantResponse, MascotFrameIntent, PetIntensity};
use crate::state::queue::{CallSnapshot, MediaCommand, MediaSnapshot, SlotItem};

/// Expanded panel tabs in Ollo v0.1.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ActiveTab {
    #[default]
    Media,
    Shelf,
    Focus,
    Alerts,
    Companion,
}

/// Coarse-grained input actions dispatched from desktop/mobile shells into `ollo-core`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case")]
pub enum AppAction {
    Tick {
        dt_ms: u32,
        now_ms: u64,
    },
    SetShellMode(ShellMode),
    ToggleExpanded,
    SelectTab(ActiveTab),
    SetLocale(LocaleId),
    SetPlacement {
        placement: ShellPlacement,
        physical_notch_width_dp: f32,
    },
    SetAutoShrinkFullscreen(bool),
    SetFeatureFlag {
        flag: FeatureFlagKind,
        enabled: bool,
    },
    SetMascotTintMode(MascotTintMode),
    SetFullscreenSuppressed(bool),
    UpdateMedia {
        now_ms: u64,
        media: Option<MediaSnapshot>,
    },
    RequestMediaCommand(MediaCommand),
    UpdateCall {
        now_ms: u64,
        call: Option<CallSnapshot>,
    },
    ToggleCallMute,
    TriggerHud {
        key: String,
        metric: String,
        percent: u8,
        now_ms: u64,
        ttl_ms: u64,
    },
    UpdatePrivacy {
        now_ms: u64,
        mic_active: bool,
        cam_active: bool,
        app_name: Option<String>,
    },
    SetDragHover {
        active: bool,
        file_count: u32,
        now_ms: u64,
    },
    StageShelfItem(ShelfEntry),
    RemoveShelfItem {
        id: String,
    },
    ClearShelf,
    RequestShelfExport {
        id: String,
    },
    UpdateNotes {
        text: String,
    },
    PushClipboardEntry {
        text: String,
        sensitive: bool,
        now_ms: u64,
    },
    CopyClipboardEntry {
        id: u64,
    },
    ClearClipboard,
    TogglePomodoro,
    ResetPomodoro,
    PetMascot,
    PetMascotWithIntensity {
        intensity: PetIntensity,
        now_ms: u64,
    },
    SetPointerHover {
        hovered: bool,
        now_ms: u64,
    },
    SetMascotGaze {
        x_norm: f32,
        y_norm: f32,
    },
    QueryAssistant {
        prompt: String,
        now_ms: u64,
    },
    ToggleAssistantInput(bool),
    SetAssistantInputText(String),
}

/// Complete immutable snapshot consumed by `ollo-renderer` and Android Compose UI.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RenderSnapshot {
    pub locale: LocaleId,
    pub placement: ShellPlacement,
    pub config: OlloConfig,
    pub shell_mode: ShellMode,
    pub active_tab: ActiveTab,
    pub width_dp: f32,
    pub height_dp: f32,
    pub corner_radius_dp: f32,
    pub content_opacity: f32,
    pub is_animating: bool,
    pub next_expiry_ms: Option<u64>,
    pub active_slot: Option<SlotItem>,
    pub media: Option<MediaSnapshot>,
    pub call: Option<CallSnapshot>,
    pub mascot: MascotFrameIntent,
    pub assistant_reply: Option<AssistantResponse>,
    pub assistant_input_open: bool,
    pub assistant_input_text: String,
    pub pomodoro: PomodoroState,
    pub shelf_count: usize,
    pub shelf_items: Vec<ShelfEntry>,
    pub notes_text: String,
    pub clipboard: Vec<ClipboardEntry>,
    pub weather: Option<WeatherSnapshot>,
}
