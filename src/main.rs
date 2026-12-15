#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod board;
mod brand;
mod canvas;
mod duck;
mod export;
mod icons;
mod panels;
mod recognition;
mod storage;
#[cfg(test)]
mod tests;
mod toolbar;

use board::*;
use duck::Pet;
use eframe::egui::{self, *};
use export::Format;
use recognition::{Alphabet, Reading};
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::{Arc, Weak},
    time::Duration,
};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Tool {
    Select,
    Hand,
    Pen,
    Eraser,
    Text,
    Shape(Figure),
    Write,
}
#[derive(Clone, Copy, Debug, PartialEq)]
enum Panel {
    File,
    Export,
    Brush,
    Paper,
    Layers,
    Shapes,
    Inspector,
    Recognition,
    Help,
    Duck,
}
#[derive(Clone, Copy, Debug)]
enum Gesture {
    Pan,
    Move(Selection),
    Ink(Selection),
    Shape(Selection),
    Erase,
}
struct Drag {
    kind: Gesture,
    button: PointerButton,
    last: Pos2,
    before: Board,
}
type Textures = HashMap<usize, (Weak<String>, TextureHandle)>;

struct Redboard {
    docs: Vec<Document>,
    active: usize,
    next_id: usize,
    recents: Vec<PathBuf>,
    tool: Tool,
    panel: Option<Panel>,
    drag: Option<Drag>,
    property_edit: Option<Board>,
    eraser: f32,
    font: Face,
    font_size: f32,
    focus_text: bool,
    alphabet: Alphabet,
    waiting: Option<(Selection, f64)>,
    preview: Vec<Reading>,
    duck: Pet,
    images: Textures,
    message: Option<(String, f64)>,
    now: f64,
    close: Option<usize>,
    quitting: bool,
    allow_exit: bool,
    canvas: Rect,
    blocked: Vec<Rect>,
    tab_offset: usize,
}

impl Default for Redboard {
    fn default() -> Self {
        Self {
            docs: vec![Document::new("Untitled 1".into(), Board::default(), None)],
            active: 0,
            next_id: 2,
            recents: storage::recent(),
            tool: Tool::Pen,
            panel: None,
            drag: None,
            property_edit: None,
            eraser: 32.,
            font: Face::Sans,
            font_size: 32.,
            focus_text: false,
            alphabet: Alphabet::Mixed,
            waiting: None,
            preview: vec![],
            duck: Pet::default(),
            images: HashMap::new(),
            message: None,
            now: 0.,
            close: None,
            quitting: false,
            allow_exit: false,
            canvas: Rect::NOTHING,
            blocked: vec![],
            tab_offset: 0,
        }
    }
}

