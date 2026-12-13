use ollo_core::generated_tokens::{RgbaToken, colors, typography};
use ollo_core::{MascotMood, RenderSnapshot};
use vello::Scene;
use vello::kurbo::{Affine, BezPath, Circle, Rect, RoundedRect, Shape, Stroke};
use vello::peniko::{Color, Fill};
use vello_cpu::{RenderContext, Resources};

use crate::layout::LogicalRect;
use crate::text::{FontWeight, ShapedText, shape_line};

pub(crate) fn to_vello_color(tok: RgbaToken) -> Color {
    Color::from_rgba8(tok.r, tok.g, tok.b, tok.a)
}

pub(crate) fn to_cpu_color(tok: RgbaToken) -> vello_cpu::color::AlphaColor<vello_cpu::color::Srgb> {
    vello_cpu::color::AlphaColor::from_rgba8(tok.r, tok.g, tok.b, tok.a)
}

pub(crate) const fn with_alpha(tok: RgbaToken, a: u8) -> RgbaToken {
    RgbaToken { a, ..tok }
}

pub(crate) trait DrawCanvas {
    fn set_transform(&mut self, transform: Affine);
    fn draw_shadow(&mut self, rect: Rect, radius: f64);
    fn fill_rrect(&mut self, rrect: RoundedRect, color: RgbaToken);
    fn stroke_rrect(&mut self, rrect: RoundedRect, stroke: &Stroke, color: RgbaToken);
    fn fill_path(&mut self, path: &BezPath, color: RgbaToken);
    fn stroke_path(&mut self, path: &BezPath, stroke: &Stroke, color: RgbaToken);
    fn fill_circle(&mut self, circle: Circle, color: RgbaToken);
    fn stroke_circle(&mut self, circle: Circle, stroke: &Stroke, color: RgbaToken);
    fn draw_text(&mut self, shaped: &ShapedText, x: f64, baseline_y: f64, color: RgbaToken);
}

pub(crate) struct GpuCanvas<'a> {
    pub scene: &'a mut Scene,
    pub transform: Affine,
}

impl<'a> GpuCanvas<'a> {
    pub fn new(scene: &'a mut Scene) -> Self {
        Self {
            scene,
            transform: Affine::IDENTITY,
        }
    }
}

impl DrawCanvas for GpuCanvas<'_> {
    fn set_transform(&mut self, transform: Affine) {
        self.transform = transform;
    }

    fn draw_shadow(&mut self, rect: Rect, radius: f64) {
        self.scene.draw_blurred_rounded_rect(
            self.transform,
            rect.inset((0.0, -2.0)),
            Color::from_rgba8(0, 0, 0, 110),
            radius,
            6.0,
        );
    }

    fn fill_rrect(&mut self, rrect: RoundedRect, color: RgbaToken) {
        self.scene.fill(
            Fill::NonZero,
            self.transform,
            to_vello_color(color),
            None,
            &rrect,
        );
    }

    fn stroke_rrect(&mut self, rrect: RoundedRect, stroke: &Stroke, color: RgbaToken) {
        self.scene
            .stroke(stroke, self.transform, to_vello_color(color), None, &rrect);
    }

    fn fill_path(&mut self, path: &BezPath, color: RgbaToken) {
        self.scene.fill(
            Fill::NonZero,
            self.transform,
            to_vello_color(color),
            None,
            path,
        );
    }

    fn stroke_path(&mut self, path: &BezPath, stroke: &Stroke, color: RgbaToken) {
        self.scene
            .stroke(stroke, self.transform, to_vello_color(color), None, path);
    }

    fn fill_circle(&mut self, circle: Circle, color: RgbaToken) {
        self.scene.fill(
            Fill::NonZero,
            self.transform,
            to_vello_color(color),
            None,
            &circle,
        );
    }

    fn stroke_circle(&mut self, circle: Circle, stroke: &Stroke, color: RgbaToken) {
        self.scene
            .stroke(stroke, self.transform, to_vello_color(color), None, &circle);
    }

    fn draw_text(&mut self, shaped: &ShapedText, x: f64, baseline_y: f64, color: RgbaToken) {
        if shaped.glyphs.is_empty() {
            return;
        }
        let ox = x as f32;
        let oy = baseline_y as f32;
        self.scene
            .draw_glyphs(&shaped.font)
            .font_size(shaped.size)
            .transform(self.transform)
            .brush(to_vello_color(color))
            .hint(true)
            .draw(
                Fill::NonZero,
                shaped.glyphs.iter().map(|g| vello::Glyph {
                    id: g.id,
                    x: g.x + ox,
                    y: g.y + oy,
                }),
            );
    }
}

pub(crate) struct CpuCanvas<'a> {
    pub ctx: &'a mut RenderContext,
    pub resources: &'a mut Resources,
}

