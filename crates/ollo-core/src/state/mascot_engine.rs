use crate::config::MascotTintMode;
use crate::generated_tokens::{mascot_bounds, mascot_timing};
use crate::state::geometry::ShellMode;
use crate::state::mascot::{
    DefaultTamagotchiAdapter, MascotActivity, MascotAdapter, MascotFrameIntent, MascotMood,
    MascotState, PetIntensity,
};

const MAX_RECENT_TAPS: usize = 3;
const WARM_AFFECTION_THRESHOLD: u8 = 70;
const SLEEPY_ENERGY_THRESHOLD: u8 = 20;
const WAKE_ENERGY_FLOOR: u8 = 60;
const BURST_STEP_MS: u64 = 16;

/// Deterministic 3-layer mood priority, TTL auto-decay, combo petting, and 0%-idle-CPU wake scheduler.
#[derive(Debug, Clone, Default)]
pub struct MascotEngine {
    last_interaction_ms: u64,
    privacy_alert: bool,
    focus_active: bool,
    music_playing: bool,
    holding_file: bool,
    pointer_hovered: bool,
    manual_gaze: Option<(f32, f32)>,
    proud_until_ms: Option<u64>,
    playful_until_ms: Option<u64>,
    curious_until_ms: Option<u64>,
    greeting_until_ms: Option<u64>,
    thinking_until_ms: Option<u64>,
    recent_taps_ms: Vec<u64>,
    pet_burst_start_ms: Option<u64>,
    pet_burst_until_ms: Option<u64>,
    last_pet_was_rub: bool,
    blink_start_ms: Option<u64>,
    next_blink_at_ms: Option<u64>,
}

impl MascotEngine {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_privacy_alert(&mut self, mascot: &mut MascotState, active: bool, now_ms: u64) {
        self.privacy_alert = active;
        if active {
            self.blink_start_ms = None;
        }
        self.recompute(mascot, now_ms);
    }

    pub fn set_focus_active(&mut self, mascot: &mut MascotState, active: bool, now_ms: u64) {
        if active {
            self.note_interaction_inner(mascot, now_ms);
            self.blink_start_ms = None;
            self.next_blink_at_ms = None;
            self.curious_until_ms = None;
            self.thinking_until_ms = None;
            self.greeting_until_ms = None;
        }
        self.focus_active = active;
        self.recompute(mascot, now_ms);
    }

    pub fn reward_focus_complete(&mut self, mascot: &mut MascotState, now_ms: u64) {
        self.focus_active = false;
        self.last_interaction_ms = now_ms;
        mascot.reward_focus_session();
        self.proud_until_ms = Some(now_ms.saturating_add(mascot_timing::PROUD_TTL_MS));
        self.blink_start_ms = None;
        self.recompute(mascot, now_ms);
    }

    pub fn set_music_playing(&mut self, mascot: &mut MascotState, playing: bool, now_ms: u64) {
        if playing {
            self.last_interaction_ms = now_ms;
        }
        self.music_playing = playing;
        self.recompute(mascot, now_ms);
    }

    pub fn set_holding_file(&mut self, mascot: &mut MascotState, holding: bool, now_ms: u64) {
        if holding {
            self.note_interaction_inner(mascot, now_ms);
        }
        self.holding_file = holding;
        self.recompute(mascot, now_ms);
    }

    pub fn set_pointer_hover(&mut self, mascot: &mut MascotState, hovered: bool, now_ms: u64) {
        self.pointer_hovered = hovered;
        if hovered {
            self.blink_start_ms = None;
        }
        self.recompute(mascot, now_ms);
    }

    pub fn trigger_curious(&mut self, mascot: &mut MascotState, now_ms: u64) {
        self.curious_until_ms = Some(now_ms.saturating_add(mascot_timing::CURIOUS_TTL_MS));
        self.recompute(mascot, now_ms);
    }

    pub fn trigger_thinking(&mut self, mascot: &mut MascotState, now_ms: u64) {
        self.note_interaction_inner(mascot, now_ms);
        self.thinking_until_ms = Some(now_ms.saturating_add(mascot_timing::THINKING_TTL_MS));
        self.curious_until_ms = Some(now_ms.saturating_add(mascot_timing::CURIOUS_TTL_MS));
        self.recompute(mascot, now_ms);
    }

