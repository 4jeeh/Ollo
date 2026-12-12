use ollo_core::generated_tokens::geometry;
#[cfg(target_os = "windows")]
use ollo_core::{AppAction, MediaCommand};
use ollo_core::{RenderSnapshot, ShellMode, ShellPlacement};
#[cfg(target_os = "windows")]
use ollo_renderer::{ShellHitAction, ShellLayoutRegions};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct PillRect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

#[cfg(target_os = "windows")]
pub(super) struct HitLayout {
    regions: ShellLayoutRegions,
    mode: ShellMode,
    scale: f64,
}

#[cfg(target_os = "windows")]
impl HitLayout {
    pub fn new(snapshot: &RenderSnapshot, canvas_width: u32, scale: f64) -> Self {
        Self {
            regions: ShellLayoutRegions::compute(snapshot, f64::from(canvas_width) / scale),
            mode: snapshot.shell_mode,
            scale,
        }
    }

    pub fn action(&self, x: i32, y: i32) -> Option<AppAction> {
        let action = self.regions.hit_test(
            f64::from(x) / self.scale,
            f64::from(y) / self.scale,
            self.mode,
        )?;
        Some(match action {
            ShellHitAction::ToggleExpanded => AppAction::ToggleExpanded,
            ShellHitAction::SelectTab(tab) => AppAction::SelectTab(tab),
            ShellHitAction::TogglePomodoro => AppAction::TogglePomodoro,
            ShellHitAction::PetMascot => AppAction::PetMascot,
            ShellHitAction::MediaPrev => AppAction::RequestMediaCommand(MediaCommand::Previous),
            ShellHitAction::MediaPlayPause => {
                AppAction::RequestMediaCommand(MediaCommand::PlayPause)
            }
            ShellHitAction::MediaNext => AppAction::RequestMediaCommand(MediaCommand::Next),
            ShellHitAction::ToggleCallMute => AppAction::ToggleCallMute,
        })
    }
}

impl PillRect {
    pub fn from_snapshot(snapshot: &RenderSnapshot, canvas_width: u32, scale: f64) -> Self {
        if snapshot.shell_mode == ShellMode::Hidden {
            return Self::default();
        }

        let width = f64::from(snapshot.width_dp).max(1.0) * scale;
        let height = f64::from(snapshot.height_dp).max(1.0) * scale;
        let left = (f64::from(canvas_width) - width) * 0.5;
        let top = match snapshot.placement {
            ShellPlacement::FloatingCapsule => f64::from(geometry::TOP_MARGIN_FLOATING_DP) * scale,
            ShellPlacement::NotchAttached | ShellPlacement::NotchSplit => 0.0,
        };

        Self {
            left: left.floor() as i32,
            top: top.floor() as i32,
            right: (left + width).ceil() as i32,
            bottom: (top + height).ceil() as i32,
        }
    }

    pub fn contains(self, x: i32, y: i32) -> bool {
        (self.left..self.right).contains(&x) && (self.top..self.bottom).contains(&y)
    }
}