impl DrawCanvas for CpuCanvas<'_> {
    fn set_transform(&mut self, transform: Affine) {
        self.ctx.set_transform(transform);
    }
    fn draw_shadow(&mut self, rect: Rect, radius: f64) {
        let shadow_rect = RoundedRect::from_rect(rect.inset((1.0, 2.0)), radius + 1.0);
        self.fill_rrect(
            shadow_rect,
            RgbaToken {
                r: 0,
                g: 0,
                b: 0,
                a: 48,
            },
        );
    }

    fn fill_rrect(&mut self, rrect: RoundedRect, color: RgbaToken) {
        let path = rrect.to_path(0.1);
        self.ctx.set_paint(to_cpu_color(color));
        self.ctx.fill_path(&path);
    }

    fn stroke_rrect(&mut self, rrect: RoundedRect, stroke: &Stroke, color: RgbaToken) {
        let path = rrect.to_path(0.1);
        self.ctx.set_paint(to_cpu_color(color));
        self.ctx.set_stroke(stroke.clone());
        self.ctx.stroke_path(&path);
    }

    fn fill_path(&mut self, path: &BezPath, color: RgbaToken) {
        self.ctx.set_paint(to_cpu_color(color));
        self.ctx.fill_path(path);
    }

    fn stroke_path(&mut self, path: &BezPath, stroke: &Stroke, color: RgbaToken) {
        self.ctx.set_paint(to_cpu_color(color));
        self.ctx.set_stroke(stroke.clone());
        self.ctx.stroke_path(path);
    }

    fn fill_circle(&mut self, circle: Circle, color: RgbaToken) {
        let path = circle.to_path(0.1);
        self.ctx.set_paint(to_cpu_color(color));
        self.ctx.fill_path(&path);
    }

    fn stroke_circle(&mut self, circle: Circle, stroke: &Stroke, color: RgbaToken) {
        let path = circle.to_path(0.1);
        self.ctx.set_paint(to_cpu_color(color));
        self.ctx.set_stroke(stroke.clone());
        self.ctx.stroke_path(&path);
    }

    fn draw_text(&mut self, shaped: &ShapedText, x: f64, baseline_y: f64, color: RgbaToken) {
        if shaped.glyphs.is_empty() {
            return;
        }
        let ox = x as f32;
        let oy = baseline_y as f32;
        self.ctx.set_paint(to_cpu_color(color));
        let _ = self
            .ctx
            .glyph_run(self.resources, &shaped.font)
            .font_size(shaped.size)
            .hint(true)
            .fill_glyphs(shaped.glyphs.iter().map(|g| vello_cpu::Glyph {
                id: g.id,
                x: g.x + ox,
                y: g.y + oy,
            }));
    }
}

pub(crate) fn aura_color(mood: MascotMood) -> RgbaToken {
    match mood {
        MascotMood::Alert => colors::ACCENT_CRIMSON,
        MascotMood::Playful | MascotMood::Proud => colors::ACCENT_AMBER,
        MascotMood::Focused => colors::ACCENT_SKY,
        _ => colors::MASCOT_AURA,
    }
}

pub(crate) fn draw_mascot_orb(
    canvas: &mut impl DrawCanvas,
    cx: f64,
    cy: f64,
    base_r: f64,
    snapshot: &RenderSnapshot,
) {
    let color = aura_color(snapshot.mascot.mood);
    let r = base_r * f64::from(snapshot.mascot.scale_pulse);
    canvas.fill_circle(Circle::new((cx, cy), r + 3.0), with_alpha(color, 44));
    canvas.fill_circle(Circle::new((cx, cy), r), color);
}

pub(crate) fn draw_text_left(
    canvas: &mut impl DrawCanvas,
    text: &str,
    size_sp: f32,
    weight: FontWeight,
    pos: (f64, f64),
    max_w: f64,
    color: RgbaToken,
) {
    if let Some(shaped) = shape_line(text, size_sp, weight, max_w) {
        let baseline = shaped.centered_baseline_y(pos.1);
        canvas.draw_text(&shaped, pos.0, baseline, color);
    }
}

pub(crate) fn draw_text_centered(
    canvas: &mut impl DrawCanvas,
    text: &str,
    size_sp: f32,
    weight: FontWeight,
    rect: LogicalRect,
    color: RgbaToken,
) {
    let max_w = (rect.width - 8.0).max(0.0);
    if let Some(shaped) = shape_line(text, size_sp, weight, max_w) {
        let tx = rect.center_x() - f64::from(shaped.width) * 0.5;
        let baseline = shaped.centered_baseline_y(rect.center_y());
        canvas.draw_text(&shaped, tx, baseline, color);
    }
}

pub(crate) fn draw_action_button(
    canvas: &mut impl DrawCanvas,
    rect: LogicalRect,
    label: &str,
    accent: RgbaToken,
) {
    let rrect = RoundedRect::from_rect(rect.to_kurbo(), 12.0);
    canvas.fill_rrect(rrect, with_alpha(accent, 34));
    canvas.stroke_rrect(rrect, &Stroke::new(1.0), with_alpha(accent, 180));
    draw_text_centered(
        canvas,
        label,
        typography::CAPTION_SP,
        FontWeight::Semibold,
        rect,
        colors::TEXT_PRIMARY,
    );
}

pub(crate) fn draw_equalizer(
    canvas: &mut impl DrawCanvas,
    start_x: f64,
    mid_y: f64,
    max_h: f64,
    bands: &[f32; 6],
) {
    for (idx, band) in bands.iter().enumerate() {
        let h = (4.0 + f64::from(band.clamp(0.0, 1.0)) * 16.0).min(max_h.max(4.0));
        let bx = start_x + (idx as f64) * 5.0;
        let bar = RoundedRect::new(bx, mid_y - h * 0.5, bx + 3.0, mid_y + h * 0.5, 1.5);
        canvas.fill_rrect(bar, colors::ACCENT_EMERALD);
    }
}
