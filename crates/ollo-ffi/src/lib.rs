//! UniFFI bindings crate exposing `ollo-core` to Android (Kotlin/Compose) and macOS (Swift).
//! Isolates `uniffi` (`MPL-2.0`) behind this boundary crate so `ollo-core` remains `MIT OR Apache-2.0`.

mod types;

use std::sync::{Arc, Mutex, MutexGuard};

use ollo_core::features::{LrcLine, LrcQuery, LrcTrack, LyricsDocument, NotesStore};
use ollo_core::{AppAction, OlloConfig, OlloCore, RenderSnapshot, SlotPayload};

pub use types::*;

uniffi::setup_scaffolding!();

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
        let speech_text = snap.mascot.speech_key.as_deref().map(|key| {
            if key == "ollo-mascot-music" {
                let title = snap
                    .media
                    .as_ref()
                    .map(|m| m.title.as_str())
                    .filter(|t| !t.trim().is_empty())
                    .unwrap_or("Ollo");
                core.i18n
                    .text_with_args(snap.locale, key, &[("title", title)])
            } else {
                core.t(key)
            }
        });

        FfiSnapshot {
            locale: snap.locale.into(),
            placement: snap.placement.into(),
            config: FfiConfigState::from(&snap.config),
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
                blink_progress: snap.mascot.blink_progress,
                pet_boost: snap.mascot.pet_boost,
                next_wake_ms: snap.mascot.next_wake_ms,
                mood_tint_monochrome: snap.mascot.mood_tint_monochrome,
                focus_streak: snap.mascot.focus_streak,
                speech_text,
            },
            assistant_reply: snap.assistant_reply.map(Into::into),
            assistant_input_open: snap.assistant_input_open,
            assistant_input_text: snap.assistant_input_text,
            pomodoro_remaining_secs: snap.pomodoro.remaining_secs,
            pomodoro_running: snap.pomodoro.is_running,
            shelf_count: u32::try_from(snap.shelf_count).unwrap_or(u32::MAX),
            shelf_items: snap.shelf_items.into_iter().map(Into::into).collect(),
            notes_text: snap.notes_text,
            clipboard: snap.clipboard.into_iter().map(Into::into).collect(),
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

    #[uniffi::constructor]
    pub fn new_from_config_json(
        config_json: String,
        initial_notes: String,
    ) -> Result<Arc<Self>, FfiError> {
        let cfg = if config_json.trim().is_empty() {
            OlloConfig::default()
        } else {
            OlloConfig::from_json(&config_json).unwrap_or_default()
        };
        let mut core = OlloCore::new(cfg).map_err(|err| FfiError::InitFailed {
            detail: err.to_string(),
        })?;
        let mut notes = NotesStore::new();
        let _ = notes.set_text(&initial_notes);
        core.state.load_notes(notes);
        Ok(Arc::new(Self {
            core: Mutex::new(core),
        }))
    }

    pub fn export_config_json(&self) -> String {
        let core = self.lock_recovered();
        core.state.config.to_json_pretty().unwrap_or_default()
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

    pub fn take_clipboard_requests(&self) -> Vec<String> {
        let mut core = self.lock_recovered();
        core.take_clipboard_requests()
    }

    pub fn take_shelf_exports(&self) -> Vec<FfiShelfEntry> {
        let mut core = self.lock_recovered();
        core.take_shelf_exports()
            .into_iter()
            .map(Into::into)
            .collect()
    }

    pub fn take_removed_shelf_items(&self) -> Vec<FfiShelfEntry> {
        let mut core = self.lock_recovered();
        core.take_removed_shelf_items()
            .into_iter()
            .map(Into::into)
            .collect()
    }

    pub fn take_config_dirty(&self) -> bool {
        let mut core = self.lock_recovered();
        core.take_config_dirty()
    }

    pub fn take_notes_dirty(&self) -> bool {
        let mut core = self.lock_recovered();
        core.take_notes_dirty()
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

    pub fn reset_pomodoro(&self) -> FfiSnapshot {
        let mut core = self.lock_recovered();
        let snap = core.dispatch(AppAction::ResetPomodoro);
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
