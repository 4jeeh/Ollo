use accesskit::{Action, Node, NodeId, Role, Toggled, TreeId, TreeInfo, TreeUpdate};
use ollo_core::generated_tokens::{colors, geometry, typography};
use ollo_core::{
    AppAction, FeatureFlagKind, I18nCatalog, LocaleId, MascotTintMode, OlloConfig, RenderSnapshot,
    ShellPlacement,
};
use vello::Scene;
use vello::kurbo::{Affine, RoundedRect, Stroke};
use vello_cpu::{Pixmap, RenderContext, Resources};

use crate::canvas::{
    CpuCanvas, DrawCanvas, GpuCanvas, draw_text_centered, draw_text_left, with_alpha,
};
use crate::icons;
use crate::layout::LogicalRect;
use crate::mascot::draw_ollo_mascot;
use crate::scene::{RenderError, draw_shell};
use crate::text::FontWeight;

pub const SETTINGS_ROOT_NODE_ID: NodeId = NodeId(100);
pub const SETTINGS_PREVIEW_NODE_ID: NodeId = NodeId(101);
pub const SETTINGS_LOCALE_BASE_ID: u64 = 110;
pub const SETTINGS_PLACEMENT_BASE_ID: u64 = 120;
pub const SETTINGS_MASCOT_TINT_BASE_ID: u64 = 125;
pub const SETTINGS_AUTOSHRINK_NODE_ID: NodeId = NodeId(130);
pub const SETTINGS_FEATURE_BASE_ID: u64 = 140;

/// Ordered feature toggles rendered in the Desktop Settings 2x4 grid.
pub const SETTINGS_FEATURES: [FeatureFlagKind; 8] = [
    FeatureFlagKind::MediaLyrics,
    FeatureFlagKind::AudioVisualizer,
    FeatureFlagKind::TransientHuds,
    FeatureFlagKind::SmartNotifications,
    FeatureFlagKind::FileShelf,
    FeatureFlagKind::Pomodoro,
    FeatureFlagKind::MascotCompanion,
    FeatureFlagKind::PrivacyRedaction,
];

/// Interactive action produced when clicking a control inside Desktop Settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsHitAction {
    SetLocale(LocaleId),
    SetPlacement(ShellPlacement),
    SetMascotTintMode(MascotTintMode),
    ToggleAutoShrink,
    ToggleFeature(FeatureFlagKind),
}

impl SettingsHitAction {
    /// Converts a Settings UI click into the corresponding `ollo-core` `AppAction`.
    #[must_use]
    pub fn into_app_action(self, config: &OlloConfig) -> AppAction {
        match self {
            Self::SetLocale(locale) => AppAction::SetLocale(locale),
            Self::SetPlacement(placement) => AppAction::SetPlacement {
                placement,
                physical_notch_width_dp: 0.0,
            },
            Self::SetMascotTintMode(mode) => AppAction::SetMascotTintMode(mode),
            Self::ToggleAutoShrink => {
                AppAction::SetAutoShrinkFullscreen(!config.auto_shrink_fullscreen)
            }
            Self::ToggleFeature(flag) => AppAction::SetFeatureFlag {
                flag,
                enabled: !config.features.get(flag),
            },
        }
    }
}

/// Deterministic logical dp regions for the Destroy-on-Close Desktop Settings window.
#[derive(Debug, Clone, PartialEq)]
pub struct SettingsLayoutRegions {
    pub canvas: LogicalRect,
    pub header: LogicalRect,
    pub preview_stage: LogicalRect,
    pub locale_buttons: [(LocaleId, LogicalRect); 2],
    pub placement_buttons: [(ShellPlacement, LogicalRect); 3],
    pub mascot_tint_buttons: [(MascotTintMode, LogicalRect); 2],
    pub auto_shrink_toggle: LogicalRect,
    pub feature_toggles: [(FeatureFlagKind, LogicalRect); 8],
}

