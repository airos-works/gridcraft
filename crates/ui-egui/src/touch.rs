//! The touch layout: GridCraft on a phone or a tablet, as air/OS Mobile presents it (and any
//! host that knows its window is a touch screen's). Numbers on the iPad is the model: a
//! spreadsheet start screen (recent workbooks, templates, Open), and a sheet with a metal top
//! bar (Spreadsheets, the title, Undo and Redo, the format and insert buttons and ⋯ for the
//! File menu), a row of sheet tabs, a formula bar that brings up the keyboard, and the grid
//! with its frozen headings scrolled by the finger. Formatting is in a popover column (tablet)
//! or a bottom sheet (phone); inserting rows, columns, sheets and charts in an action sheet.
//!
//! The host turns it on ([`Touch::set_on`]) and gives it the touch target size, the system's
//! material colours ([`Skin`]) and native pickers ([`TouchHost`]: an action sheet whose answer
//! comes back through [`Touch::answer`], and a toast). Everything else is SheetApp's: the same
//! session, commands, dialogs and file panels as the desktop layout, which comes back as it
//! was when the host turns the touch layout off. Kept in its own modules so merges from
//! upstream stay easy.

pub mod metal;
mod sheet;
mod start;

use serde_json::{Value, json};

pub use metal::{Metrics, Skin};

use crate::SheetApp;
use crate::backstage::Page;

/// Shows a native action sheet: id, title, labels, the destructive choice.
pub type ActionSheetFn = Box<dyn Fn(u32, &str, &[String], Option<usize>)>;

/// What the host does for the touch layout.
pub struct TouchHost {
    /// Shows a native action sheet: its id, title, the choices' labels and which one (if any)
    /// is destructive. The tapped choice's index comes back through [`Touch::answer`]; a
    /// cancelled sheet may send nothing.
    pub action_sheet: ActionSheetFn,
    /// A short confirmation in the middle of the window.
    pub toast: Box<dyn Fn(&str)>,
}

/// The format groups: a phone's bottom sheet, a tablet's column.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub(crate) enum Panel {
    #[default]
    Cell,
    Text,
    Table,
}

impl Panel {
    pub(crate) const ALL: [Panel; 3] = [Panel::Cell, Panel::Text, Panel::Table];

    pub(crate) fn label(self) -> &'static str {
        match self {
            Panel::Cell => "Cell",
            Panel::Text => "Text",
            Panel::Table => "Table",
        }
    }
}

/// What a choice in an action sheet does.
#[derive(Clone, Debug)]
pub(crate) enum Act {
    /// A command, as a ribbon button runs it.
    Run(String, Value),
    /// A dialog, as a ribbon button opens it.
    Dialog(String, Value),
    New,
    Open,
    Save,
    Print,
    Settings,
    Close,
}

/// The touch layout's state.
#[derive(Default)]
pub struct Touch {
    on: bool,
    metrics: Metrics,
    skin: Skin,
    host: Option<TouchHost>,
    next_sheet: u32,
    /// The sheet shown and what its choices do.
    sheet: Option<(u32, Vec<Act>)>,
    /// Its answer, handled on the next frame.
    answer: Option<(u32, i32)>,
    /// A sheet drawn in egui when the host has none: title and labels.
    fallback: Option<(String, Vec<String>)>,
    /// The open format group (a phone's bottom sheet, a tablet's column).
    pub(crate) panel: Option<Panel>,
    /// The group last opened with the format button.
    pub(crate) format_panel: Panel,
    /// egui's spacing before the touch layout changed it.
    desktop_spacing: Option<egui::style::Spacing>,
    /// The window's height in the last frame: when it shrinks (the on-screen keyboard came up)
    /// the active cell is brought into view.
    last_height: f32,
    /// The workbook, sheet and selection when a finger came down on the grid (see `sheet::grid`).
    pressed_on: Option<(u64, usize, gridcraft_engine::Selection)>,
    /// The active sheet's tab is scrolled into view on the next frame.
    reveal_tab: bool,
    /// A phone's bottom sheet is open: no keyboard under it.
    no_keyboard: bool,
}

