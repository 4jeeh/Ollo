//! UniFFI bindings crate exposing `ollo-core` to Android (Kotlin/Compose) and macOS (Swift).
//! Isolates `uniffi` (`MPL-2.0`) behind this boundary crate so `ollo-core` remains `MIT OR Apache-2.0`.

use std::sync::{Arc, Mutex, MutexGuard};

use ollo_core::features::{LrcLine, LrcQuery, LrcTrack, LyricsDocument};
use ollo_core::{
    ActiveTab, AppAction, CallSnapshot, LocaleId, MascotActivity, MascotMood, MediaCommand,
    MediaSnapshot, OlloConfig, OlloCore, RenderSnapshot, ShellMode, ShellPlacement, SlotKind,
    SlotPayload,
};
use thiserror::Error;

uniffi::setup_scaffolding!();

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

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiMascotIntent {
    pub mood: FfiMascotMood,
    pub activity: FfiMascotActivity,
    pub gaze_x_norm: f32,
    pub gaze_y_norm: f32,
    pub bounce_dp: f32,
    pub scale_pulse: f32,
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

#[uniffi::export]
pub fn build_lrclib_url(
    track_name: String,
    artist_name: String,
    album_name: Option<String>,
    duration_secs: Option<u32>,
) -> Option<String> {
    LrcQuery {
        track_name,
        artist_name,
        album_name,
        duration_secs,
    }
    .build_lrclib_url()
}

#[uniffi::export]
pub fn parse_lrclib_response(json_bytes: Vec<u8>) -> Option<FfiLyricsDocument> {
    let doc = LyricsDocument::parse_lrclib_json(&json_bytes).ok()?;
    let lines = doc
        .synced
        .map(|track| {
            track
                .lines
                .into_iter()
                .map(|line| FfiLrcLine {
                    timestamp_ms: line.timestamp_ms,
                    text: line.text,
                })
                .collect()
        })
        .unwrap_or_default();
    Some(FfiLyricsDocument {
        lines,
        plain_first_line: doc.plain_first_line,
        instrumental: doc.instrumental,
    })
}

#[uniffi::export]
pub fn resolve_lyric_line(
    doc: FfiLyricsDocument,
    position_ms: u64,
    latency_comp_ms: i32,
) -> Option<String> {
    let core_doc = LyricsDocument {
        synced: (!doc.lines.is_empty()).then(|| LrcTrack {
            lines: doc
                .lines
                .into_iter()
                .map(|line| LrcLine {
                    timestamp_ms: line.timestamp_ms,
                    text: line.text,
                })
                .collect(),
        }),
        plain_first_line: doc.plain_first_line,
        instrumental: doc.instrumental,
    };
    core_doc
        .active_line(position_ms, latency_comp_ms)
        .map(str::to_owned)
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
    TogglePomodoro,
    ResetPomodoro,
    PetMascot,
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
            FfiAction::TogglePomodoro => Self::TogglePomodoro,
            FfiAction::ResetPomodoro => Self::ResetPomodoro,
            FfiAction::PetMascot => Self::PetMascot,
        }
    }
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiSnapshot {
    pub locale: FfiLocale,
    pub placement: FfiPlacement,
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
    pub pomodoro_remaining_secs: u32,
    pub pomodoro_running: bool,
    pub shelf_count: u32,
}

/// Thread-safe handle held by Kotlin (Android) or Swift (macOS).
#[derive(uniffi::Object)]
pub struct OlloCoreHandle {
    core: Mutex<OlloCore>,
}

