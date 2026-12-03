//! The touch layout's sheet: the metal top bar, the sheet tabs, the formula bar and the grid,
//! and the format groups (Cell, Text, Table) as a popover column on a tablet or a bottom sheet
//! on a phone. Every control runs the same command a ribbon button runs.

use egui::{Rect, Sense, Ui, pos2, vec2};
use gridcraft_engine::model::{HAlign, Style, Underline, VAlign, Visibility};
use serde_json::{Value, json};

use super::metal::{self, Accessory, BarSlots, Face, Segment, Shape2};
use super::{Act, Panel};
use crate::icons::Icon;
use crate::{SheetApp, backstage::Page};

/// Number formats offered, by the names `home.numberFormat` takes.
const NUMBER_FORMATS: [(&str, &str); 11] = [
    ("Automatic", "General"),
    ("Number", "Number"),
    ("Currency", "Currency"),
    ("Accounting", "Accounting"),
    ("Percentage", "Percentage"),
    ("Date", "Short Date"),
    ("Long Date", "Long Date"),
    ("Time", "Time"),
    ("Fraction", "Fraction"),
    ("Scientific", "Scientific"),
    ("Text", "Text"),
];

const TEXT_COLORS: [(&str, &str); 8] = [
    ("Black", "#000000"),
    ("Gray", "#7F7F7F"),
    ("Red", "#C00000"),
    ("Orange", "#E36C09"),
    ("Green", "#00B050"),
    ("Blue", "#0070C0"),
    ("Dark Blue", "#1F3864"),
    ("Purple", "#7030A0"),
];

const FILLS: [(&str, &str); 8] = [
    ("No Fill", "none"),
    ("Yellow", "#FFFF00"),
    ("Light Green", "#C6EFCE"),
    ("Light Blue", "#DDEBF7"),
    ("Light Red", "#FFC7CE"),
    ("Light Orange", "#FCE4D6"),
    ("Light Gray", "#EDEDED"),
    ("Dark Blue", "#1F3864"),
];

pub(super) fn show(app: &mut SheetApp, ui: &mut Ui, phone: bool) {
    top_bar(app, ui, phone);
    sheet_tabs(app, ui);
    formula_bar(app, ui);
    if phone {
        bottom_bar(app, ui);
        if let Some(panel) = app.touch.panel {
            bottom_sheet(app, ui, panel);
        }
    } else if let Some(panel) = app.touch.panel {
        column(app, ui, panel);
    }
    let fill = crate::theme::Tokens::get(ui.ctx()).grid_bg;
    egui::CentralPanel::default().frame(egui::Frame::NONE.fill(fill)).show(ui, |ui| {
        grid(app, ui);
    });
    // A phone's bottom sheet and its keyboard don't fit together: the sheet puts it away.
    if phone && app.touch.panel.is_some() {
        app.touch.no_keyboard = true;
        ui.ctx().output_mut(|o| o.ime = None);
    }
}

/// The grid, where a tap on the cell already selected edits it in the formula bar (above the
/// keyboard), as Numbers does; a finger that moves scrolls.
fn grid(app: &mut SheetApp, ui: &mut Ui) {
    let (pressed, released, click) = ui.input(|i| (i.pointer.primary_pressed(), i.pointer.primary_released(), i.pointer.could_any_button_be_click()));
    let selection = app.session.active().map(|d| (d.uid, d.wb.active_sheet(), d.selection.clone()));
    if pressed {
        app.touch.pressed_on = if app.editor.is_none() { selection.clone() } else { None };
    }
    crate::grid::show(app, ui);
    if released {
        let before = app.touch.pressed_on.take();
        let at = ui.input(|i| i.pointer.interact_pos());
        let on_cells = app.grid.cells_rect.zip(at).is_some_and(|(r, p)| r.contains(p));
        let after = app.session.active().map(|d| (d.uid, d.wb.active_sheet(), d.selection.clone()));
        if click && on_cells && before.is_some() && before == after && app.editor.is_none() && app.dialog.is_none() {
            app.begin_edit(None, true);
        }
    }
}

