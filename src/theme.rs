use eframe::egui::{
    self, Color32, CornerRadius, Stroke, Vec2, epaint::{RectShape, Shadow},
};
use crate::settings::Theme;

/// Parse `#rrggbb` (or `#rgb`) into a Color32, falling back to the default lime.
pub fn parse_hex(hex: &str) -> Color32 {
    let h = hex.trim().trim_start_matches('#');
    let digits = match h.len() {
        3 => format!(
            "{}{}{}{}{}{}",
            &h[0..1],
            &h[0..1],
            &h[1..2],
            &h[1..2],
            &h[2..3],
            &h[2..3]
        ),
        6 => h.to_string(),
        _ => return Color32::from_rgb(0xc6, 0xf2, 0x4a),
    };
    let r = u8::from_str_radix(&digits[0..2], 16).unwrap_or(0xc6);
    let g = u8::from_str_radix(&digits[2..4], 16).unwrap_or(0xf2);
    let b = u8::from_str_radix(&digits[4..6], 16).unwrap_or(0x4a);
    Color32::from_rgb(r, g, b)
}

/// Pick black or white text for good contrast on top of the given accent.
pub fn accent_text(accent: Color32) -> Color32 {
    // Relative luminance (sRGB, perceptual approximation).
    let lum = 0.2126 * (accent.r() as f32 / 255.0).powf(2.2)
        + 0.7152 * (accent.g() as f32 / 255.0).powf(2.2)
        + 0.0722 * (accent.b() as f32 / 255.0).powf(2.2);
    if lum > 0.55 {
        Color32::from_rgb(0x16, 0x1d, 0x08)
    } else {
        Color32::from_rgb(0xff, 0xff, 0xff)
    }
}

/// Palette for the two themes plus the chosen accent.
pub struct Palette {
    pub bg: Color32,
    pub panel: Color32,
    pub panel_stroke: Color32,
    pub badge: Color32,
    pub text: Color32,
    pub text_dim: Color32,
    pub input: Color32,
    pub button: Color32,
    pub slider_track: Color32,
    pub slider_thumb: Color32,
    pub is_dark: bool,
    pub accent: Color32,
    pub accent_text: Color32,
}

impl Palette {
    pub fn dark(accent: Color32) -> Self {
        Self {
            bg: Color32::from_rgb(0x0a, 0x0b, 0x0e),
            // Frosted glass: translucent so the blurred backdrop tints the panels.
            panel: Color32::from_rgba_unmultiplied(28, 30, 36, 132),
            panel_stroke: Color32::from_rgb(0x36, 0x38, 0x40),
            badge: Color32::from_rgba_unmultiplied(255, 255, 255, 14),
            text: Color32::from_rgb(0xf4, 0xf5, 0xf6),
            text_dim: Color32::from_rgb(0x9a, 0x9d, 0xa5),
            input: Color32::from_rgba_unmultiplied(20, 21, 25, 140),
            button: Color32::from_rgba_unmultiplied(40, 42, 48, 170),
            slider_track: Color32::from_rgba_unmultiplied(255, 255, 255, 26),
            slider_thumb: Color32::from_rgb(0xf4, 0xf5, 0xf6),
            is_dark: true,
            accent,
            accent_text: accent_text(accent),
        }
    }

    pub fn light(accent: Color32) -> Self {
        Self {
            bg: Color32::from_rgb(0xdf, 0xe3, 0xe8),
            panel: Color32::from_rgba_unmultiplied(255, 255, 255, 150),
            panel_stroke: Color32::from_rgb(0xd2, 0xd6, 0xdd),
            badge: Color32::from_rgba_unmultiplied(255, 255, 255, 150),
            text: Color32::from_rgb(0x1a, 0x1c, 0x20),
            text_dim: Color32::from_rgb(0x62, 0x68, 0x73),
            input: Color32::from_rgba_unmultiplied(255, 255, 255, 170),
            button: Color32::from_rgba_unmultiplied(255, 255, 255, 200),
            slider_track: Color32::from_rgba_unmultiplied(0, 0, 0, 22),
            slider_thumb: Color32::from_rgb(0x1a, 0x1c, 0x20),
            is_dark: false,
            accent,
            accent_text: accent_text(accent),
        }
    }