impl OlloCoreHandle {
    fn lock_recovered(&self) -> MutexGuard<'_, OlloCore> {
        match self.core.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        }
    }

    fn build_snapshot(core: &OlloCore, snap: RenderSnapshot) -> FfiSnapshot {
        let active_slot_key = snap.active_slot.as_ref().map(|slot| slot.key.clone());
        let slot_kind = snap.active_slot.as_ref().map(|slot| slot.kind.into());
        let hud_percent = match snap.active_slot.as_ref().map(|s| &s.payload) {
            Some(SlotPayload::Hud { percent, .. }) => Some(*percent),
            _ => None,
        };
        let (privacy_mic_active, privacy_cam_active) =
            match core.state.queue.get("privacy:sensors").map(|s| &s.payload) {
                Some(SlotPayload::Privacy {
                    mic_active,
                    cam_active,
                    ..
                }) => (*mic_active, *cam_active),
                _ => (false, false),
            };
        let active_summary = core.format_slot_summary(snap.active_slot.as_ref());
        let speech_text = snap.mascot.speech_key.as_deref().map(|key| core.t(key));

        FfiSnapshot {
            locale: snap.locale.into(),
            placement: snap.placement.into(),
            shell_mode: snap.shell_mode.into(),
            active_tab: snap.active_tab.into(),
            width_dp: snap.width_dp,
            height_dp: snap.height_dp,
            corner_radius_dp: snap.corner_radius_dp,
            content_opacity: snap.content_opacity,
            is_animating: snap.is_animating,
            next_expiry_ms: snap.next_expiry_ms,
            active_slot_key,
            slot_kind,
            hud_percent,
            privacy_mic_active,
            privacy_cam_active,
            active_summary,
            media: snap.media.map(Into::into),
            call: snap.call.map(Into::into),
            mascot: FfiMascotIntent {
                mood: snap.mascot.mood.into(),
                activity: snap.mascot.activity.into(),
                gaze_x_norm: snap.mascot.gaze_x_norm,
                gaze_y_norm: snap.mascot.gaze_y_norm,
                bounce_dp: snap.mascot.bounce_dp,
                scale_pulse: snap.mascot.scale_pulse,
                speech_text,
            },
            pomodoro_remaining_secs: snap.pomodoro.remaining_secs,
            pomodoro_running: snap.pomodoro.is_running,
            shelf_count: u32::try_from(snap.shelf_count).unwrap_or(u32::MAX),
        }
    }
}

#[uniffi::export]
impl OlloCoreHandle {
    #[uniffi::constructor]
    pub fn new(locale: FfiLocale, placement: FfiPlacement) -> Result<Arc<Self>, FfiError> {
        let cfg = OlloConfig {
            locale: locale.into(),
            placement: placement.into(),
            ..OlloConfig::default()
        };
        let core = OlloCore::new(cfg).map_err(|err| FfiError::InitFailed {
            detail: err.to_string(),
        })?;
        Ok(Arc::new(Self {
            core: Mutex::new(core),
        }))
    }

    pub fn snapshot(&self) -> FfiSnapshot {
        let core = self.lock_recovered();
        let snap = core.state.snapshot();
        Self::build_snapshot(&core, snap)
    }

    pub fn dispatch(&self, action: FfiAction) -> FfiSnapshot {
        let mut core = self.lock_recovered();
        let snap = core.dispatch(action.into());
        Self::build_snapshot(&core, snap)
    }

    pub fn tick(&self, dt_ms: u32, now_ms: u64) -> FfiSnapshot {
        let mut core = self.lock_recovered();
        let snap = core.dispatch(AppAction::Tick { dt_ms, now_ms });
        Self::build_snapshot(&core, snap)
    }

    pub fn toggle_expanded(&self) -> FfiSnapshot {
        let mut core = self.lock_recovered();
        let snap = core.dispatch(AppAction::ToggleExpanded);
        Self::build_snapshot(&core, snap)
    }

    pub fn select_tab(&self, tab: FfiActiveTab) -> FfiSnapshot {
        let mut core = self.lock_recovered();
        let snap = core.dispatch(AppAction::SelectTab(tab.into()));
        Self::build_snapshot(&core, snap)
    }

    pub fn set_locale(&self, locale: FfiLocale) -> FfiSnapshot {
        let mut core = self.lock_recovered();
        let snap = core.dispatch(AppAction::SetLocale(locale.into()));
        Self::build_snapshot(&core, snap)
    }

