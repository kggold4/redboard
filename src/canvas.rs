use super::*;
use icons::{ACCENT, TEXT};
pub fn rgb([r, g, b]: Rgb, a: u8) -> Color32 {
    // Match the sRGB blending used by the export renderer.
    let scale = |c: u8| ((c as u16 * a as u16 + 127) / 255) as u8;
    Color32::from_rgba_premultiplied(scale(r), scale(g), scale(b), a)
}

impl Redboard {
    pub fn paint_board(&mut self, ctx: &Context, p: &Painter) {
        let c = self.canvas;
        let d = &self.docs[self.active];
        let v = d.view;
        let screen = |q| v.screen(q, c);
        p.rect_filled(c, 0, rgb(d.board.paper, 255));
        export::grid(&d.board, v, c, |a, b, color, opacity| {
            let color = rgb(color, opacity);
            if a == b {
                p.circle_filled(a, 1.25, color);
            } else {
                p.line_segment([a, b], Stroke::new(1.0f32, color));
            }
        });
        let visible = Rect::from_two_pos(v.world(c.min, c), v.world(c.max, c));
        let preview = self.duck.drag_preview(d, c, self.now);
        for e in d.board.visible() {
            if !e.bounds().intersects(visible) {
                continue;
            }
            let offset = preview
                .filter(|(item, _)| std::ptr::eq(*item, e))
                .map_or(Vec2::ZERO, |(_, delta)| delta);
            let screen = |q| screen(q) + offset;
            let brush = e.brush;
            let color = rgb(brush.color, brush.alpha());
            match &e.item {
                Item::Text {
                    at,
                    text,
                    face,
                    size,
                } => {
                    let family = if *face == Face::Sans {
                        FontFamily::Proportional
                    } else {
                        FontFamily::Monospace
                    };
                    let px = size * v.zoom;
                    let font = FontId::new(px.min(360.), family);
                    for (i, s) in text.split('\n').enumerate() {
                        p.text(
                            screen(*at) + vec2(0., i as f32 * px * 1.2),
                            Align2::LEFT_TOP,
                            s,
                            font.clone(),
                            color,
                        );
                    }
                }
                Item::Picture { at, size, data } => {
                    let key = Arc::as_ptr(data) as usize;
                    if let std::collections::hash_map::Entry::Vacant(slot) = self.images.entry(key)
                    {
                        if let Ok(img) = storage::decode(data) {
                            let src = ColorImage::from_rgba_unmultiplied(
                                [img.width() as usize, img.height() as usize],
                                img.as_raw(),
                            );
                            slot.insert((
                                Arc::downgrade(data),
                                ctx.load_texture("attachment", src, TextureOptions::LINEAR),
                            ));
                        }
                    }
                    if let Some((_, texture)) = self.images.get(&key) {
                        p.image(
                            texture.id(),
                            Rect::from_min_size(screen(*at), *size * v.zoom),
                            Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
                            Color32::from_white_alpha(brush.alpha()),
                        );
                    }
                }
                _ => {
                    let width = brush.diameter() * v.zoom;
                    for line in e.paths() {
                        let points: Vec<_> = line.into_iter().map(screen).collect();
                        if points.len() == 1 {
                            p.circle_filled(points[0], width / 2., color);
                        } else if !points.is_empty() {
                            if width > 2. && brush.alpha() == 255 {
                                p.circle_filled(points[0], width / 2., color);
                                p.circle_filled(*points.last().unwrap(), width / 2., color);
                            }
                            p.add(Shape::line(points, Stroke::new(width, color)));
                        }
                    }
                }
            }
        }
        if let Some((l, i)) = d.selected {
            let r = d.board.layers[l].elements[i].bounds();
            let r = Rect::from_min_max(screen(r.min), screen(r.max)).expand(6.);
            p.rect_stroke(r, 3, Stroke::new(1.5f32, ACCENT), StrokeKind::Middle);
            for pt in [r.min, r.right_top(), r.max, r.left_bottom()] {
                p.circle(pt, 3.5, TEXT, Stroke::new(1.5f32, ACCENT));
            }
        }
    }
    pub fn on_canvas(&self, p: Pos2) -> bool {
        self.canvas.contains(p) && !self.blocked.iter().any(|r| r.contains(p))
    }
    fn start(&mut self, ctx: &Context, pos: Pos2, button: PointerButton, pan: bool) {
        self.finish_edit();
        let v = self.doc().view;
        let q = v.world(pos, self.canvas);
        if !pan
            && self.panel.is_some_and(|p| {
                !matches!(
                    p,
                    Panel::Inspector | Panel::Layers | Panel::Recognition | Panel::Brush
                )
            })
        {
            self.panel = None;
            return;
        }
        if !pan && self.tool != Tool::Select && self.tool != Tool::Eraser && !self.can_draw() {
            return;
        }
        let before = self.doc().board.clone();
        let brush = self.doc().brush();
        let kind = if pan {
            Gesture::Pan
        } else {
            match self.tool {
                Tool::Select => {
                    let found = self.doc().board.hit(q, 6. / v.zoom);
                    self.doc_mut().selected = found;
                    let Some(sel) = found else {
                        self.panel = None;
                        return;
                    };
                    self.doc_mut().layer = sel.0;
                    self.panel = Some(Panel::Inspector);
                    self.focus_text = ctx.input(|i| i.pointer.button_double_clicked(button));
                    Gesture::Move(sel)
                }
                Tool::Pen | Tool::Write => {
                    let sel = self.doc_mut().add(Element {
                        brush,
                        item: Item::Ink(vec![q]),
                    });
                    if self.tool == Tool::Write {
                        let first = self
                            .waiting
                            .map(|x| x.0)
                            .filter(|(l, _)| *l == sel.0)
                            .unwrap_or(sel);
                        self.waiting = Some((first, self.now + 1.15));
                    }
                    Gesture::Ink(sel)
                }
                Tool::Shape(figure) => {
                    let item = Item::Shape {
                        kind: figure,
                        a: q,
                        b: q,
                        start: false,
                        end: figure == Figure::Arrow,
                    };
                    Gesture::Shape(self.doc_mut().add(Element { item, brush }))
                }
                Tool::Eraser => {
                    let radius = self.eraser / 2.;
                    self.doc_mut().board.erase(q, radius);
                    Gesture::Erase
                }
                Tool::Text => {
                    let item = Item::Text {
                        at: q,
                        text: "Text".into(),
                        face: self.font,
                        size: self.font_size,
                    };
                    let mut brush = brush;
                    brush.style = board::Style::Clean;
                    let d = self.doc_mut();
                    let sel = d.add(Element { item, brush });
                    d.selected = Some(sel);
                    d.record(before);
                    self.tool = Tool::Select;
                    self.panel = Some(Panel::Inspector);
                    self.focus_text = true;
                    return;
                }
                Tool::Hand => unreachable!(),
            }
        };
        self.drag = Some(Drag {
            kind,
            button,
            last: pos,
            before,
        });
    }
    fn motion(&mut self, pos: Pos2) {
        let Some(drag) = &mut self.drag else { return };
        let doc = &mut self.docs[self.active];
        let delta = (pos - drag.last) / doc.view.zoom;
        let q = doc.view.world(pos, self.canvas);
        match drag.kind {
            Gesture::Pan => doc.view.center -= delta,
            Gesture::Move(sel) => {
                if delta != Vec2::ZERO {
                    doc.board.element_mut(sel).translate(delta);
                }
            }
            Gesture::Ink(sel) => {
                if let Item::Ink(pts) = &mut doc.board.element_mut(sel).item {
                    if pts.last().unwrap().distance(q) * doc.view.zoom >= 0.9 {
                        pts.push(q);
                    }
                }
            }
            Gesture::Shape(sel) => {
                if let Item::Shape { a, b, kind, .. } = &mut doc.board.element_mut(sel).item {
                    *b = q;
                    if *kind == Figure::Circle {
                        let diff = q - *a;
                        let side = diff.abs().max_elem();
                        *b = *a + vec2(side.copysign(diff.x), side.copysign(diff.y));
                    }
                }
            }
            Gesture::Erase => {
                let steps = (delta.length() / (self.eraser * 0.3))
                    .ceil()
                    .clamp(1., 1000.) as usize;
                for i in 0..steps {
                    doc.board
                        .erase(q - delta * (i as f32 / steps as f32), self.eraser / 2.);
                }
            }
        }
        drag.last = pos;
    }
    pub fn end(&mut self) {
        let Some(drag) = self.drag.take() else { return };
        if let Gesture::Shape(sel) = drag.kind {
            let d = self.doc_mut();
            if let Item::Shape { a, b, .. } = &d.board.layers[sel.0].elements[sel.1].item {
                if a.distance(*b) * d.view.zoom < 2. {
                    d.board = drag.before;
                    return;
                }
            }
        }
        if matches!(drag.kind, Gesture::Ink(_)) {
            if let Some((_, due)) = &mut self.waiting {
                *due = self.now + 1.15;
            }
        }
        self.doc_mut().record(drag.before);
    }
    pub fn handle_canvas(&mut self, ctx: &Context, p: &Painter) {
        if self.drag.is_none()
            && (ctx.memory(|m| m.any_popup_open())
                || ctx
                    .pointer_hover_pos()
                    .and_then(|q| ctx.layer_id_at(q))
                    .is_some_and(|l| l.order == Order::Foreground))
        {
            return;
        }
        let space = ctx.input(|i| i.key_down(Key::Space)) && !ctx.wants_keyboard_input();
        let hand = space || self.tool == Tool::Hand;
        if let Some(pos) = ctx.pointer_hover_pos().filter(|&q| self.on_canvas(q)) {
            let dy = ctx.input(|i| i.raw_scroll_delta.y);
            if dy != 0. && self.drag.is_none() {
                let c = self.canvas;
                self.doc_mut().view.zoom_at(pos, c, (dy * 0.0025).exp());
                ctx.request_repaint();
            }
            if hand
                || matches!(
                    &self.drag,
                    Some(Drag {
                        kind: Gesture::Pan,
                        ..
                    })
                )
            {
                ctx.set_cursor_icon(if self.drag.is_some() {
                    CursorIcon::Grabbing
                } else {
                    CursorIcon::Grab
                });
            } else if self.tool == Tool::Eraser {
                let radius = self.eraser * self.doc().view.zoom / 2.;
                p.circle(
                    pos,
                    radius,
                    Color32::from_white_alpha(20),
                    Stroke::new(1.5f32, ACCENT),
                );
                ctx.set_cursor_icon(CursorIcon::None);
            } else if self.tool == Tool::Text {
                ctx.set_cursor_icon(CursorIcon::Text);
            } else if self.tool != Tool::Select {
                ctx.set_cursor_icon(CursorIcon::Crosshair);
            }
        }
        // Process every sample from the frame so fast curves keep their detail.
        for event in ctx.input(|i| i.events.clone()) {
            match event {
                Event::PointerButton {
                    pos,
                    button,
                    pressed: true,
                    ..
                } if self.drag.is_none() && self.on_canvas(pos) => {
                    let middle = button == PointerButton::Middle;
                    if button == PointerButton::Primary
                        && !space
                        && self.duck.fight_back(pos, self.now, self.canvas)
                    {
                        // Use the press location, before the duck moves or the active tool starts.
                        continue;
                    }
                    if button == PointerButton::Primary && !hand && self.duck.poked(pos) {
                        // Consume a poke before it can leave an accidental ink dot.
                        continue;
                    }
                    if middle || button == PointerButton::Primary {
                        self.start(ctx, pos, button, middle || hand);
                        ctx.request_repaint();
                    }
                }
                Event::PointerMoved(pos) if self.drag.is_some() => {
                    self.motion(pos);
                    ctx.request_repaint();
                }
                Event::PointerButton {
                    pos,
                    button,
                    pressed: false,
                    ..
                } if self.drag.as_ref().is_some_and(|d| d.button == button) => {
                    self.motion(pos);
                    self.end();
                    ctx.request_repaint();
                }
                _ => {}
            }
        }
        if self.drag.is_some() && !ctx.input(|i| i.focused && i.pointer.any_down()) {
            self.end();
        }
        if let Some((first, due)) = self.waiting {
            if self.drag.is_none() && self.property_edit.is_none() {
                if self.now >= due {
                    let rows = recognition::read(&self.doc().board, Some(first), self.alphabet);
                    self.apply_readings(&rows);
                    self.waiting = None;
                    ctx.request_repaint();
                } else {
                    ctx.request_repaint_after(Duration::from_secs_f64(due - self.now));
                }
            }
        }
    }
}
