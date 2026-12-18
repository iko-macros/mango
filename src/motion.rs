//! Tiny animation helpers: eased scalar transitions stored in egui's temp
//! memory so they persist between frames without any extra state on the app.

use eframe::egui::{self, Id};

/// Smoothly move `current` toward `target` with an exponential approach.
/// Used for hover/selection transitions so they feel springy but never bounce.
pub fn lerp_exp(current: f32, target: f32, dt: f32, speed: f32) -> f32 {
    let k = 1.0 - (-speed * dt).exp();
    current + (target - current) * k
}

/// Animated value persisted in egui memory under `id`.
/// Returns the value *after* advancing it toward `target` by `dt` seconds.
pub fn anim(ctx: &egui::Context, id: Id, target: f32, dt: f32, speed: f32) -> f32 {
    let current = ctx
        .data(|d| d.get_temp::<f32>(id))
        .unwrap_or(0.0);
    let next = lerp_exp(current, target, dt, speed);
    // Snap to the target once we're close enough to avoid endless repaint requests.
    let next = if (next - target).abs() < 0.001 { target } else { next };
    ctx.data_mut(|d| d.insert_temp(id, next));
    if next != target {
        ctx.request_repaint();
    }
    next
}

/// Ease-out cubic for opacity/page transitions (t in 0..=1).
pub fn ease_out(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}

/// Animated 0..1 value for a page fade: goes to 0 when `key` changes, then
/// eases back up to 1. Store the last key + start time in egui memory.
pub fn page_fade(ctx: &egui::Context, key: u64, now: f64, duration: f32) -> f32 {
    #[derive(Clone, Copy)]
    struct Fade {
        key: u64,
        start: f64,
    }
    let id = Id::unique("mango_page_fade");
    let existing = ctx.data(|d| d.get_temp::<Fade>(id));
    let fade = match existing {
        Some(f) if f.key == key => f,
        // First ever call: start fully visible (no fade-in on launch).
        None => {
            let f = Fade {
                key,
                start: now - duration as f64,
            };
            ctx.data_mut(|d| d.insert_temp(id, f));
            f
        }
        Some(_) => {
            let f = Fade { key, start: now };
            ctx.data_mut(|d| d.insert_temp(id, f));
            f
        }
    };
    let t = ((now - fade.start) as f32 / duration).clamp(0.0, 1.0);
    let v = ease_out(t);
    if t < 1.0 {
        ctx.request_repaint();
    }
    v
}