impl Redboard {
    fn doc(&self) -> &Document {
        &self.docs[self.active]
    }
    fn doc_mut(&mut self) -> &mut Document {
        &mut self.docs[self.active]
    }
    fn notify(&mut self, msg: impl Into<String>) {
        self.message = Some((msg.into(), self.now + 3.5));
    }
    fn toggle(&mut self, p: Panel) {
        self.finish_edit();
        self.panel = if self.panel == Some(p) { None } else { Some(p) };
    }
    fn choose(&mut self, tool: Tool) {
        self.finish_edit();
        self.waiting = None;
        self.doc_mut().selected = None;
        self.tool = tool;
        self.panel = None;
    }
    fn finish_edit(&mut self) {
        if let Some(before) = self.property_edit.take() {
            self.doc_mut().record(before);
        }
    }
    fn switch(&mut self, index: usize) {
        self.finish_edit();
        self.waiting = None;
        self.preview.clear();
        self.panel = None;
        self.active = index;
        self.doc_mut().selected = None;
        self.tab_offset = self.tab_offset.min(index);
        self.duck.set_enabled(false, self.now);
    }
    fn new_tab(&mut self) {
        self.docs.push(Document::new(
            format!("Untitled {}", self.next_id),
            Board::default(),
            None,
        ));
        self.next_id += 1;
        self.switch(self.docs.len() - 1);
    }
    fn open(&mut self, path: PathBuf) {
        if let Some(i) = self
            .docs
            .iter()
            .position(|d| d.path.as_ref() == Some(&path))
        {
            self.switch(i);
        } else {
            match storage::load(&path) {
                Ok(b) => {
                    let mut doc = Document::new(filename(&path), b, Some(path.clone()));
                    doc.view.fit(doc.board.bounds(), self.canvas);
                    if self.docs.len() == 1
                        && self.doc().path.is_none()
                        && !self.doc().dirty()
                        && !self.doc().can_redo()
                    {
                        self.docs[0] = doc;
                    } else {
                        self.docs.push(doc);
                    }
                    self.switch(self.docs.len() - 1);
                }
                Err(e) => {
                    self.notify(format!("Could not open board • {e}"));
                    return;
                }
            }
        }
        storage::remember(&mut self.recents, path);
    }
    fn pick_board(&mut self) {
        self.panel = None;
        if let Some(p) = rfd::FileDialog::new()
            .add_filter("Redboard", &["redboard"])
            .pick_file()
        {
            self.open(p);
        }
    }
    fn save(&mut self, index: usize, save_as: bool) -> bool {
        self.finish_edit();
        let doc = &self.docs[index];
        let path = if save_as || doc.path.is_none() {
            let Some(path) = rfd::FileDialog::new()
                .add_filter("Redboard", &["redboard"])
                .set_file_name(format!("{}.redboard", doc.title))
                .save_file()
            else {
                return false;
            };
            if path.extension().is_none() {
                let path = path.with_extension("redboard");
                if path.exists() {
                    self.notify("File exists. Choose its full name to confirm replacement.");
                    return false;
                }
                path
            } else if !path
                .extension()
                .is_some_and(|s| s.eq_ignore_ascii_case("redboard"))
            {
                self.notify("Use the .redboard extension for editable boards");
                return false;
            } else {
                path
            }
        } else {
            doc.path.clone().unwrap()
        };
        if self
            .docs
            .iter()
            .enumerate()
            .any(|(n, d)| n != index && d.path.as_ref() == Some(&path))
        {
            self.notify("That file is open in another tab");
            return false;
        }
        match storage::save(&doc.board, &path) {
            Ok(()) => {
                let doc = &mut self.docs[index];
                doc.title = filename(&path);
                doc.path = Some(path.clone());
                doc.mark_saved();
                storage::remember(&mut self.recents, path);
                self.notify("Board saved");
                true
            }
            Err(e) => {
                self.notify(format!("Save failed • {e}"));
                false
            }
        }
    }
    fn export(&mut self, format: Format) {
        self.panel = None;
        let ext = format.ext();
        if let Some(mut path) = rfd::FileDialog::new()
            .add_filter(ext.to_uppercase(), &[ext])
            .set_file_name(format!("{}.{ext}", self.doc().title))
            .save_file()
        {
            if path.extension().is_none() {
                path.set_extension(ext);
                if path.exists() {
                    self.notify("File exists. Choose its full name to confirm replacement.");
                    return;
                }
            }
            if !path
                .extension()
                .is_some_and(|s| s.eq_ignore_ascii_case(ext))
            {
                self.notify(format!("Choose a file ending in .{ext}"));
                return;
            }
            match export::encode(&self.doc().board, format)
                .and_then(|bytes| storage::write(&path, &bytes))
            {
                Ok(()) => self.notify(format!("Exported {}", path.display())),
                Err(e) => self.notify(format!("Export failed • {e}")),
            }
        }
    }
    fn remove_tab(&mut self, i: usize) {
        self.finish_edit();
        self.docs.remove(i);
        if self.docs.is_empty() {
            self.docs.push(Document::new(
                format!("Untitled {}", self.next_id),
                Board::default(),
                None,
            ));
            self.next_id += 1;
        }
        self.switch(if self.active > i {
            self.active - 1
        } else {
            self.active.min(self.docs.len() - 1)
        });
    }
    fn request_close(&mut self, i: usize) {
        self.finish_edit();
        self.panel = None;
        self.waiting = None;
        if self.docs[i].dirty() {
            self.close = Some(i)
        } else {
            self.remove_tab(i)
        }
    }
    fn attach(&mut self, path: PathBuf, center: Pos2) {
        if !self.can_draw() {
            return;
        }
        match storage::attach(&path, center, self.doc().view.zoom) {
            Ok(e) => {
                self.choose(Tool::Select);
                let d = self.doc_mut();
                let before = d.board.clone();
                let sel = d.add(e);
                d.selected = Some(sel);
                d.record(before);
                self.panel = Some(Panel::Inspector);
            }
            Err(e) => self.notify(format!("Image import failed • {e}")),
        }
    }
    fn pick_image(&mut self) {
        if let Some(p) = rfd::FileDialog::new()
            .add_filter("Images", &["png", "jpg", "jpeg"])
            .pick_file()
        {
            self.attach(p, self.doc().view.center);
        }
    }
    fn history(&mut self, undo: bool) {
        self.finish_edit();
        self.waiting = None;
        if self.panel == Some(Panel::Inspector) {
            self.panel = None;
        }
        self.doc_mut().history(undo);
    }
    fn delete(&mut self) {
        self.finish_edit();
        let d = self.doc_mut();
        if let Some((l, i)) = d.selected.take() {
            let before = d.board.clone();
            d.board.layers[l].elements.remove(i);
            d.record(before);
            self.panel = None;
        }
    }
    fn can_draw(&mut self) -> bool {
        let d = self.doc();
        if !d.board.layers[d.layer].editable() {
            self.notify("Choose an unlocked, visible layer");
            self.panel = Some(Panel::Layers);
            return false;
        }
        true
    }
    fn fit(&mut self) {
        let c = self.canvas;
        let d = self.doc_mut();
        d.view.fit(d.board.bounds(), c);
    }
    fn scan(&mut self) {
        self.finish_edit();
        self.waiting = None;
        self.preview = recognition::read(&self.doc().board, None, self.alphabet);
        if self.preview.is_empty() {
            self.notify("No freehand ink on visible, unlocked layers");
        } else {
            self.panel = None;
        }
    }
    fn apply_readings(&mut self, rows: &[Reading]) {
        let d = self.doc_mut();
        let before = d.board.clone();
        d.selected = None;
        recognition::apply(&mut d.board, rows);
        d.record(before);
    }
    fn keys(&mut self, ctx: &Context) {
        let key = |k| ctx.input(|i| i.key_pressed(k));
        if key(Key::Escape) {
            self.finish_edit();
            self.panel = None;
            self.waiting = None;
            self.doc_mut().selected = None;
            ctx.memory_mut(|m| m.stop_text_input());
            return;
        }
        let mods = ctx.input(|i| i.modifiers);
        if ctx.wants_keyboard_input() && !(mods.command && key(Key::S)) {
            return;
        }
        if mods.command {
            if key(Key::Z) {
                self.history(!mods.shift)
            }
            if key(Key::Y) {
                self.history(false)
            }
            if key(Key::S) {
                self.save(self.active, mods.shift);
            }
            if key(Key::N) {
                self.new_tab()
            }
            if key(Key::O) {
                self.pick_board()
            }
            if key(Key::W) {
                self.request_close(self.active)
            }
            if key(Key::E) {
                self.toggle(Panel::Export)
            }
            if key(Key::Tab) {
                self.switch((self.active + 1) % self.docs.len())
            }
            return;
        }
        if key(Key::Delete) || key(Key::Backspace) {
            self.delete()
        }
        if key(Key::F) {
            self.fit()
        }
        if key(Key::I) {
            self.pick_image()
        }
        if key(Key::G) {
            self.toggle(Panel::Paper)
        }
        if key(Key::L) {
            self.toggle(Panel::Layers)
        }
        for (k, t) in [
            (Key::P, Tool::Pen),
            (Key::V, Tool::Select),
            (Key::H, Tool::Hand),
            (Key::E, Tool::Eraser),
            (Key::T, Tool::Text),
            (Key::R, Tool::Shape(Figure::Rectangle)),
            (Key::C, Tool::Shape(Figure::Circle)),
            (Key::A, Tool::Shape(Figure::Arrow)),
            (Key::W, Tool::Write),
        ] {
            if key(k) {
                self.choose(t);
            }
        }
        for (i, k) in [
            Key::Num1,
            Key::Num2,
            Key::Num3,
            Key::Num4,
            Key::Num5,
            Key::Num6,
            Key::Num7,
            Key::Num8,
            Key::Num9,
            Key::Num0,
        ]
        .into_iter()
        .enumerate()
        {
            if key(k) {
                self.doc_mut().preset = i;
            }
        }
    }
    fn ui(&mut self, ctx: &Context) {
        self.now = ctx.input(|i| i.time);
        if ctx.input(|i| i.viewport().close_requested())
            && !self.allow_exit
            && self.docs.iter().any(Document::dirty)
        {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            self.quitting = true;
            self.request_close(self.docs.iter().position(Document::dirty).unwrap());
        }
        if self.close.is_some() {
            self.end();
        }
        let modal = self.close.is_some() || !self.preview.is_empty();
        if !modal && self.drag.is_none() {
            self.keys(ctx);
            for file in ctx.input(|i| i.raw.dropped_files.clone()) {
                if let Some(p) = file.path {
                    if p.extension()
                        .is_some_and(|s| s.eq_ignore_ascii_case("redboard"))
                    {
                        self.open(p);
                    } else {
                        let point = ctx.pointer_hover_pos().unwrap_or(self.canvas.center());
                        self.attach(p, self.doc().view.world(point, self.canvas));
                    }
                }
            }
        }
        self.blocked.clear();
        CentralPanel::default().frame(Frame::NONE).show(ctx, |ui| {
            let rect = ui.max_rect();
            self.canvas = Rect::from_min_max(rect.min + vec2(0., 60.), rect.max);
            let canvas_painter = ui.painter().with_clip_rect(self.canvas);
            self.paint_board(ctx, &canvas_painter);
            ui.add_enabled_ui(!modal && self.drag.is_none(), |ui| self.toolbar(ui, rect));
            if !modal && self.close.is_none() && self.preview.is_empty() {
                self.panels(ctx);
                if self.preview.is_empty() {
                    self.handle_canvas(ctx, &canvas_painter);
                    if self.duck.enabled {
                        self.animate(ctx, &canvas_painter);
                    }
                }
            }
        });
        self.modals(ctx);
        if let Some((msg, until)) = &self.message {
            if *until > self.now {
                Area::new(Id::new("status"))
                    .order(Order::Tooltip)
                    .anchor(Align2::CENTER_TOP, vec2(0., 82.))
                    .show(ctx, |ui| {
                        panels::frame().show(ui, |ui| {
                            ui.set_max_width(540.);
                            ui.label(msg);
                        });
                    });
                ctx.request_repaint_after(Duration::from_secs_f64(*until - self.now));
            } else {
                self.message = None;
            }
        }
        self.images.retain(|_, (weak, _)| weak.strong_count() > 0);
    }
}