fn top_bar(app: &mut SheetApp, ui: &mut Ui, phone: bool) {
    let skin = app.touch.skin();
    let m = app.touch.metrics();
    egui::Panel::top("touch_bar").exact_size(m.bar()).show_separator_line(false).frame(egui::Frame::NONE).show(ui, |ui| {
        let r = ui.max_rect();
        metal::bar(ui, r, &skin, true);
        let mut slots = BarSlots::new(r, 6.0);
        let label = "Spreadsheets";
        let w = metal::button_width(ui, &m, &Face::Text(label), Shape2::Back);
        if metal::button(ui, slots.left(w), egui::Id::unique("touch_spreadsheets"), &skin, &m, Face::Text(label), Shape2::Back, true, false).clicked() {
            app.touch.panel = None;
            app.open_backstage(Page::Home);
            return;
        }
        let undo = gridcraft_engine::cmd::can_undo(&app.session).is_ok();
        let redo = gridcraft_engine::cmd::can_redo(&app.session).is_ok();
        let id = |s: &str| egui::Id::unique(("touch_bar", s));
        // A tablet keeps Undo and Redo by Spreadsheets, a phone with the tools on the right.
        let (undo_slot, redo_slot) = if phone { (None, None) } else { (Some(slots.left(m.target)), Some(slots.left(m.target))) };
        let more = metal::button(ui, slots.right(m.target), id("more"), &skin, &m, Face::Icon(Icon::More), Shape2::Plain, true, false);
        let insert = metal::button(ui, slots.right(m.target), id("insert"), &skin, &m, Face::Icon(Icon::Plus), Shape2::Plain, true, false);
        // A phone's format groups are in its bottom bar.
        if !phone {
            let format_on = app.touch.panel.is_some();
            if metal::button(ui, slots.right(m.target), id("format"), &skin, &m, Face::Icon(Icon::Brush), Shape2::Plain, true, format_on).clicked() {
                app.touch.panel = if format_on { None } else { Some(app.touch.format_panel) };
            }
        }
        let (undo_slot, redo_slot) = match (undo_slot, redo_slot) {
            (Some(u), Some(r)) => (u, r),
            _ => {
                let r = slots.right(m.target);
                (slots.right(m.target), r)
            }
        };
        if metal::button(ui, undo_slot, id("undo"), &skin, &m, Face::Icon(Icon::Undo), Shape2::Plain, undo, false).clicked() {
            super::act_on(app, Act::Run("edit.undo".into(), json!({})));
        }
        if metal::button(ui, redo_slot, id("redo"), &skin, &m, Face::Icon(Icon::Redo), Shape2::Plain, redo, false).clicked() {
            super::act_on(app, Act::Run("edit.redo".into(), json!({})));
        }
        let (mut title, dirty) = app.session.active().map(|d| (d.title.clone(), d.is_dirty())).unwrap_or_default();
        if dirty {
            title.push_str(" •");
        }
        metal::title(ui, slots.middle(), &title, &skin);
        if insert.clicked() {
            insert_sheet(app);
        }
        if more.clicked() {
            more_sheet(app);
        }
    });
}

/// ⋯: the File menu's commands.
fn more_sheet(app: &mut SheetApp) {
    let choices: Vec<(String, Act)> = vec![
        ("New Spreadsheet".into(), Act::New),
        ("Open…".into(), Act::Open),
        ("Save".into(), Act::Save),
        ("Save As…".into(), Act::Run("file.saveAs".into(), json!({}))),
        ("Export PDF…".into(), Act::Run("file.exportPdf".into(), json!({}))),
        ("Print…".into(), Act::Print),
        ("Find…".into(), Act::Dialog("find".into(), json!({}))),
        ("Sort…".into(), Act::Dialog("sort".into(), json!({}))),
        ("Settings".into(), Act::Settings),
        ("Close Spreadsheet".into(), Act::Close),
    ];
    let last = choices.len() - 1;
    let title = app.session.active().map(|d| d.title.clone()).unwrap_or_default();
    app.touch.sheet(&title, choices, Some(last));
}