    pub fn set_gaze(&mut self, x_norm: f32, y_norm: f32) {
        let max_eye = mascot_bounds::MAX_EYE_OFFSET_NORM;
        let x = if x_norm.is_finite() {
            x_norm.clamp(-max_eye, max_eye)
        } else {
            0.0
        };
        let y = if y_norm.is_finite() {
            y_norm.clamp(-max_eye, max_eye)
        } else {
            0.0
        };
        self.manual_gaze = Some((x, y));
    }

    pub fn clear_gaze(&mut self) {
        self.manual_gaze = None;
    }

    pub fn note_interaction(&mut self, mascot: &mut MascotState, now_ms: u64) {
        self.note_interaction_inner(mascot, now_ms);
        self.recompute(mascot, now_ms);
    }

    pub fn pet(
        &mut self,
        mascot: &mut MascotState,
        requested: PetIntensity,
        now_ms: u64,
    ) -> PetIntensity {
        self.note_interaction_inner(mascot, now_ms);

        let effective = match requested {
            PetIntensity::Rub => {
                self.recent_taps_ms.clear();
                PetIntensity::Rub
            }
            PetIntensity::Tap => {
                let cutoff = now_ms.saturating_sub(mascot_timing::PET_COMBO_WINDOW_MS);
                self.recent_taps_ms.retain(|&ts| ts >= cutoff);
                self.recent_taps_ms.push(now_ms);
                if self.recent_taps_ms.len() >= MAX_RECENT_TAPS {
                    self.recent_taps_ms.clear();
                    PetIntensity::Rub
                } else {
                    PetIntensity::Tap
                }
            }
        };

        mascot.pet_interaction_with(effective);
        self.last_pet_was_rub = effective == PetIntensity::Rub;
        let ttl = if self.focus_active {
            mascot_timing::PLAYFUL_FOCUSED_TTL_MS
        } else {
            mascot_timing::PLAYFUL_TTL_MS
        };
        self.playful_until_ms = Some(now_ms.saturating_add(ttl));
        self.pet_burst_start_ms = Some(now_ms);
        self.pet_burst_until_ms = Some(now_ms.saturating_add(mascot_timing::PET_BURST_MS));
        self.blink_start_ms = None;

        self.recompute(mascot, now_ms);
        effective
    }

    pub fn tick(&mut self, mascot: &mut MascotState, now_ms: u64, _shell_mode: ShellMode) {
        self.recompute(mascot, now_ms);

        if mascot.mood == MascotMood::Calm && mascot.activity == MascotActivity::Idle {
            if let Some(start) = self.blink_start_ms {
                if now_ms >= start.saturating_add(mascot_timing::BLINK_DURATION_MS) {
                    self.blink_start_ms = None;
                    self.next_blink_at_ms =
                        Some(now_ms.saturating_add(mascot_timing::CALM_BLINK_INTERVAL_MS));
                }
            } else {
                let due = match self.next_blink_at_ms {
                    Some(ts) => ts,
                    None => {
                        let scheduled =
                            now_ms.saturating_add(mascot_timing::CALM_BLINK_INTERVAL_MS);
                        self.next_blink_at_ms = Some(scheduled);
                        scheduled
                    }
                };
                if now_ms >= due {
                    if now_ms < due.saturating_add(mascot_timing::BLINK_DURATION_MS) {
                        self.blink_start_ms = Some(due);
                    } else {
                        self.next_blink_at_ms =
                            Some(now_ms.saturating_add(mascot_timing::CALM_BLINK_INTERVAL_MS));
                    }
                }
            }
        } else {
            self.blink_start_ms = None;
            if mascot.mood == MascotMood::Focused
                || mascot.activity == MascotActivity::WorkingFocus
                || mascot.mood == MascotMood::Sleepy
            {
                self.next_blink_at_ms = None;
            }
        }
    }

