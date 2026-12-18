//! Album-art textures: lazily decode embedded cover bytes into egui textures and
//! cache them by track path so each cover is decoded only once.

use std::collections::HashMap;
use std::path::PathBuf;

use eframe::egui::{self, ColorImage, Color32, CornerRadius, Pos2, Rect, Stroke, TextureHandle, TextureOptions};

/// Cache of decoded cover textures. Keyed by track path.
#[derive(Default)]
pub struct CoverCache {
    textures: HashMap<PathBuf, Option<TextureHandle>>,
}

impl CoverCache {
    pub fn new() -> Self {
        Self::default()
    }

    /// Get (and lazily decode) the cover texture for a track.
    /// Returns `None` if the track has no embedded art or decoding fails.
    pub fn get(&mut self, ctx: &egui::Context, path: &PathBuf, bytes: Option<&[u8]>) -> Option<TextureHandle> {
        if let Some(existing) = self.textures.get(path) {
            return existing.clone();
        }
        let tex = bytes
            .and_then(|b| decode_cover(b))
            .map(|img| {
                ctx.load_texture(
                    format!("cover:{}", path.display()),
                    img,
                    TextureOptions::LINEAR,
                )
            });
        self.textures.insert(path.clone(), tex.clone());
        tex
    }
}

/// Decode compressed image bytes into a `ColorImage`, downscaled for display.
fn decode_cover(bytes: &[u8]) -> Option<ColorImage> {
    let img = image::load_from_memory(bytes).ok()?;
    let img = img.resize_to_fill(256, 256, image::imageops::FilterType::Triangle);
    let mut rgba = img.to_rgba8();
    // Round the corners by clearing alpha outside a rounded rectangle.
    let (w, h) = rgba.dimensions();
    let rad = (w.min(h) as f32 * 0.10).max(6.0);
    let rw = w as f32;
    let rh = h as f32;
    for y in 0..h {
        for x in 0..w {
            let fx = x as f32 + 0.5;
            let fy = y as f32 + 0.5;
            // distance to nearest corner-center
            let dx = if fx < rad { rad - fx } else if fx > rw - rad { fx - (rw - rad) } else { 0.0 };
            let dy = if fy < rad { rad - fy } else if fy > rh - rad { fy - (rh - rad) } else { 0.0 };
            if dx > 0.0 && dy > 0.0 {
                if dx * dx + dy * dy > rad * rad {
                    let p = rgba.get_pixel_mut(x, y);
                    p[3] = 0;
                }
            }
        }
    }
    Some(ColorImage::from_rgba_unmultiplied(
        [w as usize, h as usize],
        rgba.as_raw(),
    ))
}

/// Paint a square cover image (or placeholder) filled into `rect` with rounded corners.
/// `tex` is the texture to draw; when `None`, draws the accent-tinted gradient placeholder.
pub fn paint_square(
    painter: &egui::Painter,
    rect: Rect,
    tex: Option<&TextureHandle>,
    p: &crate::theme::Palette,
    radius: u8,
) {
    let r = CornerRadius::same(radius);
    if let Some(t) = tex {
        // The cover image is pre-masked with rounded transparent corners at
        // decode time, so we just draw it.
        let uv = Rect::from_min_max(Pos2::new(0.0, 0.0), Pos2::new(1.0, 1.0));
        painter.add(egui::Shape::image(t.id(), rect, uv, Color32::WHITE));
        painter.rect_stroke(
            rect,
            r,
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 34)),
            egui::StrokeKind::Inside,
        );
    } else {
        // Placeholder: accent-tinted disc-gradient square.
        let a = p.accent;
        let base = Color32::from_rgba_unmultiplied(a.r(), a.g(), a.b(), 36);
        painter.rect_filled(rect, r, base);
        let center = rect.center();
        let radius = rect.width() * 0.30;
        let disc = Color32::from_rgba_unmultiplied(a.r(), a.g(), a.b(), 90);
        painter.circle_filled(center, radius, disc);
        painter.circle_filled(center, radius * 0.32, p.bg);
        painter.rect_stroke(
            rect,
            r,
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 22)),
            egui::StrokeKind::Inside,
        );
    }
}

/// An animated, accent-tinted empty-state illustration: concentric translucent
/// discs (vinyl-like) with a soft glow. `t` is seconds for slow rotation.
pub fn paint_empty_state(painter: &egui::Painter, center: Pos2, radius: f32, p: &crate::theme::Palette, t: f32) {
    let a = p.accent;
    // outer glow rings
    for (i, alpha) in [(1.0, 14u8), (0.86, 22), (0.72, 32), (0.58, 46)] {
        let col = Color32::from_rgba_unmultiplied(a.r(), a.g(), a.b(), alpha);
        painter.circle_filled(center, radius * i, col);
    }
    // vinyl disc
    let disc_r = radius * 0.52;
    painter.circle_filled(center, disc_r, Color32::from_rgba_unmultiplied(18, 19, 24, 230));
    for i in 0..5 {
        let r = disc_r * (0.35 + i as f32 * 0.11);
        painter.circle_stroke(
            center,
            r,
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 18)),
        );
    }
    // label with accent
    let label_r = disc_r * 0.30;
    painter.circle_filled(center, label_r, a);
    // rotating highlight arc on the disc
    let ang = t * 0.6;
    let hx = center.x + ang.cos() * disc_r * 0.80;
    let hy = center.y + ang.sin() * disc_r * 0.80;
    painter.circle_filled(
        Pos2::new(hx, hy),
        disc_r * 0.16,
        Color32::from_rgba_unmultiplied(255, 255, 255, 26),
    );
    // center hole
    painter.circle_filled(center, label_r * 0.22, p.bg);
}
