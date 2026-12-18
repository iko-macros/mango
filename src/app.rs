use std::path::PathBuf;
use std::sync::mpsc;
use std::time::Duration;

use eframe::egui::{
    self, Align, Color32, CornerRadius, Layout, RichText, Stroke, Vec2,
};

use crate::cover::CoverCache;
use crate::library::{self, Track};
use crate::motion;
use crate::player::Audio;
use crate::settings::{Settings, Theme};
use crate::theme::{self, Palette};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Library,
    Settings,
}

pub struct MangoApp {
    settings: Settings,
    folder_input: String,
    page: Page,
    search: String,
    library: Vec<Track>,
    queue: Vec<usize>,
    queue_pos: usize,
    selected: Option<usize>,
    audio: Audio,
    scanning: bool,
    scan_rx: Option<mpsc::Receiver<Vec<Track>>>,
    status: String,
    /// Time of the previous frame, for delta-time based animations.
    last_frame: Option<std::time::Instant>,
    /// Seconds since the last click sound, used to avoid overlapping blips.
    last_click: Option<std::time::Instant>,
    /// Album-art texture cache (keyed by track path).
    covers: CoverCache,
    /// When set, only tracks of this album are shown in the library list.
    album_filter: Option<String>,
    /// Whether the library is showing the album grid instead of the flat list.
    show_grid: bool,
}

impl MangoApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let settings = Settings::load();
        theme::apply(&cc.egui_ctx, settings.theme, &settings.accent);

        let folder_input = settings
            .music_folder
            .as_ref()
            .map(|p| p.display().to_string())
            .unwrap_or_default();

        let page = if std::env::var("MANGO_PAGE").as_deref() == Ok("settings") {
            Page::Settings
        } else {
            Page::Library
        };

        let mut app = Self {
            settings,
            folder_input,
            page,
            search: String::new(),
            library: Vec::new(),
            queue: Vec::new(),
            queue_pos: 0,
            selected: None,
            audio: Audio::new(),
            scanning: false,
            scan_rx: None,
            status: String::from("Choose a music folder in Settings"),
            last_frame: None,
            last_click: None,
            covers: CoverCache::new(),
            album_filter: None,
            show_grid: std::env::var("MANGO_VIEW").as_deref() != Ok("list"),
        };

        app.audio.set_volume(app.settings.volume);
        app.audio.set_sfx_volume(app.settings.sfx_volume);
        if app.settings.music_folder.is_some() {
            app.start_scan();
        }
        app
    }

    fn visible_indices(&self) -> Vec<usize> {
        let query = self.search.trim().to_lowercase();
        self.library
            .iter()
            .enumerate()
            .filter(|(_, track)| {
                let album_ok = match &self.album_filter {
                    Some(album) => track.album.eq_ignore_ascii_case(album),
                    None => true,
                };
                album_ok && (query.is_empty() || track.matches(&query))
            })
            .map(|(index, _)| index)
            .collect()
    }

    /// Distinct albums (name + one representative track index), sorted by name.
    fn albums(&self) -> Vec<(String, usize)> {
        let mut seen: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
        for (i, t) in self.library.iter().enumerate() {
            let name = if t.album.trim().is_empty() { String::from("Unknown Album") } else { t.album.clone() };
            seen.entry(name).or_insert(i);
        }
        let mut v: Vec<(String, usize)> = seen.into_iter().collect();
        v.sort_by(|a, b| a.0.to_lowercase().cmp(&b.0.to_lowercase()));
        v
    }

    fn current_track(&self) -> Option<&Track> {
        self.queue
            .get(self.queue_pos)
            .and_then(|&index| self.library.get(index))
    }

    fn play_queue_pos(&mut self) {
        if let Some(&index) = self.queue.get(self.queue_pos) {
            if let Some(track) = self.library.get(index) {
                let path = track.path.clone();
                self.audio.play_file(&path);
                self.selected = Some(self.queue_pos);
            }
        }
    }

    fn play_at(&mut self, visible_pos: usize) {
        let visible = self.visible_indices();
        let Some(&index) = visible.get(visible_pos) else {
            return;
        };
        self.queue = visible;
        self.queue_pos = visible_pos;
        if let Some(track) = self.library.get(index) {
            let path = track.path.clone();
            self.audio.play_file(&path);
            self.selected = Some(visible_pos);
        }
    }

    fn play_next(&mut self) {
        if self.queue.is_empty() {
            return;
        }
        self.queue_pos = (self.queue_pos + 1) % self.queue.len();
        self.play_queue_pos();
    }

    fn play_prev(&mut self) {
        if self.queue.is_empty() {
            return;
        }
        self.queue_pos = if self.queue_pos == 0 {
            self.queue.len() - 1
        } else {
            self.queue_pos - 1
        };
        self.play_queue_pos();
    }

    fn start_scan(&mut self) {
        let Some(folder) = self.settings.music_folder.clone() else {
            self.status = String::from("No music folder set");
            return;
        };
        if !folder.is_dir() {
            self.status = format!("Folder not found: {}", folder.display());
            return;
        }

        self.scanning = true;
        self.status = String::from("Scanning\u{2026}");

        let (tx, rx) = mpsc::channel();
        self.scan_rx = Some(rx);
        std::thread::spawn(move || {
            let tracks = library::scan(&folder);
            let _ = tx.send(tracks);
        });
    }

    fn poll_scan(&mut self) {
        let Some(rx) = &self.scan_rx else {
            return;
        };
        if let Ok(tracks) = rx.try_recv() {
            self.library = tracks;
            self.queue.clear();
            self.queue_pos = 0;
            self.selected = None;
            self.scan_rx = None;
            self.scanning = false;
            self.album_filter = None;
            self.status = String::from("Library ready");
            // Test hook: MANGO_AUTOPLAY=1 starts playing the first track.
            if std::env::var("MANGO_AUTOPLAY").is_ok() && !self.library.is_empty() {
                self.play_at(0);
            }
        }
    }

    fn apply_folder(&mut self) {
        let folder = self.folder_input.trim().to_string();
        self.settings.music_folder = if folder.is_empty() {
            None
        } else {
            Some(PathBuf::from(folder))
        };
        self.settings.save();
        self.start_scan();
    }
}

