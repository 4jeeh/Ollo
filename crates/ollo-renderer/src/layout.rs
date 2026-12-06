use ollo_core::generated_tokens::{geometry, spacing};
use ollo_core::{ActiveTab, RenderSnapshot, ShellMode, ShellPlacement};

/// Ordered list of tabs rendered in the `Expanded` panel tab bar.
pub const ALL_TABS: [ActiveTab; 5] = [
    ActiveTab::Media,
    ActiveTab::Shelf,
    ActiveTab::Focus,
    ActiveTab::Alerts,
    ActiveTab::Companion,
];

/// Logical dp rectangle shared across `ollo-renderer`, `accesskit`, and platform hit-testing.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct LogicalRect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl LogicalRect {
    pub const ZERO: Self = Self {
        x: 0.0,
        y: 0.0,
        width: 0.0,
        height: 0.0,
    };

    #[must_use]
    pub const fn new(x: f64, y: f64, width: f64, height: f64) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    #[must_use]
    pub fn x1(self) -> f64 {
        self.x + self.width
    }

    #[must_use]
    pub fn y1(self) -> f64 {
        self.y + self.height
    }

    #[must_use]
    pub fn center_x(self) -> f64 {
        self.x + self.width * 0.5
    }

    #[must_use]
    pub fn center_y(self) -> f64 {
        self.y + self.height * 0.5
    }

    #[must_use]
    pub fn is_empty(self) -> bool {
        self.width <= 0.0 || self.height <= 0.0
    }

    #[must_use]
    pub fn contains(self, px: f64, py: f64) -> bool {
        !self.is_empty() && px >= self.x && px < self.x1() && py >= self.y && py < self.y1()
    }

    #[must_use]
    pub fn to_kurbo(self) -> vello::kurbo::Rect {
        vello::kurbo::Rect::new(self.x, self.y, self.x1(), self.y1())
    }

    #[must_use]
    pub fn to_accesskit(self) -> accesskit::Rect {
        accesskit::Rect::new(self.x, self.y, self.x1(), self.y1())
    }
}

/// Interactive action mapped from a pointer hit inside the rendered shell.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShellHitAction {
    ToggleExpanded,
    SelectTab(ActiveTab),
    TogglePomodoro,
    PetMascot,
}

/// Logical dp hit-boxes and content regions derived from a `RenderSnapshot`.
#[derive(Debug, Clone, PartialEq)]
pub struct ShellLayoutRegions {
    pub pill: LogicalRect,
    pub header: LogicalRect,
    pub tab_strip: LogicalRect,
    pub tabs: [(ActiveTab, LogicalRect); 5],
    pub content: LogicalRect,
    pub primary_action: Option<(ShellHitAction, LogicalRect)>,
    pub collapse_button: Option<LogicalRect>,
}

impl ShellLayoutRegions {
    /// Computes deterministic logical regions for a snapshot centered in `canvas_w` dp.
    #[must_use]
    pub fn compute(snapshot: &RenderSnapshot, canvas_w: f64) -> Self {
        let empty_tabs = ALL_TABS.map(|tab| (tab, LogicalRect::ZERO));
        if snapshot.shell_mode == ShellMode::Hidden {
            return Self {
                pill: LogicalRect::ZERO,
                header: LogicalRect::ZERO,
                tab_strip: LogicalRect::ZERO,
                tabs: empty_tabs,
                content: LogicalRect::ZERO,
                primary_action: None,
                collapse_button: None,
            };
        }

        let pill_w = f64::from(snapshot.width_dp).max(1.0);
        let pill_h = f64::from(snapshot.height_dp).max(1.0);
        let x = (canvas_w - pill_w) * 0.5;
        let y = match snapshot.placement {
            ShellPlacement::NotchAttached | ShellPlacement::NotchSplit => 0.0,
            ShellPlacement::FloatingCapsule => f64::from(geometry::TOP_MARGIN_FLOATING_DP),
        };
        let pill = LogicalRect::new(x, y, pill_w, pill_h);

        if snapshot.shell_mode != ShellMode::Expanded {
            return Self {
                pill,
                header: LogicalRect::ZERO,
                tab_strip: LogicalRect::ZERO,
                tabs: empty_tabs,
                content: LogicalRect::ZERO,
                primary_action: None,
                collapse_button: None,
            };
        }

        let pad = f64::from(spacing::MD_DP);
        let inner_x = x + pad;
        let inner_w = (pill_w - pad * 2.0).max(0.0);

        let header = LogicalRect::new(inner_x, y + 10.0, inner_w, 26.0);
        let collapse_size = 24.0;
        let collapse_button = (inner_w >= collapse_size).then(|| {
            LogicalRect::new(
                inner_x + inner_w - collapse_size,
                header.y + 1.0,
                collapse_size,
                collapse_size,
            )
        });

        let tab_strip = LogicalRect::new(inner_x, y + 42.0, inner_w, 28.0);
        let inset = 2.0;
        let gap = 2.0;
        let tab_w = ((tab_strip.width - inset * 2.0 - gap * 4.0) / 5.0).max(0.0);
        let tab_h = (tab_strip.height - inset * 2.0).max(0.0);
        let mut tabs = empty_tabs;
        for (idx, tab) in ALL_TABS.iter().copied().enumerate() {
            let tx = tab_strip.x + inset + (idx as f64) * (tab_w + gap);
            tabs[idx] = (tab, LogicalRect::new(tx, tab_strip.y + inset, tab_w, tab_h));
        }

        let content_top = y + 78.0;
        let content_h = (pill_h - (content_top - y) - pad).max(0.0);
        let content = LogicalRect::new(inner_x, content_top, inner_w, content_h);

        let primary_action = if content_h >= 40.0 && inner_w >= 180.0 {
            let btn_h = 34.0;
            let btn_y = content.center_y() - btn_h * 0.5;
            match snapshot.active_tab {
                ActiveTab::Focus => {
                    let btn_w = 116.0;
                    Some((
                        ShellHitAction::TogglePomodoro,
                        LogicalRect::new(content.x1() - pad - btn_w, btn_y, btn_w, btn_h),
                    ))
                }
                ActiveTab::Companion => {
                    let btn_w = 128.0;
                    Some((
                        ShellHitAction::PetMascot,
                        LogicalRect::new(content.x1() - pad - btn_w, btn_y, btn_w, btn_h),
                    ))
                }
                ActiveTab::Media | ActiveTab::Shelf | ActiveTab::Alerts => None,
            }
        } else {
            None
        };

        Self {
            pill,
            header,
            tab_strip,
            tabs,
            content,
            primary_action,
            collapse_button,
        }
    }

