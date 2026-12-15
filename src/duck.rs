use super::*;
use icons::DuckFace;

mod pranks;
use pranks::{Target, Tug};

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

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Prank {
    Drag,
    Erase,
}

pub(super) enum Activity {
    Wander(Pos2),
    Rest,
    Fuming { retaliate: bool },
    Gloat,
    Caught,
    Leaving(Side),
    Away(Side),
    Returning(Side),
    Chase { nudged: bool },
    Approach { target: Target, prank: Prank },
    Dragging(Tug),
}

pub(super) struct Pet {
    pub enabled: bool,
    pub mess: bool,
    pub pos: Pos2,
    pub velocity: Vec2,
    pub activity: Activity,
    pub until: f64,
    started: f64,
    facing: f32,
    quack_until: f64,
    rematch: bool,
    intensity: u8,
    chase_roll: f64,
    extra_pranks: u8,
    moved: Vec<Weak<Element>>,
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
            facing: 1.,
            quack_until: 0.,
            rematch: false,
            intensity: 0,
            chase_roll: 0.,
            extra_pranks: 0,
            moved: Vec::new(),
        }
    }
}

impl Pet {
    pub fn intensity(&self) -> u8 {
        self.intensity
    }

    fn scaled(&self, low: f64, high: f64) -> f64 {
        low + (high - low) * f64::from(self.intensity) / 100.
    }

    pub fn max_away_seconds(&self) -> u32 {
        self.scaled(150., 30.).round() as u32
    }

    fn chase_duration(&self) -> f64 {
        if self.intensity == 100 {
            f64::INFINITY
        } else {
            (2.5 + 2. * self.chase_roll) * self.scaled(1., 4.)
        }
    }

    pub fn set_intensity(&mut self, value: u8) {
        self.intensity = value.min(100);
        // Retune the current visit without rerolling a chase or restarting a wait.
        match self.activity {
            Activity::Away(_) => {
                self.until = self
                    .until
                    .min(self.started + f64::from(self.max_away_seconds()));
            }
            Activity::Chase { .. } => self.until = self.started + self.chase_duration(),
            _ => {}
        }
        self.extra_pranks = self.extra_pranks.min(self.intensity.div_ceil(50));
    }

    pub fn set_enabled(&mut self, enabled: bool, now: f64) {
        self.enabled = enabled;
        self.rematch = false;
        self.reset_pranks();
        self.begin(Activity::Wander(pos2(0.65, 0.4)), now, self.scaled(3., 1.5));
    }

    pub(super) fn begin(&mut self, activity: Activity, now: f64, duration: f64) {
        self.activity = activity;
        self.started = now;
        self.until = now + duration;
        self.velocity = Vec2::ZERO;
        self.quack_until = 0.;
    }

    fn flee(&mut self, now: f64, canvas: Rect) {
        self.reset_pranks();
        let side = if self.pos.x < canvas.center().x {
            Side::Left
        } else {
            Side::Right
        };
        self.begin(Activity::Leaving(side), now, f64::INFINITY);
    }

    fn chase(&mut self, now: f64, rematch: bool) {
        self.rematch = rematch;
        self.chase_roll = fastrand::f64();
        self.begin(
            Activity::Chase { nudged: false },
            now,
            self.chase_duration(),
        );
    }

    pub fn fight_back(&mut self, pos: Pos2, now: f64, canvas: Rect) -> bool {
        if self.enabled && matches!(self.activity, Activity::Chase { .. }) && self.touches(pos) {
            self.rematch = false;
            self.flee(now, canvas);
            return true;
        }
        false
    }

    pub fn poked(&self, pos: Pos2) -> bool {
        self.enabled
            && matches!(
                self.activity,
                Activity::Rest | Activity::Fuming { .. } | Activity::Dragging(_)
            )
            && self.touches(pos)
    }

    fn touches(&self, pos: Pos2) -> bool {
        ((pos - self.pos) / vec2(26., 22.)).length_sq() <= 1.
    }

