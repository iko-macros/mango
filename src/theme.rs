use crate::settings::Theme;
use eframe::egui::{self, Color32};

/// Muted matte accent used throughout the UI.
pub const ACCENT: Color32 = Color32::from_rgb(0x66, 0xc8, 0xae);

pub fn apply(ctx: &egui::Context, theme: Theme) {
    let mut visuals = match theme {
        Theme::Dark => egui::Visuals::dark(),
        Theme::Light => egui::Visuals::light(),
    };

    match theme {
        Theme::Dark => {
            visuals.panel_fill = Color32::from_rgb(0x14, 0x17, 0x1b);
            visuals.window_fill = Color32::from_rgb(0x14, 0x17, 0x1b);
            visuals.extreme_bg_color = Color32::from_rgb(0x0e, 0x10, 0x13);
            visuals.faint_bg_color = Color32::from_rgb(0x1a, 0x1e, 0x23);
            visuals.widgets.inactive.bg_fill = Color32::from_rgb(0x21, 0x26, 0x2c);
            visuals.widgets.hovered.bg_fill = Color32::from_rgb(0x2a, 0x30, 0x38);
            visuals.widgets.active.bg_fill = Color32::from_rgb(0x33, 0x3a, 0x43);
        }
        Theme::Light => {
            visuals.panel_fill = Color32::from_rgb(0xee, 0xf0, 0xf3);
            visuals.window_fill = Color32::from_rgb(0xee, 0xf0, 0xf3);
            visuals.extreme_bg_color = Color32::from_rgb(0xe3, 0xe6, 0xea);
            visuals.faint_bg_color = Color32::from_rgb(0xf7, 0xf8, 0xfa);
            visuals.widgets.inactive.bg_fill = Color32::from_rgb(0xe4, 0xe7, 0xec);
            visuals.widgets.hovered.bg_fill = Color32::from_rgb(0xd9, 0xdd, 0xe3);
            visuals.widgets.active.bg_fill = Color32::from_rgb(0xcd, 0xd2, 0xda);
        }
    }

    visuals.selection.bg_fill = ACCENT;
    visuals.selection.stroke = egui::Stroke::new(1.0, ACCENT);

    let radius = egui::CornerRadius::same(8);
    visuals.widgets.inactive.corner_radius = radius;
    visuals.widgets.hovered.corner_radius = radius;
    visuals.widgets.active.corner_radius = radius;

    ctx.set_visuals(visuals);
}
