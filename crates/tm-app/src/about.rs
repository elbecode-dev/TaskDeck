//! The "About" dialog and the sidebar entry that opens it.

use eframe::egui::{self, Id, Key, RichText, vec2};
use tm_core::i18n::{self, K};

use crate::app::TaskManApp;
use crate::app_ui::{capture_focus, consume_dialog_keys_tab_through, restore_focus};
use crate::theme::{self, font_semibold};

const PROJECT_URL: &str = "https://github.com/elbecode-dev/TaskDeck";
/// The project TaskDeck is a fork of.
const UPSTREAM_URL: &str = "https://github.com/aufkrawall/taskman";
/// The release of it the fork started from.
const UPSTREAM_VERSION: &str = "0.1.49";
const AUTHOR_MAIL: &str = "hallo@elbecode.dev";
const WEBSITE_URL: &str = "https://www.elbecode.dev";
/// The author's page, which lists the other public projects.
const PROFILE_URL: &str = "https://github.com/elbecode-dev";
const LICENSE_TEXT: &str = include_str!("../../../LICENSE");

/// The program's icon, 64 by 64 pixels of unmultiplied RGBA.
const ICON: &[u8] = include_bytes!("../assets/icon_64.raw");

/// The sidebar entry's id.
pub fn item_id() -> Id {
    Id::unique("tm-sidebar-about")
}

pub fn dialog(app: &mut TaskManApp, ctx: &egui::Context) {
    let restore_id = Id::unique("about-dialog-restore-focus");
    let license_id = Id::unique("about-license-open");
    let first = ctx
        .data(|data| data.get_temp::<Option<Id>>(restore_id))
        .is_none();
    if first {
        let captured = capture_focus(ctx);
        ctx.data_mut(|data| data.insert_temp(restore_id, captured));
    }
    // Esc always closes; Enter only while no control holds the focus.
    let keys = consume_dialog_keys_tab_through(ctx, false);
    let mut close = keys.escape || keys.enter;
    let mut open = true;
    let title = format!("{} {}", i18n::tr(K::AboutHeading), tm_core::app_name());
    egui::Window::new(title)
        .id(Id::unique("about-dialog"))
        .modal(true)
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .show(ctx, |ui| {
            ui.set_width(420.0);
            contents(app, ui, license_id);
            ui.add_space(12.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let button = ui.button(i18n::tr(K::Close));
                if first {
                    button.request_focus();
                }
                close |= button.clicked();
            });
        });
    if !open || close {
        let saved = ctx
            .data_mut(|data| data.remove_temp::<Option<Id>>(restore_id))
            .flatten();
        ctx.data_mut(|data| data.remove_temp::<bool>(license_id));
        restore_focus(ctx, saved);
        app.show_about = false;
    }
}

fn contents(app: &mut TaskManApp, ui: &mut egui::Ui, license_id: Id) {
    let pal = theme::palette(ui);
    let small = |text: &str| RichText::new(text).size(11.5).color(pal.text_dim);

    ui.horizontal(|ui| {
        ui.add(egui::Image::new(&icon_texture(ui)).fit_to_exact_size(vec2(64.0, 64.0)));
        ui.add_space(8.0);
        ui.vertical(|ui| {
            ui.label(RichText::new(tm_core::app_name()).font(font_semibold(22.0)));
            let version = i18n::trf(K::AboutVersion, &[env!("CARGO_PKG_VERSION")]);
            ui.label(RichText::new(version).color(pal.accent));
            ui.label(small(i18n::tr(K::AboutTagline)));
        });
    });
    ui.add_space(10.0);
    ui.label(i18n::trf(K::AboutForkOf, &[UPSTREAM_VERSION]));
    ui.add_space(4.0);
    ui.label(small(i18n::tr(K::AboutMadeBy)));
    ui.label(small(AUTHOR_MAIL));

    ui.add_space(12.0);
    let projects = egui::Button::new(i18n::tr(K::AboutProjects));
    if ui
        .add_sized(vec2(ui.available_width(), 30.0), projects)
        .on_hover_text(PROFILE_URL)
        .clicked()
    {
        open_url(app, ui, PROFILE_URL);
    }

    ui.add_space(8.0);
    let mut license_open = ui.data(|data| data.get_temp(license_id)).unwrap_or(false);
    ui.horizontal(|ui| {
        if ui.button("Website").on_hover_text(WEBSITE_URL).clicked() {
            open_url(app, ui, WEBSITE_URL);
        }
        if ui.button("GitHub").on_hover_text(PROJECT_URL).clicked() {
            open_url(app, ui, PROJECT_URL);
        }
        if ui
            .button(i18n::tr(K::AboutOriginal))
            .on_hover_text(UPSTREAM_URL)
            .clicked()
        {
            open_url(app, ui, UPSTREAM_URL);
        }
        if ui
            .add(egui::Button::new(i18n::tr(K::AboutShowLicense)).selected(license_open))
            .clicked()
        {
            license_open = !license_open;
            ui.data_mut(|data| data.insert_temp(license_id, license_open));
        }
    });
    if license_open {
        ui.add_space(6.0);
        egui::ScrollArea::vertical()
            .max_height(170.0)
            .show(ui, |ui| ui.label(small(&unwrap_lines(LICENSE_TEXT))));
    }

    ui.add_space(10.0);
    ui.separator();
    ui.label(small(&format!(
        "© 2026 aufkrawall, Christian (elbecode-dev) · {}",
        i18n::tr(K::AboutLicense)
    )));
    ui.label(small(i18n::tr(K::AboutComponents)));
}

