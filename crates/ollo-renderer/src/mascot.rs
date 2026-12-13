use ollo_core::generated_tokens::{
    RgbaToken, colors, mascot_bounds, mascot_expression as me, mascot_geometry as mg,
};
use ollo_core::{MascotActivity, MascotMood, RenderSnapshot};
use vello::kurbo::{BezPath, Cap, Circle, Ellipse, Join, RoundedRect, Shape, Stroke};

use crate::canvas::{DrawCanvas, with_alpha};

/// Returns the WCAG-AAA organic face tint color for `O ll o` (or `#F4F6F9` in Monochrome, except `Alert`).
#[must_use]
pub(crate) const fn mascot_face_color(mood: MascotMood, monochrome: bool) -> RgbaToken {
    if monochrome && !matches!(mood, MascotMood::Alert) {
        return colors::TEXT_PRIMARY;
    }
    match mood {
        MascotMood::Calm => colors::MASCOT_TINT_CALM,
        MascotMood::Curious => colors::MASCOT_TINT_CURIOUS,
        MascotMood::Focused => colors::MASCOT_TINT_FOCUSED,
        MascotMood::Sleepy => colors::MASCOT_TINT_SLEEPY,
        MascotMood::Playful => colors::MASCOT_TINT_PLAYFUL,
        MascotMood::Alert => colors::MASCOT_TINT_ALERT,
        MascotMood::Proud => colors::MASCOT_TINT_PROUD,
    }
}

/// Returns the subtle internal stage haze color (`<= 9%` alpha) permitted only inside the Companion stage.
#[must_use]
pub(crate) const fn mascot_stage_haze_color(mood: MascotMood) -> RgbaToken {
    match mood {
        MascotMood::Calm => with_alpha(colors::MASCOT_AURA, 18),
        MascotMood::Curious => with_alpha(colors::ACCENT_SKY, 20),
        MascotMood::Focused => with_alpha(colors::ACCENT_EMERALD, 13),
        MascotMood::Sleepy => with_alpha(colors::TEXT_SECONDARY, 8),
        MascotMood::Playful => with_alpha(colors::ACCENT_EMERALD, 23),
        MascotMood::Alert => with_alpha(colors::ACCENT_AMBER, 23),
        MascotMood::Proud => with_alpha(colors::ACCENT_EMERALD, 20),
    }
}

