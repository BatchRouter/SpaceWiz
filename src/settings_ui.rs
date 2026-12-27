//! The Settings window, in the shared Wiz settings layout.

use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};

use eframe::egui::{self, RichText};
use wiz_ui::settings::{SettingsPage, SettingsState, palette_card, settings_card, settings_view};
use wiz_ui::{Button, Icon, Notice, Product, text_edit};

use super::SpaceWizApp;
use crate::settings::{config_directory, local_file_options, require_regular_file};

const REFRESH_FILE: &str = "automatic-refresh-v1.txt";

const AMBER: egui::Color32 = egui::Color32::from_rgb(244, 186, 114);

/// Pages in sidebar order. Keywords let the sidebar search find settings by
/// the words people use for them.
pub(crate) const PAGES: [SettingsPage<'static>; 4] = [
    SettingsPage {
        id: "startup",
        title: "Startup",
        keywords: &["remember", "last scan", "resume", "reopen", "launch"],
    },
    SettingsPage {
        id: "network",
        title: "Network locations",
        keywords: &[
            "share",
            "smb",
            "nas",
            "unc",
            "mapped",
            "network drive",
            "saved",
            "remove",
        ],
    },
    SettingsPage {
        id: "advanced",
        title: "Advanced",
        keywords: &[
            "refresh",
            "scan updates",
            "automatic",
            "watch",
            "poll",
            "background",
        ],
    },
    SettingsPage {
        id: "appearance",
        title: "Appearance",
        keywords: &["theme", "palette", "colors", "colours", "shellwiz"],
    },
];

/// State of an open Settings window.
#[derive(Default)]
pub(crate) struct SettingsWindow {
    nav: SettingsState,
    fields: Fields,
}

#[derive(Default)]
struct Fields {
    network_input: String,
    network_error: Option<String>,
}

/// Whether open scans follow changes on disk. On until someone turns it off.
pub(super) struct RefreshPreference {
    enabled: bool,
    directory: Option<PathBuf>,
    notice: Option<String>,
}

impl Default for RefreshPreference {
    fn default() -> Self {
        Self {
            enabled: true,
            directory: None,
            notice: None,
        }
    }
}

impl RefreshPreference {
    pub(super) fn load() -> Self {
        Self::load_from(config_directory())
    }

    fn load_from(directory: Option<PathBuf>) -> Self {
        let mut preference = Self {
            directory,
            ..Self::default()
        };
        match &preference.directory {
            Some(directory) => match read_refresh(&directory.join(REFRESH_FILE)) {
                Ok(enabled) => preference.enabled = enabled,
                Err(error) => {
                    preference.notice = Some(format!("Could not load automatic refresh: {error}"));
                }
            },
            None => {
                preference.notice =
                    Some("The user configuration folder could not be found.".into());
            }
        }
        preference
    }

    pub(super) fn enabled(&self) -> bool {
        self.enabled
    }

    fn set_enabled(&mut self, enabled: bool) -> bool {
        let Some(directory) = &self.directory else {
            return false;
        };
        let contents: &[u8] = if enabled { b"enabled\n" } else { b"disabled\n" };
        let saved = fs::create_dir_all(directory)
            .and_then(|()| wiz_base::save::replace(&directory.join(REFRESH_FILE), contents));
        match saved {
            Ok(()) => {
                self.enabled = enabled;
                self.notice = None;
                true
            }
            Err(error) => {
                self.notice = Some(format!("Could not save automatic refresh: {error}"));
                false
            }
        }
    }
}

fn read_refresh(path: &Path) -> io::Result<bool> {
    let file = match local_file_options().open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(true),
        Err(error) => return Err(error),
    };
    require_regular_file(&file)?;
    let mut value = Vec::new();
    file.take(16).read_to_end(&mut value)?;
    match value.as_slice() {
        b"enabled\n" => Ok(true),
        b"disabled\n" => Ok(false),
        _ => Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "invalid refresh preference",
        )),
    }
}