/// +: rows, columns, sheets, charts and functions.
fn insert_sheet(app: &mut SheetApp) {
    let run = |id: &str, p: Value| Act::Run(id.into(), p);
    let choices: Vec<(String, Act)> = vec![
        ("Row Above".into(), run("home.insertRows", json!({}))),
        ("Column Before".into(), run("home.insertColumns", json!({}))),
        ("Sheet".into(), run("home.insertSheet", json!({}))),
        ("Column Chart".into(), run("insert.chart", json!({"type": "column"}))),
        ("Line Chart".into(), run("insert.chart", json!({"type": "line"}))),
        ("Pie Chart".into(), run("insert.chart", json!({"type": "pie"}))),
        ("Sum".into(), run("formulas.autoSum", json!({}))),
        ("Function…".into(), Act::Dialog("insertFunction".into(), json!({}))),
    ];
    app.touch.sheet("Insert", choices, None);
}

/// The sheet tabs: a row of plates under the top bar (the active one lit), scrolled sideways
/// when there are many, and + for a new sheet. A tap on the active tab asks what to do with it.
fn sheet_tabs(app: &mut SheetApp, ui: &mut Ui) {
    let skin = app.touch.skin();
    let m = app.touch.metrics();
    let Some((sheets, active)) = app.session.active().map(|d| {
        let sheets: Vec<(usize, String)> =
            d.wb.sheets.iter().enumerate().filter(|(_, s)| s.visibility == Visibility::Visible).map(|(i, s)| (i, s.name.clone())).collect();
        (sheets, d.wb.active_sheet())
    }) else {
        return;
    };
    egui::Panel::top("touch_tabs").exact_size(m.target + 6.0).show_separator_line(false).frame(egui::Frame::NONE).show(ui, |ui| {
        let r = ui.max_rect();
        metal::bar(ui, r, &skin, false);
        let add = Rect::from_min_max(pos2(r.right() - m.target - 4.0, r.top()), pos2(r.right() - 4.0, r.bottom()));
        if metal::button(ui, add, egui::Id::unique("touch_tab_add"), &skin, &m, Face::Icon(Icon::Plus), Shape2::Plain, true, false).clicked() {
            super::act_on(app, Act::Run("home.insertSheet".into(), json!({})));
        }
        let strip = Rect::from_min_max(pos2(r.left() + 4.0, r.top()), pos2(add.left() - 4.0, r.bottom()));
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(strip));
        let mut tapped = None;
        egui::ScrollArea::horizontal().id_salt("touch_tabs_scroll").auto_shrink([false, false]).show(&mut child, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                for (i, name) in &sheets {
                    let label = metal::fit_text(ui, name, &crate::theme::ui_bold(13.0), m.target * 4.0);
                    let w = metal::button_width(ui, &m, &Face::Text(&label), Shape2::Rounded) + 8.0;
                    let (slot, _) = ui.allocate_exact_size(vec2(w, strip.height()), Sense::hover());
                    let on = *i == active;
                    let resp = metal::button(ui, slot, egui::Id::unique(("touch_tab", *i)), &skin, &m, Face::Text(&label), Shape2::Rounded, true, on);
                    if on && app.touch.reveal_tab {
                        resp.scroll_to_me(None);
                    }
                    if resp.clicked() {
                        tapped = Some((*i, name.clone(), on));
                    }
                }
            });
        });
        app.touch.reveal_tab = false;
        match tapped {
            Some((i, name, true)) => {
                let choices = vec![
                    ("Rename…".to_string(), Act::Dialog("renameSheet".into(), json!({"sheet": i}))),
                    ("Insert Sheet".to_string(), Act::Run("home.insertSheet".into(), json!({}))),
                    ("Delete Sheet".to_string(), Act::Run("home.deleteSheet".into(), json!({"sheet": i}))),
                ];
                app.touch.sheet(&name, choices, Some(2));
            }
            Some((i, _, false)) => {
                // In point mode the formula being typed keeps going on the other sheet.
                if app.editor.as_ref().is_some_and(crate::editor::EditState::can_point) {
                    let _ = app.session.run("sheet.activate", json!({"sheet": i}));
                } else {
                    super::act_on(app, Act::Run("sheet.activate".into(), json!({"sheet": i})));
                }
                app.touch.reveal_tab = true;
            }
            None => {}
        }
    });
}