/// Draws the procedural `O ll o` (`Variasi B: Quirky Companion`) mascot centered at `(cx, cy)`.
pub(crate) fn draw_ollo_mascot(
    canvas: &mut impl DrawCanvas,
    cx: f64,
    cy: f64,
    unit_h: f64,
    snapshot: &RenderSnapshot,
) {
    let intent = &snapshot.mascot;
    let mood = intent.mood;
    let activity = intent.activity;
    let color = mascot_face_color(mood, intent.mood_tint_monochrome);

    let max_scale = 1.0 + f64::from(mascot_bounds::MAX_SCALE_PULSE);
    let pulse = if activity == MascotActivity::ListeningMusic {
        f64::from(intent.scale_pulse).clamp(1.0, max_scale)
    } else {
        1.0
    };
    let pet_boost = f64::from(intent.pet_boost).clamp(0.0, 1.0);
    let squash_x = if mood == MascotMood::Playful {
        1.0 + f64::from(me::SQUASH_X_BOOST) * pet_boost
    } else {
        1.0
    };
    let squash_y = if mood == MascotMood::Playful {
        1.0 - f64::from(me::SQUASH_Y_BOOST) * pet_boost
    } else {
        1.0
    };

    let u = unit_h.max(6.0);
    let mut rx_l = f64::from(mg::RX_LEFT) * u * pulse * squash_x;
    let mut ry_l = f64::from(mg::RY_LEFT) * u * pulse * squash_y;
    let mut rx_r = f64::from(mg::RX_RIGHT) * u * pulse * squash_x;
    let mut ry_r = f64::from(mg::RY_RIGHT) * u * pulse * squash_y;

    let sw_l = (f64::from(mg::STROKE_LEFT) * u).max(1.2);
    let sw_b = (f64::from(mg::STROKE_BAR) * u).max(1.1);
    let sw_r = (f64::from(mg::STROKE_RIGHT) * u).max(1.0);

    let mut h1 = f64::from(mg::BAR_H1) * u * squash_y;
    let mut h2 = f64::from(mg::BAR_H2) * u * squash_y;
    let mut gap_l = f64::from(mg::GAP_LEFT) * u;
    let mut bar_gap = f64::from(mg::BAR_GAP) * u;
    let mut gap_r = f64::from(mg::GAP_RIGHT) * u;
    let small_y_align = f64::from(mg::SMALL_Y_ALIGN) * u;
    let bar_y_align = f64::from(mg::BAR_Y_ALIGN) * u;

    // Mood-specific geometry adjustments (docs/mascot-design.md Section 4).
    let mut o_right_lift = 0.0;
    let mut bar_y_extra = 0.0;
    let mut bar_tilt_rad = 0.0_f64;
    let gaze_x = f64::from(intent.gaze_x_norm).clamp(-1.0, 1.0);
    let gaze_y = f64::from(intent.gaze_y_norm).clamp(-1.0, 1.0);

    match mood {
        MascotMood::Calm => {}
        MascotMood::Curious => {
            rx_l *= f64::from(me::CURIOUS_EYE_SCALE);
            ry_l *= f64::from(me::CURIOUS_EYE_SCALE);
            o_right_lift = f64::from(me::CURIOUS_RIGHT_LIFT) * u;
            bar_tilt_rad = (gaze_x * f64::from(me::CURIOUS_MAX_TILT_DEG)).to_radians();
        }
        MascotMood::Focused => {
            h1 *= f64::from(me::FOCUSED_BAR_SCALE);
            h2 *= f64::from(me::FOCUSED_BAR_SCALE);
        }
        MascotMood::Sleepy => {
            h1 *= f64::from(me::SLEEPY_BAR_SCALE);
            h2 *= f64::from(me::SLEEPY_BAR_SCALE);
            bar_y_extra = f64::from(me::SLEEPY_BAR_Y_OFFSET) * u;
        }
        MascotMood::Playful => {
            let alt = f64::from(me::PLAYFUL_ALT_AMP)
                * (f64::from(me::PLAYFUL_ALT_BASE) + f64::from(me::PLAYFUL_ALT_SCALE) * pet_boost);
            h1 *= 1.0 + alt;
            h2 *= 1.0 - alt * f64::from(me::PLAYFUL_H2_DAMPING);
        }
        MascotMood::Alert => {
            let eye_scale = f64::from(me::ALERT_EYE_SCALE);
            rx_l *= eye_scale;
            ry_l *= eye_scale;
            rx_r *= eye_scale;
            ry_r *= eye_scale;
            h1 *= f64::from(me::ALERT_BAR_SCALE);
            h2 *= f64::from(me::ALERT_BAR_SCALE);
        }
        MascotMood::Proud => {
            h1 *= f64::from(me::PROUD_BAR_SCALE);
            h2 *= f64::from(me::PROUD_BAR_SCALE);
            bar_y_extra = f64::from(me::PROUD_BAR_Y_OFFSET) * u;
        }
    }

    if matches!(mood, MascotMood::Focused | MascotMood::Alert) {
        let scale = f64::from(me::FOCUSED_OR_ALERT_GAP_SCALE);
        gap_l *= scale;
        bar_gap *= scale;
        gap_r *= scale;
    }

    // Activity modifiers running in parallel on top of mood.
    let mut wave = [0.0; 4];
    match activity {
        MascotActivity::Idle | MascotActivity::WorkingFocus => {}
        MascotActivity::ListeningMusic => {
            let (b1, b2) = snapshot
                .media
                .as_ref()
                .map(|m| (m.spectrum_bands[1], m.spectrum_bands[4]))
                .unwrap_or((me::MUSIC_FALLBACK_B1, me::MUSIC_FALLBACK_B2));
            let base = f64::from(me::MUSIC_BAR_BASE);
            let gain = f64::from(me::MUSIC_BAR_GAIN);
            h1 *= base + gain * f64::from(b1.clamp(0.0, 1.0));
            h2 *= base + gain * f64::from(b2.clamp(0.0, 1.0));
        }
        MascotActivity::Greeting => {
            wave = [
                me::WAVE_GREET_LEFT,
                me::WAVE_GREET_BAR1,
                me::WAVE_GREET_BAR2,
                me::WAVE_GREET_RIGHT,
            ];
        }
        MascotActivity::HoldingFile => {
            bar_gap *= f64::from(me::HOLDING_FILE_GAP_SCALE);
            wave = [me::WAVE_HOLD_EYE, 0.0, 0.0, me::WAVE_HOLD_EYE];
        }
        MascotActivity::Thinking => {
            wave = [
                me::WAVE_THINK_LEFT,
                me::WAVE_THINK_BAR1,
                me::WAVE_THINK_BAR2,
                me::WAVE_THINK_RIGHT,
            ];
        }
    }

    let wave = wave.map(|offset| f64::from(offset) * u);

    // Horizontal layout using stroke-edge-to-stroke-edge gaps (~40.7 dp total at unit_h = 16.0).
    let w_left = 2.0 * rx_l + sw_l;
    let w_right = 2.0 * rx_r + sw_r;
    let total_w = w_left + gap_l + sw_b + bar_gap + sw_b + gap_r + w_right;

    let show_detail = unit_h >= f64::from(me::DETAIL_MIN_UNIT_H);
    let (gaze_shift_x, gaze_shift_y) = if show_detail {
        (
            gaze_x * u * f64::from(me::GAZE_SHIFT_X),
            gaze_y * u * f64::from(me::GAZE_SHIFT_Y),
        )
    } else {
        (0.0, 0.0)
    };
    let start_x = cx - total_w * 0.5 + gaze_shift_x;
    let base_y = cy + gaze_shift_y;

    let o_left_x = start_x + sw_l * 0.5 + rx_l;
    let l1_x = start_x + w_left + gap_l + sw_b * 0.5;
    let l2_x = l1_x + sw_b + bar_gap;
    let o_right_x = l2_x + sw_b * 0.5 + gap_r + sw_r * 0.5 + rx_r;

    let o_left_y = base_y + wave[0];
    let l1_cy = base_y + bar_y_align + bar_y_extra + wave[1];
    let l2_cy = base_y + bar_y_align + bar_y_extra + (h1 - h2) * 0.5 + wave[2];
    let o_right_y = base_y + small_y_align + o_right_lift + wave[3];

    let blink = f64::from(intent.blink_progress).clamp(0.0, 1.0);

    // 1. Left large eye `O`
    draw_eye(
        canvas, o_left_x, o_left_y, rx_l, ry_l, sw_l, mood, blink, color,
    );
    if mood == MascotMood::Alert {
        let ring_r = rx_l + sw_l * 0.72 + f64::from(me::ALERT_RING_OFFSET) * u;
        canvas.stroke_circle(
            Circle::new((o_left_x, o_left_y), ring_r),
            &round_stroke((f64::from(me::ALERT_RING_STROKE_RATIO) * u).max(0.8)),
            with_alpha(color, (me::ALERT_RING_ALPHA * 255.0).round() as u8),
        );
    }

    // 2. Center staggered bars `l1` and `l2` (never hidden in any mood/activity).
    draw_bar(canvas, l1_x, l1_cy, h1, sw_b, bar_tilt_rad, color);
    draw_bar(canvas, l2_x, l2_cy, h2, sw_b, bar_tilt_rad, color);

    // Optional minimal geometric file card held between `l1` and `l2` during `HoldingFile`.
    if activity == MascotActivity::HoldingFile {
        draw_held_file(canvas, (l1_x + l2_x) * 0.5, l2_cy, bar_gap, h2, u, color);
    }

    // 3. Right small eye `o`
    draw_eye(
        canvas, o_right_x, o_right_y, rx_r, ry_r, sw_r, mood, blink, color,
    );

    // 4. Proud 4-point diamond sparkle near `o`.
    if mood == MascotMood::Proud && show_detail {
        draw_diamond_sparkle(
            canvas,
            o_right_x + rx_r * f64::from(me::PROUD_SPARKLE_OFFSET_X),
            o_right_y + ry_r * f64::from(me::PROUD_SPARKLE_OFFSET_Y),
            f64::from(me::PROUD_SPARKLE_SIZE) * u,
            color,
        );
    }
}