fn open_url(app: &mut TaskManApp, ui: &egui::Ui, url: &'static str) {
    let actions = app.actions.clone();
    app.run_shell_action(ui.ctx(), move || actions.open_url(url));
}

fn icon_texture(ui: &egui::Ui) -> egui::TextureHandle {
    let id = Id::unique("about-icon");
    if let Some(texture) = ui.data(|data| data.get_temp::<egui::TextureHandle>(id)) {
        return texture;
    }
    let image = egui::ColorImage::from_rgba_unmultiplied([64, 64], ICON);
    let texture = ui
        .ctx()
        .load_texture("about-icon", image, egui::TextureOptions::LINEAR);
    ui.data_mut(|data| data.insert_temp(id, texture.clone()));
    texture
}

/// Join the hard-wrapped lines of each paragraph, so that the text wraps at
/// the width it is shown in.
fn unwrap_lines(text: &str) -> String {
    let text = text.replace("\r\n", "\n");
    let paragraphs = text.trim().split("\n\n");
    paragraphs
        .map(|paragraph| paragraph.replace('\n', " "))
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// The sidebar entry, above "Settings". The arrow keys reach it as part of the
/// page list; Tab treats it like any other entry and goes on to the settings.
pub fn sidebar_item(app: &mut TaskManApp, ui: &mut egui::Ui, pal: &theme::Palette) {
    let collapsed = app.shared.settings.sidebar_collapsed;
    let id = item_id();
    if ui.ctx().memory(|memory| memory.has_focus(id)) {
        let pressed = |ui: &egui::Ui, key: Key, shift: bool| {
            ui.input(|input| {
                input.key_pressed(key)
                    && input.modifiers.shift == shift
                    && !input.modifiers.ctrl
                    && !input.modifiers.alt
            })
        };
        let last_tab = crate::app::Tab::ALL[crate::app::Tab::ALL.len() - 1];
        let settings = Id::unique("tm-sidebar-settings");
        let current = Id::unique(("tm-sidebar-tab", app.tab.key()));
        let moves = [
            (
                Key::ArrowUp,
                false,
                Id::unique(("tm-sidebar-tab", last_tab.key())),
            ),
            (Key::ArrowDown, false, settings),
            (Key::Tab, false, settings),
            (Key::Tab, true, current),
        ];
        for (key, shift, target) in moves {
            if !pressed(ui, key, shift) {
                continue;
            }
            if key == Key::ArrowUp {
                app.tab = last_tab;
            }
            ui.ctx().memory_mut(|memory| {
                memory.request_focus(target);
                memory.move_focus(egui::FocusDirection::None);
            });
            let modifiers = if shift {
                egui::Modifiers::SHIFT
            } else {
                egui::Modifiers::NONE
            };
            ui.input_mut(|input| input.consume_key(modifiers, key));
            break;
        }
    }
    let response = crate::app_ui::nav_item(
        ui,
        pal,
        id,
        crate::icons::Icon::Info,
        i18n::tr(K::AboutHeading),
        false,
        collapsed,
        true,
    );
    if response.has_focus() {
        ui.ctx().memory_mut(|memory| {
            memory.set_focus_lock_filter(
                response.id,
                egui::EventFilter {
                    tab: true,
                    vertical_arrows: true,
                    horizontal_arrows: true,
                    ..Default::default()
                },
            );
        });
    }
    let activate = response.clicked()
        || (response.has_focus()
            && ui.input(|input| {
                (input.key_pressed(Key::Enter) || input.key_pressed(Key::Space))
                    && !input.modifiers.any()
            }));
    if activate {
        app.show_about = true;
        ui.ctx()
            .memory_mut(|memory| memory.move_focus(egui::FocusDirection::None));
        ui.input_mut(|input| {
            input.consume_key(Default::default(), Key::Enter);
            input.consume_key(Default::default(), Key::Space);
        });
    }
    if collapsed && response.hovered() {
        response.on_hover_text(i18n::tr(K::AboutHeading));
    }
}
