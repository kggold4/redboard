use super::*;
use icons::{icon, Icon, ACCENT, BORDER, MUTED, PANEL, TEXT};

pub fn frame() -> Frame {
    Frame::new()
        .corner_radius(14)
        .inner_margin(16)
        .fill(PANEL)
        .stroke(Stroke::new(1.0f32, BORDER))
        .shadow(toolbar::shadow())
}
fn action(ui: &mut Ui, title: &str) -> bool {
    ui.add_sized(
        [ui.available_width(), 34.],
        Button::new(RichText::new(title).color(Color32::WHITE))
            .fill(ACCENT)
            .corner_radius(8),
    )
    .clicked()
}
fn row(ui: &mut Ui, i: Icon, name: &str, key: &str) -> bool {
    let (r, res) = ui.allocate_exact_size(vec2(ui.available_width(), 31.), Sense::click());
    let p = ui.painter();
    if res.hovered() {
        p.rect_filled(r, 7, icons::HOVER);
    }
    icon(p, r.left_center() + vec2(15., 0.), i, 17., TEXT);
    p.text(
        r.left_center() + vec2(32., 0.),
        Align2::LEFT_CENTER,
        name,
        FontId::proportional(14.),
        TEXT,
    );
    p.text(
        r.right_center() - vec2(7., 0.),
        Align2::RIGHT_CENTER,
        key,
        FontId::proportional(12.),
        MUTED,
    );
    res.on_hover_cursor(CursorIcon::PointingHand).clicked()
}
fn hint(ui: &mut Ui, text: &str) {
    ui.label(RichText::new(text).color(MUTED).size(13.));
}
fn color(ui: &mut Ui, label: &str, value: &mut Rgb) {
    ui.horizontal(|ui| {
        ui.color_edit_button_srgb(value);
        ui.label(label);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.monospace(format!("#{:02X}{:02X}{:02X}", value[0], value[1], value[2]));
        });
    });
}
fn opacity(ui: &mut Ui, b: &mut Brush) {
    let mut pct = (b.opacity as f32 / 2.55).round();
    if ui
        .add(
            Slider::new(&mut pct, 1.0..=100.)
                .integer()
                .suffix("%")
                .text("Opacity"),
        )
        .changed()
    {
        b.opacity = (pct * 2.55).round() as u8;
    }
}
fn brush(ui: &mut Ui, b: &mut Brush) {
    color(ui, "Color", &mut b.color);
    ui.add(
        Slider::new(&mut b.width, 1.0..=64.)
            .integer()
            .suffix(" px")
            .text("Size"),
    );
    opacity(ui, b);
    ui.horizontal(|ui| {
        for v in [
            board::Style::Clean,
            board::Style::Dashed,
            board::Style::Marker,
        ] {
            ui.selectable_value(&mut b.style, v, format!("{v:?}"));
        }
    });
}
fn alphabet(ui: &mut Ui, v: &mut Alphabet) {
    ui.horizontal(|ui| {
        ui.selectable_value(v, Alphabet::Mixed, "Mixed");
        ui.selectable_value(v, Alphabet::Letters, "Letters");
        ui.selectable_value(v, Alphabet::Digits, "Digits");
    });
}

