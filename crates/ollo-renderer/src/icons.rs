use ollo_core::generated_tokens::RgbaToken;
use vello::kurbo::{BezPath, Circle, RoundedRect, Stroke};

use crate::canvas::DrawCanvas;

/// Draws a speaker volume icon centered at `(cx, cy)`.
pub(crate) fn draw_volume_icon(
    canvas: &mut impl DrawCanvas,
    cx: f64,
    cy: f64,
    muted: bool,
    color: RgbaToken,
) {
    let mut body = BezPath::new();
    body.move_to((cx - 6.0, cy - 2.4));
    body.line_to((cx - 3.0, cy - 2.4));
    body.line_to((cx + 0.5, cy - 5.4));
    body.line_to((cx + 0.5, cy + 5.4));
    body.line_to((cx - 3.0, cy + 2.4));
    body.line_to((cx - 6.0, cy + 2.4));
    body.close_path();
    canvas.fill_path(&body, color);

    let stroke = Stroke::new(1.5);
    if muted {
        let mut slash = BezPath::new();
        slash.move_to((cx + 2.5, cy - 2.5));
        slash.line_to((cx + 6.5, cy + 2.5));
        slash.move_to((cx + 6.5, cy - 2.5));
        slash.line_to((cx + 2.5, cy + 2.5));
        canvas.stroke_path(&slash, &stroke, color);
    } else {
        let mut wave1 = BezPath::new();
        wave1.move_to((cx + 2.6, cy - 2.6));
        wave1.quad_to((cx + 4.8, cy), (cx + 2.6, cy + 2.6));
        canvas.stroke_path(&wave1, &stroke, color);

        let mut wave2 = BezPath::new();
        wave2.move_to((cx + 4.8, cy - 4.6));
        wave2.quad_to((cx + 8.0, cy), (cx + 4.8, cy + 4.6));
        canvas.stroke_path(&wave2, &stroke, color);
    }
}

/// Draws a brightness sun icon centered at `(cx, cy)`.
pub(crate) fn draw_brightness_icon(
    canvas: &mut impl DrawCanvas,
    cx: f64,
    cy: f64,
    color: RgbaToken,
) {
    canvas.fill_circle(Circle::new((cx, cy), 3.2), color);
    let mut rays = BezPath::new();
    let dirs: [(f64, f64); 8] = [
        (1.0, 0.0),
        (-1.0, 0.0),
        (0.0, 1.0),
        (0.0, -1.0),
        (0.707, 0.707),
        (-0.707, 0.707),
        (0.707, -0.707),
        (-0.707, -0.707),
    ];
    for (dx, dy) in dirs {
        rays.move_to((cx + dx * 4.8, cy + dy * 4.8));
        rays.line_to((cx + dx * 6.8, cy + dy * 6.8));
    }
    canvas.stroke_path(&rays, &Stroke::new(1.4), color);
}

/// Draws a battery icon with proportional charge bar centered at `(cx, cy)`.
pub(crate) fn draw_battery_icon(
    canvas: &mut impl DrawCanvas,
    cx: f64,
    cy: f64,
    percent: u8,
    color: RgbaToken,
) {
    let shell = RoundedRect::new(cx - 7.5, cy - 4.2, cx + 5.5, cy + 4.2, 2.0);
    canvas.stroke_rrect(shell, &Stroke::new(1.4), color);

    let cap = RoundedRect::new(cx + 6.0, cy - 1.8, cx + 7.6, cy + 1.8, 0.8);
    canvas.fill_rrect(cap, color);

    let fill_ratio = f64::from(percent.min(100)) / 100.0;
    let fill_w = (9.0 * fill_ratio).max(1.5);
    let fill = RoundedRect::new(cx - 5.5, cy - 2.3, cx - 5.5 + fill_w, cy + 2.3, 1.0);
    canvas.fill_rrect(fill, color);
}

/// Draws 3 ascending signal strength bars centered at `(cx, cy)`.
pub(crate) fn draw_network_icon(
    canvas: &mut impl DrawCanvas,
    cx: f64,
    cy: f64,
    percent: u8,
    active_color: RgbaToken,
    muted_color: RgbaToken,
) {
    let thresholds = [15_u8, 50, 80];
    let heights = [4.0, 7.5, 11.0];
    for i in 0..3 {
        let bx = cx - 6.0 + (i as f64) * 4.8;
        let h = heights[i];
        let bar = RoundedRect::new(bx, cy + 5.5 - h, bx + 2.6, cy + 5.5, 1.2);
        let color = if percent >= thresholds[i] {
            active_color
        } else {
            muted_color
        };
        canvas.fill_rrect(bar, color);
    }
}