fn round_stroke(width: f64) -> Stroke {
    Stroke::new(width)
        .with_caps(Cap::Round)
        .with_join(Join::Round)
}

#[allow(clippy::too_many_arguments)]
fn draw_eye(
    canvas: &mut impl DrawCanvas,
    cx: f64,
    cy: f64,
    rx: f64,
    ry: f64,
    stroke_w: f64,
    mood: MascotMood,
    blink: f64,
    color: RgbaToken,
) {
    let stroke = round_stroke(stroke_w);
    match mood {
        MascotMood::Calm | MascotMood::Curious | MascotMood::Alert => {
            if blink >= f64::from(me::BLINK_THRESHOLD) {
                let mut line = BezPath::new();
                line.move_to((cx - rx, cy));
                line.line_to((cx + rx, cy));
                canvas.stroke_path(&line, &stroke, color);
            } else {
                let eff_ry = (ry * (1.0 - blink * f64::from(me::BLINK_COMPRESS)))
                    .max(stroke_w * f64::from(me::BLINK_MIN_STROKE_SCALE));
                let path = Ellipse::new((cx, cy), (rx, eff_ry), 0.0).to_path(0.05);
                canvas.stroke_path(&path, &stroke, color);
            }
        }
        MascotMood::Focused => {
            // Top ~22% flattened calmly while preserving the crisp hollow `O`/`o` cavity.
            let flat = f64::from(me::FOCUSED_FLAT_TOP);
            let top_y = cy - ry * flat;
            let chord_x = rx * (1.0 - flat * flat).sqrt();
            let kx = rx * f64::from(me::FOCUSED_KAPPA);
            let ky = ry * f64::from(me::FOCUSED_KAPPA);
            let approach_top = top_y + (cy - top_y) * f64::from(me::FOCUSED_APPROACH_TOP);
            let approach_side = cy - ky * f64::from(me::FOCUSED_APPROACH_SIDE);
            let mut path = BezPath::new();
            path.move_to((cx - chord_x, top_y));
            path.line_to((cx + chord_x, top_y));
            path.curve_to(
                (cx + rx, approach_top),
                (cx + rx, approach_side),
                (cx + rx, cy),
            );
            path.curve_to((cx + rx, cy + ky), (cx + kx, cy + ry), (cx, cy + ry));
            path.curve_to((cx - kx, cy + ry), (cx - rx, cy + ky), (cx - rx, cy));
            path.curve_to(
                (cx - rx, approach_side),
                (cx - rx, approach_top),
                (cx - chord_x, top_y),
            );
            path.close_path();
            canvas.stroke_path(&path, &stroke, color);
        }
        MascotMood::Sleepy | MascotMood::Playful | MascotMood::Proud => {
            let (edge, apex) = match mood {
                MascotMood::Sleepy => (me::SLEEPY_ARC_EDGE, me::SLEEPY_ARC_APEX),
                MascotMood::Playful => (me::PLAYFUL_ARC_EDGE, me::PLAYFUL_ARC_APEX),
                _ => (me::PROUD_ARC_EDGE, me::PROUD_ARC_APEX),
            };
            let edge_y = cy + ry * f64::from(edge);
            let mut arc = BezPath::new();
            arc.move_to((cx - rx, edge_y));
            arc.quad_to((cx, cy + ry * f64::from(apex)), (cx + rx, edge_y));
            canvas.stroke_path(&arc, &stroke, color);
        }
    }
}