impl eframe::App for MangoApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let p = Palette::for_theme(self.settings.theme, &self.settings.accent);

        // Delta time for animations; clamp so a paused/hidden window doesn't jump.
        let now = std::time::Instant::now();
        let dt = match self.last_frame {
            Some(prev) => (now - prev).as_secs_f32().clamp(0.0, 0.1),
            None => 1.0 / 60.0,
        };
        self.last_frame = Some(now);

        self.poll_scan();
        if self.audio.finished() {
            self.play_next();
        }

        let screen = ctx.content_rect();
        theme::paint_backdrop(&p, screen, ui);

        self.sidebar(ui, &p, dt);
        self.player_bar(ui, &p, dt);
        self.central(ui, &p, dt);

        // Only ask for a timed repaint while a track is actually playing, so the
        // seek bar / elapsed time stay fresh. When idle, egui sleeps until the
        // next real input event — no 60 fps spin.
        if self.is_playing() {
            ctx.request_repaint_after(Duration::from_millis(100));
        }
    }
}

impl MangoApp {
    /// This is used so the app only schedules timer-driven repaints while a
    /// track is actually playing. It drives `ctx.request_repaint_after` in
    /// `App::ui`.
    fn is_playing(&self) -> bool {
        self.audio.current.is_some() && !self.audio.is_paused() && !self.audio.finished()
    }

    /// Play the UI click sound if enabled. `pitch` 1.0 for normal buttons,
    /// ~1.3 for primary/toggled actions.
    fn click_sound(&mut self, pitch: f32) {
        if !self.settings.click_sounds {
            return;
        }
        // throttle: at most one click per 30 ms
        let now = std::time::Instant::now();
        if let Some(prev) = self.last_click {
            if (now - prev) < Duration::from_millis(30) {
                return;
            }
        }
        self.last_click = Some(now);
        self.audio.click(pitch);
    }