impl Redboard {
    pub fn panels(&mut self, ctx: &Context) {
        if !ctx.input(|i| i.pointer.any_down()) {
            self.finish_edit();
        }
        let Some(panel) = self.panel else { return };
        let r = self.canvas;
        let right = (Align2::RIGHT_TOP, r.right_top() + vec2(-20., 82.));
        let (title, (pivot, pos)) = match panel {
            Panel::File => ("Boards", (Align2::LEFT_TOP, r.left_top() + vec2(14., 6.))),
            Panel::Export => (
                "Export board",
                (Align2::RIGHT_TOP, r.right_top() + vec2(-20., 6.)),
            ),
            Panel::Brush => (
                "Tool settings",
                (Align2::CENTER_BOTTOM, r.center_bottom() - vec2(0., 84.)),
            ),
            Panel::Shapes => (
                "Shapes",
                (Align2::LEFT_CENTER, r.left_center() + vec2(88., 32.)),
            ),
            Panel::Layers => ("Layers", right),
            Panel::Paper => ("Board & grid", right),
            Panel::Inspector => ("Selection", right),
            Panel::Recognition => ("Handwriting", right),
            Panel::Duck => ("Duck mode", right),
            Panel::Help => (
                "Shortcuts",
                (Align2::RIGHT_BOTTOM, r.right_bottom() - vec2(20., 80.)),
            ),
        };
        let response = Area::new(Id::new(("panel", title)))
            .order(Order::Foreground)
            .movable(false)
            .pivot(pivot)
            .fixed_pos(pos)
            .default_size(vec2(293., 330.))
            .show(ctx, |ui| {
                frame().show(ui, |ui| {
                    ui.set_width(258.);
                    ui.horizontal(|ui| {
                        ui.heading(title);
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui.small_button("×").clicked() {
                                self.panel = None;
                            }
                        });
                    });
                    ui.separator();
                    let changes = matches!(
                        panel,
                        Panel::Brush | Panel::Layers | Panel::Paper | Panel::Inspector
                    );
                    let before = changes.then(|| self.doc().board.clone());
                    self.panel_contents(ui, panel);
                    if let Some(before) = before {
                        if before != self.doc().board {
                            if ctx.input(|i| i.pointer.any_down()) {
                                self.property_edit.get_or_insert(before);
                            } else {
                                self.doc_mut().record(before);
                            }
                            ctx.request_repaint();
                        }
                    }
                });
            });
        self.blocked.push(response.response.rect.expand(3.));
    }
    fn panel_contents(&mut self, ui: &mut Ui, panel: Panel) {
        match panel {
            Panel::File => self.file_menu(ui),
            Panel::Shapes => {
                for (i, f, key) in [
                    (Icon::Rect, Figure::Rectangle, "R"),
                    (Icon::Triangle, Figure::Triangle, ""),
                    (Icon::Circle, Figure::Circle, "C"),
                    (Icon::Arrow, Figure::Arrow, "A"),
                ] {
                    if row(ui, i, &format!("{f:?}"), key) {
                        self.choose(Tool::Shape(f));
                    }
                }
            }
            Panel::Brush => self.brush_menu(ui),
            Panel::Paper => self.paper_menu(ui),
            Panel::Layers => self.layer_menu(ui),
            Panel::Inspector => self.inspector(ui),
            Panel::Recognition => {
                hint(ui,"Print separate letters or digits. Pause briefly to convert new ink to editable text.");
                alphabet(ui, &mut self.alphabet);
                ui.separator();
                hint(
                    ui,
                    "Review freehand ink across all visible, unlocked layers.",
                );
                if row(ui, Icon::Scan, "Read all ink", "") {
                    self.scan();
                }
            }
            Panel::Export => {
                hint(
                    ui,
                    "All visible layers and the board background, cropped to your drawing.",
                );
                for (fmt, label) in [
                    (Format::Png, "PNG image"),
                    (Format::Jpg, "JPEG image"),
                    (Format::Pdf, "PDF document"),
                ] {
                    if row(ui, Icon::Export, label, &format!(".{}", fmt.ext())) {
                        self.export(fmt);
                    }
                }
            }
            Panel::Duck => {
                let mut enabled = self.duck.enabled;
                if ui.checkbox(&mut enabled, "Release the duck").changed() {
                    self.duck.set_enabled(enabled, self.now);
                }
                ui.checkbox(&mut self.duck.mess, "Move and erase drawings");
                ui.separator();
                ui.scope(|ui| {
                    ui.spacing_mut().item_spacing.y = 1.;
                    ui.spacing_mut().interact_size.y = 22.;
                    ui.spacing_mut().slider_width = ui.available_width();
                    ui.visuals_mut().selection.bg_fill = ACCENT;

                    let label = ui.label("Activity");
                    let mut level = self.duck.intensity();
                    let slider = ui
                        .add(
                            Slider::new(&mut level, 0..=100)
                                .show_value(false)
                                .trailing_fill(true),
                        )
                        .labelled_by(label.id);
                    if slider.changed() {
                        self.duck.set_intensity(level);
                    }
                    ui.painter().text(
                        pos2(slider.rect.right(), label.rect.center().y),
                        Align2::RIGHT_CENTER,
                        format!("{level}%"),
                        FontId::proportional(14.),
                        ACCENT,
                    );
                    ui.horizontal(|ui| {
                        hint(ui, "Low");
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            hint(ui, "High");
                        });
                        ui.painter().text(
                            pos2(slider.rect.center().x, ui.min_rect().center().y),
                            Align2::CENTER_CENTER,
                            format!("1–{} seconds away", self.duck.max_away_seconds()),
                            FontId::proportional(13.),
                            TEXT,
                        );
                    });
                });
                if self.duck.intensity() == 100 {
                    hint(
                        ui,
                        "At maximum activity, a chase lasts until you click the duck or leave the canvas.",
                    );
                } else {
                    hint(
                        ui,
                        "Slide right for longer chases and more pranks. Click the duck to fight back.",
                    );
                }
                hint(
                    ui,
                    "Hover over the duck to wake it or rescue a drawing. Undo a prank with Ctrl+Z.",
                );
            }
            Panel::Help => {
                let shortcuts = [
                    ("Draw / erase", "P  /  E"),
                    ("Select / delete", "V  /  Del"),
                    ("Text / image", "T  /  I"),
                    ("Rectangle / circle", "R  /  C"),
                    ("Arrow / handwriting", "A  /  W"),
                    ("Pan", "Space + drag"),
                    ("Zoom / fit", "Wheel  /  F"),
                    ("Presets", "1–9, 0"),
                    ("Grid / layers", "G  /  L"),
                    ("Undo / redo", "Ctrl+Z  /  Ctrl+Y"),
                    ("New / open", "Ctrl+N  /  Ctrl+O"),
                    ("Save / export", "Ctrl+S  /  Ctrl+E"),
                    ("Close tab", "Ctrl+W"),
                ];
                for (name, key) in shortcuts {
                    ui.horizontal(|ui| {
                        ui.label(name);
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.colored_label(MUTED, key);
                        });
                    });
                }
                hint(ui,"Right-click a color to edit its preset. Select an object to change its properties.");
            }
        }
    }
    fn file_menu(&mut self, ui: &mut Ui) {
        if row(ui, Icon::Plus, "New board", "Ctrl+N") {
            self.new_tab();
        }
        if row(ui, Icon::Folder, "Open board", "Ctrl+O") {
            self.pick_board();
        }
        if row(ui, Icon::Save, "Save", "Ctrl+S") {
            self.panel = None;
            self.save(self.active, false);
        }
        if row(ui, Icon::File, "Save as…", "Ctrl+Shift+S") {
            self.panel = None;
            self.save(self.active, true);
        }
        if row(ui, Icon::Scan, "Read all ink", "") {
            self.scan();
        }
        ui.separator();
        hint(ui, "Recent boards");
        if self.recents.is_empty() {
            ui.label("No recent boards");
        }
        ScrollArea::vertical().max_height(208.).show(ui, |ui| {
            for path in self.recents.clone() {
                if ui
                    .add(Button::new(filename(&path)).truncate().frame(false))
                    .on_hover_text(path.display().to_string())
                    .clicked()
                {
                    self.panel = None;
                    self.open(path);
                    break;
                }
            }
        });
        ui.separator();
        hint(ui, &app_title());
    }
    fn brush_menu(&mut self, ui: &mut Ui) {
        if self.tool == Tool::Eraser {
            ui.add(
                Slider::new(&mut self.eraser, 4.0..=180.)
                    .integer()
                    .suffix(" px")
                    .text("Diameter"),
            );
            hint(ui, "Erases whole objects touched by the circle.");
        } else {
            let i = self.doc().preset;
            ui.label(format!("Brush preset {}", i + 1));
            let b = &mut self.doc_mut().board.brushes[i];
            brush(ui, b);
            if ui.button("Restore preset").clicked() {
                *b = Brush::new(COLORS[i]);
            }
            if self.tool == Tool::Text {
                ui.separator();
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut self.font, Face::Sans, "Sans");
                    ui.selectable_value(&mut self.font, Face::Mono, "Mono");
                });
                ui.add(Slider::new(&mut self.font_size, 8.0..=160.).text("Text size"));
            }
        }
    }
    fn paper_menu(&mut self, ui: &mut Ui) {
        let b = &mut self.doc_mut().board;
        color(ui, "Background", &mut b.paper);
        ui.horizontal(|ui| {
            for (i, c) in PAPERS.into_iter().enumerate() {
                let (r, res) = ui.allocate_exact_size(vec2(56., 32.), Sense::click());
                ui.painter().rect(
                    r,
                    7,
                    canvas::rgb(c, 255),
                    Stroke::new(1.5f32, if c == b.paper { ACCENT } else { BORDER }),
                    StrokeKind::Inside,
                );
                if b.paper == c {
                    icon(
                        ui.painter(),
                        r.center(),
                        Icon::Check,
                        18.,
                        if i < 2 { PANEL } else { TEXT },
                    );
                }
                if res
                    .on_hover_text(["White", "Grey", "Dark grey", "Black"][i])
                    .clicked()
                {
                    b.paper = c;
                }
            }
        });
        ui.separator();
        ui.horizontal(|ui| {
            for v in [board::Grid::Plain, board::Grid::Lines, board::Grid::Dots] {
                ui.selectable_value(&mut b.grid, v, format!("{v:?}"));
            }
        });
        ui.add_enabled(
            b.grid != board::Grid::Plain,
            Slider::new(&mut b.spacing, 8.0..=128.)
                .integer()
                .suffix(" px")
                .text("Grid"),
        );
        hint(ui, "Grid contrast follows your background.");
    }
    fn layer_menu(&mut self, ui: &mut Ui) {
        let d = self.doc_mut();
        if action(ui, "+   New layer") {
            d.layer = d.board.layers.len();
            d.board.layers.push(Layer::new(d.layer + 1));
            d.selected = None;
        }
        ScrollArea::vertical().max_height(168.).show(ui, |ui| {
            for (i, l) in d.board.layers.iter().enumerate().rev() {
                let status = if !l.visible {
                    "Hidden"
                } else if l.locked {
                    "Locked"
                } else {
                    ""
                };
                if ui
                    .add_sized(
                        [248., 29.],
                        Button::new(format!("{}    {}   {status}", l.name, l.elements.len()))
                            .selected(i == d.layer)
                            .truncate(),
                    )
                    .clicked()
                {
                    d.layer = i;
                    d.selected = None;
                }
            }
        });
        ui.separator();
        let n = d.board.layers.len();
        let l = &mut d.board.layers[d.layer];
        ui.add(TextEdit::singleline(&mut l.name).desired_width(244.));
        ui.horizontal(|ui| {
            ui.checkbox(&mut l.visible, "Visible");
            ui.checkbox(&mut l.locked, "Locked");
        });
        if !l.editable() {
            d.selected = None;
        }
        ui.horizontal(|ui| {
            for (name, can, offset) in [("Raise", d.layer + 1 < n, 1), ("Lower", d.layer > 0, -1)] {
                if ui.add_enabled(can, Button::new(name)).clicked() {
                    let to = d.layer.saturating_add_signed(offset);
                    d.board.layers.swap(d.layer, to);
                    d.layer = to;
                    d.selected = None;
                }
            }
            if ui.add_enabled(n > 1, Button::new("Remove")).clicked() {
                d.board.layers.remove(d.layer);
                d.layer = d.layer.min(n - 2);
                d.selected = None;
            }
        });
        self.waiting = None;
    }
    fn inspector(&mut self, ui: &mut Ui) {
        let Some(sel) = self.doc().selected else {
            self.panel = None;
            return;
        };
        let focus = std::mem::take(&mut self.focus_text);
        let d = self.doc_mut();
        let mut value = (*d.board.layers[sel.0].elements[sel.1]).clone();
        match &mut value.item {
            Item::Text {
                text, face, size, ..
            } => {
                let mut out = TextEdit::multiline(text)
                    .desired_rows(3)
                    .desired_width(244.)
                    .show(ui);
                if focus {
                    use egui::text::{CCursor, CCursorRange};
                    out.response.request_focus();
                    out.state.cursor.set_char_range(Some(CCursorRange::two(
                        CCursor::new(0),
                        CCursor::new(text.chars().count()),
                    )));
                    out.state.store(ui.ctx(), out.response.id);
                }
                ui.horizontal(|ui| {
                    ui.selectable_value(face, Face::Sans, "Sans");
                    ui.selectable_value(face, Face::Mono, "Mono");
                });
                ui.add(
                    Slider::new(size, 8.0..=160.)
                        .integer()
                        .suffix(" px")
                        .text("Size"),
                );
                color(ui, "Text color", &mut value.brush.color);
                opacity(ui, &mut value.brush);
            }
            Item::Picture { size, .. } => {
                let mut w = size.x;
                if ui
                    .add(
                        Slider::new(&mut w, 10.0..=8192.)
                            .logarithmic(true)
                            .suffix(" px")
                            .text("Width")
                            .clamping(SliderClamping::Edits),
                    )
                    .changed()
                {
                    *size *= w / size.x;
                }
                opacity(ui, &mut value.brush);
            }
            Item::Shape {
                kind,
                a,
                b,
                start,
                end,
            } => {
                ui.label(format!("{kind:?}"));
                brush(ui, &mut value.brush);
                if *kind == Figure::Arrow {
                    ui.horizontal(|ui| {
                        ui.checkbox(start, "Start head");
                        ui.checkbox(end, "End head");
                    });
                }
                ui.horizontal(|ui| {
                    ui.label("Size");
                    if ui.button("− 10%").clicked() {
                        *b = *a + (*b - *a) * 0.9;
                    }
                    if ui.button("+ 10%").clicked() {
                        *b = *a + (*b - *a) * 1.1;
                    }
                });
            }
            Item::Ink(_) => brush(ui, &mut value.brush),
        }
        if value != *d.board.layers[sel.0].elements[sel.1] {
            d.board.layers[sel.0].elements[sel.1] = Arc::new(value);
        }
        if d.board.layers.len() > 1 {
            let mut layer = sel.0;
            ComboBox::from_label("Layer")
                .selected_text(&d.board.layers[layer].name)
                .show_ui(ui, |ui| {
                    for (i, l) in d
                        .board
                        .layers
                        .iter()
                        .enumerate()
                        .filter(|(_, l)| l.editable())
                    {
                        ui.selectable_value(&mut layer, i, &l.name);
                    }
                });
            if layer != sel.0 {
                let e = d.board.layers[sel.0].elements.remove(sel.1);
                d.layer = layer;
                let l = &mut d.board.layers[layer];
                d.selected = Some((layer, l.elements.len()));
                l.elements.push(e);
            }
        }
        ui.separator();
        if ui.button("Delete selection").clicked() {
            let (l, i) = d.selected.take().unwrap();
            d.board.layers[l].elements.remove(i);
            self.panel = None;
        }
    }
    pub fn modals(&mut self, ctx: &Context) {
        if let Some(index) = self.close {
            Modal::new(Id::new("close")).frame(frame()).show(ctx, |ui| {
                ui.set_width(330.);
                ui.heading("Save changes?");
                ui.label(format!("{} has unsaved changes.", self.docs[index].title));
                ui.horizontal(|ui| {
                    if ui.button("Cancel").clicked() || ctx.input(|i| i.key_pressed(Key::Escape)) {
                        self.close = None;
                        self.quitting = false;
                    }
                    let discard = ui.button("Discard").clicked();
                    let saved = ui.button("Save").clicked() && self.save(index, false);
                    if discard || saved {
                        self.close = None;
                        self.remove_tab(index);
                        if self.quitting {
                            if let Some(i) = self.docs.iter().position(Document::dirty) {
                                self.close = Some(i);
                            } else {
                                self.allow_exit = true;
                                ctx.send_viewport_cmd(ViewportCommand::Close);
                            }
                        }
                    }
                });
            });
        } else if !self.preview.is_empty() {
            Modal::new(Id::new("recognition"))
                .frame(frame())
                .show(ctx, |ui| self.review(ui));
        }
    }
    fn review(&mut self, ui: &mut Ui) {
        ui.set_width(416.);
        ui.heading("Review handwriting");
        hint(
            ui,
            "Correct a line or clear it to keep the ink. Ctrl+Z restores all converted ink.",
        );
        let old = self.alphabet;
        alphabet(ui, &mut self.alphabet);
        if old != self.alphabet {
            self.scan();
        }
        ScrollArea::vertical().max_height(292.).show(ui, |ui| {
            for row in &mut self.preview {
                hint(ui, &self.docs[self.active].board.layers[row.layer].name);
                ui.add(TextEdit::singleline(&mut row.text).desired_width(380.));
            }
        });
        ui.horizontal(|ui| {
            if ui.button("Cancel").clicked() || ui.input(|i| i.key_pressed(Key::Escape)) {
                self.preview.clear();
            }
            if action(ui, "Convert to text") {
                let rows = std::mem::take(&mut self.preview);
                self.apply_readings(&rows);
            }
        });
    }
}