/// The formula bar: the active cell's name, its content or formula, and the editing buttons. A
/// tap edits the cell here, which brings the keyboard up.
fn formula_bar(app: &mut SheetApp, ui: &mut Ui) {
    let skin = app.touch.skin();
    let m = app.touch.metrics();
    let Some(cell) = app.session.active().map(|d| d.selection.active.to_string()) else { return };
    egui::Panel::top("touch_formula_bar").exact_size(m.target + 10.0).show_separator_line(false).frame(egui::Frame::NONE.fill(skin.table_background())).show(
        ui,
        |ui| {
            let r = ui.max_rect();
            ui.painter().hline(r.x_range(), r.bottom() - 0.5, egui::Stroke::new(1.0, skin.bar_edge));
            let mut slots = BarSlots::new(r, 6.0);
            let editing = app.editor.is_some();
            let id = |s: &str| egui::Id::unique(("touch_formula", s));
            // The cell's name, in a field of its own.
            let font = crate::theme::ui_font(15.0);
            let name_w = (ui.painter().layout_no_wrap(cell.clone(), font.clone(), skin.field_text).size().x + 20.0).max(m.target * 1.4);
            let name = slots.left(name_w).shrink2(vec2(0.0, 5.0));
            field(ui, name, &skin);
            ui.painter().text(name.center(), egui::Align2::CENTER_CENTER, &cell, font.clone(), skin.field_text);
            if editing {
                if metal::button(ui, slots.right(m.target), id("enter"), &skin, &m, Face::Icon(Icon::Check), Shape2::Plain, true, false).clicked() {
                    app.commit_edit(0, 0, false, false);
                }
                if metal::button(ui, slots.right(m.target), id("cancel"), &skin, &m, Face::Icon(Icon::Close), Shape2::Plain, true, false).clicked() {
                    app.cancel_edit();
                }
            }
            if metal::button(ui, slots.right(m.target), id("fx"), &skin, &m, Face::Icon(Icon::Fx), Shape2::Plain, true, false).clicked() {
                app.open_dialog("insertFunction", json!({}));
            }
            let mid = slots.middle();
            let left = name.right() + 6.0;
            let field_rect = Rect::from_min_max(pos2(left, name.top()), pos2(mid.right().max(left + 40.0), name.bottom()));
            field(ui, field_rect, &skin);
            let inner = field_rect.shrink2(vec2(8.0, 4.0));
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(inner).layout(egui::Layout::left_to_right(egui::Align::Center)));
            let bar_id = egui::Id::unique("gridcraft.formula_bar");
            if app.editor.is_some() {
                crate::formula_bar::editor_widget(app, &mut child, bar_id, font, false, inner.width(), inner.height());
            } else {
                let text = crate::formula_bar::active_input(app);
                let shown = metal::fit_text(&child, &text, &font, inner.width());
                child.painter().text(pos2(inner.left(), inner.center().y), egui::Align2::LEFT_CENTER, shown, font, skin.field_text);
                let read_only = crate::formula_bar::active_spill_anchor(app).is_some();
                if ui.interact(field_rect, id("field"), Sense::click()).clicked() && !read_only {
                    app.begin_edit(None, true);
                }
            }
        },
    );
}

/// A white text field's plate.
fn field(ui: &Ui, r: Rect, skin: &metal::Skin) {
    ui.painter().rect_filled(r, 6.0, skin.field_background);
    ui.painter().rect_stroke(r, 6.0, egui::Stroke::new(1.0, skin.field_border), egui::StrokeKind::Inside);
}