impl SettingsLayoutRegions {
    /// Computes responsive logical regions for Desktop Settings (`460x460`dp nominal).
    #[must_use]
    pub fn compute(canvas_w: f64, canvas_h: f64) -> Self {
        let w = canvas_w.max(320.0);
        let h = canvas_h.max(380.0);
        let pad = 16.0;
        let inner_w = (w - pad * 2.0).max(200.0);

        let header = LogicalRect::new(pad, 8.0, inner_w, 30.0);
        let preview_stage = LogicalRect::new(pad, 44.0, inner_w, 92.0);

        // Row 1: Language segmented control
        let row1_y = 146.0;
        let seg_h = 26.0;
        let label_col_w = 108.0;
        let ctrl_x = pad + label_col_w;
        let ctrl_w = (inner_w - label_col_w).max(120.0);
        let gap = 6.0;
        let loc_w = ((ctrl_w - gap) * 0.5).max(40.0);
        let locale_buttons = [
            (
                LocaleId::EnUs,
                LogicalRect::new(ctrl_x, row1_y, loc_w, seg_h),
            ),
            (
                LocaleId::IdId,
                LogicalRect::new(ctrl_x + loc_w + gap, row1_y, loc_w, seg_h),
            ),
        ];

        // Row 2: Placement segmented control
        let row2_y = 178.0;
        let plc_w = ((ctrl_w - gap * 2.0) / 3.0).max(40.0);
        let placement_buttons = [
            (
                ShellPlacement::NotchAttached,
                LogicalRect::new(ctrl_x, row2_y, plc_w, seg_h),
            ),
            (
                ShellPlacement::FloatingCapsule,
                LogicalRect::new(ctrl_x + plc_w + gap, row2_y, plc_w, seg_h),
            ),
            (
                ShellPlacement::NotchSplit,
                LogicalRect::new(ctrl_x + (plc_w + gap) * 2.0, row2_y, plc_w, seg_h),
            ),
        ];

        // Row 3: Mascot Tint segmented control
        let row3_y = 210.0;
        let mascot_tint_buttons = [
            (
                MascotTintMode::OrganicMood,
                LogicalRect::new(ctrl_x, row3_y, loc_w, seg_h),
            ),
            (
                MascotTintMode::Monochrome,
                LogicalRect::new(ctrl_x + loc_w + gap, row3_y, loc_w, seg_h),
            ),
        ];

        // Row 4: Auto-shrink fullscreen toggle
        let auto_shrink_toggle = LogicalRect::new(pad, 242.0, inner_w, 28.0);

        // Section 5: Feature flags 2x4 grid
        let grid_top = 294.0;
        let col_gap = 8.0;
        let row_gap = 7.0;
        let col_w = ((inner_w - col_gap) * 0.5).max(80.0);
        let tile_h = 32.0;
        let mut idx = 0_usize;
        let feature_toggles = SETTINGS_FEATURES.map(|flag| {
            let col = idx % 2;
            let row = idx / 2;
            idx += 1;
            let x = pad + (col as f64) * (col_w + col_gap);
            let y = grid_top + (row as f64) * (tile_h + row_gap);
            (flag, LogicalRect::new(x, y, col_w, tile_h))
        });

        Self {
            canvas: LogicalRect::new(0.0, 0.0, w, h),
            header,
            preview_stage,
            locale_buttons,
            placement_buttons,
            mascot_tint_buttons,
            auto_shrink_toggle,
            feature_toggles,
        }
    }

    /// Resolves a logical dp pointer click inside the Settings window.
    #[must_use]
    pub fn hit_test(&self, x_dp: f64, y_dp: f64) -> Option<SettingsHitAction> {
        for (locale, rect) in self.locale_buttons {
            if rect.contains(x_dp, y_dp) {
                return Some(SettingsHitAction::SetLocale(locale));
            }
        }
        for (placement, rect) in self.placement_buttons {
            if rect.contains(x_dp, y_dp) {
                return Some(SettingsHitAction::SetPlacement(placement));
            }
        }
        for (tint, rect) in self.mascot_tint_buttons {
            if rect.contains(x_dp, y_dp) {
                return Some(SettingsHitAction::SetMascotTintMode(tint));
            }
        }
        if self.auto_shrink_toggle.contains(x_dp, y_dp) {
            return Some(SettingsHitAction::ToggleAutoShrink);
        }
        for (flag, rect) in self.feature_toggles {
            if rect.contains(x_dp, y_dp) {
                return Some(SettingsHitAction::ToggleFeature(flag));
            }
        }
        None
    }
}

