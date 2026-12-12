use serde::{Deserialize, Serialize};

use crate::config::{LocaleId, OlloConfig, ShellPlacement};
use crate::features::{PomodoroState, ShelfStore, WeatherSnapshot};
use crate::state::geometry::{ShellGeometryState, ShellMode};
use crate::state::mascot::{
    DefaultTamagotchiAdapter, MascotActivity, MascotAdapter, MascotFrameIntent, MascotMood,
    MascotState,
};
use crate::state::queue::{
    CallSnapshot, MediaCommand, MediaSnapshot, PrioritySlotQueue, SlotItem, SlotKind, SlotPayload,
};

const MAX_PENDING_MEDIA_COMMANDS: usize = 32;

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
    TogglePomodoro,
    ResetPomodoro,
    PetMascot,
}

/// Complete immutable snapshot consumed by `ollo-renderer` and Android Compose UI.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RenderSnapshot {
    pub locale: LocaleId,
    pub placement: ShellPlacement,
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
    pub pomodoro: PomodoroState,
    pub shelf_count: usize,
    pub weather: Option<WeatherSnapshot>,
}

/// Unified 3-layer core state machine coordinating geometry, priority slots, and mascot.
#[derive(Debug)]
pub struct OlloAppState {
    pub config: OlloConfig,
    pub geometry: ShellGeometryState,
    pub queue: PrioritySlotQueue,
    pub mascot: MascotState,
    pub active_tab: ActiveTab,
    pub pomodoro: PomodoroState,
    pub shelf: ShelfStore,
    pub weather: Option<WeatherSnapshot>,
    fullscreen_suppressed: bool,
    elapsed_ms: u64,
    user_expanded: bool,
    pending_media_commands: Vec<MediaCommand>,
}

impl Default for OlloAppState {
    fn default() -> Self {
        Self::new(OlloConfig::default())
    }
}

impl OlloAppState {
    #[must_use]
    pub fn new(config: OlloConfig) -> Self {
        let mut geometry = ShellGeometryState {
            placement: config.placement,
            ..ShellGeometryState::default()
        };
        geometry.set_mode(ShellMode::Collapsed);
        Self {
            config,
            geometry,
            queue: PrioritySlotQueue::new(),
            mascot: MascotState::default(),
            active_tab: ActiveTab::Media,
            pomodoro: PomodoroState::default(),
            shelf: ShelfStore::default(),
            weather: None,
            fullscreen_suppressed: false,
            elapsed_ms: 0,
            user_expanded: false,
            pending_media_commands: Vec::new(),
        }
    }

    /// Drains queued outbound media transport commands for host OS execution.
    pub fn take_media_commands(&mut self) -> Vec<MediaCommand> {
        std::mem::take(&mut self.pending_media_commands)
    }