/// Draws a microphone or camera sensor privacy glyph centered at `(cx, cy)`.
pub(crate) fn draw_privacy_icon(
    canvas: &mut impl DrawCanvas,
    cx: f64,
    cy: f64,
    cam_active: bool,
    color: RgbaToken,
) {
    if cam_active {
        let body = RoundedRect::new(cx - 6.5, cy - 4.2, cx + 2.5, cy + 4.2, 2.0);
        canvas.fill_rrect(body, color);
        let mut lens = BezPath::new();
        lens.move_to((cx + 3.0, cy - 1.4));
        lens.line_to((cx + 6.8, cy - 3.6));
        lens.line_to((cx + 6.8, cy + 3.6));
        lens.line_to((cx + 3.0, cy + 1.4));
        lens.close_path();
        canvas.fill_path(&lens, color);
    } else {
        let capsule = RoundedRect::new(cx - 2.5, cy - 6.2, cx + 2.5, cy + 1.2, 2.4);
        canvas.fill_rrect(capsule, color);
        let mut cradle = BezPath::new();
        cradle.move_to((cx - 5.0, cy - 0.5));
        cradle.quad_to((cx - 5.0, cy + 4.2), (cx, cy + 4.2));
        cradle.quad_to((cx + 5.0, cy + 4.2), (cx + 5.0, cy - 0.5));
        cradle.move_to((cx, cy + 4.2));
        cradle.line_to((cx, cy + 6.5));
        cradle.move_to((cx - 2.8, cy + 6.5));
        cradle.line_to((cx + 2.8, cy + 6.5));
        canvas.stroke_path(&cradle, &Stroke::new(1.4), color);
    }
}

/// Draws a timer stopwatch glyph centered at `(cx, cy)`.
pub(crate) fn draw_timer_icon(canvas: &mut impl DrawCanvas, cx: f64, cy: f64, color: RgbaToken) {
    canvas.stroke_circle(Circle::new((cx, cy + 0.8), 5.6), &Stroke::new(1.4), color);
    let mut hands = BezPath::new();
    hands.move_to((cx - 2.2, cy - 6.4));
    hands.line_to((cx + 2.2, cy - 6.4));
    hands.move_to((cx, cy + 0.8));
    hands.line_to((cx, cy - 2.6));
    hands.move_to((cx, cy + 0.8));
    hands.line_to((cx + 2.6, cy + 2.2));
    canvas.stroke_path(&hands, &Stroke::new(1.4), color);
}

/// Draws a clean music note glyph centered at `(cx, cy)`.
pub(crate) fn draw_music_icon(canvas: &mut impl DrawCanvas, cx: f64, cy: f64, color: RgbaToken) {
    canvas.fill_circle(Circle::new((cx - 3.2, cy + 3.8), 2.2), color);
    canvas.fill_circle(Circle::new((cx + 3.2, cy + 2.6), 2.2), color);
    let mut stems = BezPath::new();
    stems.move_to((cx - 1.4, cy + 3.5));
    stems.line_to((cx - 1.4, cy - 4.4));
    stems.line_to((cx + 5.0, cy - 5.6));
    stems.line_to((cx + 5.0, cy + 2.2));
    canvas.stroke_path(&stems, &Stroke::new(1.5), color);
}

/// Draws an upward collapse chevron centered at `(cx, cy)`.
pub(crate) fn draw_chevron_up(canvas: &mut impl DrawCanvas, cx: f64, cy: f64, color: RgbaToken) {
    let mut path = BezPath::new();
    path.move_to((cx - 4.0, cy + 1.8));
    path.line_to((cx, cy - 2.2));
    path.line_to((cx + 4.0, cy + 1.8));
    canvas.stroke_path(&path, &Stroke::new(1.6), color);
}

/// Draws a right-pointing play triangle centered at `(cx, cy)`.
pub(crate) fn draw_play_icon(canvas: &mut impl DrawCanvas, cx: f64, cy: f64, color: RgbaToken) {
    let mut tri = BezPath::new();
    tri.move_to((cx - 3.4, cy - 5.2));
    tri.line_to((cx + 5.2, cy));
    tri.line_to((cx - 3.4, cy + 5.2));
    tri.close_path();
    canvas.fill_path(&tri, color);
}