fn filename(p: &Path) -> String {
    p.file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}
impl eframe::App for Redboard {
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        self.ui(ctx);
    }
}
fn setup(ctx: &Context) {
    let mut style = egui::Style {
        visuals: Visuals::dark(),
        ..Default::default()
    };
    style.visuals.panel_fill = icons::PANEL;
    style.visuals.window_fill = icons::PANEL;
    style.visuals.selection.bg_fill = Color32::from_rgb(153, 60, 57);
    style.visuals.widgets.active.bg_fill = icons::ACCENT;
    style.visuals.widgets.hovered.bg_fill = icons::HOVER;
    style.visuals.widgets.inactive.bg_fill = Color32::from_rgb(46, 49, 58);
    style.visuals.widgets.noninteractive.fg_stroke.color = icons::TEXT;
    style.visuals.widgets.inactive.fg_stroke.color = icons::TEXT;
    style.visuals.override_text_color = Some(icons::TEXT);
    style.spacing.item_spacing = vec2(8., 9.);
    style.spacing.button_padding = vec2(10., 7.);
    style.spacing.interact_size.y = 28.;
    style
        .text_styles
        .insert(TextStyle::Body, FontId::proportional(14.));
    style
        .text_styles
        .insert(TextStyle::Button, FontId::proportional(14.));
    ctx.set_style(style);
}

fn app_title() -> String {
    format!("Redboard v{}", include_str!("../VERSION").trim())
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_title(app_title())
            .with_app_id("redboard")
            .with_icon(icons::app_icon())
            .with_inner_size([1320., 840.])
            .with_min_inner_size([820., 610.]),
        ..Default::default()
    };
    eframe::run_native(
        "Redboard",
        options,
        Box::new(|cc| {
            setup(&cc.egui_ctx);
            let mut app = Redboard {
                canvas: Rect::from_min_size(Pos2::ZERO, vec2(1320., 780.)),
                ..Default::default()
            };
            for arg in std::env::args_os().skip(1) {
                app.open(arg.into());
            }
            Ok(Box::new(app))
        }),
    )
}