    /// Processes an incoming event and updates all three layers deterministically.
    pub fn dispatch(&mut self, action: AppAction) {
        match action {
            AppAction::Tick { dt_ms, now_ms } => {
                self.elapsed_ms = self.elapsed_ms.saturating_add(u64::from(dt_ms));
                let _ = self.geometry.tick(dt_ms as f32 / 1000.0);
                if self.queue.prune_expired(now_ms) {
                    self.recompute_target_mode();
                }
            }
            AppAction::SetShellMode(mode) => {
                self.user_expanded = mode == ShellMode::Expanded;
                self.geometry.set_mode(mode);
            }
            AppAction::ToggleExpanded => {
                self.user_expanded = !self.user_expanded;
                self.recompute_target_mode();
            }
            AppAction::SelectTab(tab) => {
                self.active_tab = tab;
                if !self.user_expanded {
                    self.user_expanded = true;
                    self.recompute_target_mode();
                }
            }
            AppAction::SetLocale(locale) => {
                self.config.locale = locale;
            }
            AppAction::SetPlacement {
                placement,
                physical_notch_width_dp,
            } => {
                self.config.placement = placement;
                self.geometry.placement = placement;
                self.geometry.physical_notch_width_dp = physical_notch_width_dp.max(0.0);
                self.recompute_target_mode();
            }
            AppAction::SetFullscreenSuppressed(suppressed) => {
                self.fullscreen_suppressed = suppressed;
                if suppressed && self.config.auto_shrink_fullscreen {
                    self.user_expanded = false;
                }
                self.recompute_target_mode();
            }
            AppAction::UpdateMedia { now_ms, media } => {
                match media.map(MediaSnapshot::sanitized) {
                    Some(snapshot) => {
                        if snapshot.is_playing {
                            self.mascot.activity = MascotActivity::ListeningMusic;
                        } else if self.mascot.activity == MascotActivity::ListeningMusic {
                            self.mascot.activity = MascotActivity::Idle;
                        }
                        self.queue.upsert(SlotItem {
                            key: "media:active".to_owned(),
                            kind: SlotKind::MediaLive,
                            payload: SlotPayload::Media(snapshot),
                            updated_at_ms: now_ms,
                            expires_at_ms: None,
                        });
                    }
                    None => {
                        self.queue.dismiss("media:active");
                        if self.mascot.activity == MascotActivity::ListeningMusic {
                            self.mascot.activity = MascotActivity::Idle;
                        }
                    }
                }
                self.recompute_target_mode();
            }
            AppAction::RequestMediaCommand(command) => {
                if self.pending_media_commands.len() >= MAX_PENDING_MEDIA_COMMANDS {
                    self.pending_media_commands.remove(0);
                }
                self.pending_media_commands.push(command);
            }
            AppAction::UpdateCall { now_ms, call } => {
                match call {
                    Some(call) => {
                        self.queue.upsert(SlotItem {
                            key: "call:active".to_owned(),
                            kind: SlotKind::CriticalCall,
                            payload: SlotPayload::Call {
                                caller: call.caller,
                                elapsed_secs: call.elapsed_secs,
                                muted: call.muted,
                            },
                            updated_at_ms: now_ms,
                            expires_at_ms: None,
                        });
                    }
                    None => {
                        self.queue.dismiss("call:active");
                    }
                }
                self.recompute_target_mode();
            }
            AppAction::ToggleCallMute => {
                if let Some(slot) = self.queue.get_mut("call:active")
                    && let SlotPayload::Call { muted, .. } = &mut slot.payload
                {
                    *muted = !*muted;
                }
            }
            AppAction::TriggerHud {
                key,
                metric,
                percent,
                now_ms,
                ttl_ms,
            } => {
                if self.config.features.transient_huds {
                    self.queue.upsert(SlotItem {
                        key,
                        kind: SlotKind::TransientHud,
                        payload: SlotPayload::Hud {
                            metric,
                            percent: percent.min(100),
                        },
                        updated_at_ms: now_ms,
                        expires_at_ms: Some(now_ms.saturating_add(ttl_ms.max(250))),
                    });
                    self.recompute_target_mode();
                }
            }
            AppAction::UpdatePrivacy {
                now_ms,
                mic_active,
                cam_active,
                app_name,
            } => {
                if mic_active || cam_active {
                    self.mascot.mood = MascotMood::Alert;
                    self.queue.upsert(SlotItem {
                        key: "privacy:sensors".to_owned(),
                        kind: SlotKind::PrivacyAlert,
                        payload: SlotPayload::Privacy {
                            mic_active,
                            cam_active,
                            app_name,
                        },
                        updated_at_ms: now_ms,
                        expires_at_ms: None,
                    });
                } else {
                    self.queue.dismiss("privacy:sensors");
                    if self.mascot.mood == MascotMood::Alert {
                        self.mascot.mood = MascotMood::Calm;
                    }
                }
                self.recompute_target_mode();
            }
            AppAction::SetDragHover {
                active,
                file_count,
                now_ms,
            } => {
                if active && self.config.features.file_shelf {
                    self.mascot.activity = MascotActivity::HoldingFile;
                    self.queue.upsert(SlotItem {
                        key: "drag:hover".to_owned(),
                        kind: SlotKind::DragHover,
                        payload: SlotPayload::DragDrop { file_count },
                        updated_at_ms: now_ms,
                        expires_at_ms: None,
                    });
                } else {
                    self.queue.dismiss("drag:hover");
                    if self.mascot.activity == MascotActivity::HoldingFile {
                        self.mascot.activity = MascotActivity::Idle;
                    }
                }
                self.recompute_target_mode();
            }
            AppAction::TogglePomodoro => {
                self.pomodoro.toggle();
                if self.pomodoro.is_running {
                    self.mascot.mood = MascotMood::Focused;
                    self.mascot.activity = MascotActivity::WorkingFocus;
                } else if self.mascot.activity == MascotActivity::WorkingFocus {
                    self.mascot.activity = MascotActivity::Idle;
                    self.mascot.mood = MascotMood::Calm;
                }
                self.sync_pomodoro_slot(self.elapsed_ms);
                self.recompute_target_mode();
            }
            AppAction::ResetPomodoro => {
                self.pomodoro.reset();
                self.queue.dismiss("focus:pomodoro");
                if self.mascot.activity == MascotActivity::WorkingFocus {
                    self.mascot.activity = MascotActivity::Idle;
                    self.mascot.mood = MascotMood::Calm;
                }
                self.recompute_target_mode();
            }
            AppAction::PetMascot => {
                self.mascot.pet_interaction();
            }
        }
    }

