use serde::{Deserialize, Serialize};

use crate::config::ShellPlacement;
use crate::generated_tokens::{geometry as tok_geo, motion as tok_motion};

/// Layer 1 visual footprint mode of the Ollo Island shell.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ShellMode {
    /// Completely hidden (e.g. fullscreen game suppression or user toggle).
    Hidden,
    /// Quiet resting pill.
    #[default]
    Collapsed,
    /// Active single-slot capsule (media visualizer, live call pill, timer).
    Compact,
    /// Temporary wider notification/HUD strip.
    Peek,
    /// Multi-tab interactive control panel.
    Expanded,
    /// Drag-over drop receiver target expansion.
    DragTarget,
}

impl ShellMode {
    /// Target logical `(width_dp, height_dp, corner_radius_dp)` sourced from design tokens.
    #[must_use]
    pub const fn target_dimensions(self) -> (f32, f32, f32) {
        match self {
            Self::Hidden => (0.0, 0.0, 0.0),
            Self::Collapsed => (
                tok_geo::COLLAPSED_WIDTH_DP,
                tok_geo::COLLAPSED_HEIGHT_DP,
                tok_geo::PILL_CORNER_RADIUS_DP,
            ),
            Self::Compact => (
                tok_geo::COMPACT_WIDTH_DP,
                tok_geo::COMPACT_HEIGHT_DP,
                tok_geo::PILL_CORNER_RADIUS_DP,
            ),
            Self::Peek => (
                tok_geo::PEEK_WIDTH_DP,
                tok_geo::PEEK_HEIGHT_DP,
                tok_geo::PILL_CORNER_RADIUS_DP,
            ),
            Self::Expanded => (
                tok_geo::EXPANDED_WIDTH_DP,
                tok_geo::EXPANDED_HEIGHT_DP,
                tok_geo::CARD_CORNER_RADIUS_DP,
            ),
            Self::DragTarget => (
                tok_geo::DRAG_TARGET_WIDTH_DP,
                tok_geo::DRAG_TARGET_HEIGHT_DP,
                tok_geo::CARD_CORNER_RADIUS_DP,
            ),
        }
    }
}

/// Critically-damped 1D spring solver for 0%-idle-CPU shell transitions.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Spring1D {
    pub value: f32,
    pub target: f32,
    pub velocity: f32,
    pub stiffness: f32,
    pub damping: f32,
}

impl Spring1D {
    #[must_use]
    pub const fn settled(initial: f32, stiffness: f32, damping: f32) -> Self {
        Self {
            value: initial,
            target: initial,
            velocity: 0.0,
            stiffness,
            damping,
        }
    }

    pub fn set_target(&mut self, target: f32) {
        self.target = target;
    }

    /// Advances the spring by `dt_secs` (clamped to avoid unstable large steps).
    /// Returns `true` if still moving, or `false` once snapped cleanly to rest.
    pub fn step(&mut self, dt_secs: f32) -> bool {
        let dt = dt_secs.clamp(0.0, 0.05);
        if dt <= 0.0 {
            return !self.is_at_rest();
        }
        let displacement = self.value - self.target;
        let accel = -self.stiffness * displacement - self.damping * self.velocity;
        self.velocity += accel * dt;
        self.value += self.velocity * dt;

        let eps = tok_motion::SPRING_REST_EPSILON;
        if (self.value - self.target).abs() <= eps && self.velocity.abs() <= eps {
            self.value = self.target;
            self.velocity = 0.0;
            false
        } else {
            true
        }
    }

    #[must_use]
    pub fn is_at_rest(&self) -> bool {
        let eps = tok_motion::SPRING_REST_EPSILON;
        (self.value - self.target).abs() <= eps && self.velocity.abs() <= eps
    }
}

/// Layer 1 geometry state tracking shell mode, placement, and animated bounds.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ShellGeometryState {
    pub mode: ShellMode,
    pub placement: ShellPlacement,
    pub physical_notch_width_dp: f32,
    pub width: Spring1D,
    pub height: Spring1D,
    pub corner_radius: Spring1D,
    pub content_opacity: Spring1D,
}

impl Default for ShellGeometryState {
    fn default() -> Self {
        let (w, h, r) = ShellMode::Collapsed.target_dimensions();
        Self {
            mode: ShellMode::Collapsed,
            placement: ShellPlacement::NotchAttached,
            physical_notch_width_dp: 0.0,
            width: Spring1D::settled(
                w,
                tok_motion::SPRING_SHELL_STIFFNESS,
                tok_motion::SPRING_SHELL_DAMPING,
            ),
            height: Spring1D::settled(
                h,
                tok_motion::SPRING_SHELL_STIFFNESS,
                tok_motion::SPRING_SHELL_DAMPING,
            ),
            corner_radius: Spring1D::settled(
                r,
                tok_motion::SPRING_SHELL_STIFFNESS,
                tok_motion::SPRING_SHELL_DAMPING,
            ),
            content_opacity: Spring1D::settled(
                1.0,
                tok_motion::SPRING_TAB_STIFFNESS,
                tok_motion::SPRING_TAB_DAMPING,
            ),
        }
    }
}

impl ShellGeometryState {
    /// Updates target shell mode and sets spring targets accordingly.
    pub fn set_mode(&mut self, mode: ShellMode) {
        self.mode = mode;
        let (w, h, r) = mode.target_dimensions();
        let target_w = if self.placement == ShellPlacement::NotchSplit
            && self.physical_notch_width_dp > 0.0
            && mode != ShellMode::Hidden
        {
            w + self.physical_notch_width_dp
        } else {
            w
        };
        self.width.set_target(target_w);
        self.height.set_target(h);
        self.corner_radius.set_target(r);
        self.content_opacity
            .set_target(if mode == ShellMode::Hidden { 0.0 } else { 1.0 });
    }

    /// Advances all active springs. Returns `true` if another animation frame is needed.
    pub fn tick(&mut self, dt_secs: f32) -> bool {
        let m_w = self.width.step(dt_secs);
        let m_h = self.height.step(dt_secs);
        let m_r = self.corner_radius.step(dt_secs);
        let m_o = self.content_opacity.step(dt_secs);
        m_w || m_h || m_r || m_o
    }

    #[must_use]
    pub fn is_animating(&self) -> bool {
        !self.width.is_at_rest()
            || !self.height.is_at_rest()
            || !self.corner_radius.is_at_rest()
            || !self.content_opacity.is_at_rest()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spring_converges_and_stops_animating() {
        let mut geo = ShellGeometryState::default();
        assert!(!geo.is_animating());

        geo.set_mode(ShellMode::Expanded);
        assert!(geo.is_animating());

        let mut still_moving = true;
        for _ in 0..240 {
            still_moving = geo.tick(1.0 / 60.0);
            if !still_moving {
                break;
            }
        }
        assert!(!still_moving);
        assert!(!geo.is_animating());
        assert_eq!(geo.width.value, tok_geo::EXPANDED_WIDTH_DP);
        assert_eq!(geo.height.value, tok_geo::EXPANDED_HEIGHT_DP);
    }

    #[test]
    fn notch_split_expands_around_physical_notch() {
        let mut geo = ShellGeometryState {
            placement: ShellPlacement::NotchSplit,
            physical_notch_width_dp: 160.0,
            ..ShellGeometryState::default()
        };
        geo.set_mode(ShellMode::Compact);
        assert_eq!(geo.width.target, tok_geo::COMPACT_WIDTH_DP + 160.0);
    }
}