impl Touch {
    /// Whether the touch layout is on.
    pub fn on(&self) -> bool {
        self.on
    }

    /// Turns the touch layout on or off (the host's presentation changed); repeats are harmless.
    pub fn set_on(&mut self, on: bool) {
        if on != self.on {
            self.on = on;
            self.panel = None;
            self.sheet = None;
            self.answer = None;
            self.fallback = None;
        }
    }

    /// The touch target's size in points (`BMobileKit::TargetSize()` over the interface scale).
    pub fn set_target(&mut self, points: f32) {
        self.metrics = Metrics::new(points);
    }

    pub fn set_skin(&mut self, skin: Skin) {
        self.skin = skin;
    }

    pub fn set_host(&mut self, host: TouchHost) {
        self.host = Some(host);
    }

    /// The answer to action sheet `id`: the tapped choice, or -1 when it was cancelled.
    pub fn answer(&mut self, id: u32, index: i32) {
        self.answer = Some((id, index));
    }

    pub(crate) fn metrics(&self) -> Metrics {
        self.metrics
    }

    pub(crate) fn skin(&self) -> Skin {
        self.skin
    }

    /// Whether `width` points is a phone's window: narrower than 18 touch targets (810 points at
    /// the default font size, so a 720-pixel phone counts; the rule the air/OS apps share).
    pub(crate) fn phone(&self, width: f32) -> bool {
        width < self.metrics.target * 18.0
    }

    /// Shows an action sheet whose choices do `acts`.
    pub(crate) fn sheet(&mut self, title: &str, choices: Vec<(String, Act)>, destructive: Option<usize>) {
        self.next_sheet = self.next_sheet.wrapping_add(1);
        let id = self.next_sheet;
        let (labels, acts): (Vec<String>, Vec<Act>) = choices.into_iter().unzip();
        match &self.host {
            Some(host) => (host.action_sheet)(id, title, &labels, destructive),
            None => self.fallback = Some((title.to_string(), labels)),
        }
        self.sheet = Some((id, acts));
    }

    pub(crate) fn toast(&self, text: &str) {
        if let Some(host) = &self.host {
            (host.toast)(text);
        }
    }

    /// Touch spacing for every widget while the layout is on (dialogs included).
    fn apply_style(&mut self, ctx: &egui::Context) {
        let target = self.metrics.target;
        let want = (target * 0.8).round();
        if ctx.global_style().spacing.interact_size.y == want {
            return;
        }
        let saved = ctx.global_style().spacing.clone();
        self.desktop_spacing.get_or_insert(saved);
        ctx.all_styles_mut(|s| {
            s.spacing.interact_size.y = want;
            s.spacing.button_padding = egui::vec2((target * 0.25).round(), (target * 0.15).round());
            s.spacing.item_spacing = egui::vec2(10.0, 8.0);
            s.spacing.icon_width = (target * 0.45).round();
            s.spacing.icon_width_inner = (target * 0.3).round();
            s.spacing.scroll.bar_width = 8.0;
        });
    }

    fn restore_style(&mut self, ctx: &egui::Context) {
        if let Some(spacing) = self.desktop_spacing.take() {
            ctx.all_styles_mut(|s| s.spacing = spacing.clone());
        }
    }
}

impl SheetApp {
    /// Whether the touch layout wants the on-screen keyboard: a cell is being typed (also while
    /// a tap on the grid points at a reference, when no text field has the focus for a moment),
    /// or a field (`ime`, egui's text input this frame) is, and no phone sheet is open.
    pub fn touch_keyboard(&self, ime: bool) -> bool {
        self.touch.on && !self.touch.no_keyboard && (ime || self.editor.is_some())
    }
}