    /// A glass-styled text button with animated hover/press transitions.
    fn glass_button(
        ui: &mut egui::Ui,
        p: &Palette,
        dt: f32,
        label: &str,
        size: Vec2,
        active: bool,
        radius: u8,
        font_size: f32,
        strong: bool,
    ) -> egui::Response {
        let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
        let ctx = ui.ctx().clone();
        let target = if response.is_pointer_button_down_on() {
            2.0
        } else if response.hovered() {
            1.0
        } else {
            0.0
        };
        let hover = motion::anim(&ctx, response.id.with("hover_anim"), target, dt, 14.0);

        let scale = 1.0 + hover * 0.035;
        let draw_rect = egui::Rect::from_center_size(rect.center(), rect.size() * scale);

        let base_fill = if active { p.accent } else { p.button };
        let mut fill = base_fill.gamma_multiply(1.0 + hover * 0.10);
        if active && hover > 0.0 {
            fill = p.accent.gamma_multiply(1.0 + hover * 0.08);
        }
        let base_stroke = if active {
            Stroke::new(1.0, p.accent)
        } else {
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 26))
        };
        let stroke = Stroke::new(
            base_stroke.width,
            base_stroke.color.gamma_multiply(1.0 + hover * 0.4),
        );

        let painter = ui.painter();
        painter.rect(draw_rect, radius, fill, stroke, egui::StrokeKind::Inside);

        let text_color = if active { p.accent_text } else { p.text };
        let text_color = text_color.gamma_multiply(0.85 + hover * 0.15);
        let mut rich = RichText::new(label).size(font_size).color(text_color);
        if strong {
            rich = rich.strong();
        }
        painter.text(
            draw_rect.center(),
            egui::Align2::CENTER_CENTER,
            rich.text(),
            egui::FontId::proportional(font_size),
            text_color,
        );
        response
    }

    fn sidebar(&mut self, ui: &mut egui::Ui, p: &Palette, dt: f32) {
        let frame = theme::glass_frame(p, 24, 16.0).outer_margin(12.0);
        egui::Panel::left("sidebar")
            .resizable(false)
            .exact_size(212.0)
            .frame(frame)
            .show(ui, |ui| {
                theme::paint_panel_highlight(ui.painter(), ui.max_rect(), 24, p);
                ui.vertical_centered_justified(|ui| {
                    ui.add_space(10.0);
                    ui.label(
                        RichText::new("Mango")
                            .size(36.0)
                            .strong()
                            .color(p.text),
                    );
                    // tracked-out subtitle (no letter-spacing API, so space the chars)
                    let tracked: String = "MUSIC PLAYER"
                        .chars()
                        .fold(String::new(), |mut acc, c| {
                            acc.push(c);
                            acc.push('\u{2009}');
                            acc
                        });
                    ui.label(RichText::new(tracked.trim_end()).size(11.0).color(p.accent));
                });
                ui.add_space(22.0);

                for (page, label) in [(Page::Library, "Library"), (Page::Settings, "Settings")] {
                    let active = page == self.page;
                    let width = ui.available_width();
                    if Self::glass_button(
                        ui,
                        p,
                        dt,
                        label,
                        Vec2::new(width, 36.0),
                        active,
                        18,
                        15.0,
                        active,
                    )
                    .clicked()
                    {
                        if self.page != page {
                            self.page = page;
                            self.click_sound(1.3);
                        }
                    }
                }

                ui.with_layout(Layout::bottom_up(Align::LEFT), |ui| {
                    ui.add_space(4.0);
                    theme::glass_pill(p, 18, 10.0).show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.label(
                            RichText::new(&self.status)
                                .size(12.0)
                                .color(p.text_dim),
                        );
                        ui.label(
                            RichText::new(format!("{} tracks", self.library.len()))
                                .size(13.0)
                                .color(p.text)
                                .strong(),
                        );
                    });
                });
            });
    }

    fn player_bar(&mut self, ui: &mut egui::Ui, p: &Palette, _dt: f32) {
        // Panel's exact_size includes the outer margin and frame padding.
        // 132 total - 24 outer margin - 20 inner margin = 88px of content.
        let frame = theme::glass_frame(p, 24, 10.0).outer_margin(12.0);
        egui::Panel::bottom("player")
            .resizable(false)
            .exact_size(132.0)
            .frame(frame)
            .show(ui, |ui| {
                theme::paint_panel_highlight(ui.painter(), ui.max_rect(), 24, p);
                if std::env::var("MANGO_DEBUG").is_ok() {
                    eprintln!("player_bar ui.max_rect = {:?}", ui.max_rect());
                }

                let full_w = ui.available_width();
                let left_w = 264.0;
                let right_w = 180.0;
                let mid_w = (full_w - left_w - right_w).max(160.0);

                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(0.0, 0.0);

                    // ---- Left: cover + title/artist ----
                    ui.allocate_ui(Vec2::new(left_w, 88.0), |ui| {
                        ui.horizontal_top(|ui| {
                            let (cover_rect, _) =
                                ui.allocate_exact_size(Vec2::new(64.0, 64.0), egui::Sense::hover());
                            if let Some(track) = self.current_track() {
                                let path = track.path.clone();
                                let cover_bytes = track.cover.clone();
                                let tex = self.covers.get(ui.ctx(), &path, cover_bytes.as_deref());
                                crate::cover::paint_square(
                                    ui.painter(),
                                    cover_rect,
                                    tex.as_ref(),
                                    p,
                                    10,
                                );
                            } else {
                                crate::cover::paint_square(ui.painter(), cover_rect, None, p, 10);
                            }
                            ui.add_space(10.0);
                            ui.vertical(|ui| {
                                ui.add_space(8.0);
                                if let Some(track) = self.current_track() {
                                    let title = track.title.clone();
                                    let artist = track.artist.clone();
                                    ui.add(
                                        egui::Label::new(
                                            RichText::new(title)
                                                .size(15.0)
                                                .strong()
                                                .color(p.text),
                                        )
                                        .truncate(),
                                    );
                                    ui.add_space(3.0);
                                    ui.add(
                                        egui::Label::new(
                                            RichText::new(artist).size(13.0).color(p.text_dim),
                                        )
                                        .truncate(),
                                    );
                                } else {
                                    ui.add_space(4.0);
                                    ui.add(
                                        egui::Label::new(
                                            RichText::new("Nothing playing")
                                                .size(13.0)
                                                .color(p.text_dim),
                                        )
                                        .truncate(),
                                    );
                                }
                            });
                        });
                    });

                    // ---- Middle: transport buttons + seek row ----
                    ui.allocate_ui(Vec2::new(mid_w, 88.0), |ui| {
                        ui.vertical_centered(|ui| {
                            ui.add_space(2.0);
                            ui.horizontal(|ui| {
                                // center the three buttons inside the middle column
                                let btns_w = 44.0 * 3.0 + 8.0 * 2.0;
                                ui.add_space(((ui.available_width() - btns_w) / 2.0).max(0.0));
                                let glass_stroke = Stroke::new(
                                    1.0,
                                    Color32::from_rgba_unmultiplied(255, 255, 255, 26),
                                );
                                let btn_size = Vec2::new(44.0, 34.0);

                                if crate::icons::button(
                                    ui,
                                    crate::icons::Icon::Previous,
                                    btn_size,
                                    p.button,
                                    glass_stroke,
                                    p.text,
                                    17.0,
                                )
                                .clicked()
                                {
                                    self.click_sound(1.0);
                                    self.play_prev();
                                }
                                ui.add_space(8.0);
                                let playing = !self.audio.is_paused();
                                let (icon, fill, stroke, icon_color) = if playing {
                                    (
                                        crate::icons::Icon::Pause,
                                        p.accent,
                                        Stroke::new(1.0, p.accent),
                                        p.accent_text,
                                    )
                                } else {
                                    (crate::icons::Icon::Play, p.button, glass_stroke, p.text)
                                };
                                if crate::icons::button(
                                    ui, icon, btn_size, fill, stroke, icon_color, 17.0,
                                )
                                .clicked()
                                {
                                    self.click_sound(1.25);
                                    self.audio.toggle_pause();
                                }
                                ui.add_space(8.0);
                                if crate::icons::button(
                                    ui,
                                    crate::icons::Icon::Next,
                                    btn_size,
                                    p.button,
                                    glass_stroke,
                                    p.text,
                                    17.0,
                                )
                                .clicked()
                                {
                                    self.click_sound(1.0);
                                    self.play_next();
                                }
                            });

                            ui.add_space(2.0);

                            let total = self
                                .current_track()
                                .map(|t| t.duration.as_secs_f32())
                                .unwrap_or(0.0);
                            let pos = self.audio.position().as_secs_f32();
                            let mut target = pos.clamp(0.0, total.max(0.0));

                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing = Vec2::new(4.0, 0.0);
                                ui.label(
                                    RichText::new(fmt_dur(pos))
                                        .monospace()
                                        .size(12.0)
                                        .color(p.text_dim),
                                );
                                ui.add_space(4.0);
                                let target_w = (ui.available_width() - 62.0).max(80.0);
                                let slider = theme::glass_slider_labeled(
                                    ui,
                                    &mut target,
                                    0.0..=total.max(0.1),
                                    target_w,
                                    p,
                                    |v| fmt_dur(v),
                                );
                                if slider.changed() {
                                    self.audio.seek(Duration::from_secs_f32(target));
                                }
                                ui.add_space(4.0);
                                ui.label(
                                    RichText::new(fmt_dur(total))
                                        .monospace()
                                        .size(12.0)
                                        .color(p.text_dim),
                                );
                            });
                        });
                    });

                    // ---- Right: volume ----
                    ui.allocate_ui(Vec2::new(right_w, 88.0), |ui| {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let slider = theme::glass_slider(
                                ui,
                                &mut self.settings.volume,
                                0.0..=1.0,
                                110.0,
                                p,
                            );
                            if slider.changed() {
                                self.audio.set_volume(self.settings.volume);
                            }
                            ui.add_space(8.0);
                            ui.label(RichText::new("VOL").size(11.0).color(p.text_dim));
                        });
                    });
                });
            });
    }

    fn central(&mut self, ui: &mut egui::Ui, p: &Palette, dt: f32) {
        let frame = theme::glass_frame(p, 24, 18.0).outer_margin(12.0);
        // Fade the page content in when switching between Library and Settings.
        let page_key = match self.page {
            Page::Library => 0u64,
            Page::Settings => 1u64,
        };
        let now = ui.ctx().input(|i| i.time);
        let fade = motion::page_fade(&ui.ctx().clone(), page_key, now, 0.22);
        // Slight vertical slide in from below for a sense of motion.
        let slide = (1.0 - fade) * 10.0;

        egui::CentralPanel::default().frame(frame).show(ui, |ui| {
            theme::paint_panel_highlight(ui.painter(), ui.max_rect(), 24, p);
            ui.scope(|ui| {
                ui.set_opacity(fade);
                ui.add_space(slide);
                match self.page {
                    Page::Library => self.library_page(ui, p, dt),
                    Page::Settings => self.settings_page(ui, p, dt),
                }
            });
        });
    }

    fn library_page(&mut self, ui: &mut egui::Ui, p: &Palette, dt: f32) {
        ui.add_space(2.0);
        ui.horizontal(|ui| {
            // Pill search field with magnifier glyph.
            let w = (ui.available_width() - 230.0).max(180.0);
            theme::glass_pill(p, 18, 6.0).show(ui, |ui| {
                ui.horizontal(|ui| {
                    // search icon
                    let (icon_rect, _) =
                        ui.allocate_exact_size(Vec2::new(18.0, 18.0), egui::Sense::hover());
                    crate::icons::paint(
                        ui.painter(),
                        crate::icons::Icon::Search,
                        icon_rect.center(),
                        15.0,
                        p.text_dim,
                    );
                    let edit = egui::TextEdit::singleline(&mut self.search)
                        .hint_text("Search title, artist, album")
                        .desired_width(w)
                        .frame(egui::Frame::NONE);
                    ui.add(edit);
                });
            });

            // Grid / list toggle
            let toggle = |ui: &mut egui::Ui, label: &str, active: bool| -> bool {
                Self::glass_button(
                    ui,
                    p,
                    dt,
                    label,
                    Vec2::new(70.0, 30.0),
                    active,
                    16,
                    13.0,
                    active,
                )
                .clicked()
            };
            if toggle(ui, "Grid", self.show_grid) {
                self.click_sound(1.0);
                self.show_grid = true;
            }
            if toggle(ui, "List", !self.show_grid) {
                self.click_sound(1.0);
                self.show_grid = false;
            }
            if Self::glass_button(
                ui,
                p,
                dt,
                "Rescan",
                Vec2::new(90.0, 32.0),
                false,
                18,
                14.0,
                false,
            )
            .clicked()
            {
                self.click_sound(1.0);
                self.start_scan();
            }
            if self.scanning {
                ui.spinner();
            }
        });
        ui.add_space(10.0);
        ui.separator();
        ui.add_space(8.0);

        // Scanning skeleton (shimmer placeholder rows) when the library is empty
        // and a scan is in flight.
        if self.library.is_empty() && self.scanning {
            self.paint_skeleton(ui, p, dt);
            return;
        }

        if self.library.is_empty() {
            // Empty state with an animated accent-tinted illustration.
            let avail = ui.available_size();
            let (rect, _) = ui.allocate_exact_size(avail, egui::Sense::hover());
            let center = egui::pos2(rect.center().x, rect.top() + rect.height() * 0.30);
            let t = ui.ctx().input(|i| i.time) as f32;
            crate::cover::paint_empty_state(ui.painter(), center, 110.0, p, t);
            let text_area = egui::Rect::from_center_size(
                egui::pos2(rect.center().x, center.y + 150.0),
                Vec2::new(420.0, 130.0),
            );
            let mut child = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(text_area)
                    .layout(Layout::top_down(Align::Center)),
            );
            child.vertical_centered(|ui| {
                ui.label(RichText::new("No music loaded").size(24.0).strong().color(p.text));
                ui.add_space(6.0);
                ui.label(RichText::new("Add a music folder to get started.").color(p.text_dim));
                ui.add_space(14.0);
                if Self::glass_button(
                    ui,
                    p,
                    dt,
                    "Open Settings",
                    Vec2::new(160.0, 38.0),
                    true,
                    18,
                    15.0,
                    true,
                )
                .clicked()
                {
                    self.click_sound(1.3);
                    self.page = Page::Settings;
                }
            });
            // Animated illustration needs repaints while visible.
            ui.ctx().request_repaint_after(Duration::from_millis(80));
            return;
        }

        // Column headers (list view only)
        if !self.show_grid {
            ui.horizontal(|ui| {
                ui.add_space(40.0);
                let hdr = |ui: &mut egui::Ui, text: &str, width: f32| {
                    ui.allocate_ui(Vec2::new(width, 16.0), |ui| {
                        ui.label(
                            RichText::new(text)
                                .size(10.0)
                                .color(p.text_dim)
                                .strong(),
                        );
                    });
                };
                hdr(ui, "TITLE", 220.0);
                hdr(ui, "ARTIST", 150.0);
                hdr(ui, "ALBUM", 150.0);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    hdr(ui, "TIME", 50.0);
                });
            });
            ui.add_space(4.0);
        }

        // Album filter chip when a tile is selected.
        if let Some(album) = self.album_filter.clone() {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!("Album: {album}")).size(12.0).color(p.accent),
                );
                if Self::glass_button(
                    ui,
                    p,
                    dt,
                    "Clear",
                    Vec2::new(60.0, 24.0),
                    false,
                    12,
                    11.0,
                    false,
                )
                .clicked()
                {
                    self.album_filter = None;
                }
            });
            ui.add_space(6.0);
        }

        let visible = self.visible_indices();

        if self.show_grid {
            self.album_grid(ui, p, dt);
        } else {
            self.track_list(ui, p, dt, &visible);
        }
    }

    /// A 2-3 column grid of album tiles. Clicking filters the list to that album.
    fn album_grid(&mut self, ui: &mut egui::Ui, p: &Palette, dt: f32) {
        let albums = self.albums();
        let avail_w = ui.available_width();
        let cols = ((avail_w / 190.0).floor() as usize).max(2).min(4);
        let tile_w = (avail_w - (cols.saturating_sub(1)) as f32 * 12.0) / cols as f32;

        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(12.0, 12.0);
                    for (name, index) in albums {
                        let (rect, response) = ui.allocate_exact_size(
                            Vec2::new(tile_w, tile_w + 26.0),
                            egui::Sense::click(),
                        );
                        let hover = motion::anim(
                            &ui.ctx().clone(),
                            response.id.with("tile_hover"),
                            if response.hovered() { 1.0 } else { 0.0 },
                            dt,
                            14.0,
                        );
                        let art_rect = egui::Rect::from_min_size(
                            rect.min,
                            Vec2::new(tile_w, tile_w),
                        );
                        // cover from representative track
                        let (path, cover) = {
                            let t = &self.library[index];
                            (t.path.clone(), t.cover.clone())
                        };
                        let tex = self.covers.get(ui.ctx(), &path, cover.as_deref());
                        crate::cover::paint_square(ui.painter(), art_rect, tex.as_ref(), p, 14);
                        // title under tile
                        ui.painter().text(
                            egui::pos2(rect.left() + 4.0, art_rect.bottom() + 14.0),
                            egui::Align2::LEFT_CENTER,
                            &name,
                            egui::FontId::proportional(12.5),
                            p.text,
                        );
                        // hover accent underline
                        if hover > 0.0 {
                            let a = p.accent;
                            ui.painter().rect_filled(
                                egui::Rect::from_min_size(
                                    egui::pos2(art_rect.left() + 4.0, art_rect.bottom() + 2.0),
                                    Vec2::new((tile_w - 8.0) * hover, 2.0),
                                ),
                                1.0,
                                Color32::from_rgba_unmultiplied(a.r(), a.g(), a.b(), 200),
                            );
                        }
                        if response.clicked() {
                            self.click_sound(1.0);
                            self.album_filter = Some(name);
                            self.show_grid = false;
                        }
                    }
                });
            });
    }

    /// Flat track list with column headers, animated playing bars, and hover reveal.
    fn track_list(&mut self, ui: &mut egui::Ui, p: &Palette, dt: f32, visible: &[usize]) {
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                for (pos, &index) in visible.iter().enumerate() {
                    let is_current = self.queue.get(self.queue_pos) == Some(&index);
                    let is_selected = self.selected == Some(pos);
                    let row_target = if is_current || is_selected { 1.0 } else { 0.0 };
                    let row_anim = motion::anim(
                        ui.ctx(),
                        egui::Id::unique(("row_anim", index)),
                        row_target,
                        dt,
                        16.0,
                    );

                    let (title, artist, album, dur, path, cover) = {
                        let t = &self.library[index];
                        (
                            t.title.clone(),
                            t.artist.clone(),
                            t.album.clone(),
                            fmt_dur(t.duration.as_secs_f32()),
                            t.path.clone(),
                            t.cover.clone(),
                        )
                    };

                    // hover reveal
                    let row_resp_id = egui::Id::unique(("row_hover", index));
                    let hovered = ui.ctx().read_response(row_resp_id)
                        .map(|_| false).unwrap_or(false);

                    let row_bg = if is_current {
                        let a = p.accent;
                        Color32::from_rgba_unmultiplied(a.r(), a.g(), a.b(), (row_anim * 40.0) as u8)
                    } else if is_selected {
                        Color32::from_rgba_unmultiplied(255, 255, 255, (row_anim * 28.0) as u8)
                    } else {
                        Color32::TRANSPARENT
                    };
                    let stroke = if is_current {
                        let a = p.accent;
                        Stroke::new(
                            1.0,
                            Color32::from_rgba_unmultiplied(a.r(), a.g(), a.b(), (row_anim * 120.0) as u8),
                        )
                    } else {
                        Stroke::NONE
                    };

                    let row = egui::Frame::new()
                        .fill(row_bg)
                        .stroke(stroke)
                        .corner_radius(CornerRadius::same(16))
                        .inner_margin(egui::Margin::symmetric(0, 0));
                    let resp = ui
                        .allocate_ui(Vec2::new(ui.available_width(), 34.0), |ui| {
                            row.show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    // cover thumbnail / playing bars
                                    let (thumb_rect, _) = ui.allocate_exact_size(
                                        Vec2::new(26.0, 26.0),
                                        egui::Sense::hover(),
                                    );
                                    if is_current {
                                        // animated equalizer bars
                                        self.paint_playing_bars(
                                            ui.painter(),
                                            thumb_rect,
                                            p,
                                            !self.audio.is_paused(),
                                        );
                                    } else {
                                        let tex = self.covers.get(ui.ctx(), &path, cover.as_deref());
                                        crate::cover::paint_square(
                                            ui.painter(),
                                            thumb_rect,
                                            tex.as_ref(),
                                            p,
                                            6,
                                        );
                                        // play glyph on hover
                                        let near = ui.rect_contains_pointer(thumb_rect);
                                        if near {
                                            crate::icons::paint(
                                                ui.painter(),
                                                crate::icons::Icon::Play,
                                                thumb_rect.center(),
                                                10.0,
                                                Color32::from_rgba_unmultiplied(255, 255, 255, 220),
                                            );
                                        }
                                    }
                                    let title_rich = if is_current {
                                        RichText::new(title).size(14.0).strong().color(p.accent)
                                    } else {
                                        RichText::new(title).size(14.0).color(p.text)
                                    };
                                    ui.allocate_ui(Vec2::new(200.0, 16.0), |ui| {
                                        ui.add(egui::Label::new(title_rich).truncate());
                                    });
                                    ui.add(
                                        egui::Label::new(
                                            RichText::new(artist).size(12.5).color(p.text_dim),
                                        )
                                        .truncate(),
                                    );
                                    ui.add(
                                        egui::Label::new(
                                            RichText::new(album).size(12.5).color(p.text_dim),
                                        )
                                        .truncate(),
                                    );
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        ui.label(
                                            RichText::new(dur)
                                                .monospace()
                                                .size(12.0)
                                                .color(p.text_dim),
                                        );
                                    });
                                });
                            });
                        })
                        .response
                        .interact(egui::Sense::click());

                    let _ = hovered;
                    if resp.clicked() {
                        self.selected = Some(pos);
                    }
                    if resp.double_clicked() {
                        self.play_at(pos);
                    }
                }
            });
    }

    /// Paint three animated equalizer bars that bounce while `playing` is true.
    fn paint_playing_bars(&self, painter: &egui::Painter, rect: egui::Rect, p: &Palette, playing: bool) {
        let t = painter.ctx().input(|i| i.time) as f32;
        let base = rect.center().y;
        let bar_w = 3.0;
        let gap = 3.0;
        let total = bar_w * 3.0 + gap * 2.0;
        let start_x = rect.center().x - total / 2.0;
        for i in 0..3 {
            let speed = 6.0 + i as f32 * 1.7;
            let phase = t * speed + i as f32 * 1.3;
            let h = if playing {
                (0.35 + 0.65 * (phase.sin() * 0.5 + 0.5)) * 10.0 + 3.0
            } else {
                6.0
            };
            let x = start_x + i as f32 * (bar_w + gap);
            let r = egui::Rect::from_center_size(
                egui::pos2(x + bar_w / 2.0, base),
                Vec2::new(bar_w, h),
            );
            painter.rect_filled(r, 1.5, p.accent);
        }
        if playing {
            painter.ctx().request_repaint_after(Duration::from_millis(50));
        }
    }

    /// Skeleton shimmer while the first scan is in flight.
    fn paint_skeleton(&mut self, ui: &mut egui::Ui, _p: &Palette, _dt: f32) {
        let t = ui.ctx().input(|i| i.time) as f32;
        let avail_w = ui.available_width();
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                for i in 0..8 {
                    let phase = (t * 1.5 + i as f32 * 0.35).sin() * 0.5 + 0.5;
                    let alpha = (0.06 + 0.10 * phase) as u8;
                    let col = Color32::from_rgba_unmultiplied(255, 255, 255, alpha * 2);
                    let (rect, _) =
                        ui.allocate_exact_size(Vec2::new(avail_w, 34.0), egui::Sense::hover());
                    ui.painter().rect_filled(rect, CornerRadius::same(16), col);
                    // cover block
                    let c = egui::Rect::from_min_size(
                        rect.left_center() + Vec2::new(4.0, -13.0),
                        Vec2::new(26.0, 26.0),
                    );
                    ui.painter().rect_filled(c, CornerRadius::same(6), col);
                    // two text bars
                    let t1 = egui::Rect::from_min_size(
                        egui::pos2(c.right() + 10.0, rect.center().y - 7.0),
                        Vec2::new(avail_w * 0.28, 6.0),
                    );
                    ui.painter().rect_filled(t1, CornerRadius::same(3), col);
                    let t2 = egui::Rect::from_min_size(
                        egui::pos2(c.right() + 10.0, rect.center().y + 3.0),
                        Vec2::new(avail_w * 0.16, 5.0),
                    );
                    ui.painter().rect_filled(t2, CornerRadius::same(3), col);
                }
            });
        ui.ctx().request_repaint_after(Duration::from_millis(60));
    }

    fn settings_page(&mut self, ui: &mut egui::Ui, p: &Palette, dt: f32) {
        ui.add_space(2.0);
        ui.heading(RichText::new("Settings").size(26.0).color(p.text));
        ui.add_space(12.0);

        // Music folder card
        theme::glass_pill(p, 18, 14.0).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.label(RichText::new("Music folder").strong().color(p.text));
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                let edit = egui::TextEdit::singleline(&mut self.folder_input)
                    .hint_text("Choose a folder\u{2026}")
                    .desired_width(300.0);
                let response = ui.add(edit);
                if Self::glass_button(
                    ui,
                    p,
                    dt,
                    "Browse\u{2026}",
                    Vec2::new(110.0, 30.0),
                    false,
                    16,
                    13.0,
                    false,
                )
                .clicked()
                {
                    self.click_sound(1.0);
                    if let Some(dir) = rfd::FileDialog::new().pick_folder() {
                        self.folder_input = dir.display().to_string();
                        self.apply_folder();
                    }
                }
                if response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    self.apply_folder();
                }
            });
            ui.add_space(2.0);
            ui.label(
                RichText::new(
                    "Audio files are scanned recursively (mp3, flac, wav, ogg, m4a, \u{2026}).",
                )
                .size(12.0)
                .color(p.text_dim),
            );
        });

        ui.add_space(14.0);

        // Volume + theme
        theme::glass_pill(p, 18, 14.0).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.label(RichText::new("Volume").strong().color(p.text));
            ui.horizontal(|ui| {
                ui.label(RichText::new("Volume").color(p.text_dim));
                let resp = theme::glass_slider(ui, &mut self.settings.volume, 0.0..=1.0, 240.0, p);
                if resp.changed() {
                    self.audio.set_volume(self.settings.volume);
                    self.settings.save();
                }
                ui.label(
                    RichText::new(format!("{:.0}%", self.settings.volume * 100.0))
                        .monospace()
                        .size(12.0)
                        .color(p.text_dim),
                );
            });

            ui.add_space(8.0);
            ui.separator();
            ui.add_space(8.0);

            ui.label(RichText::new("Appearance").strong().color(p.text));
            ui.horizontal(|ui| {
                for (theme, label) in [(Theme::Dark, "Dark"), (Theme::Light, "Light")] {
                    let active = self.settings.theme == theme;
                    if Self::glass_button(
                        ui,
                        p,
                        dt,
                        label,
                        Vec2::new(90.0, 32.0),
                        active,
                        16,
                        14.0,
                        active,
                    )
                    .clicked()
                        && !active
                    {
                        self.click_sound(1.3);
                        self.settings.theme = theme;
                        self.settings.save();
                    }
                }
            });

            ui.add_space(10.0);
            ui.separator();
            ui.add_space(8.0);
            ui.label(RichText::new("Accent color").strong().color(p.text));
            ui.horizontal_wrapped(|ui| {
                for (name, hex) in crate::settings::ACCENTS {
                    let color = theme::parse_hex(hex);
                    let selected = self.settings.accent.eq_ignore_ascii_case(hex);
                    if self.accent_swatch(ui, p, name, color, selected, dt) {
                        self.click_sound(1.3);
                        self.settings.accent = hex.to_string();
                        self.settings.save();
                    }
                }
                ui.add_space(6.0);
                // Free color picker for any custom accent.
                let mut custom = theme::parse_hex(&self.settings.accent);
                let tr = ui.color_edit_button_srgba(&mut custom);
                if tr.changed() {
                    self.settings.accent = format!("#{:02x}{:02x}{:02x}", custom.r(), custom.g(), custom.b());
                    self.settings.save();
                }
                // Click sound setting
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    let mut on = self.settings.click_sounds;
                    let resp = ui.checkbox(&mut on, RichText::new("Click sounds").size(13.0).color(p.text));
                    if resp.changed() {
                        self.settings.click_sounds = on;
                        self.settings.save();
                        if on {
                            self.click_sound(1.0);
                        }
                    }
                    if self.settings.click_sounds {
                        let resp = theme::glass_slider(
                            ui,
                            &mut self.settings.sfx_volume,
                            0.0..=1.0,
                            110.0,
                            p,
                        );
                        if resp.changed() {
                            self.audio.set_sfx_volume(self.settings.sfx_volume);
                            self.settings.save();
                        }
                    }
                });
            });
        });

        ui.add_space(18.0);
        ui.horizontal(|ui| {
            if Self::glass_button(
                ui,
                p,
                dt,
                "Rescan library",
                Vec2::new(130.0, 32.0),
                false,
                16,
                14.0,
                false,
            )
            .clicked()
            {
                self.click_sound(1.0);
                self.start_scan();
            }
            if self.scanning {
                ui.spinner();
            }
            ui.label(RichText::new(&self.status).size(12.0).color(p.text_dim));
        });
    }
}

