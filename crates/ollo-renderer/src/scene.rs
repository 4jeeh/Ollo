use ollo_core::generated_tokens::{RgbaToken, colors, geometry, spacing, typography};
use ollo_core::{I18nCatalog, RenderSnapshot, ShellMode, ShellPlacement, SlotPayload};
use thiserror::Error;
use vello::Scene;
use vello::kurbo::{BezPath, Circle, Rect, RoundedRect, Stroke};
use vello_cpu::{Pixmap, RenderContext, Resources};

use crate::canvas::{
    CpuCanvas, DrawCanvas, GpuCanvas, draw_equalizer, draw_text_centered, draw_text_left,
    with_alpha,
};
use crate::expanded::draw_expanded;
use crate::icons;
use crate::layout::{LogicalRect, ShellLayoutRegions};
use crate::mascot::draw_ollo_mascot;
use crate::text::FontWeight;

#[derive(Debug, Error)]
pub enum RenderError {
    #[error("offscreen canvas dimensions ({width}x{height}) exceed u16 limits")]
    CanvasTooLarge { width: u32, height: u32 },
    #[error("PNG encoding failed: {0}")]
    PngEncode(String),
}

/// Builds a shared `vello::Scene` from `RenderSnapshot` for GPU `wgpu` surface rendering.
#[must_use]
pub fn build_gpu_scene(
    snapshot: &RenderSnapshot,
    i18n: &I18nCatalog,
    canvas_w: f64,
    _canvas_h: f64,
) -> Scene {
    let mut scene = Scene::new();
    let mut canvas = GpuCanvas::new(&mut scene);
    draw_shell(&mut canvas, snapshot, i18n, canvas_w);
    scene
}

/// Deterministic CPU offscreen PNG renderer via `vello_cpu` for CI `--render-preview`.
pub fn render_offscreen_png(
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
        draw_shell(&mut canvas, snapshot, i18n, f64::from(canvas_w));
    }

    let mut pixmap = Pixmap::new(w_u16, h_u16);
    ctx.flush();
    ctx.render(&mut pixmap, &mut resources);
    pixmap
        .into_png()
        .map_err(|err| RenderError::PngEncode(err.to_string()))
}

pub(crate) fn draw_shell(
    canvas: &mut impl DrawCanvas,
    snapshot: &RenderSnapshot,
    i18n: &I18nCatalog,
    canvas_w: f64,
) {
    if snapshot.shell_mode == ShellMode::Hidden {
        return;
    }

    let regions = ShellLayoutRegions::compute(snapshot, canvas_w);
    let rect = regions.pill.to_kurbo();
    let radius = f64::from(snapshot.corner_radius_dp).min(regions.pill.height * 0.5);

    canvas.draw_shadow(rect, radius);

    if snapshot.placement == ShellPlacement::NotchAttached {
        let ear = f64::from(geometry::NOTCH_EAR_RADIUS_DP).min(radius);
        let path = build_concave_notch_path(rect, radius, ear);
        canvas.fill_path(&path, colors::BG_OBSIDIAN);
        canvas.stroke_path(&path, &Stroke::new(1.0), colors::BORDER_SUBTLE);
    } else {
        let rrect = RoundedRect::from_rect(rect, radius);
        canvas.fill_rrect(rrect, colors::BG_OBSIDIAN);
        canvas.stroke_rrect(rrect, &Stroke::new(1.0), colors::BORDER_SUBTLE);
    }

    match snapshot.shell_mode {
        ShellMode::Hidden => {}
        ShellMode::Collapsed => draw_collapsed(canvas, snapshot, i18n, &regions),
        ShellMode::Compact => draw_compact(canvas, snapshot, i18n, &regions),
        ShellMode::Peek => draw_peek(canvas, snapshot, i18n, &regions),
        ShellMode::Expanded => {
            if regions.pill.height < 120.0 {
                draw_collapsed(canvas, snapshot, i18n, &regions);
            } else {
                draw_expanded(canvas, snapshot, i18n, &regions);
            }
        }
        ShellMode::DragTarget => draw_drag_target(canvas, snapshot, i18n, &regions),
    }
}