    #[must_use]
    pub fn evaluate_frame(
        &self,
        mascot: &MascotState,
        now_ms: u64,
        audio_energy: f32,
        shell_mode: ShellMode,
        tint_mode: MascotTintMode,
    ) -> MascotFrameIntent {
        let mut frame = DefaultTamagotchiAdapter.evaluate_frame(mascot, now_ms, audio_energy);
        let max_eye = mascot_bounds::MAX_EYE_OFFSET_NORM;

        let is_locked_quiet = mascot.mood == MascotMood::Focused
            || mascot.activity == MascotActivity::WorkingFocus
            || mascot.mood == MascotMood::Sleepy;

        let blink_progress = self.blink_progress_at(now_ms);
        let pet_boost = self.pet_boost_at(now_ms);

        let (gaze_x, gaze_y) = if let Some((gx, gy)) = self.manual_gaze {
            (gx, gy)
        } else if mascot.activity == MascotActivity::Thinking {
            (0.45, -0.35)
        } else if mascot.activity == MascotActivity::HoldingFile {
            (0.0, 0.35)
        } else if shell_mode == ShellMode::Collapsed && is_locked_quiet {
            (0.0, 0.0)
        } else {
            (frame.gaze_x_norm, frame.gaze_y_norm)
        };

        let bounce_dp = if shell_mode == ShellMode::Collapsed
            && is_locked_quiet
            && self.pet_burst_until_ms.is_none()
        {
            0.0
        } else if pet_boost > 0.0 {
            let phase = (now_ms as f32) * 0.025;
            phase.sin() * (2.5 + 3.0 * pet_boost)
        } else {
            frame.bounce_dp
        };

        let speech_key = self.select_speech_key(mascot);
        let next_wake_ms = self.compute_next_wake_ms(mascot, now_ms);

        frame.gaze_x_norm = gaze_x.clamp(-max_eye, max_eye);
        frame.gaze_y_norm = gaze_y.clamp(-max_eye, max_eye);
        frame.bounce_dp = bounce_dp;
        frame.blink_progress = blink_progress;
        frame.pet_boost = pet_boost;
        frame.next_wake_ms = next_wake_ms;
        frame.mood_tint_monochrome = tint_mode == MascotTintMode::Monochrome;
        frame.focus_streak = mascot.focus_streak;
        frame.speech_key = Some(speech_key.to_owned());
        frame
    }

    fn note_interaction_inner(&mut self, mascot: &mut MascotState, now_ms: u64) {
        let was_sleepy =
            mascot.mood == MascotMood::Sleepy || self.is_baseline_sleepy(mascot, now_ms);
        if was_sleepy {
            mascot.energy = mascot.energy.max(WAKE_ENERGY_FLOOR);
            self.greeting_until_ms = Some(now_ms.saturating_add(mascot_timing::GREETING_TTL_MS));
        }
        self.last_interaction_ms = now_ms;
    }

    fn is_baseline_sleepy(&self, mascot: &MascotState, now_ms: u64) -> bool {
        let idle_long = now_ms.saturating_sub(self.last_interaction_ms)
            >= mascot_timing::SLEEPY_IDLE_MS
            && !self.focus_active
            && !self.music_playing
            && !self.holding_file
            && !self.privacy_alert
            && !self.pointer_hovered;
        idle_long || mascot.energy <= SLEEPY_ENERGY_THRESHOLD
    }

    fn recompute(&mut self, mascot: &mut MascotState, now_ms: u64) {
        prune_deadline(&mut self.proud_until_ms, now_ms);
        prune_deadline(&mut self.playful_until_ms, now_ms);
        prune_deadline(&mut self.curious_until_ms, now_ms);
        prune_deadline(&mut self.greeting_until_ms, now_ms);
        prune_deadline(&mut self.thinking_until_ms, now_ms);
        if prune_deadline(&mut self.pet_burst_until_ms, now_ms) {
            self.pet_burst_start_ms = None;
        }

        let baseline = if self.is_baseline_sleepy(mascot, now_ms) {
            MascotMood::Sleepy
        } else {
            MascotMood::Calm
        };

        mascot.mood = if self.privacy_alert {
            MascotMood::Alert
        } else if self.focus_active {
            if self.playful_until_ms.is_some() {
                MascotMood::Playful
            } else {
                MascotMood::Focused
            }
        } else if self.proud_until_ms.is_some() {
            MascotMood::Proud
        } else if self.playful_until_ms.is_some() {
            MascotMood::Playful
        } else if self.pointer_hovered || self.holding_file || self.curious_until_ms.is_some() {
            MascotMood::Curious
        } else {
            baseline
        };

        mascot.activity = if self.holding_file {
            MascotActivity::HoldingFile
        } else if self.thinking_until_ms.is_some() {
            MascotActivity::Thinking
        } else if self.greeting_until_ms.is_some() {
            MascotActivity::Greeting
        } else if self.focus_active {
            MascotActivity::WorkingFocus
        } else if self.music_playing {
            MascotActivity::ListeningMusic
        } else {
            MascotActivity::Idle
        };
    }

