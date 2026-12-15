use super::*;

const MARGIN: f32 = 32.; // Past the bill, tail and shadow of the 52-point duck.

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Side {
    Left,
    Right,
}

impl Side {
    fn outside(self, canvas: Rect) -> f32 {
        match self {
            Self::Left => canvas.left() - MARGIN,
            Self::Right => canvas.right() + MARGIN,
        }
    }
}

pub(super) enum Activity {
    Wander(Pos2),
    Rest,
    Leaving(Side),
    Away(Side),
    Returning(Side),
    Chase {
        nudged: bool,
    },
    Erase {
        index: Selection,
        object: Arc<Element>,
        point: Pos2,
    },
}

pub(super) struct Pet {
    pub enabled: bool,
    pub mess: bool,
    pub pos: Pos2,
    pub velocity: Vec2,
    pub activity: Activity,
    pub until: f64,
    started: f64,
}

impl Default for Pet {
    fn default() -> Self {
        Self {
            enabled: false,
            mess: true,
            pos: pos2(190., 200.),
            velocity: Vec2::ZERO,
            activity: Activity::Rest,
            started: 0.,
            until: 0.,
        }
    }
}

impl Pet {
    pub fn set_enabled(&mut self, enabled: bool, now: f64) {
        self.enabled = enabled;
        self.begin(Activity::Wander(pos2(0.65, 0.4)), now, 3.);
    }

    pub(super) fn begin(&mut self, activity: Activity, now: f64, duration: f64) {
        self.activity = activity;
        self.started = now;
        self.until = now + duration;
        self.velocity = Vec2::ZERO;
    }

    fn take_break(&mut self, now: f64, canvas: Rect) {
        if fastrand::bool() {
            self.begin(Activity::Rest, now, 5. + 4. * fastrand::f64());
        } else {
            let side = if self.pos.x < canvas.center().x {
                Side::Left
            } else {
                Side::Right
            };
            // Finish the run by distance, even if a frame was delayed.
            self.begin(Activity::Leaving(side), now, f64::INFINITY);
        }
    }

    fn animate_break(&mut self, ctx: &Context, p: &Painter, canvas: Rect, now: f64, dt: f32) {
        let age = (now - self.started) as f32;
        if matches!(self.activity, Activity::Rest) {
            self.pos = canvas.shrink(MARGIN).clamp(self.pos);
            let pos = self.pos + vec2(0., (age * 2.5).sin() * 1.2);
            icons::duck(p, pos, 52., 1., 0., false, true);
            p.text(
                pos - vec2(0., 32.),
                Align2::CENTER_CENTER,
                "Zzz",
                FontId::proportional(14.),
                icons::MUTED,
            );
            ctx.request_repaint_after(Duration::from_millis(100));
            return;
        }

        if let Activity::Leaving(side) | Activity::Returning(side) = self.activity {
            self.cross_edge(side, canvas, now, dt);
        }
        if matches!(self.activity, Activity::Away(_)) {
            ctx.request_repaint_after(Duration::from_secs_f64(self.until - now));
            return;
        }
        let stride = age * 24.;
        let pos = self.pos - vec2(0., stride.sin().abs() * 5.);
        icons::duck(p, pos, 52., self.velocity.x.signum(), stride, false, false);
        ctx.request_repaint_after(Duration::from_millis(16));
    }

    fn cross_edge(&mut self, side: Side, canvas: Rect, now: f64, dt: f32) {
        let leaving = matches!(self.activity, Activity::Leaving(_));
        let outside = side.outside(canvas);
        let inward = if side == Side::Left { 1. } else { -1. };
        let goal = if leaving {
            outside
        } else {
            outside + inward * (MARGIN + 96.)
        };
        let distance = goal - self.pos.x;
        let speed = if leaving { 450. } else { 290. };
        self.velocity = vec2(distance.signum() * speed, 0.);
        self.pos.y = canvas.shrink(MARGIN).clamp(self.pos).y;
        if distance.abs() > speed * dt {
            self.pos += self.velocity * dt;
        } else {
            self.pos.x = goal;
            if leaving {
                // Start the absence only when the entire sprite has cleared the canvas.
                self.begin(Activity::Away(side), now, fastrand::u32(1..=150) as f64);
            } else {
                // Pick the next activity on the next frame, once fully inside.
                self.until = now;
            }
        }
    }
}

