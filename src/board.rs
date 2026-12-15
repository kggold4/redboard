use ab_glyph::{Font, FontRef, ScaleFont};
use emath::{pos2, vec2, Pos2, Rect, Vec2};
use serde::{Deserialize, Serialize};
use std::{path::PathBuf, sync::Arc};

pub type Rgb = [u8; 3];
pub const PAPERS: [Rgb; 4] = [[255, 255, 255], [180, 184, 192], [39, 41, 46], [0, 0, 0]];
pub const COLORS: [Rgb; 10] = [
    [255, 255, 255],
    [12, 13, 17],
    [255, 85, 93],
    [255, 149, 66],
    [255, 214, 79],
    [89, 217, 139],
    [55, 209, 219],
    [91, 152, 255],
    [164, 125, 255],
    [249, 120, 186],
];

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Style {
    Clean,
    Dashed,
    Marker,
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Brush {
    pub color: Rgb,
    pub width: f32,
    pub opacity: u8,
    pub style: Style,
}
impl Brush {
    pub fn new(color: Rgb) -> Self {
        Self {
            color,
            width: 4.,
            opacity: 255,
            style: Style::Clean,
        }
    }
    pub fn alpha(self) -> u8 {
        if self.style == Style::Marker {
            self.opacity / 2
        } else {
            self.opacity
        }
    }
    pub fn diameter(self) -> f32 {
        self.width * if self.style == Style::Marker { 3. } else { 1. }
    }
    fn valid(self) -> bool {
        (0.5..=128.).contains(&self.width) && self.opacity > 0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Grid {
    Plain,
    Lines,
    Dots,
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Figure {
    Rectangle,
    Triangle,
    Circle,
    Arrow,
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Face {
    Sans,
    Mono,
}

impl Face {
    pub fn font(self) -> FontRef<'static> {
        use epaint_default_fonts::*;
        FontRef::try_from_slice(match self {
            Self::Sans => UBUNTU_LIGHT,
            Self::Mono => HACK_REGULAR,
        })
        .unwrap()
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Item {
    Ink(Vec<Pos2>),
    Shape {
        kind: Figure,
        a: Pos2,
        b: Pos2,
        start: bool,
        end: bool,
    },
    Text {
        at: Pos2,
        text: String,
        face: Face,
        size: f32,
    },
    Picture {
        at: Pos2,
        size: Vec2,
        data: Arc<String>,
    },
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Element {
    pub item: Item,
    pub brush: Brush,
}

fn shape_paths(
    kind: Figure,
    a: Pos2,
    b: Pos2,
    start: bool,
    end: bool,
    width: f32,
) -> Vec<Vec<Pos2>> {
    let r = Rect::from_two_pos(a, b);
    match kind {
        Figure::Rectangle => vec![vec![a, pos2(b.x, a.y), b, pos2(a.x, b.y), a]],
        Figure::Triangle => vec![vec![
            r.center_top(),
            r.right_bottom(),
            r.left_bottom(),
            r.center_top(),
        ]],
        Figure::Circle => {
            let radius = r.width().min(r.height()) / 2.;
            let steps = (radius.sqrt() * 10.).clamp(32., 256.) as usize;
            vec![(0..=steps)
                .map(|i| {
                    r.center()
                        + Vec2::angled(std::f32::consts::TAU * i as f32 / steps as f32) * radius
                })
                .collect()]
        }
        Figure::Arrow => {
            let mut p = vec![vec![a, b]];
            for (tip, tail, enabled) in [(a, b, start), (b, a, end)] {
                if enabled {
                    let dir =
                        (tail - tip).normalized() * (width * 3.5 + 8.).min(a.distance(b) * 0.42);
                    let wing = dir.rot90() * 0.55;
                    p.push(vec![tip + dir + wing, tip, tip + dir - wing]);
                }
            }
            p
        }
    }
}

fn dashes(points: &[Pos2], width: f32) -> Vec<Vec<Pos2>> {
    let mut result = vec![];
    let mut line = vec![points[0]];
    let unit = (width * 2.).max(4.);
    let mut left = unit * 1.8;
    let mut draw = true;
    for pair in points.windows(2) {
        let [a, b] = [pair[0], pair[1]];
        let len = a.distance(b);
        let mut s = 0.;
        while s + left < len && result.len() < 100_000 {
            s += left;
            let q = a.lerp(b, s / len);
            if draw {
                line.push(q);
                result.push(std::mem::take(&mut line));
            } else {
                line.push(q);
            }
            draw = !draw;
            left = if draw { unit * 1.8 } else { unit };
        }
        if result.len() >= 100_000 {
            break;
        }
        left -= len - s;
        if draw {
            line.push(b)
        }
    }
    if !line.is_empty() {
        result.push(line);
    }
    result
}

impl Element {
    pub fn paths(&self) -> Vec<Vec<Pos2>> {
        let mut lines = match &self.item {
            Item::Ink(v) => vec![v.clone()],
            Item::Shape {
                kind,
                a,
                b,
                start,
                end,
            } => shape_paths(*kind, *a, *b, *start, *end, self.brush.diameter()),
            _ => return vec![],
        };
        if self.brush.style == Style::Dashed && !lines[0].is_empty() {
            let main = lines.remove(0);
            lines.extend(dashes(&main, self.brush.width));
        }
        lines
    }
    pub fn bounds(&self) -> Rect {
        let pad = self.brush.diameter() / 2.;
        match &self.item {
            Item::Ink(v) => Rect::from_points(v).expand(pad),
            Item::Shape {
                kind,
                a,
                b,
                start,
                end,
            } => shape_paths(*kind, *a, *b, *start, *end, self.brush.diameter())
                .iter()
                .fold(Rect::NOTHING, |r, p| r.union(Rect::from_points(p)))
                .expand(pad),
            Item::Picture { at, size, .. } => Rect::from_min_size(*at, *size),
            Item::Text {
                at,
                text,
                face,
                size,
            } => {
                let font = face.font();
                let f = font.as_scaled(*size);
                let width = text
                    .split('\n')
                    .map(|line| {
                        line.chars()
                            .map(|c| f.h_advance(f.glyph_id(c)))
                            .sum::<f32>()
                    })
                    .fold(1., f32::max);
                Rect::from_min_size(
                    *at,
                    vec2(width, text.split('\n').count() as f32 * size * 1.2),
                )
            }
        }
    }
    pub fn translate(&mut self, delta: Vec2) {
        match &mut self.item {
            Item::Ink(v) => v.iter_mut().for_each(|p| *p += delta),
            Item::Shape { a, b, .. } => {
                *a += delta;
                *b += delta;
            }
            Item::Picture { at, .. } | Item::Text { at, .. } => *at += delta,
        }
    }
    pub fn hit(&self, q: Pos2, radius: f32) -> bool {
        if !self.bounds().expand(radius).contains(q) {
            return false;
        }
        let r = radius + self.brush.diameter() / 2.;
        let near = |p: &[Pos2]| {
            p.first().is_some_and(|a| a.distance(q) <= r)
                || p.windows(2).any(|w| segment_distance(q, w[0], w[1]) <= r)
        };
        match &self.item {
            Item::Ink(v) => near(v),
            Item::Shape {
                kind: Figure::Arrow,
                a,
                b,
                start,
                end,
            } => shape_paths(Figure::Arrow, *a, *b, *start, *end, self.brush.diameter())
                .iter()
                .any(|v| near(v)),
            Item::Shape {
                kind: Figure::Circle,
                ..
            } => q.distance(self.bounds().center()) <= self.bounds().width() / 2. + radius,
            _ => true,
        }
    }
}
pub fn segment_distance(q: Pos2, a: Pos2, b: Pos2) -> f32 {
    let v = b - a;
    q.distance(a + v * ((q - a).dot(v) / v.length_sq().max(1e-8)).clamp(0., 1.))
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Layer {
    pub name: String,
    pub visible: bool,
    pub locked: bool,
    pub elements: Vec<Arc<Element>>,
}
impl Layer {
    pub fn new(n: usize) -> Self {
        Self {
            name: format!("Layer {n}"),
            visible: true,
            locked: false,
            elements: vec![],
        }
    }
    pub fn editable(&self) -> bool {
        self.visible && !self.locked
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Board {
    pub version: u32,
    pub paper: Rgb,
    pub grid: Grid,
    pub spacing: f32,
    pub brushes: [Brush; 10],
    pub layers: Vec<Layer>,
}
impl Default for Board {
    fn default() -> Self {
        Self {
            version: 1,
            paper: PAPERS[2],
            grid: Grid::Lines,
            spacing: 32.,
            brushes: COLORS.map(Brush::new),
            layers: vec![Layer::new(1)],
        }
    }
}
pub type Selection = (usize, usize);
impl Board {
    pub fn validate(&self) -> Result<(), String> {
        if self.version != 1 {
            return Err("Unsupported board version".into());
        }
        if self.layers.is_empty()
            || !(8.0..=256.).contains(&self.spacing)
            || !self.brushes.iter().all(|b| b.valid())
        {
            return Err("Invalid board settings".into());
        }
        let valid = |p: &Pos2| p.is_finite() && p.x.abs().max(p.y.abs()) <= 1e8;
        for e in self.layers.iter().flat_map(|l| &l.elements) {
            let ok = match &e.item {
                Item::Ink(v) => !v.is_empty() && v.iter().all(valid),
                Item::Shape { a, b, .. } => valid(a) && valid(b),
                Item::Text { at, size, .. } => valid(at) && (1.0..=1024.).contains(size),
                Item::Picture { at, size, .. } => {
                    valid(at) && size.is_finite() && size.min_elem() > 0. && size.max_elem() <= 1e7
                }
            };
            if !ok || !e.brush.valid() {
                return Err("Invalid board element".into());
            }
        }
        Ok(())
    }
    pub fn visible(&self) -> impl Iterator<Item = &Element> {
        self.layers
            .iter()
            .filter(|l| l.visible)
            .flat_map(|l| l.elements.iter().map(Arc::as_ref))
    }
    pub fn bounds(&self) -> Rect {
        self.visible()
            .fold(Rect::NOTHING, |r, e| r.union(e.bounds()))
    }
    pub fn hit(&self, q: Pos2, radius: f32) -> Option<Selection> {
        self.layers
            .iter()
            .enumerate()
            .rev()
            .filter(|(_, l)| l.editable())
            .find_map(|(i, l)| {
                l.elements
                    .iter()
                    .rposition(|e| e.hit(q, radius))
                    .map(|j| (i, j))
            })
    }
    pub fn element_mut(&mut self, (l, i): Selection) -> &mut Element {
        Arc::make_mut(&mut self.layers[l].elements[i])
    }
    pub fn erase(&mut self, q: Pos2, r: f32) {
        for layer in self.layers.iter_mut().filter(|l| l.editable()) {
            layer.elements.retain(|e| !e.hit(q, r));
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    pub center: Pos2,
    pub zoom: f32,
}
impl Default for View {
    fn default() -> Self {
        Self {
            center: Pos2::ZERO,
            zoom: 1.,
        }
    }
}
impl View {
    pub fn world(self, p: Pos2, canvas: Rect) -> Pos2 {
        self.center + (p - canvas.center()) / self.zoom
    }
    pub fn screen(self, p: Pos2, canvas: Rect) -> Pos2 {
        canvas.center() + (p - self.center) * self.zoom
    }
    pub fn zoom_at(&mut self, p: Pos2, canvas: Rect, factor: f32) {
        let anchor = self.world(p, canvas);
        self.zoom = (self.zoom * factor).clamp(0.05, 12.);
        self.center += anchor - self.world(p, canvas);
    }
    pub fn fit(&mut self, bounds: Rect, canvas: Rect) {
        *self = if bounds.is_finite() {
            Self {
                center: bounds.center(),
                zoom: ((canvas.size() - vec2(220., 190.)) / bounds.size().max(Vec2::splat(1.)))
                    .min_elem()
                    .clamp(0.05, 2.),
            }
        } else {
            Self::default()
        };
    }
}

pub struct Document {
    pub board: Board,
    pub title: String,
    pub path: Option<PathBuf>,
    pub view: View,
    pub layer: usize,
    pub selected: Option<Selection>,
    pub preset: usize,
    undo: Vec<Board>,
    redo: Vec<Board>,
    saved: Board,
}
impl Document {
    pub fn new(title: String, board: Board, path: Option<PathBuf>) -> Self {
        Self {
            title,
            path,
            saved: board.clone(),
            board,
            view: View::default(),
            layer: 0,
            selected: None,
            preset: 0,
            undo: vec![],
            redo: vec![],
        }
    }
    pub fn dirty(&self) -> bool {
        self.board != self.saved
    }
    pub fn mark_saved(&mut self) {
        self.saved = self.board.clone()
    }
    pub fn brush(&self) -> Brush {
        self.board.brushes[self.preset]
    }
    pub fn add(&mut self, e: Element) -> Selection {
        let l = &mut self.board.layers[self.layer];
        let index = l.elements.len();
        l.elements.push(Arc::new(e));
        (self.layer, index)
    }
    pub fn record(&mut self, before: Board) {
        if before == self.board {
            return;
        }
        if self.undo.len() >= 100 {
            self.undo.remove(0);
        }
        self.undo.push(before);
        self.redo.clear();
    }
    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }
    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }
    pub fn history(&mut self, undo: bool) {
        let (from, to) = if undo {
            (&mut self.undo, &mut self.redo)
        } else {
            (&mut self.redo, &mut self.undo)
        };
        if let Some(b) = from.pop() {
            to.push(std::mem::replace(&mut self.board, b));
            self.selected = None;
            self.layer = self.layer.min(self.board.layers.len() - 1);
        }
    }
}