impl MangoApp {
    /// A round swatch for one named accent; returns true when clicked.
    fn accent_swatch(
        &self,
        ui: &mut egui::Ui,
        p: &Palette,
        name: &str,
        color: Color32,
        selected: bool,
        dt: f32,
    ) -> bool {
        let size = Vec2::new(34.0, 34.0);
        let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
        let ctx = ui.ctx().clone();
        let target = if selected {
            1.0
        } else if response.hovered() {
            0.5
        } else {
            0.0
        };
        let anim = motion::anim(&ctx, response.id.with("hover_anim"), target, dt, 14.0);
        let center = rect.center();
        let painter = ui.painter();
        // grow slightly on hover, a bit more when selected
        let radius = 14.0 + anim * 1.6;
        painter.circle_filled(center, radius, color);
        if selected {
            painter.circle_stroke(center, radius + 2.5, Stroke::new(2.0, p.text));
            painter.circle_stroke(center, radius + 5.0, Stroke::new(1.0, color));
        } else if response.hovered() {
            painter.circle_stroke(
                center,
                radius + 2.0,
                Stroke::new(1.0, p.text_dim.gamma_multiply(0.5 + anim)),
            );
        }
        response.clone().on_hover_text(name).clicked()
    }
}

fn fmt_dur(secs: f32) -> String {
    let s = secs.max(0.0) as u64;
    format!("{:02}:{:02}", s / 60, s % 60)
}