fn draw_bar(
    canvas: &mut impl DrawCanvas,
    cx: f64,
    cy: f64,
    height: f64,
    stroke_w: f64,
    tilt_rad: f64,
    color: RgbaToken,
) {
    let half_h = (height * 0.5).max(1.0);
    let dx = tilt_rad.sin() * half_h;
    let dy = tilt_rad.cos() * half_h;
    let mut bar = BezPath::new();
    bar.move_to((cx + dx, cy - dy));
    bar.line_to((cx - dx, cy + dy));
    canvas.stroke_path(&bar, &round_stroke(stroke_w), color);
}

fn draw_held_file(
    canvas: &mut impl DrawCanvas,
    cx: f64,
    cy: f64,
    bar_gap: f64,
    bar_h: f64,
    unit_h: f64,
    color: RgbaToken,
) {
    if unit_h < f64::from(me::HELD_FILE_MIN_UNIT_H) {
        let radius = (f64::from(me::HELD_FILE_DOT_RADIUS) * unit_h).max(1.4);
        canvas.fill_circle(Circle::new((cx, cy), radius), color);
        return;
    }
    let card_w = (bar_gap * f64::from(me::HELD_FILE_WIDTH_RATIO)).max(6.0);
    let card_h = (bar_h * f64::from(me::HELD_FILE_HEIGHT_RATIO)).max(8.0);
    let rrect = RoundedRect::new(
        cx - card_w * 0.5,
        cy - card_h * 0.5,
        cx + card_w * 0.5,
        cy + card_h * 0.5,
        (f64::from(me::HELD_FILE_CORNER_RATIO) * unit_h).max(1.5),
    );
    canvas.fill_rrect(rrect, with_alpha(color, 34));
    canvas.stroke_rrect(
        rrect,
        &round_stroke((f64::from(me::HELD_FILE_STROKE_RATIO) * unit_h).max(1.0)),
        with_alpha(color, 215),
    );

    let line_stroke = round_stroke((f64::from(me::HELD_FILE_LINE_STROKE_RATIO) * unit_h).max(0.8));
    let mut lines = BezPath::new();
    let pad_x = card_w * 0.24;
    lines.move_to((cx - card_w * 0.5 + pad_x, cy - card_h * 0.14));
    lines.line_to((cx + card_w * 0.5 - pad_x, cy - card_h * 0.14));
    lines.move_to((cx - card_w * 0.5 + pad_x, cy + card_h * 0.14));
    lines.line_to((cx + card_w * 0.22, cy + card_h * 0.14));
    canvas.stroke_path(&lines, &line_stroke, with_alpha(color, 200));
}

