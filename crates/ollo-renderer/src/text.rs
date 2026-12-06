use std::path::Path;
use std::sync::{Arc, OnceLock};

use skrifa::instance::{LocationRef, Size};
use skrifa::{FontRef, MetadataProvider};
use vello::peniko::{Blob, FontData};

/// Typographic weight selector mapped onto cached system UI fonts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FontWeight {
    Regular,
    Semibold,
}

/// Single positioned glyph relative to a text run's origin `(0, 0)` on the baseline.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PositionedGlyph {
    pub id: u32,
    pub x: f32,
    pub y: f32,
}

/// Shaped single-line text run ready for both `vello` GPU and `vello_cpu` backends.
#[derive(Debug, Clone)]
pub struct ShapedText {
    pub font: FontData,
    pub size: f32,
    pub glyphs: Vec<PositionedGlyph>,
    pub width: f32,
    pub ascent: f32,
    pub descent: f32,
}

impl ShapedText {
    /// Returns a baseline Y offset that visually centers the text vertically around `center_y`.
    #[must_use]
    pub fn centered_baseline_y(&self, center_y: f64) -> f64 {
        center_y + f64::from(self.ascent + self.descent) * 0.5
    }
}

struct FontCache {
    regular: Option<FontData>,
    semibold: Option<FontData>,
}

static FONT_CACHE: OnceLock<FontCache> = OnceLock::new();

fn load_valid_font(candidates: &[&str]) -> Option<FontData> {
    for path in candidates {
        let Ok(bytes) = std::fs::read(Path::new(path)) else {
            continue;
        };
        // Validate header before caching so downstream `vello::Scene::draw_glyphs` never panics.
        if FontRef::from_index(&bytes, 0).is_ok() {
            let blob = Blob::new(Arc::new(bytes));
            return Some(FontData::new(blob, 0));
        }
    }
    None
}

fn system_font(weight: FontWeight) -> Option<FontData> {
    let cache = FONT_CACHE.get_or_init(|| {
        #[cfg(target_os = "windows")]
        let (regular_paths, semibold_paths): (&[&str], &[&str]) = (
            &[
                r"C:\Windows\Fonts\segoeui.ttf",
                r"C:\Windows\Fonts\arial.ttf",
            ],
            &[
                r"C:\Windows\Fonts\seguisb.ttf",
                r"C:\Windows\Fonts\segoeuib.ttf",
                r"C:\Windows\Fonts\arialbd.ttf",
            ],
        );

        #[cfg(target_os = "macos")]
        let (regular_paths, semibold_paths): (&[&str], &[&str]) = (
            &[
                "/System/Library/Fonts/SFNS.ttf",
                "/System/Library/Fonts/Supplemental/Arial.ttf",
                "/System/Library/Fonts/Helvetica.ttc",
            ],
            &[
                "/System/Library/Fonts/SFNS.ttf",
                "/System/Library/Fonts/Supplemental/Arial Bold.ttf",
                "/System/Library/Fonts/Helvetica.ttc",
            ],
        );

        #[cfg(not(any(target_os = "windows", target_os = "macos")))]
        let (regular_paths, semibold_paths): (&[&str], &[&str]) = (
            &[
                "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
                "/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf",
                "/usr/share/fonts/noto/NotoSans-Regular.ttf",
                "/usr/share/fonts/TTF/DejaVuSans.ttf",
            ],
            &[
                "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
                "/usr/share/fonts/truetype/liberation/LiberationSans-Bold.ttf",
                "/usr/share/fonts/noto/NotoSans-Bold.ttf",
                "/usr/share/fonts/TTF/DejaVuSans-Bold.ttf",
            ],
        );

        let regular = load_valid_font(regular_paths);
        let semibold = load_valid_font(semibold_paths).or_else(|| regular.clone());
        FontCache { regular, semibold }
    });

    match weight {
        FontWeight::Regular => cache.regular.clone(),
        FontWeight::Semibold => cache.semibold.clone().or_else(|| cache.regular.clone()),
    }
}

/// Shapes a single line of text using the cached system UI font, ellipsizing if wider than `max_width_dp`.
#[must_use]
pub fn shape_line(
    text: &str,
    size_sp: f32,
    weight: FontWeight,
    max_width_dp: f64,
) -> Option<ShapedText> {
    if text.is_empty() || size_sp <= 0.0 || max_width_dp <= 2.0 {
        return None;
    }

    let font = system_font(weight)?;
    let font_ref = FontRef::from_index(font.data.as_ref(), font.index).ok()?;
    let size = Size::new(size_sp);
    let location = LocationRef::default();
    let charmap = font_ref.charmap();
    let glyph_metrics = font_ref.glyph_metrics(size, location);
    let line_metrics = font_ref.metrics(size, location);
    let cap_height = line_metrics
        .cap_height
        .filter(|h| *h > 0.0)
        .unwrap_or(line_metrics.ascent * 0.72);

    let max_w = max_width_dp as f32;
    let mut entries: Vec<(u32, f32)> = Vec::with_capacity(text.len());
    let mut total_w = 0.0_f32;
    for ch in text.chars() {
        let gid = charmap.map(ch).unwrap_or_default();
        let adv = glyph_metrics.advance_width(gid).unwrap_or(size_sp * 0.5);
        entries.push((gid.to_u32(), adv));
        total_w += adv;
    }

    if total_w > max_w {
        let ellipsis_glyph = charmap.map('…');
        let (ellipsis_id, ellipsis_adv) = match ellipsis_glyph {
            Some(gid) => (
                gid.to_u32(),
                glyph_metrics.advance_width(gid).unwrap_or(size_sp * 0.6),
            ),
            None => {
                let dot = charmap.map('.').unwrap_or_default();
                (
                    dot.to_u32(),
                    glyph_metrics.advance_width(dot).unwrap_or(size_sp * 0.3),
                )
            }
        };
        let budget = (max_w - ellipsis_adv).max(0.0);
        let mut trimmed_w = 0.0_f32;
        let mut keep = 0usize;
        for &(_, adv) in &entries {
            if trimmed_w + adv > budget {
                break;
            }
            trimmed_w += adv;
            keep += 1;
        }
        entries.truncate(keep);
        if max_w >= ellipsis_adv {
            entries.push((ellipsis_id, ellipsis_adv));
            total_w = trimmed_w + ellipsis_adv;
        } else {
            total_w = trimmed_w;
        }
    }

    let mut glyphs = Vec::with_capacity(entries.len());
    let mut pen_x = 0.0_f32;
    for (id, adv) in entries {
        glyphs.push(PositionedGlyph {
            id,
            x: pen_x,
            y: 0.0,
        });
        pen_x += adv;
    }

    Some(ShapedText {
        font,
        size: size_sp,
        glyphs,
        width: total_w,
        ascent: cap_height,
        descent: 0.0,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shapes_and_truncates_long_labels_within_max_width() {
        let Some(short) = shape_line("Volume 72%", 13.0, FontWeight::Semibold, 200.0) else {
            // Minimal headless containers without system fonts degrade gracefully.
            return;
        };
        assert!(!short.glyphs.is_empty());
        assert!(short.width <= 200.0);

        let long = shape_line(
            "An extraordinarily long song title that must ellipsize cleanly",
            13.0,
            FontWeight::Regular,
            80.0,
        )
        .expect("shaped long label");
        assert!(long.width <= 80.5);
        assert!(long.glyphs.len() < 40);
    }
}
