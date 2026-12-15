use super::*;

#[derive(Clone)]
pub(crate) struct Target {
    pub index: Selection,
    object: Arc<Element>,
    point: Pos2,
}

impl Target {
    // An undo, layer reorder or edit must never redirect a prank to another item.
    fn valid(&self, doc: &Document) -> bool {
        let (l, i) = self.index;
        doc.selected != Some(self.index)
            && doc
                .board
                .layers
                .get(l)
                .filter(|layer| layer.editable())
                .and_then(|layer| layer.elements.get(i))
                .is_some_and(|item| Arc::ptr_eq(item, &self.object))
    }

    pub(super) fn screen(&self, app: &Redboard, area: Rect) -> Option<Pos2> {
        let doc = app.doc();
        let screen = doc.view.screen(self.point, app.canvas);
        (self.valid(doc) && area.contains(screen) && app.on_canvas(screen)).then_some(screen)
    }
}

pub(crate) struct Tug {
    target: Target,
    view: View,
    canvas: Rect,
    origin: Pos2,
    delta: Vec2,
}

impl Tug {
    fn valid(&self, doc: &Document, canvas: Rect) -> bool {
        self.view == doc.view && self.canvas == canvas && self.target.valid(doc)
    }
}

impl Pet {
    pub(super) fn reset_pranks(&mut self) {
        self.extra_pranks = 0;
        self.moved.clear();
    }

    pub(super) fn plan_pranks(&mut self) {
        self.reset_pranks();
        // One target at low, two at halfway and three at high. Between
        // those points, roll for the fractional chance of another target.
        self.extra_pranks =
            self.intensity / 50 + u8::from(fastrand::u8(0..50) < self.intensity % 50);
    }

    fn progress(&self, now: f64) -> f32 {
        let t = ((now - self.started) / (self.until - self.started)).clamp(0., 1.) as f32;
        t * t * (3. - 2. * t)
    }

    // Only the canvas previews movement. Saving, exporting and undo always see
    // the last completed edit, even if the user interrupts the duck mid-drag.
    pub fn drag_preview(&self, doc: &Document, canvas: Rect, now: f64) -> Option<(&Element, Vec2)> {
        let Activity::Dragging(tug) = &self.activity else {
            return None;
        };
        (self.enabled && self.mess && tug.valid(doc, canvas))
            .then(|| (tug.target.object.as_ref(), tug.delta * self.progress(now)))
    }
}

impl Redboard {
    pub(super) fn continue_pranks(&mut self, area: Rect) -> bool {
        if self.duck.extra_pranks == 0 {
            return false;
        }
        let prank = if fastrand::u8(0..3) == 0 {
            Prank::Erase
        } else {
            Prank::Drag
        };
        let Some(target) = self.prank_target(area, prank) else {
            return false;
        };
        self.duck.extra_pranks -= 1;
        self.duck.begin(target, self.now, 8.);
        true
    }

    pub(crate) fn prank_target(&self, area: Rect, prank: Prank) -> Option<Activity> {
        let doc = self.doc();
        let duck = doc.view.world(self.duck.pos, self.canvas);
        let candidates = doc
            .board
            .layers
            .iter()
            .enumerate()
            .filter(|(_, layer)| layer.editable())
            .flat_map(|(l, layer)| {
                layer
                    .elements
                    .iter()
                    .enumerate()
                    .map(move |(i, e)| ((l, i), e))
            })
            .filter_map(|(index, object)| {
                if doc.selected == Some(index) || object.brush.alpha() == 0 {
                    return None;
                }
                if self
                    .duck
                    .moved
                    .iter()
                    .any(|m| m.as_ptr() == Arc::as_ptr(object))
                {
                    return None;
                }
                if prank == Prank::Drag {
                    let bounds = object.bounds();
                    if !area.contains(doc.view.screen(bounds.min, self.canvas))
                        || !area.contains(doc.view.screen(bounds.max, self.canvas))
                    {
                        return None;
                    }
                }
                let point = match &object.item {
                    Item::Ink(points) if prank == Prank::Drag => *points
                        .iter()
                        .min_by(|a, b| a.distance_sq(duck).total_cmp(&b.distance_sq(duck)))?,
                    Item::Ink(points) => points[points.len() / 2],
                    Item::Shape {
                        kind: Figure::Arrow,
                        a,
                        b,
                        ..
                    } => a.lerp(*b, 0.5),
                    Item::Shape { .. } => object.bounds().center_top(),
                    _ if prank == Prank::Drag => {
                        let bounds = object.bounds();
                        if duck.x < bounds.center().x {
                            bounds.left_center()
                        } else {
                            bounds.right_center()
                        }
                    }
                    _ => object.bounds().center(),
                };
                let screen = doc.view.screen(point, self.canvas);
                (area.contains(screen) && self.on_canvas(screen)).then_some((index, object, point))
            });
        let (index, object, point) = fastrand::choose_multiple(candidates, 1).pop()?;
        Some(Activity::Approach {
            target: Target {
                index,
                object: object.clone(),
                point,
            },
            prank,
        })
    }