fn draw_collapsed(
    canvas: &mut impl DrawCanvas,
    snapshot: &RenderSnapshot,
    i18n: &I18nCatalog,
    regions: &ShellLayoutRegions,
) {
    let pill = regions.pill;
    let cy = pill.center_y();
    if snapshot.config.features.mascot_companion {
        let bounce_y = f64::from(snapshot.mascot.bounce_dp) * 0.25;
        draw_ollo_mascot(canvas, pill.center_x(), cy + bounce_y, 16.0, snapshot);
    } else {
        let title = i18n.text(snapshot.locale, "ollo-app-name");
        let label_rect = LogicalRect::new(
            pill.x + 14.0,
            pill.y,
            (pill.width - 36.0).max(0.0),
            pill.height,
        );
        draw_text_centered(
            canvas,
            &title,
            typography::CAPTION_SP,
            FontWeight::Semibold,
            label_rect,
            colors::TEXT_SECONDARY,
        );
    }

    let dot_color = match snapshot.active_slot.as_ref().map(|s| &s.payload) {
        Some(SlotPayload::Privacy {
            cam_active: true, ..
        }) => colors::ACCENT_CRIMSON,
        Some(SlotPayload::Privacy {
            mic_active: true, ..
        }) => colors::ACCENT_AMBER,
        Some(SlotPayload::Timer {
            is_running: true, ..
        }) => colors::ACCENT_SKY,
        _ => colors::ACCENT_EMERALD,
    };
    canvas.fill_circle(Circle::new((pill.x1() - 16.0, cy), 3.2), dot_color);
}

fn draw_compact(
    canvas: &mut impl DrawCanvas,
    snapshot: &RenderSnapshot,
    i18n: &I18nCatalog,
    regions: &ShellLayoutRegions,
) {
    let pill = regions.pill;
    let cy = pill.center_y();
    let icon_cx = pill.x + 20.0;
    let summary = i18n.format_slot_summary(snapshot.locale, snapshot.active_slot.as_ref());

    match snapshot.active_slot.as_ref().map(|s| &s.payload) {
        Some(SlotPayload::Media(media)) => {
            let accent = if media.is_playing {
                colors::ACCENT_EMERALD
            } else {
                colors::TEXT_MUTED
            };
            canvas.fill_circle(Circle::new((icon_cx, cy), 11.0), colors::BG_ELEVATED);
            icons::draw_music_icon(canvas, icon_cx, cy, accent);
            let compact_label = media
                .is_playing
                .then_some(media.lyric_line.as_deref())
                .flatten()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .unwrap_or(&summary);
            draw_text_left(
                canvas,
                compact_label,
                typography::BODY_SP,
                FontWeight::Semibold,
                (pill.x + 38.0, cy),
                (pill.width - 88.0).max(0.0),
                colors::TEXT_PRIMARY,
            );
            draw_equalizer(
                canvas,
                pill.x1() - 42.0,
                cy,
                pill.height - 12.0,
                &media.spectrum_bands,
            );
        }
        Some(SlotPayload::Timer { remaining_secs, .. }) => {
            canvas.fill_circle(Circle::new((icon_cx, cy), 11.0), colors::BG_ELEVATED);
            icons::draw_timer_icon(canvas, icon_cx, cy, colors::ACCENT_SKY);
            draw_text_left(
                canvas,
                &i18n.text(snapshot.locale, "ollo-tab-focus"),
                typography::BODY_SP,
                FontWeight::Semibold,
                (pill.x + 38.0, cy),
                (pill.width - 110.0).max(0.0),
                colors::TEXT_PRIMARY,
            );
            let time_text = format!("{:02}:{:02}", remaining_secs / 60, remaining_secs % 60);
            let badge = LogicalRect::new(pill.x1() - 62.0, cy - 10.0, 50.0, 20.0);
            canvas.fill_rrect(
                RoundedRect::from_rect(badge.to_kurbo(), 10.0),
                colors::BG_ELEVATED,
            );
            draw_text_centered(
                canvas,
                &time_text,
                typography::CAPTION_SP,
                FontWeight::Semibold,
                badge,
                colors::ACCENT_SKY,
            );
        }
        Some(SlotPayload::Call {
            caller,
            elapsed_secs,
            muted,
        }) => {
            let accent = if *muted {
                colors::ACCENT_AMBER
            } else {
                colors::ACCENT_EMERALD
            };
            canvas.fill_circle(Circle::new((icon_cx, cy), 11.0), with_alpha(accent, 42));
            icons::draw_phone_call_icon(canvas, icon_cx, cy, accent);

            let right_edge = if let Some(mute_btn) = regions.call_mute_button {
                let rrect = RoundedRect::from_rect(mute_btn.to_kurbo(), mute_btn.height * 0.5);
                canvas.fill_rrect(rrect, with_alpha(accent, 40));
                canvas.stroke_rrect(rrect, &Stroke::new(1.0), with_alpha(accent, 175));
                if *muted {
                    icons::draw_mic_off_icon(
                        canvas,
                        mute_btn.center_x(),
                        mute_btn.center_y(),
                        accent,
                    );
                } else {
                    icons::draw_privacy_icon(
                        canvas,
                        mute_btn.center_x(),
                        mute_btn.center_y(),
                        false,
                        accent,
                    );
                }
                mute_btn.x - 6.0
            } else {
                pill.x1() - 10.0
            };

            let time_text = format!("{:02}:{:02}", elapsed_secs / 60, elapsed_secs % 60);
            let badge_w = 42.0;
            let badge = LogicalRect::new(right_edge - badge_w, cy - 10.0, badge_w, 20.0);
            canvas.fill_rrect(
                RoundedRect::from_rect(badge.to_kurbo(), 10.0),
                colors::BG_ELEVATED,
            );
            draw_text_centered(
                canvas,
                &time_text,
                typography::CAPTION_SP,
                FontWeight::Semibold,
                badge,
                accent,
            );

            let caller_label = if caller.trim().is_empty() {
                i18n.text(snapshot.locale, "ollo-call-active")
            } else {
                caller.trim().to_owned()
            };
            draw_text_left(
                canvas,
                &caller_label,
                typography::BODY_SP,
                FontWeight::Semibold,
                (pill.x + 36.0, cy),
                (badge.x - (pill.x + 42.0)).max(0.0),
                colors::TEXT_PRIMARY,
            );
        }
        _ => {
            draw_ollo_mascot(canvas, icon_cx + 6.0, cy, 10.0, snapshot);
            draw_text_left(
                canvas,
                &summary,
                typography::BODY_SP,
                FontWeight::Regular,
                (pill.x + 46.0, cy),
                (pill.width - 62.0).max(0.0),
                colors::TEXT_PRIMARY,
            );
        }
    }
}