/// Returns the Fluent localization key for a `FeatureFlagKind` Settings label.
#[must_use]
pub const fn feature_label_key(flag: FeatureFlagKind) -> &'static str {
    match flag {
        FeatureFlagKind::MediaLyrics => "ollo-settings-feature-media",
        FeatureFlagKind::AudioVisualizer => "ollo-settings-feature-visualizer",
        FeatureFlagKind::TransientHuds => "ollo-settings-feature-hud",
        FeatureFlagKind::SmartNotifications => "ollo-settings-feature-notifications",
        FeatureFlagKind::FileShelf => "ollo-settings-feature-shelf",
        FeatureFlagKind::Pomodoro => "ollo-settings-feature-pomodoro",
        FeatureFlagKind::MascotCompanion => "ollo-settings-feature-mascot",
        FeatureFlagKind::PrivacyRedaction => "ollo-settings-feature-privacy-redaction",
    }
}

/// Returns the Fluent localization key for a `ShellPlacement` Settings option.
#[must_use]
pub const fn placement_label_key(placement: ShellPlacement) -> &'static str {
    match placement {
        ShellPlacement::NotchAttached => "ollo-settings-placement-notch",
        ShellPlacement::FloatingCapsule => "ollo-settings-placement-floating",
        ShellPlacement::NotchSplit => "ollo-settings-placement-split",
    }
}

/// Returns the Fluent localization key for a `MascotTintMode` Settings option.
#[must_use]
pub const fn mascot_tint_label_key(mode: MascotTintMode) -> &'static str {
    match mode {
        MascotTintMode::OrganicMood => "ollo-settings-mascot-tint-organic",
        MascotTintMode::Monochrome => "ollo-settings-mascot-tint-mono",
    }
}

/// Builds a shared `vello::Scene` for Desktop Settings (1:1 live Island preview + controls).
#[must_use]
pub fn build_settings_scene(
    snapshot: &RenderSnapshot,
    i18n: &I18nCatalog,
    canvas_w: f64,
    canvas_h: f64,
) -> Scene {
    let mut scene = Scene::new();
    let mut canvas = GpuCanvas::new(&mut scene);
    draw_settings(&mut canvas, snapshot, i18n, canvas_w, canvas_h);
    scene
}

/// Deterministic CPU offscreen PNG renderer for Desktop Settings (`--render-preview`).
pub fn render_settings_offscreen_png(
    snapshot: &RenderSnapshot,
    i18n: &I18nCatalog,
    canvas_w: u32,
    canvas_h: u32,
) -> Result<Vec<u8>, RenderError> {
    let w_u16 = u16::try_from(canvas_w).map_err(|_| RenderError::CanvasTooLarge {
        width: canvas_w,
        height: canvas_h,
    })?;
    let h_u16 = u16::try_from(canvas_h).map_err(|_| RenderError::CanvasTooLarge {
        width: canvas_w,
        height: canvas_h,
    })?;

    let mut ctx = RenderContext::new(w_u16, h_u16);
    let mut resources = Resources::new();
    {
        let mut canvas = CpuCanvas {
            ctx: &mut ctx,
            resources: &mut resources,
        };
        draw_settings(
            &mut canvas,
            snapshot,
            i18n,
            f64::from(canvas_w),
            f64::from(canvas_h),
        );
    }

    let mut pixmap = Pixmap::new(w_u16, h_u16);
    ctx.flush();
    ctx.render(&mut pixmap, &mut resources);
    pixmap
        .into_png()
        .map_err(|err| RenderError::PngEncode(err.to_string()))
}

