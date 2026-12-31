//! The name the user gives the program: shown beside the sidebar's menu
//! button, changed there, from the title bar or in the settings.

use eframe::egui::{self, Key, Pos2, Rect, Sense, Stroke, vec2};
use tm_core::app_name::MAX_LEN;
use tm_core::i18n::{self, K};

use crate::app::TaskManApp;
use crate::app_ui::{capture_focus, restore_focus};
use crate::theme::{Palette, font_semibold};
use crate::widgets::menu;

const PENCIL: f32 = 22.0;

impl TaskManApp {
    /// Take a name as typed; an empty one restores the default.
    pub fn set_custom_name(&mut self, ctx: &egui::Context, raw: &str) {
        let name = tm_core::app_name::sanitize(raw);
        if name != self.shared.settings.custom_name {
            self.shared.settings.custom_name = name;
            self.apply_custom_name(ctx);
            self.save_settings();
        }
    }

    /// Carry the stored name to the window title and the start menu entry.
    pub fn apply_custom_name(&mut self, ctx: &egui::Context) {
        let name = &self.shared.settings.custom_name;
        tm_core::app_name::set_custom(name);
        ctx.send_viewport_cmd(egui::ViewportCommand::Title(
            i18n::tr(K::WindowTitle).to_string(),
        ));
        if let Err(error) = self.actions.set_launcher_name(name) {
            tracing::warn!(%error, "could not rename the start menu entry");
            self.shared
                .toast(i18n::trf(K::ErrMsg, &[&error.to_string()]));
        }
    }

    pub fn open_rename_dialog(&mut self) {
        self.rename_dialog = Some(self.shared.settings.custom_name.clone());
    }
}

/// Entries of the menu on the name and on the title bar.
pub fn menu_items(app: &mut TaskManApp, ui: &mut egui::Ui) {
    if menu::item(ui, i18n::tr(K::RenameMenu)).clicked() {
        app.open_rename_dialog();
    }
    let renamed = !app.shared.settings.custom_name.is_empty();
    if menu::item_enabled(ui, i18n::tr(K::ResetName), renamed).clicked() {
        let ctx = ui.ctx().clone();
        app.set_custom_name(&ctx, "");
    }
}

/// The name, filling the rest of the sidebar's first line. A pencil beside it
/// shows while the pointer is there.
pub fn sidebar_title(app: &mut TaskManApp, ui: &mut egui::Ui, pal: &Palette) {
    let room = ui.available_width();
    if room < PENCIL * 3.0 {
        return;
    }
    let (row, _) = ui.allocate_exact_size(vec2(room, 32.0), Sense::hover());
    let mut job = egui::text::LayoutJob::simple_singleline(
        tm_core::app_name().to_string(),
        font_semibold(15.0),
        pal.text,
    );
    job.wrap = egui::text::TextWrapping::truncate_at_width(room - PENCIL - 8.0);
    let galley = ui.painter().layout_job(job);
    let text = Rect::from_min_size(
        Pos2::new(row.left() + 4.0, row.center().y - galley.size().y / 2.0),
        galley.size(),
    );
    ui.painter().galley(text.min, galley, pal.text);
    let name = ui.interact(text, egui::Id::unique("tm-app-name"), Sense::CLICK);
    menu::context_menu(&name, |ui| menu_items(app, ui));
    name.on_hover_text(i18n::tr(K::AppNameCustomize));

    if !ui.rect_contains_pointer(row) {
        return;
    }
    let rect = Rect::from_center_size(
        Pos2::new(text.right() + 4.0 + PENCIL / 2.0, row.center().y),
        vec2(PENCIL, PENCIL),
    );
    let pencil = ui.interact(rect, egui::Id::unique("tm-app-name-pencil"), Sense::CLICK);
    pencil.widget_info(|| {
        egui::WidgetInfo::labeled(egui::Role::Button, true, i18n::tr(K::RenameMenu))
    });
    let color = if pencil.hovered() {
        ui.painter().rect_filled(rect, 6.0, pal.glass);
        pal.text
    } else {
        pal.text_dim
    };
    let stroke = Stroke::new(1.2, color);
    let at = |x: f32, y: f32| rect.center() + vec2(x, y);
    ui.painter().add(egui::Shape::closed_line(
        vec![
            at(-5.5, 5.5),
            at(-4.7, 2.2),
            at(3.0, -5.5),
            at(5.5, -3.0),
            at(-2.2, 4.7),
        ],
        stroke,
    ));
    ui.painter()
        .line_segment([at(1.5, -4.0), at(4.0, -1.5)], stroke);
    if pencil.clicked() {
        app.open_rename_dialog();
    }
}

