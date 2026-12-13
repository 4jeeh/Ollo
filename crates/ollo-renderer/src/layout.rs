use ollo_core::generated_tokens::{geometry, spacing};
use ollo_core::{ActiveTab, RenderSnapshot, ShellMode, ShellPlacement, SlotPayload};

/// Ordered list of tabs rendered in the `Expanded` panel tab bar.
pub const ALL_TABS: [ActiveTab; 5] = [
    ActiveTab::Media,
    ActiveTab::Shelf,
    ActiveTab::Focus,
    ActiveTab::Alerts,
    ActiveTab::Companion,
];

/// Maximum File Shelf rows displayed simultaneously in the `Expanded` `Shelf` tab.
pub const MAX_VISIBLE_SHELF_ROWS: usize = 3;

/// Maximum Clipboard History rows displayed simultaneously in the `Expanded` `Focus` tab.
pub const MAX_VISIBLE_CLIPBOARD_ROWS: usize = 2;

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

/// Quick offline assistant action chip rendered in the `Expanded` `Companion` tab.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssistantChipKind {
    Focus,
    Shelf,
    Status,
    Ask,
}

impl AssistantChipKind {
    /// Returns the Fluent localization key for this quick action chip.
    #[must_use]
    pub const fn label_key(self) -> &'static str {
        match self {
            Self::Focus => "ollo-assistant-chip-focus",
            Self::Shelf => "ollo-assistant-chip-shelf",
            Self::Status => "ollo-assistant-chip-status",
            Self::Ask => "ollo-assistant-chip-ask",
        }
    }

    /// Returns the offline prompt routed to `LocalAssistantEngine`, if immediate.
    #[must_use]
    pub const fn prompt(self) -> Option<&'static str> {
        match self {
            Self::Focus => Some("focus"),
            Self::Shelf => Some("shelf"),
            Self::Status => Some("status"),
            Self::Ask => None,
        }
    }
}

/// Interactive action mapped from a pointer hit inside the rendered shell.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShellHitAction {
    ToggleExpanded,
    SelectTab(ActiveTab),
    TogglePomodoro,
    ResetPomodoro,
    PetMascot,
    PetMascotStage,
    RunAssistantChip(AssistantChipKind),
    ToggleAssistantInput,
    SubmitAssistantInput,
    MediaPrev,
    MediaPlayPause,
    MediaNext,
    ToggleCallMute,
    RemoveShelfItem(usize),
    ExportShelfItem(usize),
    ClearShelf,
    CopyClipboardEntry(usize),
    ClearClipboard,
}

/// Logical hit-boxes for a single File Shelf item row in the `Shelf` tab.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShelfRowRegions {
    pub index: usize,
    pub row: LogicalRect,
    pub export_button: LogicalRect,
    pub remove_button: LogicalRect,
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
    pub pomodoro_reset: Option<LogicalRect>,
    pub media_prev: Option<LogicalRect>,
    pub media_play_pause: Option<LogicalRect>,
    pub media_next: Option<LogicalRect>,
    pub call_mute_button: Option<LogicalRect>,
    pub collapse_button: Option<LogicalRect>,
    pub shelf_rows: Vec<ShelfRowRegions>,
    pub shelf_clear_button: Option<LogicalRect>,
    pub focus_notes_card: Option<LogicalRect>,
    pub focus_clipboard_card: Option<LogicalRect>,
    pub clipboard_copy_buttons: Vec<(usize, LogicalRect)>,
    pub clipboard_clear_button: Option<LogicalRect>,
    pub companion_stage: Option<LogicalRect>,
    pub companion_reply: Option<LogicalRect>,
    pub companion_chips: Vec<(AssistantChipKind, LogicalRect)>,
    pub companion_input: Option<LogicalRect>,
    pub companion_send_button: Option<LogicalRect>,
}