    fn blink_progress_at(&self, now_ms: u64) -> f32 {
        let Some(start) = self.blink_start_ms else {
            return 0.0;
        };
        let duration = mascot_timing::BLINK_DURATION_MS;
        let elapsed = now_ms.saturating_sub(start);
        if elapsed >= duration {
            return 0.0;
        }
        let half = (duration as f32) * 0.5;
        (1.0 - ((elapsed as f32) - half).abs() / half).clamp(0.0, 1.0)
    }

    fn pet_boost_at(&self, now_ms: u64) -> f32 {
        let (Some(start), Some(end)) = (self.pet_burst_start_ms, self.pet_burst_until_ms) else {
            return 0.0;
        };
        if now_ms >= end || end <= start {
            return 0.0;
        }
        let span = (end - start) as f32;
        let remaining = (end - now_ms) as f32;
        let peak = if self.last_pet_was_rub { 1.0 } else { 0.65 };
        ((remaining / span) * peak).clamp(0.0, 1.0)
    }

    fn select_speech_key(&self, mascot: &MascotState) -> &'static str {
        let warm = mascot.affection >= WARM_AFFECTION_THRESHOLD;
        if mascot.mood == MascotMood::Alert {
            return "ollo-mascot-alert";
        }
        if mascot.activity == MascotActivity::WorkingFocus {
            return "ollo-mascot-focus";
        }
        if mascot.activity == MascotActivity::ListeningMusic {
            return "ollo-mascot-music";
        }
        match mascot.mood {
            MascotMood::Proud => "ollo-mascot-proud",
            MascotMood::Playful => {
                if warm && self.last_pet_was_rub {
                    "ollo-mascot-pet-warm"
                } else if self.last_pet_was_rub {
                    "ollo-mascot-pet-rub"
                } else {
                    "ollo-mascot-pet-tap"
                }
            }
            MascotMood::Sleepy => "ollo-mascot-sleepy",
            MascotMood::Calm | MascotMood::Curious | MascotMood::Focused => {
                if warm {
                    "ollo-mascot-greeting-warm"
                } else {
                    "ollo-mascot-greeting"
                }
            }
            MascotMood::Alert => "ollo-mascot-alert",
        }
    }

    fn compute_next_wake_ms(&self, mascot: &MascotState, now_ms: u64) -> Option<u64> {
        let mut earliest: Option<u64> = None;
        let mut push_wake = |candidate: u64| {
            earliest = Some(match earliest {
                Some(current) => current.min(candidate),
                None => candidate,
            });
        };

        for deadline in [
            self.proud_until_ms,
            self.playful_until_ms,
            self.curious_until_ms,
            self.greeting_until_ms,
            self.thinking_until_ms,
            self.pet_burst_until_ms,
        ]
        .into_iter()
        .flatten()
        {
            if deadline > now_ms {
                push_wake(deadline);
            }
        }

        if let Some(end) = self.pet_burst_until_ms
            && end > now_ms
        {
            push_wake(now_ms.saturating_add(BURST_STEP_MS).min(end));
        }
        if let Some(end) = self.greeting_until_ms
            && end > now_ms
        {
            push_wake(now_ms.saturating_add(BURST_STEP_MS).min(end));
        }
        if let Some(end) = self.thinking_until_ms
            && end > now_ms
        {
            push_wake(now_ms.saturating_add(BURST_STEP_MS).min(end));
        }
        if let Some(start) = self.blink_start_ms {
            let blink_end = start.saturating_add(mascot_timing::BLINK_DURATION_MS);
            if blink_end > now_ms {
                push_wake(now_ms.saturating_add(BURST_STEP_MS).min(blink_end));
            }
        }

        let is_locked_quiet = mascot.mood == MascotMood::Focused
            || mascot.activity == MascotActivity::WorkingFocus
            || mascot.mood == MascotMood::Sleepy;
        if is_locked_quiet {
            return earliest;
        }

        if mascot.mood == MascotMood::Calm && mascot.activity == MascotActivity::Idle {
            let next_blink = self
                .next_blink_at_ms
                .filter(|&t| t > now_ms)
                .unwrap_or_else(|| now_ms.saturating_add(mascot_timing::CALM_BLINK_INTERVAL_MS));
            push_wake(next_blink);

            let sleepy_at = self
                .last_interaction_ms
                .saturating_add(mascot_timing::SLEEPY_IDLE_MS);
            if sleepy_at > now_ms {
                push_wake(sleepy_at);
            }
        }

        earliest
    }
}