    pub fn for_theme(theme: Theme, accent_hex: &str) -> Self {
        let accent = parse_hex(accent_hex);
        match theme {
            Theme::Dark => Self::dark(accent),
            Theme::Light => Self::light(accent),
        }
    }
}

/// Apply the palette + derived egui visuals for the active theme and accent.
pub fn apply(ctx: &egui::Context, theme: Theme, accent_hex: &str) {
    let p = Palette::for_theme(theme, accent_hex);
    let mut v = if p.is_dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };

    v.panel_fill = Color32::TRANSPARENT;
    v.window_fill = p.panel;
    v.window_stroke = Stroke::new(1.0, p.panel_stroke);
    v.window_corner_radius = CornerRadius::same(20);
    v.extreme_bg_color = p.input;
    v.text_edit_bg_color = Some(p.input);
    v.faint_bg_color = p.badge;
    v.override_text_color = Some(p.text);
    v.weak_text_color = Some(p.text_dim);
    v.hyperlink_color = p.accent;

    v.selection.bg_fill = p.accent;
    v.selection.stroke = Stroke::new(1.0, p.accent_text);

    // Widgets: translucent dark "glass" with thin light borders, pill corners.
    let glass = if p.is_dark {
        Color32::from_rgba_unmultiplied(40, 42, 49, 170)
    } else {
        Color32::from_rgba_unmultiplied(255, 255, 255, 170)
    };
    let glass_hi = if p.is_dark {
        Color32::from_rgba_unmultiplied(58, 61, 70, 190)
    } else {
        Color32::from_rgba_unmultiplied(255, 255, 255, 220)
    };
    let border = p.panel_stroke;

    v.widgets.noninteractive.bg_fill = p.panel;
    v.widgets.noninteractive.weak_bg_fill = p.panel;
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, border);
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, p.text);
    v.widgets.noninteractive.corner_radius = CornerRadius::same(20);

    v.widgets.inactive.bg_fill = glass;
    v.widgets.inactive.weak_bg_fill = glass;
    v.widgets.inactive.bg_stroke = Stroke::new(1.0, border);
    v.widgets.inactive.fg_stroke = Stroke::new(1.0, p.text);
    v.widgets.inactive.corner_radius = CornerRadius::same(20);
    v.widgets.inactive.expansion = 0.0;

    v.widgets.hovered.bg_fill = glass_hi;
    v.widgets.hovered.weak_bg_fill = glass_hi;
    v.widgets.hovered.bg_stroke = Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 90));
    v.widgets.hovered.fg_stroke = Stroke::new(1.5, p.text);
    v.widgets.hovered.corner_radius = CornerRadius::same(20);
    v.widgets.hovered.expansion = 0.0;

    v.widgets.active.bg_fill = if p.is_dark {
        Color32::from_rgba_unmultiplied(72, 76, 86, 215)
    } else {
        Color32::from_rgba_unmultiplied(240, 243, 248, 235)
    };
    v.widgets.active.weak_bg_fill = v.widgets.active.bg_fill;
    v.widgets.active.bg_stroke = Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 130));
    v.widgets.active.fg_stroke = Stroke::new(1.5, p.text);
    v.widgets.active.corner_radius = CornerRadius::same(20);
    v.widgets.active.expansion = 0.0;

    // Slider: lime fill up to the handle.
    v.slider_trailing_fill = true;

    ctx.set_theme(match theme {
        Theme::Dark => egui::ThemePreference::Dark,
        Theme::Light => egui::ThemePreference::Light,
    });
    ctx.set_visuals(v);

    ctx.all_styles_mut(|style| {
        style.spacing.item_spacing = Vec2::new(10.0, 8.0);
        style.spacing.button_padding = Vec2::new(16.0, 8.0);
        style.spacing.slider_width = 220.0;
        style.spacing.interact_size.y = 26.0;
    });
}

