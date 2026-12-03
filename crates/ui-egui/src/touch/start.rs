//! The spreadsheet start screen of the touch layout (Numbers' spreadsheet manager): a metal bar
//! titled Spreadsheets with New and Open, the templates to start from and the recent workbooks
//! as a grouped table. Shown for File › Home and while no workbook is open.

use egui::{Rect, Sense, Ui, vec2};
use serde_json::json;

use super::metal::{self, Accessory, BarSlots, Face, Shape2};
use crate::SheetApp;
use crate::icons::Icon;

pub(super) fn show(app: &mut SheetApp, ui: &mut Ui, phone: bool) {
    let skin = app.touch.skin();
    let m = app.touch.metrics();
    egui::Panel::top("touch_start_bar").exact_size(m.bar()).show_separator_line(false).frame(egui::Frame::NONE).show(ui, |ui| {
        let r = ui.max_rect();
        metal::bar(ui, r, &skin, true);
        let mut slots = BarSlots::new(r, 6.0);
        // File › Home over an open workbook: back to it.
        if let Some(title) = app.session.active().map(|d| d.title.clone()) {
            let label = metal::fit_text(ui, &title, &crate::theme::ui_bold(13.0), m.target * 3.0);
            let w = metal::button_width(ui, &m, &Face::Text(&label), Shape2::Back);
            if metal::button(ui, slots.left(w), egui::Id::unique("touch_start_back"), &skin, &m, Face::Text(&label), Shape2::Back, true, false).clicked() {
                app.backstage = None;
            }
        }
        let open = metal::button(ui, slots.right(m.target), egui::Id::unique("touch_start_open"), &skin, &m, Face::Icon(Icon::OpenFolder), Shape2::Plain, true, false);
        if open.clicked() {
            super::act_on(app, super::Act::Open);
        }
        let new = metal::button(ui, slots.right(m.target), egui::Id::unique("touch_start_new"), &skin, &m, Face::Icon(Icon::Plus), Shape2::Plain, true, false);
        if new.clicked() {
            super::act_on(app, super::Act::New);
        }
        metal::title(ui, slots.middle(), "Spreadsheets", &skin);
    });
    let bg = skin.table_background();
    egui::CentralPanel::default().frame(egui::Frame::NONE.fill(bg)).show(ui, |ui| {
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            let width = ui.available_width();
            let side = if phone { 10.0 } else { (width * 0.08).clamp(16.0, 120.0) };
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.add_space(side);
                ui.vertical(|ui| {
                    ui.set_width(width - 2.0 * side);
                    contents(app, ui, phone);
                });
            });
        });
    });
}

fn contents(app: &mut SheetApp, ui: &mut Ui, phone: bool) {
    let skin = app.touch.skin();
    let m = app.touch.metrics();
    // The templates, as Excel's Home shows them: tiles that wrap.
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 26.0), Sense::hover());
    heading(ui, r, "New Spreadsheet", &skin);
    ui.add_space(4.0);
    let lang = app.ui.language;
    let samples = gridcraft_engine::sample::SAMPLES.iter().enumerate().take(if phone { 3 } else { 5 });
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(if phone { 12.0 } else { 18.0 }, 14.0);
        ui.add_space(4.0);
        if crate::backstage::tile(ui, lang.tr("Blank workbook"), None).clicked() {
            super::act_on(app, super::Act::New);
        }
        for (i, (name, title)) in samples {
            if crate::backstage::tile(ui, title, Some(i)).clicked() {
                app.run_or_alert("file.new", json!({"sample": name}));
                app.backstage = None;
            }
        }
    });
    ui.add_space(14.0);
    let recent: Vec<String> = app.ui.recent.iter().take(30).cloned().collect();
    metal::group(ui, &skin, Some("Recent"), |ui| {
        if recent.is_empty() {
            metal::row(ui, &skin, &m, None, "Spreadsheets you open will show up here.", "", Accessory::None, false);
        }
        for path in &recent {
            let p = std::path::Path::new(path);
            let name = p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| path.clone());
            let folder = p.parent().map(|d| d.to_string_lossy().to_string()).unwrap_or_default();
            if metal::row2(ui, &skin, &m, Some(Icon::Book), &name, &folder).clicked() {
                app.open_path(path);
                if app.message.is_none() {
                    app.backstage = None;
                }
            }
        }
    });
    metal::group(ui, &skin, None, |ui| {
        if metal::row(ui, &skin, &m, Some(Icon::OpenFolder), "Open Other Spreadsheet…", "", Accessory::Chevron, true).clicked() {
            super::act_on(app, super::Act::Open);
        }
        if metal::row(ui, &skin, &m, Some(Icon::Settings), "Settings", "", Accessory::Chevron, true).clicked() {
            super::act_on(app, super::Act::Settings);
        }
    });
}

fn heading(ui: &Ui, r: Rect, text: &str, skin: &metal::Skin) {
    let color = if skin.dark { egui::Color32::from_gray(170) } else { egui::Color32::from_rgb(76, 86, 108) };
    metal::engraved(ui, egui::pos2(r.left() + 14.0, r.bottom() - 4.0), egui::Align2::LEFT_BOTTOM, text, crate::theme::ui_bold(13.5), color, skin.control_emboss);
}
