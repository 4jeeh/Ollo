use ollo_core::features::{ClipboardEntry, ShelfEntry};
use ollo_core::{
    ActiveTab, AppAction, AssistantResponse, CallSnapshot, FeatureFlagKind, LocaleId,
    MascotActivity, MascotMood, MascotTintMode, MediaCommand, MediaSnapshot, OlloConfig,
    PetIntensity, ShellMode, ShellPlacement, SlotKind,
};
use thiserror::Error;

#[derive(Debug, Error, uniffi::Error)]
pub enum FfiError {
    #[error("core initialization failed: {detail}")]
    InitFailed { detail: String },
    #[error("invalid locale tag: {tag}")]
    InvalidLocale { tag: String },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum FfiLocale {
    EnUs,
    IdId,
}

impl From<FfiLocale> for LocaleId {
    fn from(value: FfiLocale) -> Self {
        match value {
            FfiLocale::EnUs => Self::EnUs,
            FfiLocale::IdId => Self::IdId,
        }
    }
}

impl From<LocaleId> for FfiLocale {
    fn from(value: LocaleId) -> Self {
        match value {
            LocaleId::EnUs => Self::EnUs,
            LocaleId::IdId => Self::IdId,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum FfiPlacement {
    NotchAttached,
    FloatingCapsule,
    NotchSplit,
}

impl From<FfiPlacement> for ShellPlacement {
    fn from(value: FfiPlacement) -> Self {
        match value {
            FfiPlacement::NotchAttached => Self::NotchAttached,
            FfiPlacement::FloatingCapsule => Self::FloatingCapsule,
            FfiPlacement::NotchSplit => Self::NotchSplit,
        }
    }
}

impl From<ShellPlacement> for FfiPlacement {
    fn from(value: ShellPlacement) -> Self {
        match value {
            ShellPlacement::NotchAttached => Self::NotchAttached,
            ShellPlacement::FloatingCapsule => Self::FloatingCapsule,
            ShellPlacement::NotchSplit => Self::NotchSplit,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum FfiShellMode {
    Hidden,
    Collapsed,
    Compact,
    Peek,
    Expanded,
    DragTarget,
}

impl From<ShellMode> for FfiShellMode {
    fn from(value: ShellMode) -> Self {
        match value {
            ShellMode::Hidden => Self::Hidden,
            ShellMode::Collapsed => Self::Collapsed,
            ShellMode::Compact => Self::Compact,
            ShellMode::Peek => Self::Peek,
            ShellMode::Expanded => Self::Expanded,
            ShellMode::DragTarget => Self::DragTarget,
        }
    }
}

impl From<FfiShellMode> for ShellMode {
    fn from(value: FfiShellMode) -> Self {
        match value {
            FfiShellMode::Hidden => Self::Hidden,
            FfiShellMode::Collapsed => Self::Collapsed,
            FfiShellMode::Compact => Self::Compact,
            FfiShellMode::Peek => Self::Peek,
            FfiShellMode::Expanded => Self::Expanded,
            FfiShellMode::DragTarget => Self::DragTarget,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum FfiActiveTab {
    Media,
    Shelf,
    Focus,
    Alerts,
    Companion,
}

impl From<FfiActiveTab> for ActiveTab {
    fn from(value: FfiActiveTab) -> Self {
        match value {
            FfiActiveTab::Media => Self::Media,
            FfiActiveTab::Shelf => Self::Shelf,
            FfiActiveTab::Focus => Self::Focus,
            FfiActiveTab::Alerts => Self::Alerts,
            FfiActiveTab::Companion => Self::Companion,
        }
    }
}

impl From<ActiveTab> for FfiActiveTab {
    fn from(value: ActiveTab) -> Self {
        match value {
            ActiveTab::Media => Self::Media,
            ActiveTab::Shelf => Self::Shelf,
            ActiveTab::Focus => Self::Focus,
            ActiveTab::Alerts => Self::Alerts,
            ActiveTab::Companion => Self::Companion,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum FfiSlotKind {
    AmbientIdle,
    FocusTimer,
    MediaLive,
    SmartNotification,
    TransientHud,
    DragHover,
    PrivacyAlert,
    CriticalCall,
}

impl From<SlotKind> for FfiSlotKind {
    fn from(value: SlotKind) -> Self {
        match value {
            SlotKind::AmbientIdle => Self::AmbientIdle,
            SlotKind::FocusTimer => Self::FocusTimer,
            SlotKind::MediaLive => Self::MediaLive,
            SlotKind::SmartNotification => Self::SmartNotification,
            SlotKind::TransientHud => Self::TransientHud,
            SlotKind::DragHover => Self::DragHover,
            SlotKind::PrivacyAlert => Self::PrivacyAlert,
            SlotKind::CriticalCall => Self::CriticalCall,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum FfiMascotMood {
    Calm,
    Curious,
    Focused,
    Sleepy,
    Playful,
    Alert,
    Proud,
}

impl From<MascotMood> for FfiMascotMood {
    fn from(value: MascotMood) -> Self {
        match value {
            MascotMood::Calm => Self::Calm,
            MascotMood::Curious => Self::Curious,
            MascotMood::Focused => Self::Focused,
            MascotMood::Sleepy => Self::Sleepy,
            MascotMood::Playful => Self::Playful,
            MascotMood::Alert => Self::Alert,
            MascotMood::Proud => Self::Proud,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum FfiMascotActivity {
    Idle,
    ListeningMusic,
    WorkingFocus,
    Greeting,
    HoldingFile,
    Thinking,
}

impl From<MascotActivity> for FfiMascotActivity {
    fn from(value: MascotActivity) -> Self {
        match value {
            MascotActivity::Idle => Self::Idle,
            MascotActivity::ListeningMusic => Self::ListeningMusic,
            MascotActivity::WorkingFocus => Self::WorkingFocus,
            MascotActivity::Greeting => Self::Greeting,
            MascotActivity::HoldingFile => Self::HoldingFile,
            MascotActivity::Thinking => Self::Thinking,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum FfiPetIntensity {
    Tap,
    Rub,
}

impl From<FfiPetIntensity> for PetIntensity {
    fn from(value: FfiPetIntensity) -> Self {
        match value {
            FfiPetIntensity::Tap => Self::Tap,
            FfiPetIntensity::Rub => Self::Rub,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum FfiMascotTintMode {
    OrganicMood,
    Monochrome,
}

impl From<FfiMascotTintMode> for MascotTintMode {
    fn from(value: FfiMascotTintMode) -> Self {
        match value {
            FfiMascotTintMode::OrganicMood => Self::OrganicMood,
            FfiMascotTintMode::Monochrome => Self::Monochrome,
        }
    }
}

impl From<MascotTintMode> for FfiMascotTintMode {
    fn from(value: MascotTintMode) -> Self {
        match value {
            MascotTintMode::OrganicMood => Self::OrganicMood,
            MascotTintMode::Monochrome => Self::Monochrome,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct FfiAssistantReply {
    pub summary: String,
    pub suggested_action: Option<String>,
}

impl From<AssistantResponse> for FfiAssistantReply {
    fn from(value: AssistantResponse) -> Self {
        Self {
            summary: value.summary,
            suggested_action: value.suggested_action,
        }
    }
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct FfiMascotIntent {
    pub mood: FfiMascotMood,
    pub activity: FfiMascotActivity,
    pub gaze_x_norm: f32,
    pub gaze_y_norm: f32,
    pub bounce_dp: f32,
    pub scale_pulse: f32,
    pub blink_progress: f32,
    pub pet_boost: f32,
    pub next_wake_ms: Option<u64>,
    pub mood_tint_monochrome: bool,
    pub focus_streak: u32,
    pub speech_text: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum FfiMediaCommand {
    PlayPause,
    Next,
    Previous,
}

impl From<FfiMediaCommand> for MediaCommand {
    fn from(value: FfiMediaCommand) -> Self {
        match value {
            FfiMediaCommand::PlayPause => Self::PlayPause,
            FfiMediaCommand::Next => Self::Next,
            FfiMediaCommand::Previous => Self::Previous,
        }
    }
}

impl From<MediaCommand> for FfiMediaCommand {
    fn from(value: MediaCommand) -> Self {
        match value {
            MediaCommand::PlayPause => Self::PlayPause,
            MediaCommand::Next => Self::Next,
            MediaCommand::Previous => Self::Previous,
        }
    }
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct FfiMediaInput {
    pub title: String,
    pub artist: String,
    pub album: String,
    pub source_app: String,
    pub position_ms: u64,
    pub duration_ms: u64,
    pub is_playing: bool,
    pub lyric_line: Option<String>,
    pub spectrum_bands: Vec<f32>,
}

impl From<FfiMediaInput> for MediaSnapshot {
    fn from(m: FfiMediaInput) -> Self {
        let mut bands = [0.0_f32; 6];
        for (dst, src) in bands.iter_mut().zip(m.spectrum_bands) {
            *dst = if src.is_finite() {
                src.clamp(0.0, 1.0)
            } else {
                0.0
            };
        }
        Self {
            title: m.title,
            artist: m.artist,
            album: m.album,
            source_app: m.source_app,
            position_ms: m.position_ms,
            duration_ms: m.duration_ms,
            is_playing: m.is_playing,
            lyric_line: m.lyric_line,
            spectrum_bands: bands,
        }
    }
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct FfiMediaState {
    pub title: String,
    pub artist: String,
    pub album: String,
    pub source_app: String,
    pub position_ms: u64,
    pub duration_ms: u64,
    pub is_playing: bool,
    pub lyric_line: Option<String>,
    pub spectrum_bands: Vec<f32>,
}

impl From<MediaSnapshot> for FfiMediaState {
    fn from(m: MediaSnapshot) -> Self {
        Self {
            title: m.title,
            artist: m.artist,
            album: m.album,
            source_app: m.source_app,
            position_ms: m.position_ms,
            duration_ms: m.duration_ms,
            is_playing: m.is_playing,
            lyric_line: m.lyric_line,
            spectrum_bands: m.spectrum_bands.to_vec(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct FfiCallState {
    pub caller: String,
    pub elapsed_secs: u32,
    pub muted: bool,
}

impl From<FfiCallState> for CallSnapshot {
    fn from(c: FfiCallState) -> Self {
        Self {
            caller: c.caller,
            elapsed_secs: c.elapsed_secs,
            muted: c.muted,
        }
    }
}

impl From<CallSnapshot> for FfiCallState {
    fn from(c: CallSnapshot) -> Self {
        Self {
            caller: c.caller,
            elapsed_secs: c.elapsed_secs,
            muted: c.muted,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct FfiShelfEntry {
    pub id: String,
    pub display_name: String,
    pub safe_rel_path: String,
    pub size_bytes: u64,
    pub mime_hint: String,
}

impl From<FfiShelfEntry> for ShelfEntry {
    fn from(e: FfiShelfEntry) -> Self {
        Self {
            id: e.id,
            display_name: e.display_name,
            safe_rel_path: e.safe_rel_path,
            size_bytes: e.size_bytes,
            mime_hint: e.mime_hint,
        }
    }
}

impl From<ShelfEntry> for FfiShelfEntry {
    fn from(e: ShelfEntry) -> Self {
        Self {
            id: e.id,
            display_name: e.display_name,
            safe_rel_path: e.safe_rel_path,
            size_bytes: e.size_bytes,
            mime_hint: e.mime_hint,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct FfiClipboardEntry {
    pub id: u64,
    pub preview: String,
    pub redacted: bool,
    pub captured_at_ms: u64,
}

impl From<ClipboardEntry> for FfiClipboardEntry {
    fn from(e: ClipboardEntry) -> Self {
        Self {
            id: e.id,
            preview: e.preview,
            redacted: e.redacted,
            captured_at_ms: e.captured_at_ms,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum FfiFeatureFlag {
    MediaLyrics,
    AudioVisualizer,
    TransientHuds,
    SmartNotifications,
    FileShelf,
    Pomodoro,
    MascotCompanion,
    PrivacyRedaction,
}

impl From<FfiFeatureFlag> for FeatureFlagKind {
    fn from(flag: FfiFeatureFlag) -> Self {
        match flag {
            FfiFeatureFlag::MediaLyrics => Self::MediaLyrics,
            FfiFeatureFlag::AudioVisualizer => Self::AudioVisualizer,
            FfiFeatureFlag::TransientHuds => Self::TransientHuds,
            FfiFeatureFlag::SmartNotifications => Self::SmartNotifications,
            FfiFeatureFlag::FileShelf => Self::FileShelf,
            FfiFeatureFlag::Pomodoro => Self::Pomodoro,
            FfiFeatureFlag::MascotCompanion => Self::MascotCompanion,
            FfiFeatureFlag::PrivacyRedaction => Self::PrivacyRedaction,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct FfiConfigState {
    pub locale: FfiLocale,
    pub placement: FfiPlacement,
    pub auto_shrink_fullscreen: bool,
    pub mascot_tint_mode: FfiMascotTintMode,
    pub media_lyrics: bool,
    pub audio_visualizer: bool,
    pub transient_huds: bool,
    pub smart_notifications: bool,
    pub file_shelf: bool,
    pub pomodoro: bool,
    pub mascot_companion: bool,
    pub privacy_redaction: bool,
}

impl From<&OlloConfig> for FfiConfigState {
    fn from(cfg: &OlloConfig) -> Self {
        Self {
            locale: cfg.locale.into(),
            placement: cfg.placement.into(),
            auto_shrink_fullscreen: cfg.auto_shrink_fullscreen,
            mascot_tint_mode: cfg.mascot_tint_mode.into(),
            media_lyrics: cfg.features.media_lyrics,
            audio_visualizer: cfg.features.audio_visualizer,
            transient_huds: cfg.features.transient_huds,
            smart_notifications: cfg.features.smart_notifications,
            file_shelf: cfg.features.file_shelf,
            pomodoro: cfg.features.pomodoro,
            mascot_companion: cfg.features.mascot_companion,
            privacy_redaction: cfg.features.privacy_redaction,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct FfiLrcLine {
    pub timestamp_ms: u64,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct FfiLyricsDocument {
    pub lines: Vec<FfiLrcLine>,
    pub plain_first_line: Option<String>,
    pub instrumental: bool,
}

/// Coarse-grained action contract across the UniFFI boundary (`dispatch` -> `FfiSnapshot`).
#[derive(Debug, Clone, uniffi::Enum)]
pub enum FfiAction {
    Tick {
        dt_ms: u32,
        now_ms: u64,
    },
    SetShellMode {
        mode: FfiShellMode,
    },
    ToggleExpanded,
    SelectTab {
        tab: FfiActiveTab,
    },
    SetLocale {
        locale: FfiLocale,
    },
    SetPlacement {
        placement: FfiPlacement,
        physical_notch_width_dp: f32,
    },
    SetAutoShrinkFullscreen {
        enabled: bool,
    },
    SetFeatureFlag {
        flag: FfiFeatureFlag,
        enabled: bool,
    },
    SetMascotTintMode {
        mode: FfiMascotTintMode,
    },
    SetFullscreenSuppressed {
        suppressed: bool,
    },
    UpdateMedia {
        now_ms: u64,
        media: Option<FfiMediaInput>,
    },
    RequestMediaCommand {
        command: FfiMediaCommand,
    },
    UpdateCall {
        now_ms: u64,
        call: Option<FfiCallState>,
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
    StageShelfItem {
        entry: FfiShelfEntry,
    },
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
        intensity: FfiPetIntensity,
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
    ToggleAssistantInput {
        open: bool,
    },
    SetAssistantInputText {
        text: String,
    },
}

impl From<FfiAction> for AppAction {
    fn from(action: FfiAction) -> Self {
        match action {
            FfiAction::Tick { dt_ms, now_ms } => Self::Tick { dt_ms, now_ms },
            FfiAction::SetShellMode { mode } => Self::SetShellMode(mode.into()),
            FfiAction::ToggleExpanded => Self::ToggleExpanded,
            FfiAction::SelectTab { tab } => Self::SelectTab(tab.into()),
            FfiAction::SetLocale { locale } => Self::SetLocale(locale.into()),
            FfiAction::SetPlacement {
                placement,
                physical_notch_width_dp,
            } => Self::SetPlacement {
                placement: placement.into(),
                physical_notch_width_dp,
            },
            FfiAction::SetAutoShrinkFullscreen { enabled } => {
                Self::SetAutoShrinkFullscreen(enabled)
            }
            FfiAction::SetFeatureFlag { flag, enabled } => Self::SetFeatureFlag {
                flag: flag.into(),
                enabled,
            },
            FfiAction::SetMascotTintMode { mode } => Self::SetMascotTintMode(mode.into()),
            FfiAction::SetFullscreenSuppressed { suppressed } => {
                Self::SetFullscreenSuppressed(suppressed)
            }
            FfiAction::UpdateMedia { now_ms, media } => Self::UpdateMedia {
                now_ms,
                media: media.map(Into::into),
            },
            FfiAction::RequestMediaCommand { command } => Self::RequestMediaCommand(command.into()),
            FfiAction::UpdateCall { now_ms, call } => Self::UpdateCall {
                now_ms,
                call: call.map(Into::into),
            },
            FfiAction::ToggleCallMute => Self::ToggleCallMute,
            FfiAction::TriggerHud {
                key,
                metric,
                percent,
                now_ms,
                ttl_ms,
            } => Self::TriggerHud {
                key,
                metric,
                percent,
                now_ms,
                ttl_ms,
            },
            FfiAction::UpdatePrivacy {
                now_ms,
                mic_active,
                cam_active,
                app_name,
            } => Self::UpdatePrivacy {
                now_ms,
                mic_active,
                cam_active,
                app_name,
            },
            FfiAction::SetDragHover {
                active,
                file_count,
                now_ms,
            } => Self::SetDragHover {
                active,
                file_count,
                now_ms,
            },
            FfiAction::StageShelfItem { entry } => Self::StageShelfItem(entry.into()),
            FfiAction::RemoveShelfItem { id } => Self::RemoveShelfItem { id },
            FfiAction::ClearShelf => Self::ClearShelf,
            FfiAction::RequestShelfExport { id } => Self::RequestShelfExport { id },
            FfiAction::UpdateNotes { text } => Self::UpdateNotes { text },
            FfiAction::PushClipboardEntry {
                text,
                sensitive,
                now_ms,
            } => Self::PushClipboardEntry {
                text,
                sensitive,
                now_ms,
            },
            FfiAction::CopyClipboardEntry { id } => Self::CopyClipboardEntry { id },
            FfiAction::ClearClipboard => Self::ClearClipboard,
            FfiAction::TogglePomodoro => Self::TogglePomodoro,
            FfiAction::ResetPomodoro => Self::ResetPomodoro,
            FfiAction::PetMascot => Self::PetMascot,
            FfiAction::PetMascotWithIntensity { intensity, now_ms } => {
                Self::PetMascotWithIntensity {
                    intensity: intensity.into(),
                    now_ms,
                }
            }
            FfiAction::SetPointerHover { hovered, now_ms } => {
                Self::SetPointerHover { hovered, now_ms }
            }
            FfiAction::SetMascotGaze { x_norm, y_norm } => Self::SetMascotGaze { x_norm, y_norm },
            FfiAction::QueryAssistant { prompt, now_ms } => Self::QueryAssistant { prompt, now_ms },
            FfiAction::ToggleAssistantInput { open } => Self::ToggleAssistantInput(open),
            FfiAction::SetAssistantInputText { text } => Self::SetAssistantInputText(text),
        }
    }
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiSnapshot {
    pub locale: FfiLocale,
    pub placement: FfiPlacement,
    pub config: FfiConfigState,
    pub shell_mode: FfiShellMode,
    pub active_tab: FfiActiveTab,
    pub width_dp: f32,
    pub height_dp: f32,
    pub corner_radius_dp: f32,
    pub content_opacity: f32,
    pub is_animating: bool,
    pub next_expiry_ms: Option<u64>,
    pub active_slot_key: Option<String>,
    pub slot_kind: Option<FfiSlotKind>,
    pub hud_percent: Option<u8>,
    pub privacy_mic_active: bool,
    pub privacy_cam_active: bool,
    pub active_summary: String,
    pub media: Option<FfiMediaState>,
    pub call: Option<FfiCallState>,
    pub mascot: FfiMascotIntent,
    pub assistant_reply: Option<FfiAssistantReply>,
    pub assistant_input_open: bool,
    pub assistant_input_text: String,
    pub pomodoro_remaining_secs: u32,
    pub pomodoro_running: bool,
    pub shelf_count: u32,
    pub shelf_items: Vec<FfiShelfEntry>,
    pub notes_text: String,
    pub clipboard: Vec<FfiClipboardEntry>,
}