/// Translucent rounded glass panel with a thin, soft border.
pub fn glass_frame(p: &Palette, radius: u8, margin: f32) -> egui::Frame {
    let stroke = if p.is_dark {
        Color32::from_rgba_unmultiplied(255, 255, 255, 30)
    } else {
        Color32::from_rgba_unmultiplied(255, 255, 255, 210)
    };
    let shadow = if p.is_dark {
        Shadow {
            offset: [0, 10],
            blur: 28,
            spread: 0,
            color: Color32::from_black_alpha(90),
        }
    } else {
        Shadow {
            offset: [0, 8],
            blur: 24,
            spread: 0,
            color: Color32::from_black_alpha(28),
        }
    };
    egui::Frame::new()
        .fill(p.panel)
        .stroke(Stroke::new(1.0, stroke))
        .corner_radius(CornerRadius::same(radius))
        .inner_margin(margin)
        .shadow(shadow)
}

/// Paint a soft top-edge inner highlight on an already-painted glass panel.
/// `rect` is the panel's painted rect; draw the contents after this call.
pub fn paint_panel_highlight(painter: &egui::Painter, rect: egui::Rect, radius: u8, p: &Palette) {
    let r = radius as f32;
    let top = egui::Rect::from_min_max(
        egui::pos2(rect.left() + r, rect.top() + 1.0),
        egui::pos2(rect.right() - r, rect.top() + 2.0),
    );
    let highlight = if p.is_dark {
        Color32::from_rgba_unmultiplied(255, 255, 255, 40)
    } else {
        Color32::from_rgba_unmultiplied(255, 255, 255, 245)
    };
    painter.line_segment(
        [top.left_center(), top.right_center()],
        Stroke::new(1.0, highlight),
    );
}

/// A smaller glass pill (badge / chip / icon container).
pub fn glass_pill(p: &Palette, radius: u8, margin: f32) -> egui::Frame {
    let stroke = if p.is_dark {
        Color32::from_rgba_unmultiplied(255, 255, 255, 22)
    } else {
        Color32::from_rgba_unmultiplied(255, 255, 255, 190)
    };
    egui::Frame::new()
        .fill(p.badge)
        .stroke(Stroke::new(1.0, stroke))
        .corner_radius(CornerRadius::same(radius))
        .inner_margin(margin)
}

/// Custom slider: pill track, lime filled part, round handle with glow ring and
/// a hover preview bubble. `label` formats the timestamp shown in the bubble.
pub fn glass_slider(
    ui: &mut egui::Ui,
    value: &mut f32,
    range: std::ops::RangeInclusive<f32>,
    width: f32,
    p: &Palette,
) -> egui::Response {
    glass_slider_labeled(ui, value, range, width, p, |v| format!("{:.0}s", v))
}