    // Prefer a getaway that pulls the drawing away from the pointer, without
    // taking any of it past the edge or dropping its handle under a toolbar.
    fn tug_destination(&self, target: &Target, pointer: Option<Pos2>, area: Rect) -> Option<Vec2> {
        let view = self.doc().view;
        let anchor = view.screen(target.point, self.canvas);
        let bounds = target.object.bounds();
        let min = view.screen(bounds.min, self.canvas);
        let max = view.screen(bounds.max, self.canvas);
        if !area.contains(min) || !area.contains(max) {
            return None;
        }
        let mouse = pointer.unwrap_or(self.canvas.center());
        let limit = Rect::from_min_max((area.min - min).to_pos2(), (area.max - max).to_pos2());
        [
            vec2(210., 62.),
            vec2(-210., 62.),
            vec2(210., -62.),
            vec2(-210., -62.),
            vec2(70., 155.),
            vec2(-70., -155.),
        ]
        .into_iter()
        .map(|v| limit.clamp(v.to_pos2()).to_vec2())
        .filter(|&v| {
            let drop = anchor + v;
            let bill = vec2(-20. * v.x.signum(), -3.);
            v.length() >= 75. && self.on_canvas(drop) && area.contains(drop - bill)
        })
        .max_by(|a, b| {
            (anchor + *a)
                .distance_sq(mouse)
                .total_cmp(&(anchor + *b).distance_sq(mouse))
        })
    }

    pub(super) fn grab(&mut self, pointer: Option<Pos2>, area: Rect) {
        let Activity::Approach { target, prank } = &self.duck.activity else {
            return;
        };
        let index = target.index;
        if *prank == Prank::Drag {
            let Some(delta) = self.tug_destination(target, pointer, area) else {
                self.duck.flee(self.now, self.canvas);
                return;
            };
            let tug = Tug {
                target: target.clone(),
                view: self.doc().view,
                canvas: self.canvas,
                origin: self.duck.pos,
                delta,
            };
            self.duck.face(-delta.x);
            self.duck.begin(Activity::Dragging(tug), self.now, 1.25);
        } else {
            let doc = self.doc_mut();
            let before = doc.board.clone();
            doc.selected = None;
            doc.board.layers[index.0].elements.remove(index.1);
            doc.record(before);
            self.duck.begin(Activity::Gloat, self.now, 0.8);
        }
    }

    pub(super) fn tug(&mut self, ctx: &Context, p: &Painter, can_edit: bool, caught: bool) {
        let duck = &mut self.duck;
        let Activity::Dragging(tug) = &duck.activity else {
            return;
        };
        let doc = &mut self.docs[self.active];
        let anchor = tug.view.screen(tug.target.point, tug.canvas);
        let offset = tug.delta * duck.progress(self.now);
        if !can_edit
            || caught
            || !tug.valid(doc, self.canvas)
            || self.blocked.iter().any(|r| r.contains(anchor + offset))
        {
            duck.begin(Activity::Caught, self.now, 0.45);
            duck.animate_break(ctx, p, self.canvas, self.now, 0.);
            return;
        }
        let age = (self.now - duck.started) as f32;
        let grip = vec2(20. * duck.facing, -3.);
        duck.pos = tug.origin.lerp(anchor - grip, (age * 6.).min(1.)) + offset;
        let pos = duck.pos - vec2(0., (age * 22.).sin().abs() * 2.);
        p.line_segment(
            [pos + grip, anchor + offset],
            Stroke::new(2.0f32, icons::ACCENT),
        );
        icons::duck(p, pos, 52., duck.facing, age * 22., DuckFace::Pulling);
        duck.caption(p, self.canvas, "Mine!");
        if self.now >= duck.until {
            let before = doc.board.clone();
            doc.board
                .element_mut(tug.target.index)
                .translate(tug.delta / tug.view.zoom);
            if duck.extra_pranks > 0 {
                let (layer, index) = tug.target.index;
                duck.moved
                    .push(Arc::downgrade(&doc.board.layers[layer].elements[index]));
            }
            doc.record(before);
            duck.begin(Activity::Gloat, self.now, 0.85);
        }
        ctx.request_repaint_after(Duration::from_millis(16));
    }
}