    fn sync_pomodoro_slot(&mut self, now_ms: u64) {
        if self.pomodoro.is_running {
            self.queue.upsert(SlotItem {
                key: "focus:pomodoro".to_owned(),
                kind: SlotKind::FocusTimer,
                payload: SlotPayload::Timer {
                    label: "Pomodoro".to_owned(),
                    remaining_secs: self.pomodoro.remaining_secs,
                    is_running: true,
                },
                updated_at_ms: now_ms,
                expires_at_ms: None,
            });
        } else {
            self.queue.dismiss("focus:pomodoro");
        }
    }

    fn recompute_target_mode(&mut self) {
        if self.fullscreen_suppressed && self.config.auto_shrink_fullscreen {
            let allow_critical = self
                .queue
                .active_slot()
                .is_some_and(|s| s.kind >= SlotKind::PrivacyAlert);
            if !allow_critical {
                self.geometry.set_mode(ShellMode::Collapsed);
                return;
            }
        }

        if self.user_expanded {
            self.geometry.set_mode(ShellMode::Expanded);
            return;
        }

        let mode = self
            .queue
            .active_slot()
            .map_or(ShellMode::Collapsed, |slot| {
                slot.kind.preferred_shell_mode()
            });
        self.geometry.set_mode(mode);
    }