/// Slider variant with a custom timestamp formatter for the hover bubble.
pub fn glass_slider_labeled(
    ui: &mut egui::Ui,
    value: &mut f32,
    range: std::ops::RangeInclusive<f32>,
    width: f32,
    p: &Palette,
    label: impl Fn(f32) -> String,
) -> egui::Response {
    let (min, max) = (*range.start(), *range.end());
    let (rect, mut response) = ui.allocate_exact_size(Vec2::new(width, 30.0), egui::Sense::click_and_drag());

    let mut v = value.clamp(min, max);
    if response.is_pointer_button_down_on() || response.dragged() {
        if let Some(pos) = response.interact_pointer_pos() {
            let t = ((pos.x - rect.left()) / rect.width()).clamp(0.0, 1.0);
            v = min + t * (max - min);
            *value = v;
            response.mark_changed();
        }
    }

    let hover_t = response.hovered().then(|| {
        response
            .hover_pos()
            .map(|pos| ((pos.x - rect.left()) / rect.width()).clamp(0.0, 1.0))
    }).flatten();

    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        let track_h = 8.0;
        let center_y = rect.center().y;
        let track_rect = egui::Rect::from_min_size(
            egui::pos2(rect.left(), center_y - track_h / 2.0),
            Vec2::new(rect.width(), track_h),
        );
        let track_r = egui::CornerRadius::same(8);
        painter.rect_filled(track_rect, track_r, p.slider_track);

        let t = if max > min { ((v - min) / (max - min)).clamp(0.0, 1.0) } else { 0.0 };
        let fill_w = (rect.width() * t).max(if t > 0.0 { track_h } else { 0.0 });
        if fill_w > 0.0 {
            let fill_rect = egui::Rect::from_min_size(track_rect.min, Vec2::new(fill_w, track_h));
            painter.rect_filled(fill_rect, track_r, p.accent);
        }

        // Hover preview bubble on the seek bar.
        if let Some(ht) = hover_t {
            if response.hovered() || response.dragged() {
                let hv = min + ht * (max - min);
                let label_text = label(hv);
                let bubble_x = (rect.left() + rect.width() * ht).clamp(rect.left() + 22.0, rect.right() - 22.0);
                let bubble_center = egui::pos2(bubble_x, rect.top() - 6.0);
                let galley = painter.layout_no_wrap(
                    label_text,
                    egui::FontId::monospace(11.0),
                    p.text,
                );
                let bsize = galley.size() + Vec2::new(10.0, 4.0);
                let brect = egui::Rect::from_center_size(bubble_center - Vec2::new(0.0, bsize.y / 2.0), bsize);
                painter.rect_filled(brect, egui::CornerRadius::same(6), p.badge);
                painter.rect_stroke(
                    brect,
                    egui::CornerRadius::same(6),
                    Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 40)),
                    egui::StrokeKind::Inside,
                );
                let text_pos = brect.center() - galley.size() / 2.0;
                painter.galley(text_pos, galley, p.text);

                // faint vertical guide line at the preview position
                let gx = rect.left() + rect.width() * ht;
                painter.line_segment(
                    [egui::pos2(gx, rect.top()), egui::pos2(gx, rect.bottom())],
                    Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 46)),
                );
            }
        }

        // Handle with glow ring
        let hx = rect.left() + rect.width() * t;
        let hx = hx.clamp(rect.left() + 12.0, rect.right() - 12.0);
        let handle_radius = 10.0;
        let handle_center = egui::pos2(hx, center_y);
        let glow = if response.hovered() || response.dragged() { 120u8 } else { 70u8 };
        painter.circle_filled(
            handle_center,
            handle_radius + 4.0,
            Color32::from_rgba_unmultiplied(p.accent.r(), p.accent.g(), p.accent.b(), glow),
        );
        painter.circle_filled(handle_center, handle_radius, p.slider_thumb);
        painter.circle_stroke(
            handle_center,
            handle_radius,
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(0, 0, 0, 60)),
        );
    }

    response
}