impl SpaceWizApp {
    pub(crate) fn settings_window(&mut self, ctx: &egui::Context) {
        let Some(mut window) = self.settings.take() else {
            return;
        };
        let close = wiz_ui::settings::SettingsWindow::new()
            .size(820.0, 560.0)
            .footer("Changes apply right away.")
            .show(ctx, |ui| {
                let fields = &mut window.fields;
                settings_view(ui, &mut window.nav, &PAGES, |ui, page| {
                    self.settings_page(ui, fields, page);
                });
            });
        if !close {
            self.settings = Some(window);
        }
    }

    fn settings_page(&mut self, ui: &mut egui::Ui, window: &mut Fields, page: &str) {
        match page {
            "startup" => {
                settings_card(
                    ui,
                    "Remember last scan",
                    Some("Reopens the last scanned location when SpaceWiz starts."),
                    |ui| {
                        let mut remember = self.scan_resume.enabled();
                        if ui
                            .add_enabled_ui(self.scan_resume.available(), |ui| {
                                wiz_ui::switch(ui, &mut remember, "Remember last scan on startup")
                            })
                            .inner
                            .on_hover_text("Turn this off to forget the saved location.")
                            .changed()
                        {
                            self.scan_resume.set_enabled(remember);
                        }
                        if let Some(message) = self.scan_resume.notice() {
                            Notice::warning(message).show(ui);
                        }
                    },
                );
            }
            "network" => {
                settings_card(
                    ui,
                    "Saved network locations",
                    Some(
                        "Shares listed under Network drives on the start screen. Mapped drives appear there on their own.",
                    ),
                    |ui| {
                        if self.startup_settings_loading.is_some() {
                            ui.label(
                                RichText::new("Loading saved network locations…")
                                    .color(wiz_ui::palette(ui.ctx()).muted),
                            );
                            return;
                        }
                        let mut removed = None;
                        if self.network_locations.locations().is_empty() {
                            ui.label(
                                RichText::new("No saved locations yet.")
                                    .color(wiz_ui::palette(ui.ctx()).muted),
                            );
                        }
                        for path in self.network_locations.locations() {
                            ui.horizontal(|ui| {
                                if ui
                                    .add(Button::quiet(Icon::Trash, "Remove"))
                                    .on_hover_text(format!("Remove {}", path.display()))
                                    .clicked()
                                {
                                    removed = Some(path.clone());
                                }
                                ui.add(egui::Label::new(path.display().to_string()).truncate());
                            });
                        }
                        if let Some(path) = removed {
                            self.network_notice = self.network_locations.remove(&path).err();
                            if self.network_notice.is_none() {
                                self.refresh_network_drives();
                            }
                        }
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            let hint = if cfg!(windows) {
                                r"\\server\share"
                            } else {
                                "/Volumes/Share or /mnt/share"
                            };
                            let field = text_edit(ui, &mut window.network_input)
                                .hint_text(hint)
                                .desired_width((ui.available_width() - 70.0).max(120.0))
                                .show(ui)
                                .response;
                            let submitted = field.lost_focus()
                                && ui.input(|input| input.key_pressed(egui::Key::Enter));
                            let text = window.network_input.trim().to_owned();
                            if (ui
                                .add_enabled(!text.is_empty(), Button::secondary(Icon::Plus, "Add"))
                                .clicked()
                                || submitted)
                                && !text.is_empty()
                            {
                                match self.network_locations.add(&text) {
                                    Ok(()) => {
                                        window.network_input.clear();
                                        window.network_error = None;
                                        self.refresh_network_drives();
                                    }
                                    Err(error) => window.network_error = Some(error),
                                }
                            }
                        });
                        if let Some(message) = window
                            .network_error
                            .as_deref()
                            .or(self.network_notice.as_deref())
                            .or(self.network_locations.warning())
                        {
                            ui.colored_label(AMBER, message);
                        }
                    },
                );
            }
            "advanced" => self.advanced_page(ui),
            "appearance" => {
                palette_card(ui, Product::SpaceWiz);
            }
            _ => {}
        }
    }

    fn advanced_page(&mut self, ui: &mut egui::Ui) {
        settings_card(
            ui,
            "Scan updates",
            Some("Keeps an open scan current as files change. Press F5 to refresh it yourself."),
            |ui| {
                let loading = self.startup_settings_loading.is_some();
                let available = !loading && self.refresh_preference.directory.is_some();
                let mut enabled = self.refresh_preference.enabled();
                if ui
                    .add_enabled_ui(available, |ui| {
                        wiz_ui::switch(ui, &mut enabled, "Refresh scans automatically")
                    })
                    .inner
                    .changed()
                    && self.refresh_preference.set_enabled(enabled)
                    && !enabled
                {
                    self.stop_automatic_refresh();
                }
                if loading {
                    ui.label(
                        RichText::new("Loading the saved choice…")
                            .color(wiz_ui::palette(ui.ctx()).muted),
                    );
                } else if let Some(message) = &self.refresh_preference.notice {
                    Notice::warning(message).show(ui);
                }
                ui.label(
                    RichText::new("Turning it on takes effect with the next scan or refresh.")
                        .small()
                        .color(wiz_ui::palette(ui.ctx()).muted),
                );
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::{Fields, PAGES, RefreshPreference, SettingsState, SettingsWindow, SpaceWizApp};
    use eframe::egui;
    use std::fs;

    #[test]
    fn sidebar_search_finds_pages_by_the_words_people_use() {
        let find = |query: &str| -> Vec<&str> {
            PAGES
                .iter()
                .filter(|page| page.matches(query))
                .map(|page| page.id)
                .collect()
        };
        assert_eq!(find("smb"), ["network"]);
        assert_eq!(find("last scan"), ["startup"]);
        assert_eq!(find("automatic watch"), ["advanced"]);
        assert_eq!(find(""), ["startup", "network", "advanced", "appearance"]);
        assert_eq!(find("theme"), ["appearance"]);
    }

    #[test]
    fn saves_refresh_preference_and_skips_watchers_on_new_scans() {
        let serial = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root =
            std::env::temp_dir().join(format!("spacewiz-refresh-{}-{serial}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let location = root.join("scan");
        fs::create_dir(&location).unwrap();
        let directory = root.join("settings");
        let mut preference = RefreshPreference::load_from(Some(directory.clone()));
        assert!(preference.enabled());
        assert!(preference.set_enabled(false));
        {
            let ctx = egui::Context::default();
            let mut app = SpaceWizApp::build(&ctx);
            app.refresh_preference = RefreshPreference::load_from(Some(directory.clone()));
            assert!(!app.refresh_preference.enabled());
            app.begin_scan(location);
            assert!(app.scan.is_some());
            assert!(app.watch.is_none());
            assert!(app.refresh_preference.set_enabled(true));
            app.scan.as_ref().unwrap().wait();
        }
        assert!(RefreshPreference::load_from(Some(directory)).enabled());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn the_new_controls_are_drawn_on_their_pages() {
        let ctx = egui::Context::default();
        let mut app = SpaceWizApp::build(&ctx);
        let (_sender, receiver) = std::sync::mpsc::channel();
        app.startup_settings_loading = Some(receiver);
        for (page, expected) in [
            ("advanced", "Refresh scans automatically"),
            ("network", "Loading saved network locations…"),
        ] {
            app.settings = Some(SettingsWindow {
                nav: SettingsState::on_page(page),
                fields: Fields::default(),
            });
            let mut drawn = false;
            for _ in 0..3 {
                let input = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(900.0, 640.0),
                    )),
                    ..Default::default()
                };
                let output = ctx.run_ui(input, |ui| app.settings_window(ui.ctx()));
                drawn |= output.shapes.iter().any(|shape| {
                    matches!(&shape.shape, egui::epaint::Shape::Text(text)
                        if text.galley.text() == expected)
                });
            }
            assert!(drawn, "{expected}");
        }
    }
}