    /// Resolves a logical dp click coordinate to a shell interaction, if any.
    #[must_use]
    pub fn hit_test(&self, x_dp: f64, y_dp: f64, mode: ShellMode) -> Option<ShellHitAction> {
        if !self.pill.contains(x_dp, y_dp) {
            return None;
        }
        if mode != ShellMode::Expanded {
            return Some(ShellHitAction::ToggleExpanded);
        }
        if self
            .collapse_button
            .is_some_and(|rect| rect.contains(x_dp, y_dp))
        {
            return Some(ShellHitAction::ToggleExpanded);
        }
        for (tab, rect) in self.tabs {
            if rect.contains(x_dp, y_dp) {
                return Some(ShellHitAction::SelectTab(tab));
            }
        }
        if let Some((action, rect)) = self.primary_action
            && rect.contains(x_dp, y_dp)
        {
            return Some(action);
        }
        None
    }

    /// Returns the logical rect for a specific expanded tab, if expanded.
    #[must_use]
    pub fn tab_rect(&self, target: ActiveTab) -> Option<LogicalRect> {
        self.tabs
            .iter()
            .find_map(|(tab, rect)| (*tab == target && !rect.is_empty()).then_some(*rect))
    }
}

/// Returns the Fluent localization key for a tab header.
#[must_use]
pub const fn tab_label_key(tab: ActiveTab) -> &'static str {
    match tab {
        ActiveTab::Media => "ollo-tab-media",
        ActiveTab::Shelf => "ollo-tab-shelf",
        ActiveTab::Focus => "ollo-tab-focus",
        ActiveTab::Alerts => "ollo-tab-alerts",
        ActiveTab::Companion => "ollo-tab-mascot",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ollo_core::{AppAction, OlloAppState};

    fn settled_expanded(tab: ActiveTab) -> RenderSnapshot {
        let mut app = OlloAppState::default();
        app.dispatch(AppAction::SelectTab(tab));
        for _ in 0..120 {
            app.dispatch(AppAction::Tick {
                dt_ms: 16,
                now_ms: 0,
            });
        }
        app.snapshot()
    }

    #[test]
    fn expanded_layout_maps_tabs_collapse_and_primary_actions() {
        let snap = settled_expanded(ActiveTab::Focus);
        let regions = ShellLayoutRegions::compute(&snap, 520.0);

        for (tab, rect) in regions.tabs {
            assert!(!rect.is_empty());
            assert_eq!(
                regions.hit_test(rect.center_x(), rect.center_y(), snap.shell_mode),
                Some(ShellHitAction::SelectTab(tab))
            );
        }

        let collapse = regions.collapse_button.expect("collapse button");
        assert_eq!(
            regions.hit_test(collapse.center_x(), collapse.center_y(), snap.shell_mode),
            Some(ShellHitAction::ToggleExpanded)
        );

        let (action, btn) = regions.primary_action.expect("focus button");
        assert_eq!(action, ShellHitAction::TogglePomodoro);
        assert_eq!(
            regions.hit_test(btn.center_x(), btn.center_y(), snap.shell_mode),
            Some(ShellHitAction::TogglePomodoro)
        );

        assert_eq!(regions.hit_test(1.0, 1.0, snap.shell_mode), None);
    }

    #[test]
    fn companion_tab_exposes_pet_mascot_action() {
        let snap = settled_expanded(ActiveTab::Companion);
        let regions = ShellLayoutRegions::compute(&snap, 520.0);
        let (action, btn) = regions.primary_action.expect("pet button");
        assert_eq!(action, ShellHitAction::PetMascot);
        assert_eq!(
            regions.hit_test(btn.center_x(), btn.center_y(), snap.shell_mode),
            Some(ShellHitAction::PetMascot)
        );
    }

    #[test]
    fn collapsed_pill_click_toggles_expanded() {
        let app = OlloAppState::default();
        let snap = app.snapshot();
        let regions = ShellLayoutRegions::compute(&snap, 520.0);
        assert_eq!(
            regions.hit_test(
                regions.pill.center_x(),
                regions.pill.center_y(),
                snap.shell_mode
            ),
            Some(ShellHitAction::ToggleExpanded)
        );
    }
}