impl Redboard {
    // Store both the index and the exact object. A user edit, layer reorder or
    // undo during the approach must never redirect a peck to a different item.
    pub(super) fn erase_target(&self, area: Rect) -> Option<Activity> {
        let doc = self.doc();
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
                let point = match &object.item {
                    Item::Ink(points) => points[points.len() / 2],
                    Item::Shape {
                        kind: Figure::Arrow,
                        a,
                        b,
                        ..
                    } => a.lerp(*b, 0.5),
                    Item::Shape { .. } => object.bounds().center_top(),
                    _ => object.bounds().center(),
                };
                let screen = doc.view.screen(point, self.canvas);
                (area.contains(screen) && self.on_canvas(screen)).then_some((index, object, point))
            });
        let (index, object, point) = fastrand::choose_multiple(candidates, 1).pop()?;
        Some(Activity::Erase {
            index,
            object: object.clone(),
            point,
        })
    }

    fn next_activity(&mut self, area: Rect, pointer: Option<Pos2>, can_edit: bool) {
        match self.duck.activity {
            Activity::Chase { .. } | Activity::Erase { .. } => {
                self.duck.take_break(self.now, self.canvas);
                return;
            }
            Activity::Away(side) => {
                // The window may have been resized during the absence.
                self.duck.pos.x = side.outside(self.canvas);
                self.duck
                    .begin(Activity::Returning(side), self.now, f64::INFINITY);
                return;
            }
            _ => {}
        }
        let roll = fastrand::u8(0..100);
        if can_edit && roll < 25 {
            if let Some(target) = self.erase_target(area) {
                self.duck.begin(target, self.now, 8.);
                return;
            }
        }
        if pointer.is_some() && roll < 70 {
            self.duck.begin(
                Activity::Chase { nudged: false },
                self.now,
                2.5 + 2. * fastrand::f64(),
            );
        } else if matches!(self.duck.activity, Activity::Wander(_)) {
            self.duck.take_break(self.now, self.canvas);
        } else {
            let goal = pos2(fastrand::f32(), fastrand::f32());
            self.duck
                .begin(Activity::Wander(goal), self.now, 3. + 3. * fastrand::f64());
        }
    }

    fn duck_target(
        &self,
        area: Rect,
        pointer: Option<Pos2>,
        can_edit: bool,
    ) -> Option<(Pos2, f32)> {
        match &self.duck.activity {
            Activity::Wander(fraction) => Some((area.min + area.size() * fraction.to_vec2(), 95.)),
            Activity::Chase { .. } => {
                let mouse = pointer?;
                let distance = mouse.distance(self.duck.pos);
                let speed = if distance < 130. {
                    335.
                } else {
                    (distance * 0.85).clamp(210., 620.)
                };
                Some((mouse, speed))
            }
            Activity::Erase {
                index: (l, i),
                object,
                point,
            } if can_edit => {
                let d = self.doc();
                let layer = d.board.layers.get(*l)?;
                let current = layer.elements.get(*i)?;
                let screen = d.view.screen(*point, self.canvas);
                (layer.editable()
                    && Arc::ptr_eq(current, object)
                    && area.contains(screen)
                    && self.on_canvas(screen))
                .then_some((screen, 225.))
            }
            _ => None,
        }
    }

    pub fn animate(&mut self, ctx: &Context, p: &Painter) {
        let area = self.canvas.shrink(MARGIN);
        let pointer = ctx.pointer_hover_pos().filter(|&pt| self.on_canvas(pt));
        let can_edit = self.duck.mess
            && self.drag.is_none()
            && self.property_edit.is_none()
            && self.waiting.is_none()
            && self.panel != Some(Panel::Inspector)
            && !ctx.wants_keyboard_input()
            && ctx.input(|i| i.focused && !i.pointer.any_down());
        if self.now >= self.duck.until {
            self.next_activity(area, pointer, can_edit);
        }

        let dt = ctx.input(|i| i.stable_dt).clamp(0., 0.05);
        let Some((target, speed)) = self.duck_target(area, pointer, can_edit) else {
            // A canceled chase or erase must still paint the first frame of the break.
            if matches!(
                self.duck.activity,
                Activity::Chase { .. } | Activity::Erase { .. }
            ) {
                self.duck.take_break(self.now, self.canvas);
            }
            self.duck.animate_break(ctx, p, self.canvas, self.now, dt);
            return;
        };

        let d = &mut self.docs[self.active];
        let duck = &mut self.duck;
        let age = (self.now - duck.started) as f32;
        duck.pos = area.clamp(duck.pos);

        let delta = target - duck.pos;
        let chasing = matches!(duck.activity, Activity::Chase { .. });
        let wanted = delta.normalized()
            * if chasing {
                speed
            } else {
                speed.min(delta.length() * 6.)
            };
        duck.velocity += (wanted - duck.velocity) * (dt * 6.);
        duck.pos = area.clamp(duck.pos + duck.velocity * dt);
        let distance = target.distance(duck.pos);
        let attack = chasing && distance < 48.;
        let peck = matches!(duck.activity, Activity::Erase { .. }) && distance < 24.;
        let dir = if duck.velocity.x >= 0. { 1. } else { -1. };
        let bob = (age * 13.).sin().abs() * 4.;
        icons::duck(
            p,
            duck.pos - vec2(0., bob),
            52.,
            dir,
            age * 13.,
            attack || peck,
            false,
        );
        if attack {
            p.text(
                duck.pos - vec2(0., 37.),
                Align2::CENTER_CENTER,
                "Quack!",
                FontId::proportional(14.),
                icons::ACCENT,
            );
            if distance < 16. {
                duck.velocity = -delta.normalized() * 420.;
            }
        }

        match &mut duck.activity {
            Activity::Erase { index: (l, i), .. } if peck && age >= 0.65 => {
                let before = d.board.clone();
                d.selected = None;
                d.board.layers[*l].elements.remove(*i);
                d.record(before);
                duck.take_break(self.now, self.canvas);
            }
            Activity::Chase { nudged } if can_edit && !*nudged => {
                let v = d.view;
                if let Some(index) = d.board.hit(v.world(duck.pos, self.canvas), 17. / v.zoom) {
                    let before = d.board.clone();
                    d.selected = None;
                    d.board
                        .element_mut(index)
                        .translate((duck.velocity.normalized() * 44. + vec2(0., -12.)) / v.zoom);
                    d.record(before);
                    *nudged = true;
                }
            }
            _ => {}
        }
        ctx.request_repaint_after(Duration::from_millis(16));
    }
}
