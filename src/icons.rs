//! Small vector icons drawn directly with the egui painter.
//!
//! Using shapes instead of font glyphs means they always render, regardless of
//! which fonts are installed or bundled.

use eframe::egui::{
    self, Color32, Pos2, Rect, Response, Sense, Shape, Stroke, Vec2,
};

#[derive(Clone, Copy)]
pub enum Icon {
    Previous,
    Play,
    Pause,
    Next,
    Search,
    #[allow(dead_code)]
    Note,
}

/// Draw an icon centered in `center`, scaled to `size` (the icon's shorter side).
pub fn paint(painter: &egui::Painter, icon: Icon, center: Pos2, size: f32, color: Color32) {
    match icon {
        Icon::Previous => {
            let w = size * 0.34;
            let h = size * 0.56;
            // left-pointing triangle
            let base_x = center.x + w * 0.5;
            let tri = vec![
                Pos2::new(base_x, center.y - h * 0.5),
                Pos2::new(base_x, center.y + h * 0.5),
                Pos2::new(base_x - w, center.y),
            ];
            painter.add(Shape::convex_polygon(tri, color, Stroke::NONE));
            // vertical bar on the left
            let bar = Rect::from_center_size(
                Pos2::new(base_x - w - w * 0.22, center.y),
                Vec2::new(w * 0.2, h),
            );
            painter.rect_filled(bar, 1.0, color);
        }
        Icon::Next => {
            let w = size * 0.34;
            let h = size * 0.56;
            let base_x = center.x - w * 0.5;
            let tri = vec![
                Pos2::new(base_x, center.y - h * 0.5),
                Pos2::new(base_x, center.y + h * 0.5),
                Pos2::new(base_x + w, center.y),
            ];
            painter.add(Shape::convex_polygon(tri, color, Stroke::NONE));
            let bar = Rect::from_center_size(
                Pos2::new(base_x + w + w * 0.22, center.y),
                Vec2::new(w * 0.2, h),
            );
            painter.rect_filled(bar, 1.0, color);
        }
        Icon::Play => {
            let w = size * 0.42;
            let h = size * 0.52;
            let tri = vec![
                Pos2::new(center.x - w * 0.5, center.y - h * 0.5),
                Pos2::new(center.x - w * 0.5, center.y + h * 0.5),
                Pos2::new(center.x + w * 0.5, center.y),
            ];
            painter.add(Shape::convex_polygon(tri, color, Stroke::NONE));
        }
        Icon::Pause => {
            let w = size * 0.13;
            let h = size * 0.52;
            let gap = size * 0.14;
            let left = Rect::from_center_size(
                Pos2::new(center.x - gap * 0.5 - w * 0.5, center.y),
                Vec2::new(w, h),
            );
            let right = Rect::from_center_size(
                Pos2::new(center.x + gap * 0.5 + w * 0.5, center.y),
                Vec2::new(w, h),
            );
            painter.rect_filled(left, 2.0, color);
            painter.rect_filled(right, 2.0, color);
        }
        Icon::Search => {
            let r = size * 0.30;
            let c = Pos2::new(center.x - size * 0.08, center.y - size * 0.08);
            painter.circle_stroke(c, r, Stroke::new(size * 0.10, color));
            let a = Pos2::new(c.x + r * 0.70, c.y + r * 0.70);
            let b = Pos2::new(center.x + size * 0.36, center.y + size * 0.36);
            painter.line_segment([a, b], Stroke::new(size * 0.11, color));
        }
        Icon::Note => {
            // two vertical bars of different heights, like a music note
            let h1 = size * 0.60;
            let h2 = size * 0.42;
            painter.line_segment(
                [
                    Pos2::new(center.x - size * 0.12, center.y - h1 * 0.5),
                    Pos2::new(center.x - size * 0.12, center.y + h1 * 0.5),
                ],
                Stroke::new(size * 0.12, color),
            );
            painter.line_segment(
                [
                    Pos2::new(center.x + size * 0.12, center.y - h2 * 0.5),
                    Pos2::new(center.x + size * 0.12, center.y + h2 * 0.5),
                ],
                Stroke::new(size * 0.12, color),
            );
            // top beam
            painter.line_segment(
                [
                    Pos2::new(center.x - size * 0.12, center.y - h1 * 0.5),
                    Pos2::new(center.x + size * 0.12, center.y - h2 * 0.5),
                ],
                Stroke::new(size * 0.10, color),
            );
        }
    }
}

/// A pill/circle button that draws `icon` centered instead of text.
/// Uses the same glass styling as the rest of the UI, with smooth hover and
/// press transitions (scale + brightness).
pub fn button(
    ui: &mut egui::Ui,
    icon: Icon,
    size: Vec2,
    fill: Color32,
    stroke: Stroke,
    icon_color: Color32,
    corner_radius: f32,
) -> Response {
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let ctx = ui.ctx().clone();
    let id = response.id.with("hover_anim");
    let target = if response.is_pointer_button_down_on() {
        2.0
    } else if response.hovered() {
        1.0
    } else {
        0.0
    };
    let hover = crate::motion::anim(&ctx, id, target, 1.0 / 60.0, 14.0);

    // subtle scale-up while hovered/pressed
    let scale = 1.0 + hover * 0.05;
    let draw_rect = Rect::from_center_size(rect.center(), rect.size() * scale);
    let painter = ui.painter();
    let draw_fill = fill.gamma_multiply(1.0 + hover * 0.14);
    let draw_stroke = if stroke == Stroke::NONE {
        Stroke::NONE
    } else {
        Stroke::new(
            stroke.width,
            stroke.color.gamma_multiply(1.0 + hover * 0.35),
        )
    };
    painter.rect(
        draw_rect,
        corner_radius * scale,
        draw_fill,
        draw_stroke,
        egui::StrokeKind::Inside,
    );
    paint(
        painter,
        icon,
        draw_rect.center(),
        size.y * 0.52 * (1.0 + hover * 0.06),
        icon_color,
    );
    response
}