fn prune_deadline(slot: &mut Option<u64>, now_ms: u64) -> bool {
    if slot.is_some_and(|deadline| now_ms >= deadline) {
        *slot = None;
        true
    } else {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alert_overrides_focus_and_petting_until_cleared() {
        let mut engine = MascotEngine::new();
        let mut mascot = MascotState::default();

        engine.set_focus_active(&mut mascot, true, 100);
        assert_eq!(mascot.mood, MascotMood::Focused);

        engine.set_privacy_alert(&mut mascot, true, 200);
        assert_eq!(mascot.mood, MascotMood::Alert);

        engine.pet(&mut mascot, PetIntensity::Rub, 300);
        assert_eq!(mascot.mood, MascotMood::Alert);

        engine.set_privacy_alert(&mut mascot, false, 400);
        assert_eq!(mascot.mood, MascotMood::Playful);

        engine.tick(&mut mascot, 2300, ShellMode::Collapsed);
        assert_eq!(mascot.mood, MascotMood::Focused);
    }

    #[test]
    fn reactive_ttls_auto_decay_to_baseline() {
        let mut engine = MascotEngine::new();
        let mut mascot = MascotState::default();

        engine.pet(&mut mascot, PetIntensity::Tap, 1000);
        assert_eq!(mascot.mood, MascotMood::Playful);
        engine.tick(&mut mascot, 4999, ShellMode::Collapsed);
        assert_eq!(mascot.mood, MascotMood::Playful);
        engine.tick(&mut mascot, 5000, ShellMode::Collapsed);
        assert_eq!(mascot.mood, MascotMood::Calm);

        engine.reward_focus_complete(&mut mascot, 6000);
        assert_eq!(mascot.mood, MascotMood::Proud);
        assert_eq!(mascot.focus_streak, 1);
        engine.tick(&mut mascot, 17_999, ShellMode::Collapsed);
        assert_eq!(mascot.mood, MascotMood::Proud);
        engine.tick(&mut mascot, 18_000, ShellMode::Collapsed);
        assert_eq!(mascot.mood, MascotMood::Calm);

        engine.trigger_thinking(&mut mascot, 20_000);
        assert_eq!(mascot.activity, MascotActivity::Thinking);
        assert_eq!(mascot.mood, MascotMood::Curious);
        engine.tick(&mut mascot, 20_400, ShellMode::Expanded);
        assert_eq!(mascot.activity, MascotActivity::Idle);
        assert_eq!(mascot.mood, MascotMood::Curious);
        engine.tick(&mut mascot, 24_000, ShellMode::Expanded);
        assert_eq!(mascot.mood, MascotMood::Calm);
    }

    #[test]
    fn sleepy_after_15_minutes_idle_wakes_with_greeting_and_locks_zero_cpu() {
        let mut engine = MascotEngine::new();
        let mut mascot = MascotState::default();

        let calm_frame = engine.evaluate_frame(
            &mascot,
            1000,
            0.0,
            ShellMode::Collapsed,
            MascotTintMode::OrganicMood,
        );
        assert!(calm_frame.next_wake_ms.is_some());

        engine.tick(
            &mut mascot,
            mascot_timing::SLEEPY_IDLE_MS,
            ShellMode::Collapsed,
        );
        assert_eq!(mascot.mood, MascotMood::Sleepy);
        let sleepy_frame = engine.evaluate_frame(
            &mascot,
            mascot_timing::SLEEPY_IDLE_MS,
            0.0,
            ShellMode::Collapsed,
            MascotTintMode::OrganicMood,
        );
        assert_eq!(sleepy_frame.next_wake_ms, None);
        assert_eq!(sleepy_frame.bounce_dp, 0.0);

        engine.note_interaction(&mut mascot, mascot_timing::SLEEPY_IDLE_MS + 100);
        assert_eq!(mascot.mood, MascotMood::Calm);
        assert_eq!(mascot.activity, MascotActivity::Greeting);

        engine.tick(
            &mut mascot,
            mascot_timing::SLEEPY_IDLE_MS + 100 + mascot_timing::GREETING_TTL_MS,
            ShellMode::Collapsed,
        );
        assert_eq!(mascot.activity, MascotActivity::Idle);
    }

    #[test]
    fn focus_lock_keeps_next_wake_none_at_rest_and_pet_combo_upgrades_to_rub() {
        let mut engine = MascotEngine::new();
        let mut mascot = MascotState::default();

        engine.set_focus_active(&mut mascot, true, 500);
        let focused = engine.evaluate_frame(
            &mascot,
            500,
            0.0,
            ShellMode::Collapsed,
            MascotTintMode::Monochrome,
        );
        assert_eq!(focused.mood, MascotMood::Focused);
        assert_eq!(focused.next_wake_ms, None);
        assert_eq!(focused.bounce_dp, 0.0);
        assert!(focused.mood_tint_monochrome);

        engine.set_focus_active(&mut mascot, false, 600);
        let start_affection = mascot.affection;
        assert_eq!(
            engine.pet(&mut mascot, PetIntensity::Tap, 1000),
            PetIntensity::Tap
        );
        assert_eq!(mascot.affection, start_affection + 3);
        assert_eq!(
            engine.pet(&mut mascot, PetIntensity::Tap, 1400),
            PetIntensity::Tap
        );
        assert_eq!(mascot.affection, start_affection + 6);
        assert_eq!(
            engine.pet(&mut mascot, PetIntensity::Tap, 1900),
            PetIntensity::Rub
        );
        assert_eq!(mascot.affection, start_affection + 12);

        let frame = engine.evaluate_frame(
            &mascot,
            1950,
            0.0,
            ShellMode::Expanded,
            MascotTintMode::OrganicMood,
        );
        assert!(frame.pet_boost > 0.5);
        assert_eq!(frame.speech_key.as_deref(), Some("ollo-mascot-pet-rub"));

        mascot.affection = 75;
        let warm_frame = engine.evaluate_frame(
            &mascot,
            1960,
            0.0,
            ShellMode::Expanded,
            MascotTintMode::OrganicMood,
        );
        assert_eq!(
            warm_frame.speech_key.as_deref(),
            Some("ollo-mascot-pet-warm")
        );
    }

    #[test]
    fn calm_micro_blink_pulses_and_returns_to_idle_wake() {
        let mut engine = MascotEngine::new();
        let mut mascot = MascotState::default();

        engine.tick(&mut mascot, 100, ShellMode::Collapsed);
        let idle = engine.evaluate_frame(
            &mascot,
            100,
            0.0,
            ShellMode::Collapsed,
            MascotTintMode::OrganicMood,
        );
        let blink_at = idle.next_wake_ms.expect("calm schedules next blink");
        assert_eq!(idle.blink_progress, 0.0);

        engine.tick(&mut mascot, blink_at + 105, ShellMode::Collapsed);
        let mid_blink = engine.evaluate_frame(
            &mascot,
            blink_at + 105,
            0.0,
            ShellMode::Collapsed,
            MascotTintMode::OrganicMood,
        );
        assert!(mid_blink.blink_progress > 0.8);

        engine.tick(
            &mut mascot,
            blink_at + mascot_timing::BLINK_DURATION_MS + 1,
            ShellMode::Collapsed,
        );
        let after = engine.evaluate_frame(
            &mascot,
            blink_at + mascot_timing::BLINK_DURATION_MS + 1,
            0.0,
            ShellMode::Collapsed,
            MascotTintMode::OrganicMood,
        );
        assert_eq!(after.blink_progress, 0.0);
        assert!(after.next_wake_ms.is_some_and(|w| w > blink_at + 3000));
    }
}