/// Draws the window in the touch layout; false when it is off (the desktop layout draws).
pub(crate) fn paint_window(app: &mut SheetApp, ui: &mut egui::Ui) -> bool {
    let ctx = ui.ctx().clone();
    if !app.touch.on {
        app.touch.restore_style(&ctx);
        return false;
    }
    app.touch.apply_style(&ctx);
    take_answer(app);
    let screen = ctx.content_rect();
    // The keyboard came up (the window got shorter): keep the active cell in view.
    if screen.height() + 1.0 < app.touch.last_height {
        app.grid.ensure_visible = true;
    }
    app.touch.last_height = screen.height();
    let phone = app.touch.phone(screen.width());
    app.touch.no_keyboard = false;
    match app.backstage.as_ref().map(|b| b.page) {
        Some(Page::Home) => start::show(app, ui, phone),
        Some(_) => sheet::backstage(app, ui),
        None if app.session.active().is_none() => start::show(app, ui, phone),
        None => sheet::show(app, ui, phone),
    }
    fallback_sheet(app, &ctx);
    true
}

/// Does what the tapped choice of the last action sheet does.
fn take_answer(app: &mut SheetApp) {
    let Some((id, index)) = app.touch.answer.take() else { return };
    let Some((sheet, _)) = &app.touch.sheet else { return };
    if *sheet != id {
        return;
    }
    let Some((_, acts)) = app.touch.sheet.take() else { return };
    let Some(act) = usize::try_from(index).ok().and_then(|i| acts.get(i)).cloned() else { return };
    act_on(app, act);
}

pub(crate) fn act_on(app: &mut SheetApp, act: Act) {
    match act {
        Act::Run(id, params) => {
            // A cell still being typed goes in first, as the ribbon's buttons do it.
            if app.commit_edit(0, 0, false, false) {
                app.run_or_alert(&id, params);
            }
        }
        Act::Dialog(name, params) => app.open_dialog(&name, params),
        Act::New => {
            app.run_or_alert("file.new", json!({}));
            app.backstage = None;
        }
        Act::Open => app.run_or_alert("file.open", json!({})),
        Act::Save => {
            if !app.commit_edit(0, 0, false, false) {
                return;
            }
            let untitled = app.session.active().is_some_and(|d| d.path.is_none());
            app.run_or_alert("file.save", json!({}));
            if !untitled && app.session.active().is_some_and(|d| !d.is_dirty()) {
                app.touch.toast("Saved");
            }
        }
        Act::Print => app.run_or_alert("file.print", json!({})),
        Act::Settings => app.open_backstage(Page::Options),
        Act::Close => {
            if app.commit_edit(0, 0, false, false) {
                app.run_or_alert("file.close", json!({}));
            }
        }
    }
}