    pub fn trigger_hud(
        &self,
        key: String,
        metric: String,
        percent: u8,
        now_ms: u64,
        ttl_ms: u64,
    ) -> FfiSnapshot {
        let mut core = self.lock_recovered();
        let snap = core.dispatch(AppAction::TriggerHud {
            key,
            metric,
            percent,
            now_ms,
            ttl_ms,
        });
        Self::build_snapshot(&core, snap)
    }

    pub fn update_media(&self, now_ms: u64, media: Option<FfiMediaInput>) -> FfiSnapshot {
        let mut core = self.lock_recovered();
        let snap = core.dispatch(AppAction::UpdateMedia {
            now_ms,
            media: media.map(Into::into),
        });
        Self::build_snapshot(&core, snap)
    }

    pub fn request_media_command(&self, command: FfiMediaCommand) -> FfiSnapshot {
        let mut core = self.lock_recovered();
        let snap = core.dispatch(AppAction::RequestMediaCommand(command.into()));
        Self::build_snapshot(&core, snap)
    }

    pub fn take_media_commands(&self) -> Vec<FfiMediaCommand> {
        let mut core = self.lock_recovered();
        core.take_media_commands()
            .into_iter()
            .map(Into::into)
            .collect()
    }

    pub fn update_call(&self, now_ms: u64, call: Option<FfiCallState>) -> FfiSnapshot {
        let mut core = self.lock_recovered();
        let snap = core.dispatch(AppAction::UpdateCall {
            now_ms,
            call: call.map(Into::into),
        });
        Self::build_snapshot(&core, snap)
    }

    pub fn toggle_call_mute(&self) -> FfiSnapshot {
        let mut core = self.lock_recovered();
        let snap = core.dispatch(AppAction::ToggleCallMute);
        Self::build_snapshot(&core, snap)
    }

    pub fn update_privacy(
        &self,
        now_ms: u64,
        mic_active: bool,
        cam_active: bool,
        app_name: Option<String>,
    ) -> FfiSnapshot {
        let mut core = self.lock_recovered();
        let snap = core.dispatch(AppAction::UpdatePrivacy {
            now_ms,
            mic_active,
            cam_active,
            app_name,
        });
        Self::build_snapshot(&core, snap)
    }

    pub fn toggle_pomodoro(&self) -> FfiSnapshot {
        let mut core = self.lock_recovered();
        let snap = core.dispatch(AppAction::TogglePomodoro);
        Self::build_snapshot(&core, snap)
    }

    pub fn pet_mascot(&self) -> FfiSnapshot {
        let mut core = self.lock_recovered();
        let snap = core.dispatch(AppAction::PetMascot);
        Self::build_snapshot(&core, snap)
    }