    fn face(&mut self, dx: f32) {
        if dx.abs() > 1. {
            self.facing = dx.signum();
        }
    }

    fn animate_break(&mut self, ctx: &Context, p: &Painter, canvas: Rect, now: f64, dt: f32) {
        let age = (now - self.started) as f32;
        if let Activity::Leaving(side) | Activity::Returning(side) = self.activity {
            self.cross_edge(side, canvas, now, dt);
        }
        match self.activity {
            Activity::Away(_) => {
                ctx.request_repaint_after(Duration::from_secs_f64(self.until - now));
                return;
            }
            Activity::Leaving(_) | Activity::Returning(_) => {
                let stride = age * 24.;
                let pos = self.pos - vec2(0., stride.sin().abs() * 5.);
                let face = if matches!(self.activity, Activity::Leaving(_)) {
                    DuckFace::Alarmed
                } else {
                    DuckFace::Sly
                };
                self.face(self.velocity.x);
                icons::duck(p, pos, 52., self.facing, stride, face);
            }
            _ => {
                self.pos = canvas.shrink(MARGIN).clamp(self.pos);
                let (face, offset, caption) = match self.activity {
                    Activity::Fuming { .. } => (
                        DuckFace::Furious,
                        vec2((age * 65.).sin() * 2., -10. * (age * 6.).sin().abs()),
                        "HEY!",
                    ),
                    Activity::Caught => {
                        (DuckFace::Alarmed, vec2(0., -8. * (age * 7.).sin()), "Oops!")
                    }
                    Activity::Gloat => (
                        DuckFace::Smug,
                        vec2(0., -8. * (age * 10.).sin().abs()),
                        "Heh!",
                    ),
                    _ => (DuckFace::Sleeping, vec2(0., (age * 2.5).sin() * 1.2), "Zzz"),
                };
                icons::duck(p, self.pos + offset, 52., self.facing, age * 16., face);
                self.caption(p, canvas, caption);
                if face == DuckFace::Sleeping {
                    ctx.request_repaint_after(Duration::from_millis(100));
                    return;
                }
            }
        }
        ctx.request_repaint_after(Duration::from_millis(16));
    }

    fn caption(&self, p: &Painter, canvas: Rect, text: &str) {
        let y = if self.pos.y < canvas.top() + 62. {
            40.
        } else {
            -45.
        };
        let c = canvas.shrink2(vec2(44., 14.)).clamp(self.pos + vec2(0., y));
        let font = FontId::proportional(14.);
        let label = p.layout_no_wrap(text.into(), font, icons::TEXT);
        p.rect_filled(
            Rect::from_center_size(c, label.size() + vec2(14., 6.)),
            8,
            icons::PANEL,
        );
        p.galley(c - label.size() * 0.5, label, icons::TEXT);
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
                let seconds = fastrand::u32(1..=self.max_away_seconds());
                self.begin(Activity::Away(side), now, f64::from(seconds));
            } else {
                // Pick the next activity on the next frame, once fully inside.
                self.until = now;
            }
        }
    }
}

impl Redboard {
    fn next_activity(&mut self, area: Rect, pointer: Option<Pos2>, can_edit: bool) {
        let duck = &mut self.duck;
        match duck.activity {
            Activity::Chase { .. } | Activity::Approach { .. } | Activity::Caught => {
                duck.flee(self.now, self.canvas);
                return;
            }
            Activity::Gloat => {
                if !can_edit || !self.continue_pranks(area) {
                    self.duck.flee(self.now, self.canvas);
                }
                return;
            }
            Activity::Fuming { retaliate } => {
                if retaliate && pointer.is_some() {
                    duck.chase(self.now, true);
                } else {
                    duck.flee(self.now, self.canvas);
                }
                return;
            }
            Activity::Away(side) => {
                // The window may have been resized during the absence.
                duck.pos.x = side.outside(self.canvas);
                duck.begin(Activity::Returning(side), self.now, f64::INFINITY);
                return;
            }
            Activity::Returning(_) if std::mem::take(&mut duck.rematch) && pointer.is_some() => {
                // One rematch per chase. Then give wandering and naps a turn.
                duck.chase(self.now, false);
                return;
            }
            _ => {}
        }

        self.choose_activity(area, pointer, can_edit, fastrand::u8(0..100));
    }