/// Builds an AccessKit semantic tree for the interactive Desktop Settings window.
#[must_use]
pub fn build_settings_accesskit_tree(
    snapshot: &RenderSnapshot,
    i18n: &I18nCatalog,
    canvas_w: f64,
    canvas_h: f64,
) -> TreeUpdate {
    let regions = SettingsLayoutRegions::compute(canvas_w, canvas_h);

    let mut root = Node::new(Role::Window);
    root.set_label(i18n.text(snapshot.locale, "ollo-settings-title"));
    root.set_bounds(regions.canvas.to_accesskit());

    let mut preview = Node::new(Role::Label);
    preview.set_label(i18n.format_slot_summary(snapshot.locale, snapshot.active_slot.as_ref()));
    preview.set_bounds(regions.preview_stage.to_accesskit());

    let mut children = vec![SETTINGS_PREVIEW_NODE_ID];
    let mut nodes = vec![(SETTINGS_PREVIEW_NODE_ID, preview)];

    for (idx, (locale, rect)) in regions.locale_buttons.into_iter().enumerate() {
        let id = NodeId(SETTINGS_LOCALE_BASE_ID + idx as u64);
        let mut node = Node::new(Role::RadioButton);
        node.set_label(locale.as_tag());
        node.set_toggled(if snapshot.config.locale == locale {
            Toggled::True
        } else {
            Toggled::False
        });
        node.add_action(Action::Click);
        node.set_bounds(rect.to_accesskit());
        children.push(id);
        nodes.push((id, node));
    }

    for (idx, (placement, rect)) in regions.placement_buttons.into_iter().enumerate() {
        let id = NodeId(SETTINGS_PLACEMENT_BASE_ID + idx as u64);
        let mut node = Node::new(Role::RadioButton);
        node.set_label(i18n.text(snapshot.locale, placement_label_key(placement)));
        node.set_toggled(if snapshot.config.placement == placement {
            Toggled::True
        } else {
            Toggled::False
        });
        node.add_action(Action::Click);
        node.set_bounds(rect.to_accesskit());
        children.push(id);
        nodes.push((id, node));
    }

    for (idx, (tint, rect)) in regions.mascot_tint_buttons.into_iter().enumerate() {
        let id = NodeId(SETTINGS_MASCOT_TINT_BASE_ID + idx as u64);
        let mut node = Node::new(Role::RadioButton);
        node.set_label(i18n.text(snapshot.locale, mascot_tint_label_key(tint)));
        node.set_toggled(if snapshot.config.mascot_tint_mode == tint {
            Toggled::True
        } else {
            Toggled::False
        });
        node.add_action(Action::Click);
        node.set_bounds(rect.to_accesskit());
        children.push(id);
        nodes.push((id, node));
    }

    let mut auto_shrink = Node::new(Role::Switch);
    auto_shrink.set_label(i18n.text(snapshot.locale, "ollo-settings-autoshrink"));
    auto_shrink.set_toggled(if snapshot.config.auto_shrink_fullscreen {
        Toggled::True
    } else {
        Toggled::False
    });
    auto_shrink.add_action(Action::Click);
    auto_shrink.set_bounds(regions.auto_shrink_toggle.to_accesskit());
    children.push(SETTINGS_AUTOSHRINK_NODE_ID);
    nodes.push((SETTINGS_AUTOSHRINK_NODE_ID, auto_shrink));

    for (idx, (flag, rect)) in regions.feature_toggles.into_iter().enumerate() {
        let id = NodeId(SETTINGS_FEATURE_BASE_ID + idx as u64);
        let mut node = Node::new(Role::Switch);
        node.set_label(i18n.text(snapshot.locale, feature_label_key(flag)));
        node.set_toggled(if snapshot.config.features.get(flag) {
            Toggled::True
        } else {
            Toggled::False
        });
        node.add_action(Action::Click);
        node.set_bounds(rect.to_accesskit());
        children.push(id);
        nodes.push((id, node));
    }

    root.set_children(children);
    let mut ordered = Vec::with_capacity(nodes.len() + 1);
    ordered.push((SETTINGS_ROOT_NODE_ID, root));
    ordered.extend(nodes);

    TreeUpdate {
        nodes: ordered,
        tree: Some(TreeInfo::new(SETTINGS_ROOT_NODE_ID)),
        tree_id: TreeId::ROOT,
        focus: SETTINGS_ROOT_NODE_ID,
    }
}

