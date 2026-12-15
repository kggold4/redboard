use super::*;
use icons::{icon, Icon, ACCENT, BORDER, HOVER, MUTED, PANEL, TEXT};

fn area(c: Pos2, w: f32, h: f32) -> Rect {
    Rect::from_center_size(c, vec2(w, h))
}
fn label(p: &Painter, c: Pos2, s: &str, size: f32, color: Color32) {
    p.text(
        c,
        Align2::CENTER_CENTER,
        s,
        FontId::proportional(size),
        color,
    );
}
pub fn shadow() -> epaint::Shadow {
    epaint::Shadow {
        offset: [0, 5],
        blur: 16,
        spread: 0,
        color: Color32::from_black_alpha(76),
    }
}
fn tile(p: &Painter, r: Rect, radius: u8) {
    p.add(shadow().as_shape(r, CornerRadius::same(radius)));
    p.rect(
        r,
        radius,
        PANEL,
        Stroke::new(1.0f32, BORDER),
        StrokeKind::Inside,
    );
}
fn hot(ui: &Ui, r: Rect, tip: &str) -> Response {
    ui.interact(
        r,
        ui.id()
            .with((tip, r.center().x as i32, r.center().y as i32)),
        Sense::click(),
    )
    .on_hover_cursor(CursorIcon::PointingHand)
    .on_hover_text(tip)
}
fn button(ui: &Ui, c: Pos2, i: Icon, active: bool, tip: &str, size: f32) -> bool {
    let r = area(c, size, size);
    let res = hot(ui, r, tip);
    if active || res.hovered() {
        ui.painter()
            .rect_filled(r, 9, if active { ACCENT } else { HOVER });
    }
    icon(
        ui.painter(),
        c,
        i,
        size * 0.58,
        if active { Color32::WHITE } else { TEXT },
    );
    res.clicked()
}
fn divider(p: &Painter, c: Pos2) {
    p.line_segment(
        [c - vec2(0., 11.), c + vec2(0., 11.)],
        Stroke::new(1.0f32, BORDER),
    );
}
impl Redboard {
    pub fn toolbar(&mut self, ui: &mut Ui, r: Rect) {
        self.topbar(ui, r);
        self.tools(ui);
        self.palette(ui, r);
        let p = ui.painter();
        let left = r.left() + 20.;
        let bottom = r.bottom() - 44.;
        let zoom = area(pos2(left + 88., bottom), 176., 44.);
        self.blocked.push(zoom);
        tile(p, zoom, 13);
        let c = |x| pos2(left + x, bottom);
        for (x, i, f, t) in [
            (22., Icon::Minus, 0.8, "Zoom out"),
            (108., Icon::Plus, 1.25, "Zoom in"),
        ] {
            if button(ui, c(x), i, false, t, 32.) {
                let r = self.canvas;
                self.doc_mut().view.zoom_at(r.center(), r, f);
            }
        }
        let reset = hot(ui, area(c(65.), 51., 32.), "Reset to 100%");
        label(
            p,
            c(65.),
            &format!("{:.0}%", self.doc().view.zoom * 100.),
            14.,
            if reset.hovered() { ACCENT } else { TEXT },
        );
        if reset.clicked() {
            self.doc_mut().view.zoom = 1.;
        }
        divider(p, c(130.));
        if button(ui, c(153.), Icon::Fit, false, "Fit drawing   F", 32.) {
            self.fit();
        }
        let help = area(pos2(r.right() - 42., bottom), 44., 44.);
        self.blocked.push(help);
        tile(p, help, 13);
        if button(
            ui,
            help.center(),
            Icon::Help,
            self.panel == Some(Panel::Help),
            "Help & shortcuts",
            34.,
        ) {
            self.toggle(Panel::Help);
        }
    }
    fn topbar(&mut self, ui: &Ui, r: Rect) {
        let p = ui.painter();
        let c = |x| pos2(x, r.top() + 30.);
        let right = r.right();
        let top = Rect::from_min_size(r.min, vec2(r.width(), 60.));
        p.rect_filled(top, 0, Color32::from_rgb(22, 24, 29));
        p.hline(top.x_range(), top.bottom(), Stroke::new(1.0f32, BORDER));
        let menu = area(c(91.), 156., 42.);
        let res = hot(ui, menu, "File menu");
        if res.hovered() || self.panel == Some(Panel::File) {
            p.rect_filled(menu, 9, HOVER);
        }
        icons::logo(p, c(36.), 31.);
        label(p, c(101.), "Redboard", 18., TEXT);
        icon(p, c(155.), Icon::Chevron, 15., MUTED);
        if res.clicked() {
            self.toggle(Panel::File);
        }
        divider(p, c(180.));
        let available = r.width() - 518.;
        let capacity = (available / 132.).floor().max(1.) as usize;
        let overflow = self.docs.len() > capacity;
        let n = capacity.min(self.docs.len());
        if self.active >= self.tab_offset + n {
            self.tab_offset = self.active + 1 - n;
        }
        self.tab_offset = self.tab_offset.min(self.active).min(self.docs.len() - n);
        let w = ((available - if overflow { 62. } else { 0. }) / n as f32).min(194.);
        let start = 195.;
        let mut close = None;
        for j in 0..n {
            let idx = self.tab_offset + j;
            let x = start + w * j as f32;
            let tab = area(c(x + w / 2.), w - 4., 38.);
            let active = self.active == idx;
            let doc = &self.docs[idx];
            let res = hot(
                ui,
                Rect::from_min_max(tab.min, tab.max - vec2(33., 0.)),
                &doc.title,
            );
            if active || res.hovered() {
                p.rect_filled(
                    tab,
                    9,
                    if active {
                        Color32::from_rgb(51, 54, 63)
                    } else {
                        HOVER
                    },
                );
            }
            let color = if active { TEXT } else { MUTED };
            icon(
                p,
                c(x + 21.),
                Icon::File,
                17.,
                if active { ACCENT } else { color },
            );
            let text = p.layout(
                doc.title.clone(),
                FontId::proportional(14.),
                color,
                f32::INFINITY,
            );
            p.with_clip_rect(Rect::from_min_max(tab.min, tab.max - vec2(36., 0.)))
                .galley(c(x + 37.) - vec2(0., text.size().y / 2.), text, color);
            let q = c(x + w - 23.);
            let exit = hot(ui, area(q, 28., 28.), "Close tab   Ctrl+W");
            if exit.hovered() {
                p.rect_filled(area(q, 24., 24.), 6, BORDER);
            }
            if doc.dirty() && !exit.hovered() {
                p.circle_filled(q, 3.5, ACCENT);
            } else {
                icon(p, q, Icon::Close, 14., MUTED);
            }
            if res.clicked() {
                self.switch(idx);
            }
            if exit.clicked() {
                close = Some(idx);
            }
        }
        let mut x = start + w * n as f32;
        if overflow {
            for (offset, i, tip) in [
                (-1, Icon::Back, "Previous board"),
                (1, Icon::Next, "Next board"),
            ] {
                if button(ui, c(x + 14.), i, false, tip, 27.) {
                    self.switch(
                        self.active
                            .saturating_add_signed(offset)
                            .min(self.docs.len() - 1),
                    );
                }
                x += 30.;
            }
        }
        if button(ui, c(x + 19.), Icon::Plus, false, "New board   Ctrl+N", 34.) {
            self.new_tab();
        }
        if let Some(i) = close {
            self.request_close(i);
        }
        for (offset, i, enabled, undo, tip) in [
            (
                250.,
                Icon::Undo,
                self.doc().can_undo(),
                true,
                "Undo   Ctrl+Z",
            ),
            (
                209.,
                Icon::Redo,
                self.doc().can_redo(),
                false,
                "Redo   Ctrl+Y",
            ),
        ] {
            if enabled {
                if button(ui, c(right - offset), i, false, tip, 35.) {
                    self.history(undo);
                }
            } else {
                icon(p, c(right - offset), i, 20., Color32::from_gray(117));
            }
        }
        divider(p, c(right - 177.));
        if button(
            ui,
            c(right - 146.),
            Icon::Save,
            false,
            "Save board   Ctrl+S",
            35.,
        ) {
            self.save(self.active, false);
        }
        let e = area(c(right - 69.), 100., 36.);
        let res = hot(ui, e, "Export PNG, JPG or PDF   Ctrl+E");
        p.rect_filled(
            e,
            9,
            if res.hovered() {
                Color32::from_rgb(255, 121, 108)
            } else {
                ACCENT
            },
        );
        icon(p, c(right - 95.), Icon::Export, 19., Color32::WHITE);
        label(p, c(right - 57.), "Export", 15., Color32::WHITE);
        if res.clicked() {
            self.toggle(Panel::Export);
        }
    }
    fn tools(&mut self, ui: &Ui) {
        let p = ui.painter();
        let h = (self.canvas.height() - 125.).clamp(367., 425.);
        let rail = area(pos2(48., self.canvas.center().y - 19.), 56., h);
        self.blocked.push(rail);
        tile(p, rail, 16);
        let step = (h - 35.) / 9.;
        let shape = matches!(self.tool,Tool::Shape(k) if k!=Figure::Arrow);
        let tools = [
            (Icon::Select, Tool::Select, "Select & move   V"),
            (Icon::Hand, Tool::Hand, "Pan   H  /  Space"),
            (Icon::Pen, Tool::Pen, "Pen   P"),
            (Icon::Eraser, Tool::Eraser, "Eraser   E"),
            (Icon::Text, Tool::Text, "Text   T"),
            (
                Icon::Shapes,
                Tool::Shape(Figure::Rectangle),
                "Shapes   R / C",
            ),
            (Icon::Arrow, Tool::Shape(Figure::Arrow), "Arrow   A"),
            (Icon::Image, Tool::Select, "Attach image   I"),
            (Icon::Write, Tool::Write, "Handwriting   W"),
        ];
        for (j, (i, t, tip)) in tools.into_iter().enumerate() {
            let y = rail.top()
                + 8.
                + step * (j as f32 + 0.5)
                + if j >= 8 {
                    19.
                } else if j >= 2 {
                    10.
                } else {
                    0.
                };
            if j == 2 || j == 8 {
                p.hline(
                    rail.x_range().shrink(12.),
                    y - step / 2. - 5.,
                    Stroke::new(1.0f32, BORDER),
                );
            }
            let center = pos2(48., y);
            let selected = match i {
                Icon::Image => false,
                Icon::Shapes => shape || self.panel == Some(Panel::Shapes),
                _ => t == self.tool,
            };
            if button(ui, center, i, selected, tip, step.min(40.)) {
                match i {
                    Icon::Image => self.pick_image(),
                    Icon::Shapes => self.toggle(Panel::Shapes),
                    Icon::Write => {
                        self.choose(Tool::Write);
                        self.panel = Some(Panel::Recognition);
                    }
                    _ => self.choose(t),
                }
            }
            if i == Icon::Shapes {
                let b = center + vec2(15., 15.);
                p.add(Shape::convex_polygon(
                    vec![b, b - vec2(5., 0.), b - vec2(0., 5.)],
                    MUTED,
                    Stroke::NONE,
                ));
            }
        }
        let box_ = area(self.canvas.right_top() + vec2(-94., 45.), 148., 48.);
        self.blocked.push(box_);
        tile(p, box_, 14);
        for (offset, i, panel, tip) in [
            (-46., Icon::Layers, Panel::Layers, "Layers   L"),
            (0., Icon::Grid, Panel::Paper, "Board & grid   G"),
            (46., Icon::Duck, Panel::Duck, "Duck mode"),
        ] {
            let center = box_.center() + vec2(offset, 0.);
            if button(
                ui,
                center,
                i,
                self.panel == Some(panel) || (panel == Panel::Duck && self.duck.enabled),
                tip,
                36.,
            ) {
                self.toggle(panel);
            }
        }
    }
    fn palette(&mut self, ui: &Ui, r: Rect) {
        let p = ui.painter();
        let eraser = self.tool == Tool::Eraser;
        let step = ((r.width() - 500.) / 10.).clamp(30., 38.);
        let w = if eraser { 190. } else { step * 10. + 204. };
        let cx = r.center().x.max(210. + w / 2.);
        let bar = area(pos2(cx, r.bottom() - 44.), w, 56.);
        self.blocked.push(bar);
        tile(p, bar, 16);
        let at = |x| pos2(bar.left() + x, bar.center().y);
        let brush = self.doc().brush();
        if !eraser {
            for i in 0..10 {
                let b = self.doc().board.brushes[i];
                let c = at(12. + step * (i as f32 + 0.5));
                let response = hot(
                    ui,
                    area(c, step - 1., 40.),
                    &format!("Preset {}   •   Right-click to edit", i + 1),
                );
                let selected = self.doc().preset == i;
                let radius = if response.hovered() { 12.8 } else { 11.5 };
                let color = canvas::rgb(b.color, 255);
                p.circle(
                    c,
                    radius,
                    color,
                    Stroke::new(0.8f32, Color32::from_white_alpha(48)),
                );
                if selected {
                    p.circle_stroke(
                        c,
                        15.,
                        Stroke::new(1.8f32, if i == 1 { MUTED } else { color }),
                    );
                    let ink = if b.color.iter().map(|&k| k as u32).sum::<u32>() > 405 {
                        PANEL
                    } else {
                        TEXT
                    };
                    icon(p, c, Icon::Check, 15., ink);
                }
                if response.clicked() || response.secondary_clicked() {
                    self.doc_mut().preset = i;
                    if matches!(self.tool, Tool::Hand | Tool::Select) {
                        self.choose(Tool::Pen);
                    }
                    if response.secondary_clicked() {
                        self.panel = Some(Panel::Brush);
                    }
                }
            }
        }
        let x = if eraser { 10. } else { 20. + step * 10. };
        if !eraser {
            divider(p, at(x));
        }
        let properties = hot(
            ui,
            area(at(x + 72.), 135., 40.),
            if eraser {
                "Eraser size"
            } else {
                "Brush size, opacity & style"
            },
        );
        if properties.hovered() {
            p.rect_filled(properties.rect, 9, HOVER);
        }
        if eraser {
            icon(p, at(x + 21.), Icon::Eraser, 21., TEXT);
            label(p, at(x + 83.), &format!("{:.0} px", self.eraser), 15., TEXT);
        } else {
            p.circle_filled(at(x + 20.), (brush.width / 2.).clamp(2.5, 8.), TEXT);
            label(p, at(x + 47.), &format!("{:.0} px", brush.width), 14., TEXT);
            icon(p, at(x + 86.), Icon::Drop, 18., MUTED);
            label(
                p,
                at(x + 116.),
                &format!("{:.0}%", brush.opacity as f32 / 2.55),
                14.,
                TEXT,
            );
        }
        if properties.clicked()
            || button(
                ui,
                at(x + 158.),
                Icon::Tune,
                self.panel == Some(Panel::Brush),
                "Tool settings",
                34.,
            )
        {
            self.toggle(Panel::Brush);
        }
    }
}