/// Draws a two-bar pause glyph centered at `(cx, cy)`.
pub(crate) fn draw_pause_icon(canvas: &mut impl DrawCanvas, cx: f64, cy: f64, color: RgbaToken) {
    let left = RoundedRect::new(cx - 4.2, cy - 5.0, cx - 1.4, cy + 5.0, 1.0);
    let right = RoundedRect::new(cx + 1.4, cy - 5.0, cx + 4.2, cy + 5.0, 1.0);
    canvas.fill_rrect(left, color);
    canvas.fill_rrect(right, color);
}

/// Draws a skip-previous glyph centered at `(cx, cy)`.
pub(crate) fn draw_skip_previous_icon(
    canvas: &mut impl DrawCanvas,
    cx: f64,
    cy: f64,
    color: RgbaToken,
) {
    let bar = RoundedRect::new(cx - 5.2, cy - 4.4, cx - 3.4, cy + 4.4, 0.8);
    canvas.fill_rrect(bar, color);
    let mut tri = BezPath::new();
    tri.move_to((cx - 2.8, cy));
    tri.line_to((cx + 4.4, cy - 4.4));
    tri.line_to((cx + 4.4, cy + 4.4));
    tri.close_path();
    canvas.fill_path(&tri, color);
}

/// Draws a skip-next glyph centered at `(cx, cy)`.
pub(crate) fn draw_skip_next_icon(
    canvas: &mut impl DrawCanvas,
    cx: f64,
    cy: f64,
    color: RgbaToken,
) {
    let mut tri = BezPath::new();
    tri.move_to((cx - 4.4, cy - 4.4));
    tri.line_to((cx + 2.8, cy));
    tri.line_to((cx - 4.4, cy + 4.4));
    tri.close_path();
    canvas.fill_path(&tri, color);
    let bar = RoundedRect::new(cx + 3.4, cy - 4.4, cx + 5.2, cy + 4.4, 0.8);
    canvas.fill_rrect(bar, color);
}

/// Draws a stylized phone call receiver centered at `(cx, cy)`.
pub(crate) fn draw_phone_call_icon(
    canvas: &mut impl DrawCanvas,
    cx: f64,
    cy: f64,
    color: RgbaToken,
) {
    let mut arc = BezPath::new();
    arc.move_to((cx - 4.6, cy - 4.2));
    arc.quad_to((cx - 4.8, cy + 4.8), (cx + 4.2, cy + 4.6));
    canvas.stroke_path(&arc, &Stroke::new(2.2), color);
    canvas.fill_circle(Circle::new((cx - 3.8, cy - 3.8), 1.9), color);
    canvas.fill_circle(Circle::new((cx + 3.8, cy + 3.8), 1.9), color);
}

/// Draws a muted microphone glyph with diagonal slash centered at `(cx, cy)`.
pub(crate) fn draw_mic_off_icon(canvas: &mut impl DrawCanvas, cx: f64, cy: f64, color: RgbaToken) {
    draw_privacy_icon(canvas, cx, cy, false, color);
    let mut slash = BezPath::new();
    slash.move_to((cx - 5.6, cy - 5.4));
    slash.line_to((cx + 5.6, cy + 5.4));
    canvas.stroke_path(&slash, &Stroke::new(1.6), color);
}

/// Draws a folder glyph for the File Shelf & drag target centered at `(cx, cy)`.
pub(crate) fn draw_folder_shelf_icon(
    canvas: &mut impl DrawCanvas,
    cx: f64,
    cy: f64,
    color: RgbaToken,
) {
    let mut folder = BezPath::new();
    folder.move_to((cx - 6.8, cy - 4.4));
    folder.line_to((cx - 2.0, cy - 4.4));
    folder.line_to((cx - 0.4, cy - 2.6));
    folder.line_to((cx + 6.8, cy - 2.6));
    folder.line_to((cx + 6.8, cy + 4.8));
    folder.line_to((cx - 6.8, cy + 4.8));
    folder.close_path();
    canvas.stroke_path(&folder, &Stroke::new(1.4), color);
}