/// A phone's bottom bar: the format groups as segments; a tap opens the group's sheet.
fn bottom_bar(app: &mut SheetApp, ui: &mut Ui) {
    let skin = app.touch.skin();
    let m = app.touch.metrics();
    egui::Panel::bottom("touch_bottom_bar").exact_size(m.bar()).show_separator_line(false).frame(egui::Frame::NONE).show(ui, |ui| {
        let r = ui.max_rect();
        metal::bar(ui, r, &skin, false);
        let open = app.touch.panel;
        let segs: Vec<Segment> = Panel::ALL.iter().map(|p| Segment::text(p.label(), open == Some(*p))).collect();
        let seg_rect = Rect::from_center_size(r.center(), vec2((r.width() - 16.0).min(m.target * 9.0), m.target));
        if let Some(i) = metal::segmented(ui, seg_rect, egui::Id::unique("touch_bottom_groups"), &skin, &m, &segs) {
            let tapped = Panel::ALL[i];
            app.touch.panel = if open == Some(tapped) { None } else { Some(tapped) };
            app.touch.format_panel = tapped;
        }
    });
}

/// A phone's bottom sheet with a format group, above the bottom bar.
fn bottom_sheet(app: &mut SheetApp, ui: &mut Ui, panel: Panel) {
    let skin = app.touch.skin();
    let m = app.touch.metrics();
    let height = (ui.ctx().content_rect().height() * 0.42).max(m.target * 5.0);
    egui::Panel::bottom("touch_sheet").exact_size(height).show_separator_line(false).frame(egui::Frame::NONE.fill(skin.table_background())).show(
        ui,
        |ui| {
            let r = ui.max_rect();
            ui.painter().hline(r.x_range(), r.top() + 0.5, egui::Stroke::new(1.0, skin.bar_edge));
            metal::grabber(ui, pos2(r.center().x, r.top()), &skin);
            // The group's name and Done, on the sheet's header line.
            let header = Rect::from_min_size(r.min + vec2(0.0, 14.0), vec2(r.width(), m.target));
            let done = Rect::from_min_size(pos2(header.right() - m.target * 2.0 - 6.0, header.top()), vec2(m.target * 2.0, m.target));
            metal::engraved(
                ui,
                pos2(header.left() + 16.0, header.center().y),
                egui::Align2::LEFT_CENTER,
                panel.label(),
                crate::theme::ui_bold(16.0),
                skin.row_text(),
                skin.control_emboss,
            );
            if metal::button(ui, done, egui::Id::unique("touch_sheet_done"), &skin, &m, Face::Text("Done"), Shape2::Rounded, true, false).clicked() {
                app.touch.panel = None;
            }
            let body = Rect::from_min_max(pos2(r.left(), header.bottom() + 8.0), r.max);
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(body));
            egui::ScrollArea::vertical().id_salt("touch_sheet_scroll").auto_shrink([false, false]).show(&mut child, |ui| {
                ui.horizontal(|ui| {
                    ui.add_space(10.0);
                    ui.vertical(|ui| {
                        ui.set_width(body.width() - 20.0);
                        panel_contents(app, ui, panel);
                    });
                });
            });
        },
    );
}

/// A tablet's popover column on the right, with the groups as segments at its top.
fn column(app: &mut SheetApp, ui: &mut Ui, panel: Panel) {
    let skin = app.touch.skin();
    let m = app.touch.metrics();
    let width = (m.target * 8.5).min(ui.ctx().content_rect().width() * 0.45);
    egui::Panel::right("touch_column").exact_size(width).show_separator_line(false).frame(egui::Frame::NONE.fill(skin.table_background())).show(
        ui,
        |ui| {
            let r = ui.max_rect();
            ui.painter().vline(r.left() + 0.5, r.y_range(), egui::Stroke::new(1.0, skin.bar_edge));
            let head = Rect::from_min_size(r.min + vec2(10.0, 6.0), vec2(r.width() - 20.0, m.target));
            groups(app, ui, head, panel);
            let body = Rect::from_min_max(pos2(r.left() + 1.0, head.bottom() + 8.0), r.max);
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(body));
            egui::ScrollArea::vertical().id_salt("touch_column_scroll").auto_shrink([false, false]).show(&mut child, |ui| {
                ui.horizontal(|ui| {
                    ui.add_space(10.0);
                    ui.vertical(|ui| {
                        ui.set_width(body.width() - 20.0);
                        panel_contents(app, ui, panel);
                    });
                });
            });
        },
    );
}