impl ShellLayoutRegions {
    /// Computes deterministic logical regions for a snapshot centered in `canvas_w` dp.
    #[must_use]
    pub fn compute(snapshot: &RenderSnapshot, canvas_w: f64) -> Self {
        let empty_tabs = ALL_TABS.map(|tab| (tab, LogicalRect::ZERO));
        if snapshot.shell_mode == ShellMode::Hidden {
            return Self::empty(empty_tabs);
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
            let is_compact_call = snapshot.shell_mode == ShellMode::Compact
                && matches!(
                    snapshot.active_slot.as_ref().map(|s| &s.payload),
                    Some(SlotPayload::Call { .. })
                );
            let call_mute_button = (is_compact_call && pill_w >= 160.0).then(|| {
                let size = 24.0;
                LogicalRect::new(
                    pill.x1() - 8.0 - size,
                    pill.center_y() - size * 0.5,
                    size,
                    size,
                )
            });
            return Self {
                pill,
                call_mute_button,
                ..Self::empty(empty_tabs)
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
        let call_mute_button = match (snapshot.call.as_ref(), collapse_button) {
            (Some(_), Some(collapse)) if inner_w >= 260.0 => {
                let btn_w = 72.0;
                Some(LogicalRect::new(
                    collapse.x - 8.0 - btn_w,
                    header.y + 1.0,
                    btn_w,
                    24.0,
                ))
            }
            _ => None,
        };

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

        let (media_prev, media_play_pause, media_next) =
            compute_media_controls(snapshot, content, pad);
        let (shelf_rows, shelf_clear_button) = compute_shelf_regions(snapshot, content);
        let (
            companion_stage,
            companion_reply,
            companion_chips,
            companion_input,
            companion_send_button,
        ) = compute_companion_regions(snapshot, content);
        let (
            primary_action,
            pomodoro_reset,
            focus_notes_card,
            focus_clipboard_card,
            clipboard_copy_buttons,
            clipboard_clear_button,
        ) = compute_tab_actions(snapshot, content, companion_stage);

        Self {
            pill,
            header,
            tab_strip,
            tabs,
            content,
            primary_action,
            pomodoro_reset,
            media_prev,
            media_play_pause,
            media_next,
            call_mute_button,
            collapse_button,
            shelf_rows,
            shelf_clear_button,
            focus_notes_card,
            focus_clipboard_card,
            clipboard_copy_buttons,
            clipboard_clear_button,
            companion_stage,
            companion_reply,
            companion_chips,
            companion_input,
            companion_send_button,
        }
    }

    fn empty(tabs: [(ActiveTab, LogicalRect); 5]) -> Self {
        Self {
            pill: LogicalRect::ZERO,
            header: LogicalRect::ZERO,
            tab_strip: LogicalRect::ZERO,
            tabs,
            content: LogicalRect::ZERO,
            primary_action: None,
            pomodoro_reset: None,
            media_prev: None,
            media_play_pause: None,
            media_next: None,
            call_mute_button: None,
            collapse_button: None,
            shelf_rows: Vec::new(),
            shelf_clear_button: None,
            focus_notes_card: None,
            focus_clipboard_card: None,
            clipboard_copy_buttons: Vec::new(),
            clipboard_clear_button: None,
            companion_stage: None,
            companion_reply: None,
            companion_chips: Vec::new(),
            companion_input: None,
            companion_send_button: None,
        }
    }

    /// Resolves a logical dp click coordinate to a shell interaction, if any.
    #[must_use]
    pub fn hit_test(&self, x_dp: f64, y_dp: f64, mode: ShellMode) -> Option<ShellHitAction> {
        if !self.pill.contains(x_dp, y_dp) {
            return None;
        }
        if mode != ShellMode::Expanded {
            if self
                .call_mute_button
                .is_some_and(|rect| rect.contains(x_dp, y_dp))
            {
                return Some(ShellHitAction::ToggleCallMute);
            }
            return Some(ShellHitAction::ToggleExpanded);
        }
        if self
            .collapse_button
            .is_some_and(|rect| rect.contains(x_dp, y_dp))
        {
            return Some(ShellHitAction::ToggleExpanded);
        }
        if self
            .call_mute_button
            .is_some_and(|rect| rect.contains(x_dp, y_dp))
        {
            return Some(ShellHitAction::ToggleCallMute);
        }
        for (tab, rect) in self.tabs {
            if rect.contains(x_dp, y_dp) {
                return Some(ShellHitAction::SelectTab(tab));
            }
        }
        if self
            .media_prev
            .is_some_and(|rect| rect.contains(x_dp, y_dp))
        {
            return Some(ShellHitAction::MediaPrev);
        }
        if self
            .media_play_pause
            .is_some_and(|rect| rect.contains(x_dp, y_dp))
        {
            return Some(ShellHitAction::MediaPlayPause);
        }
        if self
            .media_next
            .is_some_and(|rect| rect.contains(x_dp, y_dp))
        {
            return Some(ShellHitAction::MediaNext);
        }
        if self
            .shelf_clear_button
            .is_some_and(|rect| rect.contains(x_dp, y_dp))
        {
            return Some(ShellHitAction::ClearShelf);
        }
        for row in &self.shelf_rows {
            if row.remove_button.contains(x_dp, y_dp) {
                return Some(ShellHitAction::RemoveShelfItem(row.index));
            }
            if row.export_button.contains(x_dp, y_dp) {
                return Some(ShellHitAction::ExportShelfItem(row.index));
            }
        }
        if self
            .pomodoro_reset
            .is_some_and(|rect| rect.contains(x_dp, y_dp))
        {
            return Some(ShellHitAction::ResetPomodoro);
        }
        if self
            .companion_send_button
            .is_some_and(|rect| rect.contains(x_dp, y_dp))
        {
            return Some(ShellHitAction::SubmitAssistantInput);
        }
        if self
            .companion_input
            .is_some_and(|rect| rect.contains(x_dp, y_dp))
        {
            return Some(ShellHitAction::ToggleAssistantInput);
        }
        for &(chip, rect) in &self.companion_chips {
            if rect.contains(x_dp, y_dp) {
                return Some(match chip {
                    AssistantChipKind::Ask => ShellHitAction::ToggleAssistantInput,
                    other => ShellHitAction::RunAssistantChip(other),
                });
            }
        }
        if let Some((action, rect)) = self.primary_action
            && rect.contains(x_dp, y_dp)
        {
            return Some(action);
        }
        if self
            .clipboard_clear_button
            .is_some_and(|rect| rect.contains(x_dp, y_dp))
        {
            return Some(ShellHitAction::ClearClipboard);
        }
        for &(index, rect) in &self.clipboard_copy_buttons {
            if rect.contains(x_dp, y_dp) {
                return Some(ShellHitAction::CopyClipboardEntry(index));
            }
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

fn compute_media_controls(
    snapshot: &RenderSnapshot,
    content: LogicalRect,
    pad: f64,
) -> (
    Option<LogicalRect>,
    Option<LogicalRect>,
    Option<LogicalRect>,
) {
    if snapshot.active_tab != ActiveTab::Media
        || snapshot.media.is_none()
        || content.height < 72.0
        || content.width < 220.0
    {
        return (None, None, None);
    }
    let row_cy = content.y1() - 22.0;
    let small = 28.0;
    let main = 32.0;
    let gap_btn = 8.0;
    let next_rect = LogicalRect::new(
        content.x1() - pad - small,
        row_cy - small * 0.5,
        small,
        small,
    );
    let play_rect = LogicalRect::new(
        next_rect.x - gap_btn - main,
        row_cy - main * 0.5,
        main,
        main,
    );
    let prev_rect = LogicalRect::new(
        play_rect.x - gap_btn - small,
        row_cy - small * 0.5,
        small,
        small,
    );
    (Some(prev_rect), Some(play_rect), Some(next_rect))
}

fn compute_shelf_regions(
    snapshot: &RenderSnapshot,
    content: LogicalRect,
) -> (Vec<ShelfRowRegions>, Option<LogicalRect>) {
    if snapshot.active_tab != ActiveTab::Shelf
        || snapshot.shelf_items.is_empty()
        || content.height < 72.0
        || content.width < 220.0
    {
        return (Vec::new(), None);
    }
    let clear_w = 64.0;
    let clear_btn = LogicalRect::new(
        content.x1() - 10.0 - clear_w,
        content.y + 6.0,
        clear_w,
        20.0,
    );
    let row_x = content.x + 8.0;
    let row_w = (content.width - 16.0).max(0.0);
    let row_h = 22.0;
    let gap = 3.0;
    let btn_w = 22.0;
    let btn_h = 18.0;
    let visible = snapshot.shelf_items.len().min(MAX_VISIBLE_SHELF_ROWS);
    let mut rows = Vec::with_capacity(visible);
    for idx in 0..visible {
        let ry = content.y + 30.0 + (idx as f64) * (row_h + gap);
        let row = LogicalRect::new(row_x, ry, row_w, row_h);
        let remove_button = LogicalRect::new(row.x1() - btn_w - 4.0, ry + 2.0, btn_w, btn_h);
        let export_button = LogicalRect::new(remove_button.x - btn_w - 4.0, ry + 2.0, btn_w, btn_h);
        rows.push(ShelfRowRegions {
            index: idx,
            row,
            export_button,
            remove_button,
        });
    }
    (rows, Some(clear_btn))
}

type FocusTabRegions = (
    Option<(ShellHitAction, LogicalRect)>,
    Option<LogicalRect>,
    Option<LogicalRect>,
    Option<LogicalRect>,
    Vec<(usize, LogicalRect)>,
    Option<LogicalRect>,
);

type CompanionTabRegions = (
    Option<LogicalRect>,
    Option<LogicalRect>,
    Vec<(AssistantChipKind, LogicalRect)>,
    Option<LogicalRect>,
    Option<LogicalRect>,
);

fn compute_companion_regions(
    snapshot: &RenderSnapshot,
    content: LogicalRect,
) -> CompanionTabRegions {
    if snapshot.active_tab != ActiveTab::Companion || content.height < 64.0 || content.width < 220.0
    {
        return (None, None, Vec::new(), None, None);
    }
    let pad = 8.0;
    let stage_w = 148.0_f64.min((content.width - pad * 3.0) * 0.44);
    let stage_h = (content.height - pad * 1.5).max(56.0);
    let stage = LogicalRect::new(content.x + pad, content.y + 6.0, stage_w, stage_h);

    let right_x = stage.x1() + 10.0;
    let right_w = (content.x1() - pad - right_x).max(0.0);
    let reply = LogicalRect::new(right_x, stage.y, right_w, (stage_h - 50.0).max(24.0));

    if snapshot.assistant_input_open {
        let input_h = 26.0;
        let input_y = stage.y1() - input_h;
        let send_w = 48.0;
        let gap = 6.0;
        let input_w = (right_w - send_w - gap).max(40.0);
        let input_rect = LogicalRect::new(right_x, input_y, input_w, input_h);
        let send_rect = LogicalRect::new(input_rect.x1() + gap, input_y, send_w, input_h);
        (
            Some(stage),
            Some(reply),
            Vec::new(),
            Some(input_rect),
            Some(send_rect),
        )
    } else {
        let gap = 4.0;
        let chip_h = 22.0;
        let chip_w = ((right_w - gap) * 0.5).max(40.0);
        let row2_y = stage.y1() - chip_h;
        let row1_y = row2_y - gap - chip_h;
        let chips = vec![
            (
                AssistantChipKind::Focus,
                LogicalRect::new(right_x, row1_y, chip_w, chip_h),
            ),
            (
                AssistantChipKind::Shelf,
                LogicalRect::new(right_x + chip_w + gap, row1_y, chip_w, chip_h),
            ),
            (
                AssistantChipKind::Status,
                LogicalRect::new(right_x, row2_y, chip_w, chip_h),
            ),
            (
                AssistantChipKind::Ask,
                LogicalRect::new(right_x + chip_w + gap, row2_y, chip_w, chip_h),
            ),
        ];
        (Some(stage), Some(reply), chips, None, None)
    }
}

fn compute_tab_actions(
    snapshot: &RenderSnapshot,
    content: LogicalRect,
    companion_stage: Option<LogicalRect>,
) -> FocusTabRegions {
    if content.height < 40.0 || content.width < 180.0 {
        return (None, None, None, None, Vec::new(), None);
    }
    match snapshot.active_tab {
        ActiveTab::Focus => {
            let btn_h = 28.0;
            let btn_y = content.y + 10.0;
            let reset_w = 28.0;
            let reset_rect = LogicalRect::new(content.x1() - 10.0 - reset_w, btn_y, reset_w, btn_h);
            let toggle_w = 96.0;
            let toggle_rect =
                LogicalRect::new(reset_rect.x - 6.0 - toggle_w, btn_y, toggle_w, btn_h);

            let (notes_card, clip_card, copy_buttons, clear_btn) = if content.height >= 92.0
                && content.width >= 260.0
            {
                let card_y = content.y + 46.0;
                let card_h = (content.y1() - card_y - 6.0).max(40.0);
                let notes_w = ((content.width - 28.0) * 0.42).floor();
                let notes_rect = LogicalRect::new(content.x + 10.0, card_y, notes_w, card_h);
                let clip_x = notes_rect.x1() + 8.0;
                let clip_w = (content.x1() - 10.0 - clip_x).max(0.0);
                let clip_rect = LogicalRect::new(clip_x, card_y, clip_w, card_h);

                let clip_clear = (!snapshot.clipboard.is_empty() && clip_w >= 110.0).then(|| {
                    LogicalRect::new(clip_rect.x1() - 50.0, clip_rect.y + 3.0, 44.0, 15.0)
                });
                let mut copies = Vec::new();
                for (idx, entry) in snapshot
                    .clipboard
                    .iter()
                    .take(MAX_VISIBLE_CLIPBOARD_ROWS)
                    .enumerate()
                {
                    if !entry.redacted {
                        let ry = clip_rect.y + 20.0 + (idx as f64) * 15.0;
                        copies.push((idx, LogicalRect::new(clip_rect.x1() - 24.0, ry, 18.0, 13.0)));
                    }
                }
                (Some(notes_rect), Some(clip_rect), copies, clip_clear)
            } else {
                (None, None, Vec::new(), None)
            };

            (
                Some((ShellHitAction::TogglePomodoro, toggle_rect)),
                Some(reset_rect),
                notes_card,
                clip_card,
                copy_buttons,
                clear_btn,
            )
        }
        ActiveTab::Companion => (
            companion_stage.map(|stage| (ShellHitAction::PetMascotStage, stage)),
            None,
            None,
            None,
            Vec::new(),
            None,
        ),
        ActiveTab::Media | ActiveTab::Shelf | ActiveTab::Alerts => {
            (None, None, None, None, Vec::new(), None)
        }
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
#[path = "layout_tests.rs"]
mod tests;