    /// Produces an immutable snapshot for UI rendering or FFI serialization.
    #[must_use]
    pub fn snapshot(&self) -> RenderSnapshot {
        let active_slot = self.queue.active_slot().cloned();
        let media = self
            .queue
            .get("media:active")
            .and_then(|s| match &s.payload {
                SlotPayload::Media(m) => Some(m.clone()),
                _ => None,
            });
        let call = self
            .queue
            .get("call:active")
            .and_then(|s| match &s.payload {
                SlotPayload::Call {
                    caller,
                    elapsed_secs,
                    muted,
                } => Some(CallSnapshot {
                    caller: caller.clone(),
                    elapsed_secs: *elapsed_secs,
                    muted: *muted,
                }),
                _ => None,
            });
        let audio_energy = media
            .as_ref()
            .filter(|m| m.is_playing)
            .map(|m| m.spectrum_bands.iter().copied().sum::<f32>() / 6.0)
            .unwrap_or(0.0);

        let mascot_adapter = DefaultTamagotchiAdapter;
        let mascot = mascot_adapter.evaluate_frame(&self.mascot, self.elapsed_ms, audio_energy);

        RenderSnapshot {
            locale: self.config.locale,
            placement: self.geometry.placement,
            shell_mode: self.geometry.mode,
            active_tab: self.active_tab,
            width_dp: self.geometry.width.value,
            height_dp: self.geometry.height.value,
            corner_radius_dp: self.geometry.corner_radius.value,
            content_opacity: self.geometry.content_opacity.value,
            is_animating: self.geometry.is_animating(),
            next_expiry_ms: self.queue.next_expiry_ms(),
            active_slot,
            media,
            call,
            mascot,
            pomodoro: self.pomodoro.clone(),
            shelf_count: self.shelf.len(),
            weather: self.weather.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn app_state_transitions_and_pomodoro_mascot_sync() {
        let mut app = OlloAppState::default();
        app.dispatch(AppAction::TogglePomodoro);
        let snap = app.snapshot();
        assert_eq!(snap.shell_mode, ShellMode::Compact);
        assert_eq!(snap.mascot.activity, MascotActivity::WorkingFocus);

        app.dispatch(AppAction::SetDragHover {
            active: true,
            file_count: 2,
            now_ms: 500,
        });
        assert_eq!(app.snapshot().shell_mode, ShellMode::DragTarget);

        app.dispatch(AppAction::SetDragHover {
            active: false,
            file_count: 0,
            now_ms: 800,
        });
        assert_eq!(app.snapshot().shell_mode, ShellMode::Compact);
    }

    #[test]
    fn snapshot_exposes_next_expiry_ms_and_extends_on_burst_upsert() {
        let mut app = OlloAppState::default();
        assert_eq!(app.snapshot().next_expiry_ms, None);

        app.dispatch(AppAction::TriggerHud {
            key: "hud:volume".to_owned(),
            metric: "volume".to_owned(),
            percent: 20,
            now_ms: 1000,
            ttl_ms: 1800,
        });
        assert_eq!(app.snapshot().next_expiry_ms, Some(2800));
        assert_eq!(app.queue.len(), 1);

        // Burst update deduplicates in place and extends the deadline.
        app.dispatch(AppAction::TriggerHud {
            key: "hud:volume".to_owned(),
            metric: "volume".to_owned(),
            percent: 80,
            now_ms: 1500,
            ttl_ms: 1800,
        });
        assert_eq!(app.queue.len(), 1);
        assert_eq!(app.snapshot().next_expiry_ms, Some(3300));

        app.dispatch(AppAction::Tick {
            dt_ms: 16,
            now_ms: 3300,
        });
        assert_eq!(app.snapshot().next_expiry_ms, None);
        assert_eq!(app.snapshot().shell_mode, ShellMode::Collapsed);
    }

    #[test]
    fn fullscreen_suppression_hides_hud_and_media_but_allows_privacy_alert() {
        let mut app = OlloAppState::default();
        app.dispatch(AppAction::ToggleExpanded);
        assert_eq!(app.snapshot().shell_mode, ShellMode::Expanded);

        app.dispatch(AppAction::SetFullscreenSuppressed(true));
        assert_eq!(app.snapshot().shell_mode, ShellMode::Collapsed);

        app.dispatch(AppAction::UpdateMedia {
            now_ms: 100,
            media: Some(MediaSnapshot {
                title: "Track".to_owned(),
                is_playing: true,
                ..MediaSnapshot::default()
            }),
        });
        assert_eq!(app.snapshot().shell_mode, ShellMode::Collapsed);

        app.dispatch(AppAction::TriggerHud {
            key: "hud:volume".to_owned(),
            metric: "volume".to_owned(),
            percent: 55,
            now_ms: 200,
            ttl_ms: 1800,
        });
        assert_eq!(app.snapshot().shell_mode, ShellMode::Collapsed);

        app.dispatch(AppAction::UpdatePrivacy {
            now_ms: 300,
            mic_active: true,
            cam_active: false,
            app_name: Some("Meet".to_owned()),
        });
        assert_eq!(app.snapshot().shell_mode, ShellMode::Peek);

        app.dispatch(AppAction::UpdatePrivacy {
            now_ms: 400,
            mic_active: false,
            cam_active: false,
            app_name: None,
        });
        assert_eq!(app.snapshot().shell_mode, ShellMode::Collapsed);

        app.dispatch(AppAction::SetFullscreenSuppressed(false));
        assert_eq!(app.snapshot().shell_mode, ShellMode::Peek);
    }

    #[test]
    fn media_commands_queue_and_drain_in_order() {
        let mut app = OlloAppState::default();
        assert!(app.take_media_commands().is_empty());

        app.dispatch(AppAction::RequestMediaCommand(MediaCommand::Previous));
        app.dispatch(AppAction::RequestMediaCommand(MediaCommand::PlayPause));
        app.dispatch(AppAction::RequestMediaCommand(MediaCommand::Next));

        assert_eq!(
            app.take_media_commands(),
            vec![
                MediaCommand::Previous,
                MediaCommand::PlayPause,
                MediaCommand::Next,
            ]
        );
        assert!(app.take_media_commands().is_empty());
    }

    #[test]
    fn critical_call_preempts_hud_and_media_survives_fullscreen_and_toggles_mute() {
        let mut app = OlloAppState::default();
        app.dispatch(AppAction::UpdateMedia {
            now_ms: 100,
            media: Some(MediaSnapshot {
                title: "Midnight City".to_owned(),
                artist: "M83".to_owned(),
                is_playing: true,
                spectrum_bands: [1.5, -0.2, f32::NAN, 0.5, 0.25, 0.8],
                ..MediaSnapshot::default()
            }),
        });
        let media_snap = app.snapshot();
        let active_media = media_snap.media.as_ref().expect("media in snapshot");
        assert_eq!(active_media.spectrum_bands, [1.0, 0.0, 0.0, 0.5, 0.25, 0.8]);

        app.dispatch(AppAction::TriggerHud {
            key: "hud:volume".to_owned(),
            metric: "volume".to_owned(),
            percent: 70,
            now_ms: 200,
            ttl_ms: 1800,
        });
        assert_eq!(
            app.snapshot().active_slot.as_ref().map(|s| s.kind),
            Some(SlotKind::TransientHud)
        );
        assert!(app.snapshot().media.is_some());

        app.dispatch(AppAction::SetFullscreenSuppressed(true));
        assert_eq!(app.snapshot().shell_mode, ShellMode::Collapsed);

        app.dispatch(AppAction::UpdateCall {
            now_ms: 300,
            call: Some(CallSnapshot {
                caller: "Design Sync".to_owned(),
                elapsed_secs: 42,
                muted: false,
            }),
        });
        let call_snap = app.snapshot();
        assert_eq!(call_snap.shell_mode, ShellMode::Compact);
        assert_eq!(
            call_snap.active_slot.as_ref().map(|s| s.kind),
            Some(SlotKind::CriticalCall)
        );
        assert_eq!(
            call_snap.call,
            Some(CallSnapshot {
                caller: "Design Sync".to_owned(),
                elapsed_secs: 42,
                muted: false,
            })
        );

        app.dispatch(AppAction::ToggleCallMute);
        assert_eq!(app.snapshot().call.map(|c| c.muted), Some(true));
        app.dispatch(AppAction::ToggleCallMute);
        assert_eq!(app.snapshot().call.map(|c| c.muted), Some(false));

        // Ending call under fullscreen collapses cleanly; exiting fullscreen restores media.
        app.dispatch(AppAction::UpdateCall {
            now_ms: 2500,
            call: None,
        });
        app.dispatch(AppAction::Tick {
            dt_ms: 16,
            now_ms: 2500,
        });
        assert_eq!(app.snapshot().call, None);
        assert_eq!(app.snapshot().shell_mode, ShellMode::Collapsed);

        app.dispatch(AppAction::SetFullscreenSuppressed(false));
        assert_eq!(app.snapshot().shell_mode, ShellMode::Compact);
        assert_eq!(
            app.snapshot().active_slot.as_ref().map(|s| s.kind),
            Some(SlotKind::MediaLive)
        );
    }
}