/// Draws a compact trash-can delete icon centered at `(cx, cy)`.
pub(crate) fn draw_trash_clear_icon(
    canvas: &mut impl DrawCanvas,
    cx: f64,
    cy: f64,
    color: RgbaToken,
) {
    let mut path = BezPath::new();
    path.move_to((cx - 4.4, cy - 3.2));
    path.line_to((cx + 4.4, cy - 3.2));
    path.move_to((cx - 1.8, cy - 4.8));
    path.line_to((cx + 1.8, cy - 4.8));
    path.move_to((cx - 3.4, cy - 3.2));
    path.line_to((cx - 2.8, cy + 4.6));
    path.line_to((cx + 2.8, cy + 4.6));
    path.line_to((cx + 3.4, cy - 3.2));
    path.move_to((cx - 1.2, cy - 1.2));
    path.line_to((cx - 1.0, cy + 2.8));
    path.move_to((cx + 1.2, cy - 1.2));
    path.line_to((cx + 1.0, cy + 2.8));
    canvas.stroke_path(&path, &Stroke::new(1.2), color);
}

/// Draws a counter-clockwise reset timer arrow centered at `(cx, cy)`.
pub(crate) fn draw_reset_timer_icon(
    canvas: &mut impl DrawCanvas,
    cx: f64,
    cy: f64,
    color: RgbaToken,
) {
    let mut arc = BezPath::new();
    arc.move_to((cx - 3.8, cy - 2.6));
    arc.quad_to((cx, cy - 6.2), (cx + 4.4, cy - 2.6));
    arc.quad_to((cx + 6.2, cy + 2.2), (cx + 1.8, cy + 4.8));
    arc.quad_to((cx - 3.6, cy + 5.6), (cx - 4.8, cy + 1.2));
    // Arrowhead at top-left
    arc.move_to((cx - 4.6, cy - 5.2));
    arc.line_to((cx - 4.2, cy - 2.2));
    arc.line_to((cx - 1.2, cy - 2.4));
    canvas.stroke_path(&arc, &Stroke::new(1.4), color);
}

/// Draws an overlapping double-sheet copy glyph centered at `(cx, cy)`.
pub(crate) fn draw_copy_clip_icon(
    canvas: &mut impl DrawCanvas,
    cx: f64,
    cy: f64,
    color: RgbaToken,
) {
    let front = RoundedRect::new(cx - 3.8, cy - 2.0, cx + 1.8, cy + 4.6, 1.2);
    canvas.stroke_rrect(front, &Stroke::new(1.2), color);
    let mut back = BezPath::new();
    back.move_to((cx - 1.4, cy - 2.2));
    back.line_to((cx - 1.4, cy - 4.4));
    back.line_to((cx + 4.0, cy - 4.4));
    back.line_to((cx + 4.0, cy + 2.2));
    back.line_to((cx + 2.0, cy + 2.2));
    canvas.stroke_path(&back, &Stroke::new(1.2), color);
}

/// Draws a checkmark glyph for active Settings toggles centered at `(cx, cy)`.
pub(crate) fn draw_check_toggle_icon(
    canvas: &mut impl DrawCanvas,
    cx: f64,
    cy: f64,
    color: RgbaToken,
) {
    let mut check = BezPath::new();
    check.move_to((cx - 3.4, cy + 0.2));
    check.line_to((cx - 0.8, cy + 2.8));
    check.line_to((cx + 3.8, cy - 2.6));
    canvas.stroke_path(&check, &Stroke::new(1.6), color);
}

/// Draws an upward export/share arrow from a tray centered at `(cx, cy)`.
pub(crate) fn draw_share_export_icon(
    canvas: &mut impl DrawCanvas,
    cx: f64,
    cy: f64,
    color: RgbaToken,
) {
    let mut path = BezPath::new();
    path.move_to((cx, cy + 1.6));
    path.line_to((cx, cy - 4.4));
    path.move_to((cx - 2.6, cy - 1.8));
    path.line_to((cx, cy - 4.4));
    path.line_to((cx + 2.6, cy - 1.8));
    path.move_to((cx - 4.2, cy + 1.0));
    path.line_to((cx - 4.2, cy + 4.2));
    path.line_to((cx + 4.2, cy + 4.2));
    path.line_to((cx + 4.2, cy + 1.0));
    canvas.stroke_path(&path, &Stroke::new(1.2), color);
}