    pub(super) fn choose_activity(
        &mut self,
        area: Rect,
        pointer: Option<Pos2>,
        can_edit: bool,
        roll: u8,
    ) {
        let duck = &mut self.duck;
        // Increase both kinds of pranks and the chance of a chase at the
        // expense of quiet time. Keep the original roll ranges at zero.
        let active = duck.scaled(68., 96.).round() as u8;
        let drag = duck.scaled(32., 38.).round() as u8;
        let erase = duck.scaled(12., 18.).round() as u8;
        let chase = duck.scaled(35., 5.).round() as u8;
        let close = pointer.is_some_and(|p| p.distance(duck.pos) < 110.);
        if matches!(duck.activity, Activity::Wander(_)) && !close && roll >= active {
            let duration = (5. + 4. * fastrand::f64()) * duck.scaled(1., 0.4);
            duck.begin(Activity::Rest, self.now, duration);
            return;
        }
        if can_edit && roll < drag + erase && !close {
            let prank = if roll < drag {
                Prank::Drag
            } else {
                Prank::Erase
            };
            if let Some(target) = self.prank_target(area, prank) {
                self.duck.plan_pranks();
                self.duck.begin(target, self.now, 8.);
                return;
            }
        }
        if pointer.is_some() && (close || (chase..active).contains(&roll)) {
            self.duck.chase(self.now, true);
        } else {
            let goal = pos2(fastrand::f32(), fastrand::f32());
            let duration = (3. + 3. * fastrand::f64()) * self.duck.scaled(1., 0.5);
            self.duck.begin(Activity::Wander(goal), self.now, duration);
        }
    }