/// The action sheet drawn in egui when the host has no native one (tests, other hosts).
fn fallback_sheet(app: &mut SheetApp, ctx: &egui::Context) {
    let Some((title, labels)) = app.touch.fallback.clone() else { return };
    let skin = app.touch.skin;
    let m = app.touch.metrics;
    let mut picked = None;
    let mut cancel = false;
    let screen = ctx.content_rect();
    egui::Area::new(egui::Id::unique("touch_fallback_sheet")).order(egui::Order::Foreground).fixed_pos(screen.min).show(ctx, |ui| {
        let shade = ui.allocate_rect(screen, egui::Sense::click());
        ui.painter().rect_filled(screen, 0.0, egui::Color32::from_black_alpha(110));
        if shade.clicked() {
            cancel = true;
        }
        let height = ((labels.len() as f32 + 2.5) * (m.target + 1.0)).min(screen.height() * 0.85);
        let r = egui::Rect::from_min_max(egui::pos2(screen.left(), screen.bottom() - height), screen.max);
        ui.painter().rect_filled(r, 0.0, skin.table_background());
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(r.shrink(10.0)));
        child.label(egui::RichText::new(&title).strong());
        egui::ScrollArea::vertical().show(&mut child, |ui| {
            metal::group(ui, &skin, None, |ui| {
                for (i, l) in labels.iter().enumerate() {
                    if metal::row(ui, &skin, &m, None, l, "", metal::Accessory::None, true).clicked() {
                        picked = Some(i);
                    }
                }
            });
            if metal::row(ui, &skin, &m, None, "Cancel", "", metal::Accessory::None, true).clicked() {
                cancel = true;
            }
        });
    });
    if let Some(i) = picked {
        app.touch.fallback = None;
        if let Some((id, _)) = app.touch.sheet {
            app.touch.answer(id, i32::try_from(i).unwrap_or(-1));
            take_answer(app);
        }
    } else if cancel {
        app.touch.fallback = None;
        app.touch.sheet = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app() -> SheetApp {
        let mut s = gridcraft_engine::Session::new();
        s.new_workbook();
        SheetApp::new(s, Default::default())
    }

    #[test]
    fn a_sheet_without_a_host_answers_through_the_fallback() {
        let mut app = app();
        app.touch.set_on(true);
        app.touch.sheet("Insert", vec![("Row".into(), Act::Run("home.insertRows".into(), json!({})))], None);
        assert!(app.touch.fallback.is_some());
        let id = app.touch.sheet.as_ref().map(|s| s.0).unwrap_or_default();
        app.touch.answer(id, 0);
        take_answer(&mut app);
        assert!(app.touch.sheet.is_none());
        let rows = app.session.active().and_then(|d| d.wb.active().map(|s| s.name.clone()));
        assert!(rows.is_some());
    }

    #[test]
    fn a_stale_answer_does_nothing() {
        let mut app = app();
        app.touch.set_on(true);
        app.touch.sheet("More", vec![("Close".into(), Act::Close)], Some(0));
        app.touch.answer(9999, 0);
        take_answer(&mut app);
        assert!(app.touch.sheet.is_some());
        assert!(app.session.active().is_some());
    }

    /// Draws `frames` passes of the whole window at `size` points.
    fn draw(app: &mut SheetApp, ctx: &egui::Context, size: egui::Vec2, frames: usize) {
        for _ in 0..frames {
            let raw = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)), ..Default::default() };
            let _ = ctx.run_logic(&raw, |ctx| app.logic(ctx));
            let mut out = ctx.run_ui(raw, |ui| app.ui(ui));
            out.textures_delta.clear();
        }
    }

    #[test]
    fn every_screen_draws_on_a_phone_and_a_tablet_and_the_desktop_comes_back() {
        let ctx = egui::Context::default();
        ctx.set_fonts(crate::theme::font_definitions());
        let mut app = app();
        app.fonts_ready = true;
        app.fonts_set = true;
        let desktop = ctx.global_style().spacing.interact_size;
        app.touch.set_target(45.0);
        app.touch.set_on(true);
        for size in [egui::vec2(720.0, 1180.0), egui::vec2(1280.0, 700.0)] {
            app.backstage = None;
            for panel in [None, Some(Panel::Cell), Some(Panel::Text), Some(Panel::Table)] {
                app.touch.panel = panel;
                draw(&mut app, &ctx, size, 2);
            }
            app.begin_edit(None, true);
            draw(&mut app, &ctx, size, 2);
            app.cancel_edit();
            app.open_backstage(Page::Home);
            draw(&mut app, &ctx, size, 2);
            app.open_backstage(Page::Options);
            draw(&mut app, &ctx, size, 2);
        }
        assert_ne!(ctx.global_style().spacing.interact_size, desktop, "touch spacing while on");
        app.backstage = None;
        app.touch.set_on(false);
        draw(&mut app, &ctx, egui::vec2(1280.0, 700.0), 2);
        assert_eq!(ctx.global_style().spacing.interact_size, desktop, "the desktop's spacing comes back");
    }

    #[test]
    fn phone_is_narrower_than_eighteen_targets() {
        let mut t = Touch::default();
        t.set_target(45.0);
        assert!(t.phone(720.0));
        assert!(t.phone(800.0));
        assert!(!t.phone(810.0));
        assert!(!t.phone(1280.0));
    }
}
