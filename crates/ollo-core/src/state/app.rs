use crate::config::{FeatureFlagKind, OlloConfig};
use crate::features::{
    AssistantContext, AssistantIntent, ClipboardHistory, NotesStore, PomodoroState, ShelfEntry,
    ShelfStore, WeatherSnapshot, build_localized_reply, classify_intent, sanitize_assistant_draft,
    sanitize_assistant_prompt,
};
use crate::i18n::I18nCatalog;
pub use crate::state::actions::{ActiveTab, AppAction, RenderSnapshot};
use crate::state::geometry::{ShellGeometryState, ShellMode};
use crate::state::mascot::{AssistantResponse, MascotState, PetIntensity};
use crate::state::mascot_engine::MascotEngine;
use crate::state::queue::{
    CallSnapshot, MediaCommand, MediaSnapshot, PrioritySlotQueue, SlotItem, SlotKind, SlotPayload,
};

const MAX_PENDING_COMMANDS: usize = 32;
const MAX_PENDING_SHELF_REMOVALS: usize = 64;

/// Unified 3-layer core state machine coordinating geometry, priority slots, and mascot.
#[derive(Debug)]
pub struct OlloAppState {
    pub config: OlloConfig,
    pub geometry: ShellGeometryState,
    pub queue: PrioritySlotQueue,
    pub mascot: MascotState,
    mascot_engine: MascotEngine,
    pub active_tab: ActiveTab,
    pub pomodoro: PomodoroState,
    pub shelf: ShelfStore,
    pub notes: NotesStore,
    pub clipboard: ClipboardHistory,
    pub weather: Option<WeatherSnapshot>,
    assistant_reply: Option<AssistantResponse>,
    assistant_input_open: bool,
    assistant_input_text: String,
    fullscreen_suppressed: bool,
    elapsed_ms: u64,
    last_now_ms: u64,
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
            mascot_engine: MascotEngine::new(),
            active_tab: ActiveTab::Media,
            pomodoro: PomodoroState::default(),
            shelf: ShelfStore::default(),
            notes: NotesStore::default(),
            clipboard: ClipboardHistory::new(),
            weather: None,
            assistant_reply: None,
            assistant_input_open: false,
            assistant_input_text: String::new(),
            fullscreen_suppressed: false,
            elapsed_ms: 0,
            last_now_ms: 0,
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
                if !self.user_expanded {
                    self.close_assistant_input();
                }
                self.geometry.set_mode(mode);
            }
            AppAction::ToggleExpanded => {
                self.user_expanded = !self.user_expanded;
                if self.user_expanded {
                    let now = self.current_clock_ms();
                    self.mascot_engine.note_interaction(&mut self.mascot, now);
                } else {
                    self.close_assistant_input();
                }
                self.recompute_target_mode();
            }
            AppAction::SelectTab(tab) => {
                if tab != ActiveTab::Companion {
                    self.close_assistant_input();
                    self.mascot_engine.clear_gaze();
                }
                self.active_tab = tab;
                let now = self.current_clock_ms();
                self.mascot_engine.note_interaction(&mut self.mascot, now);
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
                    let now = self.current_clock_ms();
                    if !enabled {
                        match flag {
                            FeatureFlagKind::FileShelf => {
                                self.queue.dismiss("drag:hover");
                                self.mascot_engine
                                    .set_holding_file(&mut self.mascot, false, now);
                            }
                            FeatureFlagKind::Pomodoro => {
                                self.pomodoro.is_running = false;
                                self.pomodoro_accum_ms = 0;
                                self.queue.dismiss("focus:pomodoro");
                                self.mascot_engine
                                    .set_focus_active(&mut self.mascot, false, now);
                            }
                            _ => {}
                        }
                    }
                    self.recompute_target_mode();
                }
            }
            AppAction::SetMascotTintMode(mode) => {
                if self.config.mascot_tint_mode != mode {
                    self.config.mascot_tint_mode = mode;
                    self.config_dirty = true;
                }
            }
            AppAction::SetFullscreenSuppressed(suppressed) => {
                self.fullscreen_suppressed = suppressed;
                if suppressed && self.config.auto_shrink_fullscreen {
                    self.user_expanded = false;
                    self.close_assistant_input();
                }
                self.recompute_target_mode();
            }
            AppAction::UpdateMedia { now_ms, media } => {
                self.observe_clock(now_ms);
                match media.map(MediaSnapshot::sanitized) {
                    Some(snapshot) => {
                        self.mascot_engine.set_music_playing(
                            &mut self.mascot,
                            snapshot.is_playing,
                            now_ms,
                        );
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
                        self.mascot_engine
                            .set_music_playing(&mut self.mascot, false, now_ms);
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
                self.observe_clock(now_ms);
                let active = mic_active || cam_active;
                self.mascot_engine
                    .set_privacy_alert(&mut self.mascot, active, now_ms);
                if active {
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
                }
                self.recompute_target_mode();
            }
            AppAction::SetDragHover {
                active,
                file_count,
                now_ms,
            } => {
                self.observe_clock(now_ms);
                let holding = active && self.config.features.file_shelf;
                self.mascot_engine
                    .set_holding_file(&mut self.mascot, holding, now_ms);
                if holding {
                    self.queue.upsert(SlotItem {
                        key: "drag:hover".to_owned(),
                        kind: SlotKind::DragHover,
                        payload: SlotPayload::DragDrop { file_count },
                        updated_at_ms: now_ms,
                        expires_at_ms: None,
                    });
                } else {
                    self.queue.dismiss("drag:hover");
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
                self.toggle_pomodoro_at(self.current_clock_ms());
            }
            AppAction::ResetPomodoro => {
                let now = self.current_clock_ms();
                self.pomodoro.reset();
                self.pomodoro_accum_ms = 0;
                self.queue.dismiss("focus:pomodoro");
                self.mascot_engine
                    .set_focus_active(&mut self.mascot, false, now);
                self.recompute_target_mode();
            }
            AppAction::PetMascot => {
                let now = self.current_clock_ms();
                self.mascot_engine
                    .pet(&mut self.mascot, PetIntensity::Tap, now);
            }
            AppAction::PetMascotWithIntensity { intensity, now_ms } => {
                self.observe_clock(now_ms);
                self.mascot_engine.pet(&mut self.mascot, intensity, now_ms);
            }
            AppAction::SetPointerHover { hovered, now_ms } => {
                self.observe_clock(now_ms);
                self.mascot_engine
                    .set_pointer_hover(&mut self.mascot, hovered, now_ms);
            }
            AppAction::SetMascotGaze { x_norm, y_norm } => {
                self.mascot_engine.set_gaze(x_norm, y_norm);
            }
            AppAction::QueryAssistant { prompt, now_ms } => {
                self.handle_assistant_query(&prompt, now_ms);
            }
            AppAction::ToggleAssistantInput(open) => {
                self.assistant_input_open = open;
                if open {
                    self.active_tab = ActiveTab::Companion;
                    self.user_expanded = true;
                    let now = self.current_clock_ms();
                    self.mascot_engine.note_interaction(&mut self.mascot, now);
                    self.recompute_target_mode();
                } else {
                    self.assistant_input_text.clear();
                }
            }
            AppAction::SetAssistantInputText(text) => {
                self.assistant_input_text = sanitize_assistant_draft(&text);
            }
        }
    }

    fn observe_clock(&mut self, now_ms: u64) {
        if now_ms > self.last_now_ms {
            self.last_now_ms = now_ms;
        }
    }

    fn current_clock_ms(&self) -> u64 {
        self.last_now_ms.max(self.elapsed_ms)
    }

    fn close_assistant_input(&mut self) {
        self.assistant_input_open = false;
        self.assistant_input_text.clear();
    }

    fn toggle_pomodoro_at(&mut self, now_ms: u64) {
        if !self.config.features.pomodoro && !self.pomodoro.is_running {
            return;
        }
        self.pomodoro.toggle();
        self.pomodoro_accum_ms = 0;
        self.mascot_engine
            .set_focus_active(&mut self.mascot, self.pomodoro.is_running, now_ms);
        self.sync_pomodoro_slot(now_ms);
        self.recompute_target_mode();
    }

    fn handle_assistant_query(&mut self, raw_prompt: &str, now_ms: u64) {
        self.observe_clock(now_ms);
        self.close_assistant_input();
        let prompt = sanitize_assistant_prompt(raw_prompt);
        let intent = classify_intent(&prompt);

        match intent {
            AssistantIntent::ToggleFocus => self.toggle_pomodoro_at(now_ms),
            AssistantIntent::OpenShelf => {
                self.active_tab = ActiveTab::Shelf;
                self.user_expanded = true;
                self.mascot_engine.trigger_curious(&mut self.mascot, now_ms);
                self.recompute_target_mode();
            }
            AssistantIntent::ShowStatus
            | AssistantIntent::EvaluateMath
            | AssistantIntent::Fallback => {
                self.mascot_engine
                    .trigger_thinking(&mut self.mascot, now_ms);
            }
        }

        let ctx = AssistantContext {
            mood: self.mascot.mood,
            focus_streak: self.mascot.focus_streak,
            pomodoro_running: self.pomodoro.is_running,
            pomodoro_remaining_secs: self.pomodoro.remaining_secs,
            shelf_count: self.shelf.len(),
        };
        let reply = I18nCatalog::shared().map_or_else(
            || AssistantResponse {
                summary: "Local assistant ready.".to_owned(),
                suggested_action: None,
            },
            |i18n| build_localized_reply(self.config.locale, i18n, &prompt, intent, ctx),
        );
        self.assistant_reply = Some(reply);
    }

    fn handle_tick(&mut self, dt_ms: u32, now_ms: u64) {
        self.elapsed_ms = self.elapsed_ms.saturating_add(u64::from(dt_ms));
        self.observe_clock(now_ms);
        let clock_ms = self.current_clock_ms();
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
                    self.mascot_engine
                        .reward_focus_complete(&mut self.mascot, clock_ms);
                } else if !self.pomodoro.is_running {
                    self.pomodoro_accum_ms = 0;
                    self.mascot_engine
                        .set_focus_active(&mut self.mascot, false, clock_ms);
                }
                self.sync_pomodoro_slot(clock_ms);
                recompute = true;
            }
        } else {
            self.pomodoro_accum_ms = 0;
        }

        self.mascot_engine
            .tick(&mut self.mascot, clock_ms, self.geometry.mode);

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

        let mascot = self.mascot_engine.evaluate_frame(
            &self.mascot,
            self.current_clock_ms(),
            audio_energy,
            self.geometry.mode,
            self.config.mascot_tint_mode,
        );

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
            assistant_reply: self.assistant_reply.clone(),
            assistant_input_open: self.assistant_input_open,
            assistant_input_text: self.assistant_input_text.clone(),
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