/// Paint the ambient background: a dark base plus soft, blurred colour blobs and
/// the `"Matte Background"`-style frosted vignette. Drawn into the given (root)
/// Ui before any panel, so it sits at the lowest z-order behind the glass panels.
pub fn paint_backdrop(p: &Palette, rect: egui::Rect, ui: &egui::Ui) {
    let painter = ui.painter().clone();
    painter.rect_filled(rect, 0.0, p.bg);

    // Soft big blobs positioned relative to the window's corners so edges and
    // panels always pick up some frosted colour regardless of window size.
    // Offsets are fractions of the window size for the base blob position.
    let blobs: [(&[u8], f32, [f32; 2], f32); 6] = if p.is_dark {
        [
            (&[0x3d, 0x6e, 0xd8], 0.50, [0.06, 0.22], 0.34), // saturated blue top-left
            (&[0x7a, 0x86, 0x9c], 0.40, [0.10, 0.86], 0.38), // cool grey bottom-left
            (&[0x36, 0x52, 0xa8], 0.52, [0.90, 0.14], 0.40), // blue top-right
            (&[0xb8, 0x8a, 0x40], 0.34, [0.86, 0.92], 0.32), // warm amber bottom-right
            (&[0x68, 0x6e, 0x7c], 0.42, [0.50, 0.50], 0.50), // centre grey
            (&[0x10, 0x12, 0x16], 0.45, [0.50, 0.50], 0.80), // vignette
        ]
    } else {
        [
            (&[0xa7, 0xc4, 0xf0], 0.70, [0.06, 0.22], 0.34),
            (&[0xcf, 0xd4, 0xdd], 0.68, [0.10, 0.86], 0.38),
            (&[0xa8, 0xc2, 0xee], 0.72, [0.90, 0.14], 0.40),
            (&[0xf2, 0xdd, 0xa8], 0.50, [0.86, 0.92], 0.32),
            (&[0xc8, 0xcd, 0xd5], 0.55, [0.50, 0.50], 0.50),
            (&[0xf4, 0xf6, 0xf8], 0.55, [0.50, 0.50], 0.80),
        ]
    };

    let reference = rect.size().max(Vec2::splat(1.0)).min_elem();
    for (rgb, alpha, offset, size_f) in blobs {
        let center = egui::pos2(
            rect.left() + rect.width() * offset[0],
            rect.top() + rect.height() * offset[1],
        );
        let size = (reference * size_f).max(160.0);
        let color = Color32::from_rgba_unmultiplied(rgb[0], rgb[1], rgb[2], (alpha * 255.0) as u8);
        let blob = RectShape::filled(
            egui::Rect::from_center_size(center, Vec2::splat(size)),
            size / 2.0,
            color,
        )
        .with_blur_width((size * 0.35).max(40.0));
        painter.add(egui::epaint::Shape::from(blob));
    }

    // Accent glow: a soft radial tint derived from the current accent color,
    // behind the logo (top-left) and the active control area (bottom-center).
    paint_accent_glow(&painter, rect, p);
}

/// Soft blurred glow using the accent color, so switching accents visibly lights
/// up the whole UI. Placed behind the sidebar logo and around the player bar.
fn paint_accent_glow(painter: &egui::Painter, rect: egui::Rect, p: &Palette) {
    let a = p.accent;
    let strength = if p.is_dark { 0.16 } else { 0.22 };
    // Top-left glow behind logo
    let logo_center = egui::pos2(rect.left() + rect.width() * 0.08, rect.top() + rect.height() * 0.10);
    let logo_size = rect.width() * 0.42;
    let logo = RectShape::filled(
        egui::Rect::from_center_size(logo_center, Vec2::splat(logo_size)),
        logo_size / 2.0,
        Color32::from_rgba_unmultiplied(a.r(), a.g(), a.b(), (strength * 255.0) as u8),
    )
    .with_blur_width(logo_size * 0.55);
    painter.add(egui::epaint::Shape::from(logo));

    // Bottom-center glow around the transport controls
    let ctl_center = egui::pos2(rect.center().x, rect.bottom() - rect.height() * 0.12);
    let ctl_size = rect.width() * 0.30;
    let ctl = RectShape::filled(
        egui::Rect::from_center_size(ctl_center, Vec2::splat(ctl_size)),
        ctl_size / 2.0,
        Color32::from_rgba_unmultiplied(a.r(), a.g(), a.b(), (strength * 0.8 * 255.0) as u8),
    )
    .with_blur_width(ctl_size * 0.6);
    painter.add(egui::epaint::Shape::from(ctl));
}