fn hud_accent(metric: &str, percent: u8) -> RgbaToken {
    match metric.trim().to_ascii_lowercase().as_str() {
        "brightness" | "hud:brightness" | "display" => colors::ACCENT_AMBER,
        "network" | "hud:network" | "wifi" => colors::ACCENT_SKY,
        "battery" | "hud:battery" | "power" => {
            if percent <= 15 {
                colors::ACCENT_CRIMSON
            } else if percent <= 25 {
                colors::ACCENT_AMBER
            } else {
                colors::ACCENT_EMERALD
            }
        }
        _ => colors::ACCENT_EMERALD,
    }
}

fn draw_peek(
    canvas: &mut impl DrawCanvas,
    snapshot: &RenderSnapshot,
    i18n: &I18nCatalog,
    regions: &ShellLayoutRegions,
) {
    let pill = regions.pill;
    let cy = pill.center_y();
    let badge_cx = pill.x + 26.0;
    let text_x = pill.x + 50.0;
    let right_pad = f64::from(spacing::LG_DP);
    let content_w = (pill.x1() - right_pad - text_x).max(0.0);

    canvas.fill_circle(Circle::new((badge_cx, cy), 14.0), colors::BG_ELEVATED);
    canvas.stroke_circle(
        Circle::new((badge_cx, cy), 14.0),
        &Stroke::new(1.0),
        colors::BORDER_SUBTLE,
    );

    match snapshot.active_slot.as_ref().map(|s| &s.payload) {
        Some(SlotPayload::Hud { metric, percent }) => {
            let accent = hud_accent(metric, *percent);
            match metric.trim().to_ascii_lowercase().as_str() {
                "brightness" | "hud:brightness" | "display" => {
                    icons::draw_brightness_icon(canvas, badge_cx, cy, accent);
                }
                "battery" | "hud:battery" | "power" => {
                    icons::draw_battery_icon(canvas, badge_cx, cy, *percent, accent);
                }
                "network" | "hud:network" | "wifi" => {
                    icons::draw_network_icon(
                        canvas,
                        badge_cx,
                        cy,
                        *percent,
                        accent,
                        colors::TEXT_MUTED,
                    );
                }
                _ => {
                    icons::draw_volume_icon(
                        canvas,
                        badge_cx,
                        cy,
                        *percent == 0,
                        if *percent == 0 {
                            colors::TEXT_MUTED
                        } else {
                            accent
                        },
                    );
                }
            }

            let label = i18n.format_hud_label(snapshot.locale, metric, *percent);
            draw_text_left(
                canvas,
                &label,
                typography::BODY_SP,
                FontWeight::Semibold,
                (text_x, pill.y + 18.0),
                content_w,
                colors::TEXT_PRIMARY,
            );

            let bar_y = pill.y + 32.0;
            let bar_h = 6.0;
            let track = RoundedRect::new(text_x, bar_y, text_x + content_w, bar_y + bar_h, 3.0);
            canvas.fill_rrect(track, colors::BG_ELEVATED);

            let ratio = f64::from((*percent).min(100)) / 100.0;
            let fill_w = (content_w * ratio).max(if *percent > 0 { 6.0 } else { 0.0 });
            if fill_w > 0.0 {
                let fill = RoundedRect::new(text_x, bar_y, text_x + fill_w, bar_y + bar_h, 3.0);
                canvas.fill_rrect(fill, accent);
            }
        }
        Some(SlotPayload::Privacy {
            mic_active,
            cam_active,
            ..
        }) => {
            let accent = if *cam_active {
                colors::ACCENT_CRIMSON
            } else {
                colors::ACCENT_AMBER
            };
            icons::draw_privacy_icon(canvas, badge_cx, cy, *cam_active, accent);

            let label = i18n.format_slot_summary(snapshot.locale, snapshot.active_slot.as_ref());
            let dots_w = if *mic_active && *cam_active {
                34.0
            } else {
                18.0
            };
            draw_text_left(
                canvas,
                &label,
                typography::BODY_SP,
                FontWeight::Semibold,
                (text_x, cy),
                (content_w - dots_w).max(0.0),
                colors::TEXT_PRIMARY,
            );

            let mut dot_x = pill.x1() - right_pad - 5.0;
            if *cam_active {
                canvas.fill_circle(
                    Circle::new((dot_x, cy), 7.0),
                    with_alpha(colors::ACCENT_CRIMSON, 56),
                );
                canvas.fill_circle(Circle::new((dot_x, cy), 4.2), colors::ACCENT_CRIMSON);
                dot_x -= 16.0;
            }
            if *mic_active {
                canvas.fill_circle(
                    Circle::new((dot_x, cy), 7.0),
                    with_alpha(colors::ACCENT_AMBER, 56),
                );
                canvas.fill_circle(Circle::new((dot_x, cy), 4.2), colors::ACCENT_AMBER);
            }
        }
        _ => {
            draw_ollo_mascot(canvas, badge_cx, cy, 8.5, snapshot);
            let label = i18n.format_slot_summary(snapshot.locale, snapshot.active_slot.as_ref());
            draw_text_left(
                canvas,
                &label,
                typography::BODY_SP,
                FontWeight::Semibold,
                (text_x, cy),
                content_w,
                colors::TEXT_PRIMARY,
            );
        }
    }
}