/// "Application name" in the settings. A typed name applies on Enter, on
/// leaving the field and when the dialog closes.
pub fn settings_row(app: &mut TaskManApp, ui: &mut egui::Ui) {
    let ctx = ui.ctx().clone();
    let mut draft = app
        .name_draft
        .take()
        .unwrap_or_else(|| app.shared.settings.custom_name.clone());
    ui.label(i18n::tr(K::AppNameLabel));
    ui.horizontal(|ui| {
        let field = ui.add(
            egui::TextEdit::singleline(&mut draft)
                .id(egui::Id::unique("settings-app-name"))
                .margin(crate::theme::FIELD_MARGIN)
                .char_limit(MAX_LEN)
                .hint_text(tm_core::APP_NAME)
                .desired_width(250.0),
        );
        let renamed = !draft.is_empty() || !app.shared.settings.custom_name.is_empty();
        let reset = ui.add_enabled(renamed, egui::Button::new(i18n::tr(K::Reset)));
        if reset.clicked() {
            app.set_custom_name(&ctx, "");
            draft.clear();
        } else if field.lost_focus() {
            app.set_custom_name(&ctx, &draft);
            draft.clone_from(&app.shared.settings.custom_name);
        }
        // Kept only while being typed, so that a change made elsewhere shows.
        if field.has_focus() {
            app.name_draft = Some(draft);
        }
    });
}

/// The small dialog behind "Rename…".
pub fn dialog(app: &mut TaskManApp, ctx: &egui::Context) {
    let Some(mut draft) = app.rename_dialog.take() else {
        return;
    };
    let restore_id = egui::Id::unique("rename-dialog-restore-focus");
    let first = ctx
        .data(|data| data.get_temp::<Option<egui::Id>>(restore_id))
        .is_none();
    if first {
        let captured = capture_focus(ctx);
        ctx.data_mut(|data| data.insert_temp(restore_id, captured));
    }
    // `Some(Some(name))` renames, `Some(None)` leaves the name as it is.
    let mut outcome: Option<Option<String>> = ctx
        .input_mut(|input| input.consume_key(Default::default(), Key::Escape))
        .then_some(None);
    let mut open = true;
    egui::Window::new(i18n::tr(K::RenameTitle))
        .id(egui::Id::unique("rename-dialog"))
        .modal(true)
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, [0.0, -40.0])
        .show(ctx, |ui| {
            ui.set_width(380.0);
            let field = ui.add(
                egui::TextEdit::singleline(&mut draft)
                    .id(egui::Id::unique("rename-dialog-field"))
                    .margin(crate::theme::FIELD_MARGIN)
                    .char_limit(MAX_LEN)
                    .hint_text(tm_core::APP_NAME)
                    .desired_width(f32::INFINITY),
            );
            if first {
                field.request_focus();
            }
            if field.lost_focus() && ui.input(|input| input.key_pressed(Key::Enter)) {
                outcome = Some(Some(draft.clone()));
            }
            ui.add_space(4.0);
            ui.label(i18n::tr(K::AppNameHelp));
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                if ui.button(i18n::tr(K::Ok)).clicked() {
                    outcome = Some(Some(draft.clone()));
                }
                if ui.button(i18n::tr(K::Cancel)).clicked() {
                    outcome = Some(None);
                }
                if ui.button(i18n::tr(K::ResetName)).clicked() {
                    outcome = Some(Some(String::new()));
                }
            });
        });
    if !open {
        outcome = outcome.or(Some(None));
    }
    let Some(choice) = outcome else {
        app.rename_dialog = Some(draft);
        return;
    };
    let saved = ctx
        .data_mut(|data| data.remove_temp::<Option<egui::Id>>(restore_id))
        .flatten();
    restore_focus(ctx, saved);
    if let Some(name) = choice {
        app.set_custom_name(ctx, &name);
    }
}
