//! UniFFI bindings crate exposing `ollo-core` to Android (Kotlin/Compose) and macOS (Swift).
//! Isolates `uniffi` (`MPL-2.0`) behind this boundary crate so `ollo-core` remains `MIT OR Apache-2.0`.

use std::sync::{Arc, Mutex, MutexGuard};

use ollo_core::{
    ActiveTab, AppAction, LocaleId, MascotActivity, MascotMood, MediaSnapshot, OlloConfig,
    OlloCore, RenderSnapshot, ShellMode, ShellPlacement,
};
use thiserror::Error;

uniffi::setup_scaffolding!();

#[derive(Debug, Error, uniffi::Error)]
pub enum FfiError {
    #[error("core initialization failed: {message}")]
    InitFailed { message: String },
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

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiMediaInput {
    pub title: String,
    pub artist: String,
    pub album: String,
    pub source_app: String,
    pub position_ms: u64,
    pub duration_ms: u64,
    pub is_playing: bool,
    pub lyric_line: Option<String>,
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
    pub active_slot_key: Option<String>,
    pub active_summary: String,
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
        let active_summary = match snap.active_slot.as_ref().map(|s| &s.payload) {
            Some(ollo_core::SlotPayload::Media(m)) => {
                if m.artist.is_empty() {
                    m.title.clone()
                } else {
                    format!("{} — {}", m.title, m.artist)
                }
            }
            Some(ollo_core::SlotPayload::Hud { metric, percent }) => {
                format!("{metric}: {percent}%")
            }
            Some(ollo_core::SlotPayload::Timer {
                label,
                remaining_secs,
                ..
            }) => format!(
                "{label} {:02}:{:02}",
                remaining_secs / 60,
                remaining_secs % 60
            ),
            Some(ollo_core::SlotPayload::Call { caller, .. }) => caller.clone(),
            Some(ollo_core::SlotPayload::Privacy {
                mic_active,
                cam_active,
                ..
            }) => match (mic_active, cam_active) {
                (_, true) => core.t("ollo-hud-cam-active"),
                (true, false) => core.t("ollo-hud-mic-active"),
                _ => core.t("ollo-status-idle"),
            },
            Some(ollo_core::SlotPayload::Notification { title, .. }) => title.clone(),
            Some(ollo_core::SlotPayload::DragDrop { file_count }) => core.i18n.text_with_number(
                snap.locale,
                "ollo-shelf-count",
                "count",
                i64::from(*file_count),
            ),
            Some(ollo_core::SlotPayload::Ambient { clock_label, .. }) => clock_label.clone(),
            None => core.t("ollo-status-idle"),
        };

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
            active_slot_key,
            active_summary,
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
            message: err.to_string(),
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
        let mapped = media.map(|m| MediaSnapshot {
            title: m.title,
            artist: m.artist,
            album: m.album,
            source_app: m.source_app,
            position_ms: m.position_ms,
            duration_ms: m.duration_ms,
            is_playing: m.is_playing,
            lyric_line: m.lyric_line,
            spectrum_bands: [0.0; 6],
        });
        let snap = core.dispatch(AppAction::UpdateMedia {
            now_ms,
            media: mapped,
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
        let after_hud =
            handle.trigger_hud("hud:volume".to_owned(), "Volume".to_owned(), 72, 100, 1800);
        assert_eq!(after_hud.shell_mode, FfiShellMode::Peek);
        assert_eq!(after_hud.active_summary, "Volume: 72%");
    }
}