/// The format groups as segments (a tablet's column).
fn groups(app: &mut SheetApp, ui: &mut Ui, r: Rect, panel: Panel) {
    let skin = app.touch.skin();
    let m = app.touch.metrics();
    let segs: Vec<Segment> = Panel::ALL.iter().map(|p| Segment::text(p.label(), *p == panel)).collect();
    if let Some(i) = metal::segmented(ui, r, egui::Id::unique("touch_groups"), &skin, &m, &segs) {
        app.touch.panel = Some(Panel::ALL[i]);
        app.touch.format_panel = Panel::ALL[i];
    }
}

fn panel_contents(app: &mut SheetApp, ui: &mut Ui, panel: Panel) {
    match panel {
        Panel::Cell => cell_panel(app, ui),
        Panel::Text => text_panel(app, ui),
        Panel::Table => table_panel(app, ui),
    }
}

fn run(app: &mut SheetApp, id: &str, params: Value) {
    super::act_on(app, Act::Run(id.into(), params));
}

/// The active cell's style.
fn active_style(app: &SheetApp) -> Style {
    app.session
        .active()
        .and_then(|d| {
            let sh = d.wb.active()?;
            Some(d.wb.styles.get(sh.style_id(d.selection.active)).clone())
        })
        .unwrap_or_default()
}

/// A row with − and + plates and a value before them.
fn stepper(app: &mut SheetApp, ui: &mut Ui, title: &str, value: &str, icon: Option<Icon>, steps: (&str, &str)) {
    let skin = app.touch.skin();
    let m = app.touch.metrics();
    let resp = metal::row(ui, &skin, &m, icon, title, "", Accessory::None, true);
    let r = resp.rect;
    let plus = Rect::from_min_size(pos2(r.right() - m.target - 8.0, r.top()), vec2(m.target, m.target));
    let minus = plus.translate(vec2(-m.target - 6.0, 0.0));
    ui.painter().text(pos2(minus.left() - 12.0, r.center().y), egui::Align2::RIGHT_CENTER, value, crate::theme::ui_font(14.5), skin.row_detail());
    if metal::button(ui, minus, egui::Id::unique(("touch_minus", title)), &skin, &m, Face::Icon(Icon::Minus), Shape2::Rounded, true, false).clicked() {
        run(app, steps.0, json!({}));
    }
    if metal::button(ui, plus, egui::Id::unique(("touch_plus", title)), &skin, &m, Face::Icon(Icon::Plus), Shape2::Rounded, true, false).clicked() {
        run(app, steps.1, json!({}));
    }
}