fn draw_settings(
    canvas: &mut impl DrawCanvas,
    snapshot: &RenderSnapshot,
    i18n: &I18nCatalog,
    canvas_w: f64,
    canvas_h: f64,
) {
    let regions = SettingsLayoutRegions::compute(canvas_w, canvas_h);

    // Base surface fill matching token BG_ELEVATED.
    canvas.fill_rrect(
        RoundedRect::from_rect(regions.canvas.to_kurbo(), 0.0),
        colors::BG_ELEVATED,
    );

    // Header
    draw_ollo_mascot(
        canvas,
        regions.header.x + 14.0,
        regions.header.y + 11.0,
        9.0,
        snapshot,
    );
    let title = i18n.text(snapshot.locale, "ollo-settings-title");
    draw_text_left(
        canvas,
        &title,
        typography::TITLE_SP,
        FontWeight::Semibold,
        (regions.header.x + 32.0, regions.header.y + 9.0),
        (regions.header.width - 36.0).max(0.0),
        colors::TEXT_PRIMARY,
    );
    let hint = i18n.text(snapshot.locale, "ollo-settings-destroy-hint");
    draw_text_left(
        canvas,
        &hint,
        typography::CAPTION_SP,
        FontWeight::Regular,
        (regions.header.x + 32.0, regions.header.y + 24.0),
        (regions.header.width - 36.0).max(0.0),
        colors::TEXT_MUTED,
    );

    // 1:1 Live Island Preview Stage
    let stage = regions.preview_stage;
    let stage_bg = RoundedRect::from_rect(stage.to_kurbo(), 14.0);
    canvas.fill_rrect(stage_bg, colors::BG_GLASS_CLEAR);
    canvas.stroke_rrect(stage_bg, &Stroke::new(1.0), colors::BORDER_SUBTLE);

    let top_margin = if snapshot.placement == ShellPlacement::FloatingCapsule {
        f64::from(geometry::TOP_MARGIN_FLOATING_DP)
    } else {
        0.0
    };
    let pill_total_h = f64::from(snapshot.height_dp).max(1.0) + top_margin;
    let scale = if pill_total_h <= stage.height - 10.0 {
        1.0
    } else {
        ((stage.height - 12.0) / pill_total_h).clamp(0.35, 1.0)
    };
    let scaled_w = stage.width * scale;
    let offset_x = stage.x + (stage.width - scaled_w) * 0.5;
    let offset_y = if snapshot.placement == ShellPlacement::FloatingCapsule {
        stage.y + ((stage.height - pill_total_h * scale) * 0.5).max(2.0)
    } else {
        stage.y + 1.0
    };
    canvas.set_transform(Affine::translate((offset_x, offset_y)) * Affine::scale(scale));
    draw_shell(canvas, snapshot, i18n, stage.width);
    canvas.set_transform(Affine::IDENTITY);

    // Language row
    let locale_label = i18n.text(snapshot.locale, "ollo-settings-locale");
    draw_text_left(
        canvas,
        &locale_label,
        typography::BODY_SP,
        FontWeight::Semibold,
        (regions.header.x, regions.locale_buttons[0].1.center_y()),
        102.0,
        colors::TEXT_SECONDARY,
    );
    for (locale, rect) in regions.locale_buttons {
        let active = snapshot.config.locale == locale;
        let text = match locale {
            LocaleId::EnUs => "English (en-US)",
            LocaleId::IdId => "Indonesia (id-ID)",
        };
        draw_segment_button(canvas, rect, text, active);
    }

    // Placement row
    let place_label = i18n.text(snapshot.locale, "ollo-settings-placement");
    draw_text_left(
        canvas,
        &place_label,
        typography::BODY_SP,
        FontWeight::Semibold,
        (regions.header.x, regions.placement_buttons[0].1.center_y()),
        102.0,
        colors::TEXT_SECONDARY,
    );
    for (placement, rect) in regions.placement_buttons {
        let active = snapshot.config.placement == placement;
        let text = i18n.text(snapshot.locale, placement_label_key(placement));
        draw_segment_button(canvas, rect, &text, active);
    }

    // Mascot Tint row
    let tint_label = i18n.text(snapshot.locale, "ollo-settings-mascot-tint");
    draw_text_left(
        canvas,
        &tint_label,
        typography::BODY_SP,
        FontWeight::Semibold,
        (
            regions.header.x,
            regions.mascot_tint_buttons[0].1.center_y(),
        ),
        102.0,
        colors::TEXT_SECONDARY,
    );
    for (tint, rect) in regions.mascot_tint_buttons {
        let active = snapshot.config.mascot_tint_mode == tint;
        let text = i18n.text(snapshot.locale, mascot_tint_label_key(tint));
        draw_segment_button(canvas, rect, &text, active);
    }

    // Auto-shrink toggle row
    let auto_label = i18n.text(snapshot.locale, "ollo-settings-autoshrink");
    draw_toggle_tile(
        canvas,
        regions.auto_shrink_toggle,
        &auto_label,
        snapshot.config.auto_shrink_fullscreen,
    );

    // Features section header & 2x4 toggle grid
    let features_title = i18n.text(snapshot.locale, "ollo-settings-features");
    draw_text_left(
        canvas,
        &features_title,
        typography::CAPTION_SP,
        FontWeight::Semibold,
        (regions.header.x, 282.0),
        regions.header.width,
        colors::TEXT_MUTED,
    );
    for (flag, rect) in regions.feature_toggles {
        let label = i18n.text(snapshot.locale, feature_label_key(flag));
        let enabled = snapshot.config.features.get(flag);
        draw_toggle_tile(canvas, rect, &label, enabled);
    }
}

