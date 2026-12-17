use std::path::PathBuf;
use std::sync::mpsc;
use std::time::Duration;

use eframe::egui::{self, Align, Layout, RichText};

use crate::library::{self, Track};
use crate::player::Audio;
use crate::settings::{Settings, Theme};
use crate::theme;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Library,
    Settings,
}

pub struct MusicPlayerApp {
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

impl MusicPlayerApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let settings = Settings::load();
        theme::apply(&cc.egui_ctx, settings.theme);

        let folder_input = settings
            .music_folder
            .as_ref()
            .map(|p| p.display().to_string())
            .unwrap_or_default();

        let mut app = Self {
            settings,
            folder_input,
            page: Page::Library,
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
                self.audio.play_file(&track.path);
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
            self.audio.play_file(&track.path);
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

impl eframe::App for MusicPlayerApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();

        theme::apply(&ctx, self.settings.theme);
        self.poll_scan();

        if self.audio.finished() {
            self.play_next();
        }

        self.sidebar(ui);
        self.player_bar(ui);
        self.central(ui);

        ctx.request_repaint_after(Duration::from_millis(250));
    }
}

impl MusicPlayerApp {
    fn sidebar(&mut self, ui: &mut egui::Ui) {
        egui::Panel::left("sidebar")
            .resizable(false)
            .exact_size(184.0)
            .show(ui, |ui| {
                ui.add_space(14.0);
                ui.label(
                    RichText::new("music-player")
                        .size(20.0)
                        .strong()
                        .color(theme::ACCENT),
                );
                ui.add_space(18.0);

                for (page, label) in [(Page::Library, "Library"), (Page::Settings, "Settings")] {
                    if ui
                        .selectable_label(page == self.page, RichText::new(label).size(15.0))
                        .clicked()
                    {
                        self.page = page;
                    }
                }

                ui.add_space(16.0);
                ui.separator();
                ui.add_space(8.0);
                ui.label(
                    RichText::new(format!("{} tracks", self.library.len()))
                        .color(ui.visuals().weak_text_color()),
                );
                ui.label(
                    RichText::new(&self.status).color(ui.visuals().weak_text_color()),
                );
            });
    }