    pub fn localize(&self, key: String) -> String {
        let core = self.lock_recovered();
        core.t(&key)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handle_roundtrips_actions_without_panicking() {
        let handle = OlloCoreHandle::new(FfiLocale::IdId, FfiPlacement::FloatingCapsule)
            .expect("handle init");
        assert_eq!(handle.localize("ollo-tab-shelf".to_owned()), "Rak File");
        let after_hud = handle.dispatch(FfiAction::TriggerHud {
            key: "hud:volume".to_owned(),
            metric: "Volume".to_owned(),
            percent: 72,
            now_ms: 100,
            ttl_ms: 1800,
        });
        assert_eq!(after_hud.shell_mode, FfiShellMode::Peek);
        assert_eq!(after_hud.active_summary, "Volume 72%");
        assert_eq!(after_hud.next_expiry_ms, Some(1900));
        assert_eq!(after_hud.slot_kind, Some(FfiSlotKind::TransientHud));
        assert_eq!(after_hud.hud_percent, Some(72));
        assert!(!after_hud.privacy_mic_active);
        assert!(!after_hud.privacy_cam_active);

        let brightness = handle.trigger_hud(
            "hud:brightness".to_owned(),
            "brightness".to_owned(),
            50,
            200,
            1800,
        );
        assert_eq!(brightness.active_summary, "Kecerahan 50%");
        assert_eq!(brightness.hud_percent, Some(50));

        let expired = handle.tick(16, 2100);
        assert_eq!(expired.shell_mode, FfiShellMode::Collapsed);
        assert_eq!(expired.next_expiry_ms, None);
        assert_eq!(expired.slot_kind, None);
        assert_eq!(expired.hud_percent, None);

        let privacy = handle.update_privacy(2200, true, true, Some("Meet".to_owned()));
        assert_eq!(privacy.shell_mode, FfiShellMode::Peek);
        assert_eq!(privacy.slot_kind, Some(FfiSlotKind::PrivacyAlert));
        assert!(privacy.privacy_mic_active);
        assert!(privacy.privacy_cam_active);
        assert_eq!(privacy.active_summary, "Mikrofon & Kamera aktif (Meet)");

        let cleared = handle.update_privacy(2300, false, false, None);
        assert_eq!(cleared.shell_mode, FfiShellMode::Collapsed);
        assert!(!cleared.privacy_mic_active);
        assert!(!cleared.privacy_cam_active);
    }

    #[test]
    fn handle_roundtrips_media_spectrum_commands_calls_and_lyrics() {
        let handle = OlloCoreHandle::new(FfiLocale::EnUs, FfiPlacement::FloatingCapsule)
            .expect("handle init");

        let media_snap = handle.update_media(
            100,
            Some(FfiMediaInput {
                title: "Midnight City".to_owned(),
                artist: "M83".to_owned(),
                album: "Hurry Up".to_owned(),
                source_app: "Spotify".to_owned(),
                position_ms: 42_000,
                duration_ms: 243_000,
                is_playing: true,
                lyric_line: Some("Waiting in a car".to_owned()),
                spectrum_bands: vec![1.4, -0.3, f32::NAN, 0.6],
            }),
        );
        let media = media_snap.media.expect("media state");
        assert_eq!(media.title, "Midnight City");
        assert_eq!(media.position_ms, 42_000);
        assert_eq!(media.duration_ms, 243_000);
        assert_eq!(media.lyric_line.as_deref(), Some("Waiting in a car"));
        assert_eq!(media.spectrum_bands, vec![1.0, 0.0, 0.0, 0.6, 0.0, 0.0]);

        handle.request_media_command(FfiMediaCommand::Previous);
        handle.dispatch(FfiAction::RequestMediaCommand {
            command: FfiMediaCommand::PlayPause,
        });
        assert_eq!(
            handle.take_media_commands(),
            vec![FfiMediaCommand::Previous, FfiMediaCommand::PlayPause]
        );
        assert!(handle.take_media_commands().is_empty());

        let call_snap = handle.update_call(
            200,
            Some(FfiCallState {
                caller: "Standup".to_owned(),
                elapsed_secs: 65,
                muted: false,
            }),
        );
        assert_eq!(call_snap.slot_kind, Some(FfiSlotKind::CriticalCall));
        assert_eq!(
            call_snap.call,
            Some(FfiCallState {
                caller: "Standup".to_owned(),
                elapsed_secs: 65,
                muted: false,
            })
        );
        assert!(call_snap.media.is_some());

        let muted = handle.toggle_call_mute();
        assert_eq!(muted.call.as_ref().map(|c| c.muted), Some(true));
        let ended = handle.update_call(300, None);
        assert_eq!(ended.call, None);
        assert_eq!(ended.slot_kind, Some(FfiSlotKind::MediaLive));

        let url = build_lrclib_url(
            "Midnight City".to_owned(),
            "M83".to_owned(),
            None,
            Some(243),
        )
        .expect("lrclib url");
        assert!(url.contains("track_name=Midnight%20City"));

        let raw = br#"{"syncedLyrics":"[00:10.00]Line A\n[00:20.00]Line B"}"#.to_vec();
        let doc = parse_lrclib_response(raw).expect("parsed doc");
        assert_eq!(
            resolve_lyric_line(doc, 15_000, 0).as_deref(),
            Some("Line A")
        );
    }
}
