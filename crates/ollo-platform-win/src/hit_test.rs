use ollo_core::generated_tokens::geometry;
#[cfg(target_os = "windows")]
use ollo_core::{AppAction, MediaCommand, PetIntensity};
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
    shelf_ids: Vec<String>,
    clipboard_ids: Vec<u64>,
}

#[cfg(target_os = "windows")]
impl HitLayout {
    pub fn new(snapshot: &RenderSnapshot, canvas_width: u32, scale: f64) -> Self {
        Self {
            regions: ShellLayoutRegions::compute(snapshot, f64::from(canvas_width) / scale),
            mode: snapshot.shell_mode,
            scale,
            shelf_ids: snapshot
                .shelf_items
                .iter()
                .map(|item| item.id.clone())
                .collect(),
            clipboard_ids: snapshot.clipboard.iter().map(|entry| entry.id).collect(),
        }
    }

    pub fn stage(&self, x: i32, y: i32) -> Option<StagePoint> {
        let rect = self.regions.companion_stage?;
        let x = f64::from(x) / self.scale;
        let y = f64::from(y) / self.scale;
        (self.mode == ShellMode::Expanded && rect.contains(x, y)).then(|| StagePoint {
            x,
            y,
            gaze: (
                ((x - rect.center_x()) * 2.0 / rect.width) as f32,
                ((y - rect.center_y()) * 2.0 / rect.height) as f32,
            ),
        })
    }

    #[cfg(test)]
    pub fn action(&self, x: i32, y: i32) -> Option<AppAction> {
        self.action_at(x, y, 1, "")
    }

    pub fn action_at(&self, x: i32, y: i32, now_ms: u64, draft: &str) -> Option<AppAction> {
        let action = self.regions.hit_test(
            f64::from(x) / self.scale,
            f64::from(y) / self.scale,
            self.mode,
        )?;
        match action {
            ShellHitAction::ToggleExpanded => Some(AppAction::ToggleExpanded),
            ShellHitAction::SelectTab(tab) => Some(AppAction::SelectTab(tab)),
            ShellHitAction::TogglePomodoro => Some(AppAction::TogglePomodoro),
            ShellHitAction::ResetPomodoro => Some(AppAction::ResetPomodoro),
            ShellHitAction::PetMascot | ShellHitAction::PetMascotStage => {
                Some(AppAction::PetMascotWithIntensity {
                    intensity: PetIntensity::Tap,
                    now_ms,
                })
            }
            ShellHitAction::RunAssistantChip(chip) => {
                chip.prompt().map(|prompt| AppAction::QueryAssistant {
                    prompt: prompt.to_owned(),
                    now_ms,
                })
            }
            ShellHitAction::ToggleAssistantInput => Some(AppAction::ToggleAssistantInput(true)),
            ShellHitAction::SubmitAssistantInput => Some(AppAction::QueryAssistant {
                prompt: draft.to_owned(),
                now_ms,
            }),
            ShellHitAction::MediaPrev => {
                Some(AppAction::RequestMediaCommand(MediaCommand::Previous))
            }
            ShellHitAction::MediaPlayPause => {
                Some(AppAction::RequestMediaCommand(MediaCommand::PlayPause))
            }
            ShellHitAction::MediaNext => Some(AppAction::RequestMediaCommand(MediaCommand::Next)),
            ShellHitAction::ToggleCallMute => Some(AppAction::ToggleCallMute),
            ShellHitAction::RemoveShelfItem(idx) => self
                .shelf_ids
                .get(idx)
                .cloned()
                .map(|id| AppAction::RemoveShelfItem { id }),
            ShellHitAction::ExportShelfItem(idx) => self
                .shelf_ids
                .get(idx)
                .cloned()
                .map(|id| AppAction::RequestShelfExport { id }),
            ShellHitAction::ClearShelf => Some(AppAction::ClearShelf),
            ShellHitAction::CopyClipboardEntry(idx) => self
                .clipboard_ids
                .get(idx)
                .copied()
                .map(|id| AppAction::CopyClipboardEntry { id }),
            ShellHitAction::ClearClipboard => Some(AppAction::ClearClipboard),
        }
    }
}

#[cfg(target_os = "windows")]
#[derive(Clone, Copy)]
pub(super) struct StagePoint {
    pub x: f64,
    pub y: f64,
    pub gaze: (f32, f32),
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

#[cfg(test)]
#[cfg(target_os = "windows")]
mod tests {
    use super::*;
    use ollo_core::{ActiveTab, CallSnapshot, MediaSnapshot, OlloAppState};

    #[test]
    fn scaled_clicks_route_transport_in_order_and_mute_in_both_modes() -> Result<(), &'static str> {
        let mut app = OlloAppState::default();
        app.dispatch(AppAction::UpdateMedia {
            now_ms: 0,
            media: Some(MediaSnapshot::default()),
        });
        app.dispatch(AppAction::UpdateCall {
            now_ms: 0,
            call: Some(CallSnapshot::default()),
        });
        for expanded in [false, true] {
            if expanded {
                app.dispatch(AppAction::SelectTab(ActiveTab::Media));
            }
            for i in 1..=120 {
                app.dispatch(AppAction::Tick {
                    now_ms: i * 16,
                    dt_ms: 16,
                });
            }
            let hit = HitLayout::new(&app.snapshot(), 780, 1.5);
            let mut click = |rect: Option<ollo_renderer::LogicalRect>| {
                let r = rect.ok_or("missing control")?;
                app.dispatch(
                    hit.action(
                        (r.center_x() * 1.5).round() as i32,
                        (r.center_y() * 1.5).round() as i32,
                    )
                    .ok_or("missed control")?,
                );
                Ok::<_, &str>(())
            };
            click(hit.regions.call_mute_button)?;
            if expanded {
                click(hit.regions.media_prev)?;
                click(hit.regions.media_play_pause)?;
                click(hit.regions.media_next)?;
                assert_eq!(
                    app.take_media_commands(),
                    [
                        MediaCommand::Previous,
                        MediaCommand::PlayPause,
                        MediaCommand::Next
                    ]
                );
                assert!(app.take_media_commands().is_empty());
            }
            assert_eq!(app.snapshot().call.ok_or("missing call")?.muted, !expanded);
        }
        Ok(())
    }
}
