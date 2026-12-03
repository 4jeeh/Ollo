use ollo_core::generated_tokens::{RgbaToken, colors, geometry};
use ollo_core::{RenderSnapshot, ShellMode, ShellPlacement, SlotPayload};
use thiserror::Error;
use vello::Scene;
use vello::kurbo::{Affine, BezPath, Circle, Rect, RoundedRect, Stroke};
use vello::peniko::{Color, Fill};
use vello_cpu::{Pixmap, RenderContext, Resources};

#[derive(Debug, Error)]
pub enum RenderError {
    #[error("offscreen canvas dimensions ({width}x{height}) exceed u16 limits")]
    CanvasTooLarge { width: u32, height: u32 },
    #[error("PNG encoding failed: {0}")]
    PngEncode(String),
}

fn to_vello_color(tok: RgbaToken) -> Color {
    Color::from_rgba8(tok.r, tok.g, tok.b, tok.a)
}

fn to_cpu_color(tok: RgbaToken) -> vello_cpu::color::AlphaColor<vello_cpu::color::Srgb> {
    vello_cpu::color::AlphaColor::from_rgba8(tok.r, tok.g, tok.b, tok.a)
}

/// Builds a shared `vello::Scene` from `RenderSnapshot` for GPU `wgpu` surface rendering.
#[must_use]
pub fn build_gpu_scene(snapshot: &RenderSnapshot, canvas_w: f64, _canvas_h: f64) -> Scene {
    let mut scene = Scene::new();
    if snapshot.shell_mode == ShellMode::Hidden {
        return scene;
    }

    let pill_w = f64::from(snapshot.width_dp).max(1.0);
    let pill_h = f64::from(snapshot.height_dp).max(1.0);
    let x = (canvas_w - pill_w) * 0.5;
    let y = match snapshot.placement {
        ShellPlacement::NotchAttached | ShellPlacement::NotchSplit => 0.0,
        ShellPlacement::FloatingCapsule => f64::from(geometry::TOP_MARGIN_FLOATING_DP),
    };
    let radius = f64::from(snapshot.corner_radius_dp).min(pill_h * 0.5);
    let rect = Rect::new(x, y, x + pill_w, y + pill_h);

    // Subtle soft drop shadow beneath capsule.
    scene.draw_blurred_rounded_rect(
        Affine::IDENTITY,
        rect.inset((0.0, -2.0)),
        Color::from_rgba8(0, 0, 0, 110),
        radius,
        6.0,
    );

    if snapshot.placement == ShellPlacement::NotchAttached {
        let ear = f64::from(geometry::NOTCH_EAR_RADIUS_DP).min(radius);
        let path = build_concave_notch_path(rect, radius, ear);
        scene.fill(
            Fill::NonZero,
            Affine::IDENTITY,
            to_vello_color(colors::BG_OBSIDIAN),
            None,
            &path,
        );
        scene.stroke(
            &Stroke::new(1.0),
            Affine::IDENTITY,
            to_vello_color(colors::BORDER_SUBTLE),
            None,
            &path,
        );
    } else {
        let rrect = RoundedRect::from_rect(rect, radius);
        scene.fill(
            Fill::NonZero,
            Affine::IDENTITY,
            to_vello_color(colors::BG_OBSIDIAN),
            None,
            &rrect,
        );
        scene.stroke(
            &Stroke::new(1.0),
            Affine::IDENTITY,
            to_vello_color(colors::BORDER_SUBTLE),
            None,
            &rrect,
        );
    }

    // Render mascot aura dot on the left and status indicator bars on the right.
    let aura_cx = x + 20.0;
    let aura_cy = y + pill_h * 0.5 + f64::from(snapshot.mascot.bounce_dp) * 0.25;
    let aura_r = 7.0 * f64::from(snapshot.mascot.scale_pulse);
    scene.fill(
        Fill::NonZero,
        Affine::IDENTITY,
        to_vello_color(colors::MASCOT_AURA),
        None,
        &Circle::new((aura_cx, aura_cy), aura_r),
    );

    if let Some(slot) = &snapshot.active_slot
        && let SlotPayload::Media(media) = &slot.payload
    {
        let start_x = x + pill_w - 42.0;
        let mid_y = y + pill_h * 0.5;
        for (idx, band) in media.spectrum_bands.iter().enumerate() {
            let h = (4.0 + f64::from(*band) * 14.0).min(pill_h - 10.0);
            let bx = start_x + (idx as f64) * 5.0;
            let bar = RoundedRect::new(bx, mid_y - h * 0.5, bx + 3.0, mid_y + h * 0.5, 1.5);
            scene.fill(
                Fill::NonZero,
                Affine::IDENTITY,
                to_vello_color(colors::ACCENT_EMERALD),
                None,
                &bar,
            );
        }
    }

    scene
}

/// Deterministic CPU offscreen PNG renderer via `vello_cpu` for CI `--render-preview`.
pub fn render_offscreen_png(
    snapshot: &RenderSnapshot,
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

    if snapshot.shell_mode != ShellMode::Hidden {
        let pill_w = f64::from(snapshot.width_dp).max(1.0);
        let pill_h = f64::from(snapshot.height_dp).max(1.0);
        let x = (f64::from(canvas_w) - pill_w) * 0.5;
        let y = match snapshot.placement {
            ShellPlacement::NotchAttached | ShellPlacement::NotchSplit => 0.0,
            ShellPlacement::FloatingCapsule => f64::from(geometry::TOP_MARGIN_FLOATING_DP),
        };
        let radius = f64::from(snapshot.corner_radius_dp).min(pill_h * 0.5);
        let rect = vello_cpu::kurbo::Rect::new(x, y, x + pill_w, y + pill_h);
        let rrect = vello_cpu::kurbo::RoundedRect::from_rect(rect, radius);

        ctx.set_paint(to_cpu_color(colors::BG_OBSIDIAN));
        use vello_cpu::kurbo::Shape;
        let path = rrect.to_path(0.1);
        ctx.fill_path(&path);

        ctx.set_paint(to_cpu_color(colors::BORDER_SUBTLE));
        ctx.set_stroke(vello_cpu::kurbo::Stroke::new(1.0));
        ctx.stroke_path(&path);

        let aura_cx = x + 20.0;
        let aura_cy = y + pill_h * 0.5;
        let aura_r = 7.0 * f64::from(snapshot.mascot.scale_pulse);
        let aura = vello_cpu::kurbo::Circle::new((aura_cx, aura_cy), aura_r).to_path(0.1);
        ctx.set_paint(to_cpu_color(colors::MASCOT_AURA));
        ctx.fill_path(&aura);
    }

    let mut pixmap = Pixmap::new(w_u16, h_u16);
    ctx.flush();
    ctx.render(&mut pixmap, &mut resources);
    pixmap
        .into_png()
        .map_err(|err| RenderError::PngEncode(err.to_string()))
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
    use ollo_core::{AppAction, OlloConfig, OlloCore};

    #[test]
    fn builds_gpu_scene_and_offscreen_png() {
        let mut core = OlloCore::new(OlloConfig::default()).expect("core init");
        let snap = core.dispatch(AppAction::ToggleExpanded);

        let scene = build_gpu_scene(&snap, 520.0, 260.0);
        assert!(!scene.encoding().is_empty());

        let png = render_offscreen_png(&snap, 520, 260).expect("offscreen png");
        assert!(png.starts_with(b"\x89PNG\r\n\x1a\n"));
    }
}
