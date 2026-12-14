use std::fs;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

use eframe::egui::{self, RichText};
use wiz_ui::settings::{SettingsPage, SettingsState, settings_card, settings_view};

use crate::settings::{config_directory, local_file_options, replace_file, require_regular_file};

use super::SpaceWizApp;

const REFRESH_FILE: &str = "automatic-refresh-v1.txt";
const AMBER: egui::Color32 = egui::Color32::from_rgb(244, 186, 114);

const PAGES: [SettingsPage<'static>; 3] = [
    SettingsPage {
        id: "startup",
        title: "Startup",
        keywords: &["remember", "last scan", "resume", "reopen", "launch"],
    },
    SettingsPage {
        id: "network",
        title: "Network locations",
        keywords: &[
            "share", "smb", "nas", "unc", "mapped", "drive", "saved", "remove",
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
];

#[derive(Default)]
pub(super) struct SettingsWindow {
    nav: SettingsState,
    network_input: String,
    network_error: Option<String>,
}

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
        if let Some(directory) = &preference.directory {
            match read_refresh(&directory.join(REFRESH_FILE)) {
                Ok(enabled) => preference.enabled = enabled,
                Err(error) => {
                    preference.notice = Some(format!("Could not load automatic refresh: {error}"))
                }
            }
        } else {
            preference.notice = Some("The user configuration folder could not be found.".into());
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
        let saved = fs::create_dir_all(directory).and_then(|()| {
            replace_file(&directory.join(REFRESH_FILE), |file| {
                file.write_all(if enabled { b"enabled\n" } else { b"disabled\n" })
            })
        });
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
    pub(super) fn can_open_settings(&self) -> bool {
        self.settings_window.is_none()
            && self.network_draft.is_none()
            && self.picker.is_none()
            && !self.show_scan_dialog
            && !self.finder.is_open()
    }

    pub(super) fn show_settings(&mut self, ctx: &egui::Context) {
        let Some(mut window) = self.settings_window.take() else {
            return;
        };
        let screen = ctx.content_rect();
        let size = (screen.size() - egui::vec2(56.0, 56.0))
            .min(egui::vec2(820.0, 560.0))
            .max(egui::Vec2::ZERO);
        let close = egui::Modal::new(egui::Id::new("spacewiz_settings"))
            .frame(egui::Frame::popup(&ctx.global_style()).inner_margin(egui::Margin::same(18)))
            .show(ctx, |ui| {
                ui.set_width(size.x);
                ui.set_height(size.y);
                let close = ui
                    .horizontal(|ui| {
                        ui.label(RichText::new("Settings").size(22.0).strong());
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.button("Close").clicked()
                        })
                        .inner
                    })
                    .inner;
                ui.separator();
                ui.add_space(4.0);
                let height = ui.available_height();
                ui.allocate_ui_with_layout(
                    egui::vec2(ui.available_width(), height),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        let SettingsWindow {
                            nav,
                            network_input,
                            network_error,
                        } = &mut window;
                        settings_view(ui, nav, &PAGES, |ui, page| match page {
                            "startup" => self.startup_page(ui),
                            "network" => self.network_page(ui, network_input, network_error),
                            "advanced" => self.advanced_page(ui),
                            _ => (),
                        });
                    },
                );
                close
            });
        if !close.inner && !close.should_close() {
            self.settings_window = Some(window);
        }
    }

    fn startup_page(&mut self, ui: &mut egui::Ui) {
        settings_card(
            ui,
            "Last scan",
            Some("Reopen the most recent scan when SpaceWiz starts."),
            |ui| {
                let mut remember = self.scan_resume.enabled();
                if ui
                    .add_enabled(
                        self.scan_resume.available(),
                        egui::Checkbox::new(&mut remember, "Remember last scan on startup"),
                    )
                    .on_hover_text("Turn this off to forget the saved location.")
                    .changed()
                {
                    self.scan_resume.set_enabled(remember);
                }
                if let Some(message) = self.scan_resume.notice() {
                    ui.colored_label(AMBER, message);
                }
            },
        );
    }

    fn network_page(&mut self, ui: &mut egui::Ui, input: &mut String, error: &mut Option<String>) {
        settings_card(
            ui,
            "Saved network locations",
            Some("Saved shares and mapped drives appear under Network drives."),
            |ui| {
                if self.startup_settings_loading.is_some() {
                    ui.weak("Loading saved network locations…");
                    return;
                }
                if self.network_locations.locations().is_empty() {
                    ui.weak("No saved network locations.");
                }
                let mut remove = None;
                for path in self.network_locations.locations() {
                    let label = path.display().to_string();
                    ui.horizontal(|ui| {
                        let button = ui
                            .small_button("Remove")
                            .on_hover_text(format!("Remove {label}"));
                        button.widget_info(|| {
                            egui::WidgetInfo::labeled(
                                egui::WidgetType::Button,
                                true,
                                format!("Remove {label}"),
                            )
                        });
                        if button.clicked() {
                            remove = Some(path.clone());
                        }
                        ui.add(egui::Label::new(&label).truncate())
                            .on_hover_text(&label);
                    });
                }
                if let Some(path) = remove {
                    *error = self.network_locations.remove(&path).err();
                    if error.is_none() {
                        self.network_notice = None;
                        self.refresh_network_drives();
                    }
                }
                ui.add_space(6.0);
                ui.label("Network path");
                ui.horizontal(|ui| {
                    let hint = if cfg!(windows) {
                        r"\\server\share"
                    } else {
                        "/Volumes/Share or /mnt/share"
                    };
                    let field = wiz_ui::text_edit(ui, input)
                        .hint_text(hint)
                        .desired_width((ui.available_width() - 60.0).max(0.0))
                        .show(ui)
                        .response;
                    field.widget_info(|| {
                        egui::WidgetInfo::labeled(egui::WidgetType::TextEdit, true, "Network path")
                    });
                    let requested = input.trim();
                    let submitted = field.lost_focus()
                        && ui.input(|events| events.key_pressed(egui::Key::Enter));
                    if (ui
                        .add_enabled(!requested.is_empty(), egui::Button::new("Add"))
                        .clicked()
                        || submitted)
                        && !requested.is_empty()
                    {
                        *error = self.network_locations.add(requested).err();
                        if error.is_none() {
                            input.clear();
                            self.network_notice = None;
                            self.refresh_network_drives();
                        }
                    }
                });
                if let Some(message) = error
                    .as_deref()
                    .or(self.network_notice.as_deref())
                    .or(self.network_locations.warning())
                {
                    ui.colored_label(AMBER, message);
                }
            },
        );
    }

    fn advanced_page(&mut self, ui: &mut egui::Ui) {
        settings_card(
            ui,
            "Scan updates",
            Some("Keep an open scan current as files change. Use F5 to refresh manually."),
            |ui| {
                let mut enabled = self.refresh_preference.enabled();
                if ui
                    .add_enabled(
                        self.refresh_preference.directory.is_some(),
                        egui::Checkbox::new(&mut enabled, "Refresh scans automatically"),
                    )
                    .changed()
                    && self.refresh_preference.set_enabled(enabled)
                    && !enabled
                {
                    self.stop_automatic_refresh();
                }
                if self.startup_settings_loading.is_some() {
                    ui.weak("Loading automatic refresh preference…");
                } else if let Some(message) = &self.refresh_preference.notice {
                    ui.colored_label(AMBER, message);
                } else if self.refresh_preference.directory.is_none() {
                    ui.weak("Automatic refresh preference is unavailable.");
                }
                ui.weak("Turning this back on takes effect when you start or refresh a scan.");
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scanner::ScanHandle;

    #[test]
    fn searches_for_settings_by_title_and_keywords() {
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
        assert_eq!(find(""), ["startup", "network", "advanced"]);
        assert!(find("theme").is_empty());
    }

    #[test]
    fn compact_settings_takes_focus_and_keeps_explorer_shortcuts_paused() {
        let ctx = egui::Context::default();
        let mut app = SpaceWizApp::build(&ctx);
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
        let scan = ScanHandle::start(path.clone(), Default::default());
        scan.wait();
        app.set_scan(path, scan);
        let mut frame = eframe::Frame::_new_kittest();
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(640.0, 480.0));
        let mut draw = |app: &mut SpaceWizApp, modifiers, events| {
            ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(screen),
                    modifiers,
                    events,
                    ..Default::default()
                },
                |ui| eframe::App::ui(app, ui, &mut frame),
            )
        };
        let key = |key, modifiers| egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        };
        let command = egui::Modifiers::COMMAND;
        draw(&mut app, command, vec![key(egui::Key::Comma, command)]);
        assert!(app.settings_window.is_some());
        let output = draw(&mut app, command, vec![key(egui::Key::F, command)]);
        for expected in ["Settings", "Network locations", "Advanced", "Close"] {
            assert!(
                output.shapes.iter().any(|shape| {
                    let egui::epaint::Shape::Text(label) = &shape.shape else {
                        return false;
                    };
                    let center = label.pos + label.galley.rect.center().to_vec2();
                    label.galley.text() == expected
                        && shape.clip_rect.contains(center)
                        && screen.contains(center)
                }),
                "{expected} should be visible"
            );
        }
        assert!(ctx.memory(|memory| memory.focused()).is_some());
        assert!(!app.focus_filter);
        for shortcut in [egui::Key::K, egui::Key::O] {
            draw(&mut app, command, vec![key(shortcut, command)]);
        }
        assert!(!app.finder.is_open());
        assert!(!app.show_scan_dialog);
        let no_modifier = egui::Modifiers::NONE;
        draw(
            &mut app,
            no_modifier,
            vec![key(egui::Key::Escape, no_modifier)],
        );
        assert!(app.settings_window.is_none());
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
}