fn cell_panel(app: &mut SheetApp, ui: &mut Ui) {
    let skin = app.touch.skin();
    let m = app.touch.metrics();
    let st = active_style(app);
    let code = st.num_fmt.as_str().to_string();
    let format_name = NUMBER_FORMATS
        .iter()
        .find(|(_, name)| gridcraft_engine::cmd::format::format_code_for(name) == code)
        .map_or("Custom", |(label, _)| label)
        .to_string();
    metal::group(ui, &skin, Some("Data Format"), |ui| {
        if metal::row(ui, &skin, &m, Some(Icon::Currency), "Format", &format_name, Accessory::Chevron, true).clicked() {
            let choices = NUMBER_FORMATS.iter().map(|(label, name)| (label.to_string(), Act::Run("home.numberFormat".into(), json!({"format": name})))).collect();
            app.touch.sheet("Data Format", choices, None);
        }
        stepper(app, ui, "Decimals", "", Some(Icon::DecInc), ("home.decreaseDecimal", "home.increaseDecimal"));
    });
    metal::group(ui, &skin, Some("Cell"), |ui| {
        if metal::row(ui, &skin, &m, Some(Icon::Fill), "Fill", "", Accessory::Chevron, true).clicked() {
            let choices = FILLS.iter().map(|(n, c)| (n.to_string(), Act::Run("home.fillColor".into(), json!({"color": c})))).collect();
            app.touch.sheet("Fill", choices, None);
        }
        let wrap = st.align.wrap;
        if metal::row(ui, &skin, &m, Some(Icon::Wrap), "Wrap Text", "", if wrap { Accessory::Check } else { Accessory::None }, true).clicked() {
            run(app, "home.wrapText", json!({"on": !wrap}));
        }
        if metal::row(ui, &skin, &m, Some(Icon::Merge), "Merge and Center", "", Accessory::None, true).clicked() {
            run(app, "home.mergeCenter", json!({}));
        }
        if metal::row(ui, &skin, &m, Some(Icon::Eraser), "Clear", "", Accessory::Chevron, true).clicked() {
            let choices = vec![
                ("Clear Contents".to_string(), Act::Run("edit.clearContents".into(), json!({}))),
                ("Clear Formats".to_string(), Act::Run("edit.clearFormats".into(), json!({}))),
                ("Clear All".to_string(), Act::Run("edit.clearAll".into(), json!({}))),
            ];
            app.touch.sheet("Clear", choices, Some(2));
        }
    });
}

fn text_panel(app: &mut SheetApp, ui: &mut Ui) {
    let skin = app.touch.skin();
    let m = app.touch.metrics();
    let st = active_style(app);
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), m.target), Sense::hover());
    let segs = [
        Segment::icon(Icon::Bold, st.font.bold),
        Segment::icon(Icon::Italic, st.font.italic),
        Segment::icon(Icon::Underline, st.font.underline != Underline::None),
        Segment::icon(Icon::Strike, st.font.strike),
    ];
    if let Some(i) = metal::segmented(ui, r, egui::Id::unique("touch_biu"), &skin, &m, &segs) {
        run(app, ["home.bold", "home.italic", "home.underline", "home.strikethrough"][i], json!({}));
    }
    ui.add_space(10.0);
    let size = st.font.size;
    let size_text = if size.fract() == 0.0 { format!("{size:.0} pt") } else { format!("{size} pt") };
    metal::group(ui, &skin, Some("Font"), |ui| {
        metal::row(ui, &skin, &m, None, "Font", &st.font.name, Accessory::None, true);
        stepper(app, ui, "Size", &size_text, None, ("home.decreaseFontSize", "home.increaseFontSize"));
        if metal::row(ui, &skin, &m, Some(Icon::FontColor), "Text Color", "", Accessory::Chevron, true).clicked() {
            let choices = TEXT_COLORS.iter().map(|(n, c)| (n.to_string(), Act::Run("home.fontColor".into(), json!({"color": c})))).collect();
            app.touch.sheet("Text Color", choices, None);
        }
    });
    metal::group(ui, &skin, Some("Alignment"), |ui| {
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), m.target), Sense::hover());
        ui.painter().rect_filled(r, 0.0, skin.row_fill());
        let h = st.align.h;
        let segs = [
            Segment::icon(Icon::AlignLeft, h == HAlign::Left),
            Segment::icon(Icon::AlignCenter, h == HAlign::Center),
            Segment::icon(Icon::AlignRight, h == HAlign::Right),
        ];
        if let Some(i) = metal::segmented(ui, r.shrink2(vec2(8.0, 0.0)), egui::Id::unique("touch_halign"), &skin, &m, &segs) {
            run(app, ["home.alignLeft", "home.alignCenter", "home.alignRight"][i], json!({}));
        }
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), m.target), Sense::hover());
        ui.painter().rect_filled(r, 0.0, skin.row_fill());
        let v = st.align.v;
        let segs = [
            Segment::icon(Icon::AlignTop, v == VAlign::Top),
            Segment::icon(Icon::AlignMiddle, v == VAlign::Center),
            Segment::icon(Icon::AlignBottom, v == VAlign::Bottom),
        ];
        if let Some(i) = metal::segmented(ui, r.shrink2(vec2(8.0, 0.0)), egui::Id::unique("touch_valign"), &skin, &m, &segs) {
            run(app, ["home.alignTop", "home.alignMiddle", "home.alignBottom"][i], json!({}));
        }
    });
}

