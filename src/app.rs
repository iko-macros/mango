use std::path::PathBuf;
use std::sync::mpsc;
use std::time::Duration;

use eframe::egui::{
    self, Align, Color32, CornerRadius, Layout, RichText, Stroke, Vec2,
};

use crate::library::{self, Track};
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
        };

        app.audio.set_volume(app.settings.volume);
        if app.settings.music_folder.is_some() {
            app.start_scan();
        }
        app
    }

    fn visible_indices(&self) -> Vec<usize> {
        let query = self.search.trim().to_lowercase();
        if query.is_empty() {
            (0..self.library.len()).collect()
        } else {
            self.library
                .iter()
                .enumerate()
                .filter(|(_, track)| track.matches(&query))
                .map(|(index, _)| index)
                .collect()
        }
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
            self.status = format!("{} tracks", self.library.len());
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

        self.poll_scan();
        if self.audio.finished() {
            self.play_next();
        }

        let screen = ctx.content_rect();
        theme::paint_backdrop(&p, screen, ui);

        self.sidebar(ui, &p);
        self.player_bar(ui, &p);
        self.central(ui, &p);

        ctx.request_repaint_after(Duration::from_millis(100));
    }
}

impl MangoApp {
    fn sidebar(&mut self, ui: &mut egui::Ui, p: &Palette) {
        let frame = theme::glass_frame(p, 24, 16.0).outer_margin(12.0);
        egui::Panel::left("sidebar")
            .resizable(false)
            .exact_size(212.0)
            .frame(frame)
            .show(ui, |ui| {
                ui.vertical_centered_justified(|ui| {
                    ui.add_space(10.0);
                    ui.label(
                        RichText::new("Mango")
                            .size(34.0)
                            .strong()
                            .color(p.text),
                    );
                    ui.label(
                        RichText::new("MUSIC PLAYER")
                            .size(11.0)
                            .color(p.accent),
                    );
                });
                ui.add_space(22.0);

                for (page, label) in [(Page::Library, "Library"), (Page::Settings, "Settings")] {
                    let active = page == self.page;
                    let text = if active {
                        RichText::new(label).size(15.0).color(p.accent_text).strong()
                    } else {
                        RichText::new(label).size(15.0).color(p.text)
                    };
                    let btn = egui::Button::new(text)
                        .min_size(Vec2::new(ui.available_width(), 36.0))
                        .corner_radius(CornerRadius::same(18));
                    let btn = if active {
                        btn.fill(p.accent).stroke(Stroke::new(1.0, p.accent))
                    } else {
                        btn.fill(p.button).stroke(Stroke::NONE)
                    };
                    if ui.add(btn).clicked() {
                        self.page = page;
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

    fn player_bar(&mut self, ui: &mut egui::Ui, p: &Palette) {
        let frame = theme::glass_frame(p, 24, 12.0).outer_margin(12.0);
        egui::Panel::bottom("player")
            .resizable(false)
            .exact_size(104.0)
            .frame(frame)
            .show(ui, |ui| {
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    // Now playing
                    ui.allocate_ui(Vec2::new(220.0, 60.0), |ui| {
                        ui.vertical_centered(|ui| {
                            if let Some(track) = self.current_track() {
                                let title = track.title.clone();
                                let artist = track.artist.clone();
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(title).size(15.0).strong().color(p.text),
                                    )
                                    .truncate(),
                                );
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(artist).size(13.0).color(p.text_dim),
                                    )
                                    .truncate(),
                                );
                            } else {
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

                    // Controls and seek bar
                    ui.vertical(|ui| {
                        ui.horizontal(|ui| {
                            ui.add_space(8.0);
                            let glass_stroke = Stroke::new(
                                1.0,
                                Color32::from_rgba_unmultiplied(255, 255, 255, 26),
                            );
                            let btn_size = Vec2::new(44.0, 38.0);
                            if crate::icons::button(
                                ui,
                                crate::icons::Icon::Previous,
                                btn_size,
                                p.button,
                                glass_stroke,
                                p.text,
                                19.0,
                            )
                            .clicked()
                            {
                                self.play_prev();
                            }

                            let playing = !self.audio.is_paused();
                            let (icon, fill, stroke, icon_color) = if playing {
                                (crate::icons::Icon::Pause, p.accent, Stroke::new(1.0, p.accent), p.accent_text)
                            } else {
                                (crate::icons::Icon::Play, p.button, glass_stroke, p.text)
                            };
                            if crate::icons::button(ui, icon, btn_size, fill, stroke, icon_color, 19.0)
                                .clicked()
                            {
                                self.audio.toggle_pause();
                            }

                            if crate::icons::button(
                                ui,
                                crate::icons::Icon::Next,
                                btn_size,
                                p.button,
                                glass_stroke,
                                p.text,
                                19.0,
                            )
                            .clicked()
                            {
                                self.play_next();
                            }
                        });

                        let total = self
                            .current_track()
                            .map(|t| t.duration.as_secs_f32())
                            .unwrap_or(0.0);
                        let pos = self.audio.position().as_secs_f32();
                        let mut target = pos.clamp(0.0, total.max(0.0));
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(fmt_dur(pos))
                                    .monospace()
                                    .size(12.0)
                                    .color(p.text_dim),
                            );
                            let width = (ui.available_width() - 90.0).max(120.0);
                            let slider = theme::glass_slider(
                                ui,
                                &mut target,
                                0.0..=total.max(0.1),
                                width,
                                p,
                            );
                            if slider.changed() {
                                self.audio.seek(Duration::from_secs_f32(target));
                            }
                            ui.label(
                                RichText::new(fmt_dur(total))
                                    .monospace()
                                    .size(12.0)
                                    .color(p.text_dim),
                            );
                        });
                    });

                    // Volume
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let width = 100.0;
                        let slider = theme::glass_slider(
                            ui,
                            &mut self.settings.volume,
                            0.0..=1.0,
                            width,
                            p,
                        );
                        if slider.changed() {
                            self.audio.set_volume(self.settings.volume);
                        }
                        ui.label(RichText::new("VOL").size(11.0).color(p.text_dim));
                    });
                });
            });
    }

    fn central(&mut self, ui: &mut egui::Ui, p: &Palette) {
        let frame = theme::glass_frame(p, 24, 18.0).outer_margin(12.0);
        egui::CentralPanel::default().frame(frame).show(ui, |ui| match self.page {
            Page::Library => self.library_page(ui, p),
            Page::Settings => self.settings_page(ui, p),
        });
    }

    fn library_page(&mut self, ui: &mut egui::Ui, p: &Palette) {
        ui.add_space(2.0);
        ui.horizontal(|ui| {
            // Pill search field with magnifier glyph.
            let w = (ui.available_width() - 110.0).max(200.0);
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
            let rescan = egui::Button::new(RichText::new("Rescan").size(14.0).color(p.text))
                .corner_radius(CornerRadius::same(18))
                .fill(p.button)
                .stroke(Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 26)))
                .min_size(Vec2::new(90.0, 32.0));
            if ui.add(rescan).clicked() {
                self.start_scan();
            }
            if self.scanning {
                ui.spinner();
            }
        });
        ui.add_space(10.0);
        ui.separator();
        ui.add_space(8.0);

        if self.library.is_empty() {
            ui.vertical_centered(|ui| {
                ui.add_space(70.0);
                ui.label(RichText::new("No music loaded").size(24.0).strong().color(p.text));
                ui.add_space(6.0);
                ui.label(RichText::new("Add a music folder to get started.").color(p.text_dim));
                ui.add_space(14.0);
                let btn = egui::Button::new(
                    RichText::new("Open Settings").size(15.0).color(p.accent_text).strong(),
                )
                .corner_radius(CornerRadius::same(18))
                .fill(p.accent)
                .stroke(Stroke::new(1.0, p.accent))
                .min_size(Vec2::new(150.0, 38.0));
                if ui.add(btn).clicked() {
                    self.page = Page::Settings;
                }
            });
            return;
        }

        let visible = self.visible_indices();

        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                for (pos, &index) in visible.iter().enumerate() {
                    let is_current = self.queue.get(self.queue_pos) == Some(&index);
                    let is_selected = self.selected == Some(pos);

                    let (title, meta, dur) = {
                        let t = &self.library[index];
                        (
                            t.title.clone(),
                            format!("{}  \u{00B7}  {}", t.artist, t.album),
                            fmt_dur(t.duration.as_secs_f32()),
                        )
                    };

                    let row_bg = if is_current {
                        {
                            let a = p.accent;
                            Color32::from_rgba_unmultiplied(a.r(), a.g(), a.b(), 40)
                        }
                    } else if is_selected {
                        Color32::from_rgba_unmultiplied(255, 255, 255, 28)
                    } else {
                        Color32::TRANSPARENT
                    };
                    let stroke = if is_current {
                        let a = p.accent;
                        Stroke::new(1.0, Color32::from_rgba_unmultiplied(a.r(), a.g(), a.b(), 120))
                    } else {
                        Stroke::NONE
                    };

                    let row = egui::Frame::new()
                        .fill(row_bg)
                        .stroke(stroke)
                        .corner_radius(CornerRadius::same(16))
                        .inner_margin(egui::Margin::symmetric(0, 0));
                    let resp = ui
                        .allocate_ui(Vec2::new(ui.available_width(), 30.0), |ui| {
                            row.show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    let (icon_rect, _) =
                                        ui.allocate_exact_size(Vec2::new(16.0, 16.0), egui::Sense::hover());
                                    let icon = if is_current {
                                        crate::icons::Icon::Play
                                    } else {
                                        crate::icons::Icon::Note
                                    };
                                    crate::icons::paint(
                                        ui.painter(),
                                        icon,
                                        icon_rect.center(),
                                        11.0,
                                        if is_current { p.accent } else { p.text_dim },
                                    );
                                    let title_rich = if is_current {
                                        RichText::new(title).size(14.0).strong().color(p.accent)
                                    } else {
                                        RichText::new(title).size(14.0).color(p.text)
                                    };
                                    ui.add(egui::Label::new(title_rich).truncate());
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        ui.label(
                                            RichText::new(dur)
                                                .monospace()
                                                .size(12.0)
                                                .color(p.text_dim),
                                        );
                                        ui.add_space(4.0);
                                        ui.add(
                                            egui::Label::new(
                                                RichText::new(meta).size(12.5).color(p.text_dim),
                                            )
                                            .truncate(),
                                        );
                                    });
                                });
                            });
                        })
                        .response
                        .interact(egui::Sense::click());

                    if resp.clicked() {
                        self.selected = Some(pos);
                    }
                    if resp.double_clicked() {
                        self.play_at(pos);
                    }
                }
            });
    }

    fn settings_page(&mut self, ui: &mut egui::Ui, p: &Palette) {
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
                let browse = egui::Button::new(RichText::new("Browse\u{2026}").color(p.text))
                    .corner_radius(CornerRadius::same(16))
                    .fill(p.button)
                    .stroke(Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 26)));
                if ui.add(browse).clicked() {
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
                    let text = if active {
                        RichText::new(label).size(14.0).color(p.accent_text).strong()
                    } else {
                        RichText::new(label).size(14.0).color(p.text)
                    };
                    let btn = egui::Button::new(text)
                        .corner_radius(CornerRadius::same(16))
                        .min_size(Vec2::new(90.0, 32.0))
                        .fill(if active { p.accent } else { p.button })
                        .stroke(Stroke::new(
                            1.0,
                            if active {
                                p.accent
                            } else {
                                Color32::from_rgba_unmultiplied(255, 255, 255, 26)
                            },
                        ));
                    if ui.add(btn).clicked() && !active {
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
                    if self.accent_swatch(ui, p, name, color, selected) {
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
            });
        });

        ui.add_space(18.0);
        ui.horizontal(|ui| {
            let rescan = egui::Button::new(RichText::new("Rescan library").color(p.text))
                .corner_radius(CornerRadius::same(16))
                .fill(p.button)
                .stroke(Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 26)));
            if ui.add(rescan).clicked() {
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
    ) -> bool {
        let size = Vec2::new(34.0, 34.0);
        let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
        let center = rect.center();
        let painter = ui.painter();
        let radius = 14.0;
        painter.circle_filled(center, radius, color);
        if selected {
            painter.circle_stroke(center, radius + 2.5, Stroke::new(2.0, p.text));
            painter.circle_stroke(center, radius + 5.0, Stroke::new(1.0, color));
        } else if response.hovered() {
            painter.circle_stroke(center, radius + 2.0, Stroke::new(1.0, p.text_dim));
        }
        response.clone().on_hover_text(name).clicked()
    }
}

fn fmt_dur(secs: f32) -> String {
    let s = secs.max(0.0) as u64;
    format!("{:02}:{:02}", s / 60, s % 60)
}
