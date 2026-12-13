use serde::{Deserialize, Serialize};

use crate::config::{FeatureFlagKind, LocaleId, OlloConfig, ShellPlacement};
use crate::features::{
    ClipboardEntry, ClipboardHistory, NotesStore, PomodoroState, ShelfEntry, ShelfStore,
    WeatherSnapshot,
};
use crate::state::geometry::{ShellGeometryState, ShellMode};
use crate::state::mascot::{
    DefaultTamagotchiAdapter, MascotActivity, MascotAdapter, MascotFrameIntent, MascotMood,
    MascotState,
};
use crate::state::queue::{
    CallSnapshot, MediaCommand, MediaSnapshot, PrioritySlotQueue, SlotItem, SlotKind, SlotPayload,
};

const MAX_PENDING_COMMANDS: usize = 32;
const MAX_PENDING_SHELF_REMOVALS: usize = 64;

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
    pub pomodoro: PomodoroState,
    pub shelf_count: usize,
    pub shelf_items: Vec<ShelfEntry>,
    pub notes_text: String,
    pub clipboard: Vec<ClipboardEntry>,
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
    pub notes: NotesStore,
    pub clipboard: ClipboardHistory,
    pub weather: Option<WeatherSnapshot>,
    fullscreen_suppressed: bool,
    elapsed_ms: u64,
    pomodoro_accum_ms: u32,
    user_expanded: bool,
    pending_media_commands: Vec<MediaCommand>,
    pending_clipboard_requests: Vec<String>,
    pending_shelf_exports: Vec<ShelfEntry>,
    pending_shelf_removals: Vec<ShelfEntry>,
    config_dirty: bool,
    notes_dirty: bool,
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
            notes: NotesStore::default(),
            clipboard: ClipboardHistory::new(),
            weather: None,
            fullscreen_suppressed: false,
            elapsed_ms: 0,
            pomodoro_accum_ms: 0,
            user_expanded: false,
            pending_media_commands: Vec::new(),
            pending_clipboard_requests: Vec::new(),
            pending_shelf_exports: Vec::new(),
            pending_shelf_removals: Vec::new(),
            config_dirty: false,
            notes_dirty: false,
        }
    }

    /// Hydrates initial persisted notes without flagging `notes_dirty`.
    pub fn load_notes(&mut self, notes: NotesStore) {
        self.notes = notes;
        self.notes_dirty = false;
    }

    /// Drains queued outbound media transport commands for host OS execution.
    pub fn take_media_commands(&mut self) -> Vec<MediaCommand> {
        std::mem::take(&mut self.pending_media_commands)
    }

    /// Drains queued outbound clipboard write requests for host OS execution.
    pub fn take_clipboard_requests(&mut self) -> Vec<String> {
        std::mem::take(&mut self.pending_clipboard_requests)
    }

    /// Drains queued outbound shelf export / drag-out requests for host OS execution.
    pub fn take_shelf_exports(&mut self) -> Vec<ShelfEntry> {
        std::mem::take(&mut self.pending_shelf_exports)
    }

    /// Drains removed/cleared shelf entries so the host can delete sandboxed copies safely.
    pub fn take_removed_shelf_items(&mut self) -> Vec<ShelfEntry> {
        std::mem::take(&mut self.pending_shelf_removals)
    }

    /// Returns `true` and resets the dirty flag if user config changed since the last drain.
    pub fn take_config_dirty(&mut self) -> bool {
        std::mem::take(&mut self.config_dirty)
    }

    /// Returns `true` and resets the dirty flag if scratch notes changed since the last drain.
    pub fn take_notes_dirty(&mut self) -> bool {
        std::mem::take(&mut self.notes_dirty)
    }

    /// Processes an incoming event and updates all three layers deterministically.
    pub fn dispatch(&mut self, action: AppAction) {
        match action {
            AppAction::Tick { dt_ms, now_ms } => self.handle_tick(dt_ms, now_ms),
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
                if self.config.locale != locale {
                    self.config.locale = locale;
                    self.config_dirty = true;
                }
            }
            AppAction::SetPlacement {
                placement,
                physical_notch_width_dp,
            } => {
                if self.config.placement != placement {
                    self.config.placement = placement;
                    self.config_dirty = true;
                }
                self.geometry.placement = placement;
                self.geometry.physical_notch_width_dp = physical_notch_width_dp.max(0.0);
                self.recompute_target_mode();
            }
            AppAction::SetAutoShrinkFullscreen(enabled) => {
                if self.config.auto_shrink_fullscreen != enabled {
                    self.config.auto_shrink_fullscreen = enabled;
                    self.config_dirty = true;
                    self.recompute_target_mode();
                }
            }
            AppAction::SetFeatureFlag { flag, enabled } => {
                if self.config.features.set(flag, enabled) {
                    self.config_dirty = true;
                    if !enabled {
                        match flag {
                            FeatureFlagKind::FileShelf => {
                                self.queue.dismiss("drag:hover");
                                if self.mascot.activity == MascotActivity::HoldingFile {
                                    self.mascot.activity = MascotActivity::Idle;
                                }
                            }
                            FeatureFlagKind::Pomodoro => {
                                self.pomodoro.is_running = false;
                                self.pomodoro_accum_ms = 0;
                                self.queue.dismiss("focus:pomodoro");
                                if self.mascot.activity == MascotActivity::WorkingFocus {
                                    self.mascot.activity = MascotActivity::Idle;
                                    self.mascot.mood = MascotMood::Calm;
                                }
                            }
                            _ => {}
                        }
                    }
                    self.recompute_target_mode();
                }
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
                push_bounded(
                    &mut self.pending_media_commands,
                    command,
                    MAX_PENDING_COMMANDS,
                );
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
            AppAction::StageShelfItem(entry) => {
                if self.config.features.file_shelf {
                    let _ = self.shelf.insert_entry(entry);
                }
            }
            AppAction::RemoveShelfItem { id } => {
                if let Ok(removed) = self.shelf.remove(&id) {
                    push_bounded(
                        &mut self.pending_shelf_removals,
                        removed,
                        MAX_PENDING_SHELF_REMOVALS,
                    );
                }
            }
            AppAction::ClearShelf => {
                for removed in self.shelf.clear() {
                    push_bounded(
                        &mut self.pending_shelf_removals,
                        removed,
                        MAX_PENDING_SHELF_REMOVALS,
                    );
                }
            }
            AppAction::RequestShelfExport { id } => {
                if let Some(entry) = self.shelf.get(&id).cloned() {
                    push_bounded(&mut self.pending_shelf_exports, entry, MAX_PENDING_COMMANDS);
                }
            }
            AppAction::UpdateNotes { text } => {
                if self.notes.set_text(&text) {
                    self.notes_dirty = true;
                }
            }
            AppAction::PushClipboardEntry {
                text,
                sensitive,
                now_ms,
            } => {
                let _ = self.clipboard.push(
                    &text,
                    sensitive,
                    self.config.features.privacy_redaction,
                    now_ms,
                );
            }
            AppAction::CopyClipboardEntry { id } => {
                if let Some(entry) = self.clipboard.get(id)
                    && !entry.redacted
                    && let Some(text) = &entry.text
                {
                    push_bounded(
                        &mut self.pending_clipboard_requests,
                        text.clone(),
                        MAX_PENDING_COMMANDS,
                    );
                }
            }
            AppAction::ClearClipboard => {
                self.clipboard.clear();
            }
            AppAction::TogglePomodoro => {
                if !self.config.features.pomodoro && !self.pomodoro.is_running {
                    return;
                }
                self.pomodoro.toggle();
                self.pomodoro_accum_ms = 0;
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
                self.pomodoro_accum_ms = 0;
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

    fn handle_tick(&mut self, dt_ms: u32, now_ms: u64) {
        self.elapsed_ms = self.elapsed_ms.saturating_add(u64::from(dt_ms));
        let _ = self.geometry.tick(dt_ms as f32 / 1000.0);
        let mut recompute = self.queue.prune_expired(now_ms);

        if self.pomodoro.is_running {
            self.pomodoro_accum_ms = self.pomodoro_accum_ms.saturating_add(dt_ms);
            let elapsed_secs = self.pomodoro_accum_ms / 1000;
            if elapsed_secs > 0 {
                self.pomodoro_accum_ms %= 1000;
                let completed_focus = self.pomodoro.tick_secs(elapsed_secs);
                if completed_focus {
                    self.pomodoro_accum_ms = 0;
                    self.mascot.mood = MascotMood::Proud;
                    self.mascot.activity = MascotActivity::Idle;
                } else if !self.pomodoro.is_running {
                    self.pomodoro_accum_ms = 0;
                    if self.mascot.activity == MascotActivity::WorkingFocus {
                        self.mascot.activity = MascotActivity::Idle;
                        self.mascot.mood = MascotMood::Calm;
                    }
                }
                self.sync_pomodoro_slot(now_ms);
                recompute = true;
            }
        } else {
            self.pomodoro_accum_ms = 0;
        }

        if recompute {
            self.recompute_target_mode();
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
            config: self.config.clone(),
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
            shelf_items: self.shelf.entries().to_vec(),
            notes_text: self.notes.text().to_owned(),
            clipboard: self.clipboard.entries().to_vec(),
            weather: self.weather.clone(),
        }
    }
}

fn push_bounded<T>(queue: &mut Vec<T>, item: T, limit: usize) {
    if queue.len() >= limit {
        queue.remove(0);
    }
    queue.push(item);
}

#[cfg(test)]
#[path = "app_tests.rs"]
mod tests;
