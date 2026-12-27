//! The Settings window, in the shared Wiz settings layout.

use eframe::egui::{self, RichText};
use wiz_ui::settings::{SettingsPage, SettingsState, palette_card, settings_card, settings_view};
use wiz_ui::{Button, Icon, Notice, Product, text_edit};

use super::SpaceWizApp;

const AMBER: egui::Color32 = egui::Color32::from_rgb(244, 186, 114);

/// Pages in sidebar order. Keywords let the sidebar search find settings by
/// the words people use for them.
pub(crate) const PAGES: [SettingsPage<'static>; 3] = [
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
                        let mut removed = None;
                        if self.network_locations.locations().is_empty() {
                            ui.label(
                                RichText::new("No saved locations yet.")
                                    .color(wiz_ui::palette(ui.ctx()).muted),
                            );
                        }
                        for path in self.network_locations.locations() {
                            ui.horizontal(|ui| {
                                if ui.add(Button::quiet(Icon::Trash, "Remove")).clicked() {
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
            "appearance" => {
                palette_card(ui, Product::SpaceWiz);
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::PAGES;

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
        assert_eq!(find(""), ["startup", "network", "appearance"]);
        assert_eq!(find("theme"), ["appearance"]);
    }
}