    fn player_bar(&mut self, ui: &mut egui::Ui) {
        egui::Panel::bottom("player")
            .resizable(false)
            .exact_size(92.0)
            .show(ui, |ui| {
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    // Now playing
                    ui.allocate_ui(egui::vec2(280.0, 64.0), |ui| {
                        ui.vertical_centered(|ui| {
                            if let Some(track) = self.current_track() {
                                let title = track.title.clone();
                                let artist = track.artist.clone();
                                ui.add(
                                    egui::Label::new(RichText::new(title).size(15.0).strong())
                                        .truncate(),
                                );
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(artist)
                                            .size(13.0)
                                            .color(ui.visuals().weak_text_color()),
                                    )
                                    .truncate(),
                                );
                            } else {
                                ui.add(
                                    egui::Label::new(
                                        RichText::new("Nothing playing")
                                            .color(ui.visuals().weak_text_color()),
                                    )
                                    .truncate(),
                                );
                            }
                        });
                    });

                    // Controls and seek bar
                    ui.vertical(|ui| {
                        ui.horizontal(|ui| {
                            ui.with_layout(
                                Layout::centered_and_justified(egui::Direction::LeftToRight),
                                |ui| {
                                    if ui.button("\u{23EE}").clicked() {
                                        self.play_prev();
                                    }
                                    let label = if self.audio.is_paused() {
                                        "\u{25B6}"
                                    } else {
                                        "\u{23F8}"
                                    };
                                    if ui.button(label).clicked() {
                                        self.audio.toggle_pause();
                                    }
                                    if ui.button("\u{23ED}").clicked() {
                                        self.play_next();
                                    }
                                },
                            );
                        });

                        let total = self
                            .current_track()
                            .map(|t| t.duration.as_secs_f32())
                            .unwrap_or(0.0);
                        let pos = self.audio.position().as_secs_f32();
                        let mut target = pos.clamp(0.0, total.max(0.0));
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(fmt_dur(pos)).monospace().size(12.0));
                            let slider = egui::Slider::new(&mut target, 0.0..=total.max(0.1))
                                .show_value(false);
                            if ui.add(slider).changed() {
                                self.audio.seek(Duration::from_secs_f32(target));
                            }
                            ui.label(RichText::new(fmt_dur(total)).monospace().size(12.0));
                        });
                    });

                    // Volume
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let slider =
                            egui::Slider::new(&mut self.settings.volume, 0.0..=1.0)
                                .show_value(false);
                        if ui.add(slider).changed() {
                            self.audio.set_volume(self.settings.volume);
                        }
                        ui.label("\u{1F50A}");
                    });
                });
            });
    }

    fn central(&mut self, ui: &mut egui::Ui) {
        egui::CentralPanel::default().show(ui, |ui| match self.page {
            Page::Library => self.library_page(ui),
            Page::Settings => self.settings_page(ui),
        });
    }

    fn library_page(&mut self, ui: &mut egui::Ui) {
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut self.search)
                    .hint_text("Search title, artist, album")
                    .desired_width(280.0),
            );
            if ui.button("Rescan").clicked() {
                self.start_scan();
            }
            if self.scanning {
                ui.spinner();
            }
        });
        ui.add_space(6.0);
        ui.separator();
        ui.add_space(6.0);

        if self.library.is_empty() {
            ui.vertical_centered(|ui| {
                ui.add_space(80.0);
                ui.label(RichText::new("No music loaded").size(20.0).strong());
                ui.add_space(6.0);
                ui.label("Add a music folder to get started.");
                ui.add_space(10.0);
                if ui.button("Open Settings").clicked() {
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

                    let row = {
                        let track = &self.library[index];
                        let icon = if is_current { "\u{266A}  " } else { "    " };
                        format!(
                            "{} {}  \u{00B7}  {}  \u{00B7}  {}  \u{00B7}  {}",
                            icon,
                            track.title,
                            track.artist,
                            track.album,
                            fmt_dur(track.duration.as_secs_f32())
                        )
                    };

                    let mut rich = RichText::new(row).size(14.0);
                    if is_current {
                        rich = rich.color(theme::ACCENT);
                    }

                    let response = ui.selectable_label(is_current || is_selected, rich);
                    if response.clicked() {
                        self.selected = Some(pos);
                    }
                    if response.double_clicked() {
                        self.play_at(pos);
                    }
                }
            });
    }

    fn settings_page(&mut self, ui: &mut egui::Ui) {
        ui.add_space(6.0);
        ui.heading("Settings");
        ui.add_space(12.0);

        ui.label(RichText::new("Music folder").strong());
        ui.horizontal(|ui| {
            let edit = egui::TextEdit::singleline(&mut self.folder_input)
                .hint_text("Choose a folder\u{2026}")
                .desired_width(360.0);
            let response = ui.add(edit);
            if ui.button("Browse\u{2026}").clicked() {
                if let Some(dir) = rfd::FileDialog::new().pick_folder() {
                    self.folder_input = dir.display().to_string();
                    self.apply_folder();
                }
            }
            if response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                self.apply_folder();
            }
        });
        ui.label(
            RichText::new("Audio files are scanned recursively (mp3, flac, wav, ogg, m4a, \u{2026}).")
                .size(12.0)
                .color(ui.visuals().weak_text_color()),
        );

        ui.add_space(16.0);
        ui.separator();
        ui.add_space(12.0);

        ui.label(RichText::new("Volume").strong());
        ui.horizontal(|ui| {
            ui.label("\u{1F50A}");
            let response = ui.add(egui::Slider::new(&mut self.settings.volume, 0.0..=1.0));
            if response.changed() {
                self.audio.set_volume(self.settings.volume);
                self.settings.save();
            }
        });

        ui.add_space(12.0);

        ui.label(RichText::new("Appearance").strong());
        ui.horizontal(|ui| {
            let dark = ui.selectable_value(&mut self.settings.theme, Theme::Dark, "Dark");
            let light = ui.selectable_value(&mut self.settings.theme, Theme::Light, "Light");
            if dark.changed() || light.changed() {
                self.settings.save();
            }
        });

        ui.add_space(20.0);

        ui.horizontal(|ui| {
            if ui.button("Rescan library").clicked() {
                self.start_scan();
            }
            if self.scanning {
                ui.spinner();
            }
            ui.label(
                RichText::new(&self.status).color(ui.visuals().weak_text_color()),
            );
        });
    }
}

fn fmt_dur(secs: f32) -> String {
    let s = secs.max(0.0) as u64;
    format!("{:02}:{:02}", s / 60, s % 60)
}
