use serde::{Deserialize, Serialize};

/// Current Pomodoro interval phase.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum PomodoroPhase {
    #[default]
    Focus,
    ShortBreak,
    LongBreak,
}

/// Deterministic Pomodoro focus timer state.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PomodoroState {
    pub phase: PomodoroPhase,
    pub remaining_secs: u32,
    pub is_running: bool,
    pub completed_focus_cycles: u32,
}

impl Default for PomodoroState {
    fn default() -> Self {
        Self {
            phase: PomodoroPhase::Focus,
            remaining_secs: 25 * 60,
            is_running: false,
            completed_focus_cycles: 0,
        }
    }
}

impl PomodoroState {
    pub fn toggle(&mut self) {
        self.is_running = !self.is_running;
    }

    pub fn reset(&mut self) {
        self.is_running = false;
        self.remaining_secs = Self::duration_for(self.phase);
    }

    /// Advances the timer by `elapsed_secs`. Returns `true` if a focus phase completed.
    pub fn tick_secs(&mut self, elapsed_secs: u32) -> bool {
        if !self.is_running || elapsed_secs == 0 {
            return false;
        }
        if elapsed_secs < self.remaining_secs {
            self.remaining_secs -= elapsed_secs;
            return false;
        }
        let completed_focus = self.phase == PomodoroPhase::Focus;
        if completed_focus {
            self.completed_focus_cycles = self.completed_focus_cycles.saturating_add(1);
            self.phase = if self.completed_focus_cycles.is_multiple_of(4) {
                PomodoroPhase::LongBreak
            } else {
                PomodoroPhase::ShortBreak
            };
        } else {
            self.phase = PomodoroPhase::Focus;
        }
        self.remaining_secs = Self::duration_for(self.phase);
        self.is_running = false;
        completed_focus
    }

    #[must_use]
    pub const fn duration_for(phase: PomodoroPhase) -> u32 {
        match phase {
            PomodoroPhase::Focus => 25 * 60,
            PomodoroPhase::ShortBreak => 5 * 60,
            PomodoroPhase::LongBreak => 15 * 60,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn focus_completion_transitions_to_break() {
        let mut timer = PomodoroState::default();
        timer.toggle();
        let completed = timer.tick_secs(25 * 60);
        assert!(completed);
        assert_eq!(timer.phase, PomodoroPhase::ShortBreak);
        assert_eq!(timer.completed_focus_cycles, 1);
        assert!(!timer.is_running);
    }
}