    fn duck_target(
        &self,
        area: Rect,
        pointer: Option<Pos2>,
        velocity: Vec2,
        can_edit: bool,
    ) -> Option<(Pos2, f32)> {
        match &self.duck.activity {
            Activity::Wander(fraction) => Some((area.min + area.size() * fraction.to_vec2(), 95.)),
            Activity::Chase { .. } => {
                let mouse = pointer?;
                let distance = mouse.distance(self.duck.pos);
                // Cut across the cursor's path at a distance, aim directly at it up close.
                let lead = (velocity * 0.12)
                    .length()
                    .min(80.)
                    .min((distance - 50.).max(0.) * 0.5);
                let aim = self.canvas.clamp(mouse + velocity.normalized() * lead);
                let speed = if distance < 130. {
                    355.
                } else {
                    (distance * 1.1).clamp(230., 660.)
                };
                Some((aim, speed))
            }
            Activity::Approach { target, .. } if can_edit => {
                target.screen(self, area).map(|pt| (pt, 225.))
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
            && matches!(self.panel, None | Some(Panel::Duck))
            && !ctx.wants_keyboard_input()
            && ctx.input(|i| {
                i.focused
                    && !i.pointer.any_down()
                    && !i.pointer.any_pressed()
                    && !i
                        .events
                        .iter()
                        .any(|e| matches!(e, Event::Key { pressed: true, .. }))
            });
        let dt = ctx.input(|i| i.stable_dt).clamp(0., 0.05);
        let touched = pointer.is_some_and(|q| self.duck.poked(q))
            || ctx.input(|i| {
                i.events.iter().any(|e| match e {
                    Event::PointerMoved(pos) | Event::PointerButton { pos, .. } => {
                        self.duck.poked(*pos) && self.on_canvas(*pos)
                    }
                    _ => false,
                })
            });

        if matches!(self.duck.activity, Activity::Dragging(_)) {
            self.tug(ctx, p, can_edit, touched);
            return;
        }
        if touched && matches!(self.duck.activity, Activity::Rest) {
            let retaliate = fastrand::bool();
            self.duck
                .begin(Activity::Fuming { retaliate }, self.now, 0.65);
        } else if touched
            && matches!(self.duck.activity, Activity::Fuming { .. })
            && self.drag.is_none()
            && ctx.input(|i| i.pointer.primary_pressed())
        {
            // Poking the duck again while it's protesting is a challenge.
            self.duck.chase(self.now, true);
        }
        if self.now >= self.duck.until {
            self.next_activity(area, pointer, can_edit);
        }

        let velocity = ctx.input(|i| i.pointer.velocity());
        let Some((target, speed)) = self.duck_target(area, pointer, velocity, can_edit) else {
            if matches!(
                self.duck.activity,
                Activity::Chase { .. } | Activity::Approach { .. }
            ) {
                self.duck.flee(self.now, self.canvas);
            } else if matches!(self.duck.activity, Activity::Fuming { .. }) {
                if let Some(mouse) = pointer {
                    self.duck.face(mouse.x - self.duck.pos.x);
                }
            }
            self.duck.animate_break(ctx, p, self.canvas, self.now, dt);
            return;
        };

        let duck = &mut self.duck;
        let age = (self.now - duck.started) as f32;
        duck.pos = area.clamp(duck.pos);
        let delta = target - duck.pos;
        let chasing = matches!(duck.activity, Activity::Chase { .. });
        let approaching = matches!(duck.activity, Activity::Approach { .. });
        let wanted = delta.normalized()
            * if chasing {
                speed
            } else {
                speed.min(delta.length() * 6.)
            };
        duck.velocity += (wanted - duck.velocity) * (dt * 6.);
        duck.pos = area.clamp(duck.pos + duck.velocity * dt);

        // A successful bite gives the pointer a short head start.
        let distance = target.distance(duck.pos);
        if chasing && distance < 18. && self.now >= duck.quack_until {
            duck.quack_until = self.now + duck.scaled(0.36, 0.22);
            duck.velocity = if delta.length_sq() > 1. {
                -delta.normalized() * 420.
            } else {
                vec2(-duck.facing * 420., 0.)
            };
        }
        let quacking = self.now < duck.quack_until;
        let peck = approaching && distance < 24.;
        if chasing || approaching {
            duck.face(target.x - duck.pos.x);
        } else {
            duck.face(duck.velocity.x);
        }
        let face = if peck || quacking || (chasing && distance < 48.) {
            DuckFace::Biting
        } else if chasing {
            DuckFace::Focused
        } else if approaching {
            DuckFace::Sly
        } else {
            DuckFace::Calm
        };
        let stride = age * if chasing { 20. } else { 13. };
        let bob = stride.sin().abs() * 4.;
        icons::duck(p, duck.pos - vec2(0., bob), 52., duck.facing, stride, face);
        if quacking {
            duck.caption(p, self.canvas, "Gotcha!");
        } else if chasing && distance < 48. {
            duck.caption(p, self.canvas, "Quack!");
        }

        if peck && age >= 0.65 {
            self.grab(pointer, area);
        } else if let Activity::Chase { nudged } = &mut duck.activity {
            if can_edit && !*nudged {
                let d = &mut self.docs[self.active];
                let v = d.view;
                if let Some(index) = d
                    .board
                    .hit(v.world(duck.pos, self.canvas), 17. / v.zoom)
                    .filter(|index| d.selected != Some(*index))
                {
                    let before = d.board.clone();
                    d.board
                        .element_mut(index)
                        .translate((duck.velocity.normalized() * 44. + vec2(0., -12.)) / v.zoom);
                    d.record(before);
                    *nudged = true;
                }
            }
        }
        ctx.request_repaint_after(Duration::from_millis(16));
    }
}