fn draw_segment_button(canvas: &mut impl DrawCanvas, rect: LogicalRect, label: &str, active: bool) {
    let rrect = RoundedRect::from_rect(rect.to_kurbo(), 10.0);
    if active {
        canvas.fill_rrect(rrect, with_alpha(colors::ACCENT_EMERALD, 36));
        canvas.stroke_rrect(rrect, &Stroke::new(1.1), colors::ACCENT_EMERALD);
    } else {
        canvas.fill_rrect(rrect, colors::BG_OBSIDIAN);
        canvas.stroke_rrect(rrect, &Stroke::new(0.9), colors::BORDER_SUBTLE);
    }
    draw_text_centered(
        canvas,
        label,
        typography::CAPTION_SP,
        if active {
            FontWeight::Semibold
        } else {
            FontWeight::Regular
        },
        rect,
        if active {
            colors::TEXT_PRIMARY
        } else {
            colors::TEXT_SECONDARY
        },
    );
}

fn draw_toggle_tile(canvas: &mut impl DrawCanvas, rect: LogicalRect, label: &str, enabled: bool) {
    let rrect = RoundedRect::from_rect(rect.to_kurbo(), 10.0);
    canvas.fill_rrect(rrect, colors::BG_OBSIDIAN);
    canvas.stroke_rrect(
        rrect,
        &Stroke::new(0.9),
        if enabled {
            with_alpha(colors::BORDER_FOCUS, 110)
        } else {
            colors::BORDER_SUBTLE
        },
    );

    let indicator_size = 16.0;
    let ind_x = rect.x1() - 10.0 - indicator_size;
    let ind_y = rect.center_y() - indicator_size * 0.5;
    let ind_rect = RoundedRect::new(
        ind_x,
        ind_y,
        ind_x + indicator_size,
        ind_y + indicator_size,
        5.0,
    );
    if enabled {
        canvas.fill_rrect(ind_rect, with_alpha(colors::ACCENT_EMERALD, 48));
        canvas.stroke_rrect(ind_rect, &Stroke::new(1.1), colors::ACCENT_EMERALD);
        icons::draw_check_toggle_icon(
            canvas,
            ind_x + indicator_size * 0.5,
            ind_y + indicator_size * 0.5,
            colors::ACCENT_EMERALD,
        );
    } else {
        canvas.fill_rrect(ind_rect, colors::BG_ELEVATED);
        canvas.stroke_rrect(ind_rect, &Stroke::new(1.0), colors::BORDER_SUBTLE);
    }

    draw_text_left(
        canvas,
        label,
        typography::CAPTION_SP,
        if enabled {
            FontWeight::Semibold
        } else {
            FontWeight::Regular
        },
        (rect.x + 10.0, rect.center_y()),
        (ind_x - (rect.x + 16.0)).max(0.0),
        if enabled {
            colors::TEXT_PRIMARY
        } else {
            colors::TEXT_SECONDARY
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use ollo_core::{OlloConfig, OlloCore};

    #[test]
    fn settings_layout_hits_and_accesskit_and_png_render_cleanly() {
        let mut core = OlloCore::new(OlloConfig::default()).expect("core init");
        let w = f64::from(geometry::SETTINGS_WIDTH_DP);
        let h = f64::from(geometry::SETTINGS_HEIGHT_DP);
        let regions = SettingsLayoutRegions::compute(w, h);

        let id_btn = regions.locale_buttons[1].1;
        assert_eq!(
            regions.hit_test(id_btn.center_x(), id_btn.center_y()),
            Some(SettingsHitAction::SetLocale(LocaleId::IdId))
        );
        let float_btn = regions.placement_buttons[1].1;
        assert_eq!(
            regions.hit_test(float_btn.center_x(), float_btn.center_y()),
            Some(SettingsHitAction::SetPlacement(
                ShellPlacement::FloatingCapsule
            ))
        );
        assert_eq!(
            regions.hit_test(
                regions.auto_shrink_toggle.center_x(),
                regions.auto_shrink_toggle.center_y()
            ),
            Some(SettingsHitAction::ToggleAutoShrink)
        );
        let privacy_tile = regions.feature_toggles[7].1;
        let hit = regions
            .hit_test(privacy_tile.center_x(), privacy_tile.center_y())
            .expect("privacy toggle hit");
        assert_eq!(
            hit,
            SettingsHitAction::ToggleFeature(FeatureFlagKind::PrivacyRedaction)
        );

        let mono_btn = regions.mascot_tint_buttons[1].1;
        assert_eq!(
            regions.hit_test(mono_btn.center_x(), mono_btn.center_y()),
            Some(SettingsHitAction::SetMascotTintMode(
                MascotTintMode::Monochrome
            ))
        );
        let snap = core.dispatch(
            SettingsHitAction::SetMascotTintMode(MascotTintMode::Monochrome)
                .into_app_action(&core.state.config),
        );
        assert_eq!(snap.config.mascot_tint_mode, MascotTintMode::Monochrome);

        let snap = core.dispatch(hit.into_app_action(&core.state.config));
        assert!(snap.config.features.privacy_redaction);

        let tree = build_settings_accesskit_tree(&snap, &core.i18n, w, h);
        // Root + Preview + 2 Locales + 3 Placements + 2 Mascot Tints + AutoShrink + 8 Features = 18 nodes.
        assert_eq!(tree.nodes.len(), 18);

        let scene = build_settings_scene(&snap, &core.i18n, w, h);
        assert!(!scene.encoding().is_empty());

        let png = render_settings_offscreen_png(&snap, &core.i18n, w as u32, h as u32)
            .expect("settings png");
        assert!(png.starts_with(b"\x89PNG\r\n\x1a\n"));
    }
}