fn table_panel(app: &mut SheetApp, ui: &mut Ui) {
    let skin = app.touch.skin();
    let m = app.touch.metrics();
    let freeze = app.session.active().and_then(|d| d.wb.active().and_then(|s| s.freeze)).unwrap_or((0, 0));
    metal::group(ui, &skin, Some("Rows and Columns"), |ui| {
        for (icon, title, id) in [
            (Icon::Insert, "Insert Row Above", "home.insertRows"),
            (Icon::Insert, "Insert Column Before", "home.insertColumns"),
            (Icon::Delete, "Delete Row", "home.deleteRows"),
            (Icon::Delete, "Delete Column", "home.deleteColumns"),
            (Icon::Format, "Fit Column Width", "home.autofitColumnWidth"),
        ] {
            if metal::row(ui, &skin, &m, Some(icon), title, "", Accessory::None, true).clicked() {
                run(app, id, json!({}));
            }
        }
    });
    metal::group(ui, &skin, Some("Headers"), |ui| {
        let row_on = freeze.0 > 0;
        let col_on = freeze.1 > 0;
        if metal::row(ui, &skin, &m, Some(Icon::Freeze), "Freeze Header Row", "", if row_on { Accessory::Check } else { Accessory::None }, true).clicked() {
            run(app, if row_on && !col_on { "view.unfreezePanes" } else { "view.freezeTopRow" }, json!({}));
        }
        if metal::row(ui, &skin, &m, Some(Icon::Freeze), "Freeze Header Column", "", if col_on { Accessory::Check } else { Accessory::None }, true).clicked() {
            run(app, if col_on && !row_on { "view.unfreezePanes" } else { "view.freezeFirstColumn" }, json!({}));
        }
    });
    metal::group(ui, &skin, Some("Sort"), |ui| {
        if metal::row(ui, &skin, &m, Some(Icon::SortAsc), "Sort Ascending", "", Accessory::None, true).clicked() {
            run(app, "data.sortAscending", json!({}));
        }
        if metal::row(ui, &skin, &m, Some(Icon::SortDesc), "Sort Descending", "", Accessory::None, true).clicked() {
            run(app, "data.sortDescending", json!({}));
        }
    });
}

/// A File page other than Home (Print, Settings, Save As…) under a metal bar with Done.
pub(super) fn backstage(app: &mut SheetApp, ui: &mut Ui) {
    let skin = app.touch.skin();
    let m = app.touch.metrics();
    let page = app.backstage.as_ref().map(|b| b.page.label()).unwrap_or("File");
    egui::Panel::top("touch_backstage_bar").exact_size(m.bar()).show_separator_line(false).frame(egui::Frame::NONE).show(ui, |ui| {
        let r = ui.max_rect();
        metal::bar(ui, r, &skin, true);
        let mut slots = BarSlots::new(r, 6.0);
        let w = metal::button_width(ui, &m, &Face::Text("Done"), Shape2::Rounded);
        if metal::button(ui, slots.right(w), egui::Id::unique("touch_backstage_done"), &skin, &m, Face::Text("Done"), Shape2::Rounded, true, false).clicked() {
            app.backstage = None;
        }
        slots.left(w);
        metal::title(ui, slots.middle(), page, &skin);
    });
    egui::CentralPanel::default().frame(egui::Frame::NONE).show(ui, |ui| {
        crate::backstage::show(app, ui);
    });
}