fn draw_drag_target(
    canvas: &mut impl DrawCanvas,
    snapshot: &RenderSnapshot,
    i18n: &I18nCatalog,
    regions: &ShellLayoutRegions,
) {
    let pill = regions.pill;
    let pad = f64::from(spacing::SM_DP);
    let inner = LogicalRect::new(
        pill.x + pad,
        pill.y + pad,
        (pill.width - pad * 2.0).max(0.0),
        (pill.height - pad * 2.0).max(0.0),
    );
    let rrect = RoundedRect::from_rect(inner.to_kurbo(), 18.0);
    canvas.fill_rrect(rrect, colors::BG_ELEVATED);
    canvas.stroke_rrect(rrect, &Stroke::new(1.5), colors::BORDER_FOCUS);

    let cy = inner.center_y();
    let badge_cx = inner.x + 28.0;
    canvas.fill_circle(
        Circle::new((badge_cx, cy), 15.0),
        with_alpha(colors::MASCOT_AURA, 38),
    );
    canvas.stroke_circle(
        Circle::new((badge_cx, cy), 15.0),
        &Stroke::new(1.0),
        with_alpha(colors::MASCOT_AURA, 175),
    );
    icons::draw_folder_shelf_icon(canvas, badge_cx, cy, colors::MASCOT_AURA);

    let text_x = inner.x + 54.0;
    let text_w = (inner.x1() - 14.0 - text_x).max(0.0);
    let file_count = match snapshot.active_slot.as_ref().map(|s| &s.payload) {
        Some(SlotPayload::DragDrop { file_count }) => *file_count,
        _ => 0,
    };
    let headline = i18n.format_slot_summary(snapshot.locale, snapshot.active_slot.as_ref());
    let hint_key = if file_count == 0 {
        "ollo-shelf-empty"
    } else {
        "ollo-shelf-drop-hint"
    };
    let hint = i18n.text(snapshot.locale, hint_key);

    draw_text_left(
        canvas,
        &headline,
        typography::TITLE_SP,
        FontWeight::Semibold,
        (text_x, cy - 9.0),
        text_w,
        colors::TEXT_PRIMARY,
    );
    draw_text_left(
        canvas,
        &hint,
        typography::CAPTION_SP,
        FontWeight::Regular,
        (text_x, cy + 11.0),
        text_w,
        colors::TEXT_SECONDARY,
    );
}