fn draw_diamond_sparkle(
    canvas: &mut impl DrawCanvas,
    cx: f64,
    cy: f64,
    radius: f64,
    color: RgbaToken,
) {
    let inner = radius * f64::from(me::SPARKLE_INNER_RATIO);
    let mut star = BezPath::new();
    star.move_to((cx, cy - radius));
    star.quad_to((cx + inner, cy - inner), (cx + radius, cy));
    star.quad_to((cx + inner, cy + inner), (cx, cy + radius));
    star.quad_to((cx - inner, cy + inner), (cx - radius, cy));
    star.quad_to((cx - inner, cy - inner), (cx, cy - radius));
    star.close_path();
    canvas.fill_path(&star, color);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::canvas::GpuCanvas;
    use ollo_core::{AppAction, MascotTintMode, OlloConfig, OlloCore};
    use vello::Scene;

    #[test]
    fn monochrome_keeps_text_primary_except_alert() {
        assert_eq!(
            mascot_face_color(MascotMood::Calm, false),
            colors::MASCOT_TINT_CALM
        );
        assert_eq!(
            mascot_face_color(MascotMood::Calm, true),
            colors::TEXT_PRIMARY
        );
        assert_eq!(
            mascot_face_color(MascotMood::Playful, true),
            colors::TEXT_PRIMARY
        );
        assert_eq!(
            mascot_face_color(MascotMood::Alert, true),
            colors::MASCOT_TINT_ALERT
        );
    }

    #[test]
    fn draws_all_7_moods_and_6_activities_at_16dp_and_42dp_without_panicking() {
        let mut core = OlloCore::new(OlloConfig::default()).expect("core init");
        core.dispatch(AppAction::SetMascotTintMode(MascotTintMode::OrganicMood));
        let base = core.state.snapshot();

        let moods = [
            MascotMood::Calm,
            MascotMood::Curious,
            MascotMood::Focused,
            MascotMood::Sleepy,
            MascotMood::Playful,
            MascotMood::Alert,
            MascotMood::Proud,
        ];
        let activities = [
            MascotActivity::Idle,
            MascotActivity::ListeningMusic,
            MascotActivity::WorkingFocus,
            MascotActivity::Greeting,
            MascotActivity::HoldingFile,
            MascotActivity::Thinking,
        ];

        for mood in moods {
            for activity in activities {
                let mut snap = base.clone();
                snap.mascot.mood = mood;
                snap.mascot.activity = activity;
                snap.mascot.blink_progress = if mood == MascotMood::Calm { 0.5 } else { 0.0 };
                snap.mascot.pet_boost = if mood == MascotMood::Playful {
                    0.8
                } else {
                    0.0
                };
                for unit_h in [16.0, 42.0] {
                    let mut scene = Scene::new();
                    let mut canvas = GpuCanvas::new(&mut scene);
                    draw_ollo_mascot(&mut canvas, 100.0, 60.0, unit_h, &snap);
                    assert!(!scene.encoding().is_empty());
                }
            }
        }
    }
}