fn build_concave_notch_path(rect: Rect, bottom_radius: f64, ear_radius: f64) -> BezPath {
    let mut path = BezPath::new();
    let x0 = rect.x0;
    let x1 = rect.x1;
    let y0 = rect.y0;
    let y1 = rect.y1;

    path.move_to((x0 - ear_radius, y0));
    path.quad_to((x0, y0), (x0, y0 + ear_radius));
    path.line_to((x0, y1 - bottom_radius));
    path.quad_to((x0, y1), (x0 + bottom_radius, y1));
    path.line_to((x1 - bottom_radius, y1));
    path.quad_to((x1, y1), (x1, y1 - bottom_radius));
    path.line_to((x1, y0 + ear_radius));
    path.quad_to((x1, y0), (x1 + ear_radius, y0));
    path.close_path();
    path
}

#[cfg(test)]
mod tests {
    use super::*;
    use ollo_core::{ActiveTab, AppAction, MediaSnapshot, OlloConfig, OlloCore};

    #[test]
    fn builds_gpu_scene_and_offscreen_png_across_all_modes() {
        let mut core = OlloCore::new(OlloConfig::default()).expect("core init");

        let collapsed = core.state.snapshot();
        assert!(
            !build_gpu_scene(&collapsed, &core.i18n, 520.0, 260.0)
                .encoding()
                .is_empty()
        );
        assert!(
            render_offscreen_png(&collapsed, &core.i18n, 520, 260)
                .expect("collapsed png")
                .starts_with(b"\x89PNG\r\n\x1a\n")
        );

        core.dispatch(AppAction::TriggerHud {
            key: "hud:volume".to_owned(),
            metric: "volume".to_owned(),
            percent: 72,
            now_ms: 100,
            ttl_ms: 1800,
        });
        for _ in 0..100 {
            core.dispatch(AppAction::Tick {
                dt_ms: 16,
                now_ms: 200,
            });
        }
        let peek = core.state.snapshot();
        let peek_png = render_offscreen_png(&peek, &core.i18n, 520, 260).expect("peek png");
        assert!(peek_png.starts_with(b"\x89PNG\r\n\x1a\n"));

        core.dispatch(AppAction::Tick {
            dt_ms: 16,
            now_ms: 3000,
        });
        core.dispatch(AppAction::UpdateMedia {
            now_ms: 3100,
            media: Some(MediaSnapshot {
                title: "Midnight City".to_owned(),
                artist: "M83".to_owned(),
                is_playing: true,
                spectrum_bands: [0.3, 0.7, 0.9, 0.6, 0.8, 0.4],
                ..MediaSnapshot::default()
            }),
        });
        for _ in 0..100 {
            core.dispatch(AppAction::Tick {
                dt_ms: 16,
                now_ms: 3200,
            });
        }
        let compact = core.state.snapshot();
        assert!(
            !build_gpu_scene(&compact, &core.i18n, 520.0, 260.0)
                .encoding()
                .is_empty()
        );

        core.dispatch(AppAction::SelectTab(ActiveTab::Focus));
        for _ in 0..120 {
            core.dispatch(AppAction::Tick {
                dt_ms: 16,
                now_ms: 3300,
            });
        }
        let expanded = core.state.snapshot();
        assert!(
            !build_gpu_scene(&expanded, &core.i18n, 520.0, 260.0)
                .encoding()
                .is_empty()
        );
        assert!(
            render_offscreen_png(&expanded, &core.i18n, 520, 260)
                .expect("expanded png")
                .starts_with(b"\x89PNG\r\n\x1a\n")
        );
    }
}
