use super::*;
use duck::{Activity, Side};
use std::fs;
fn element(item: Item) -> Arc<Element> {
    Arc::new(Element {
        item,
        brush: Brush::new(COLORS[0]),
    })
}
fn ink(coords: &[(f32, f32)]) -> Arc<Element> {
    element(Item::Ink(coords.iter().map(|&(x, y)| pos2(x, y)).collect()))
}
fn arrow() -> Arc<Element> {
    element(Item::Shape {
        kind: Figure::Arrow,
        a: pos2(0., 0.),
        b: pos2(100., 100.),
        start: false,
        end: true,
    })
}
#[test]
fn defaults_and_independent_presets() {
    let mut b = Board::default();
    assert_eq!(b.paper, PAPERS[2]);
    assert_eq!(b.grid, board::Grid::Lines);
    assert_eq!(b.brushes.len(), 10);
    assert_eq!(b.brushes[0], Brush::new([255; 3]));
    b.brushes[1].opacity = 88;
    b.brushes[1].style = board::Style::Marker;
    assert_eq!(b.brushes[1].alpha(), 44);
    assert_eq!(b.brushes[0].alpha(), 255);
}
#[test]
fn history_preserves_saved_state_and_forks() {
    let mut d = Document::new("Test".into(), Board::default(), None);
    let before = d.board.clone();
    let sel = d.add((*arrow()).clone());
    d.record(before);
    d.mark_saved();
    let before = d.board.clone();
    d.board.element_mut(sel).translate(vec2(9., -44.));
    d.record(before);
    assert!(d.dirty());
    d.history(true);
    assert!(!d.dirty());
    d.history(false);
    assert!(d.dirty());
    d.history(true);
    let before = d.board.clone();
    d.board.erase(pos2(50., 50.), 1.);
    d.record(before);
    assert!(!d.can_redo());
    assert_eq!(d.board.visible().count(), 0);
}
#[test]
fn two_independent_arrowheads() {
    let mut e = (*arrow()).clone();
    for (s, t) in [(true, true), (false, true), (true, false), (false, false)] {
        if let Item::Shape { start, end, .. } = &mut e.item {
            *start = s;
            *end = t;
        }
        assert_eq!(e.paths().len(), 1 + s as usize + t as usize);
        if s {
            assert_eq!(e.paths()[1][1], Pos2::ZERO);
        }
        if t {
            assert_eq!(e.paths().last().unwrap()[1], pos2(100., 100.));
        }
    }
}
#[test]
fn layer_order_and_lock_protect_ink() {
    let mut b = Board::default();
    b.layers[0].elements.push(arrow());
    b.layers.push(Layer::new(2));
    b.layers[1].elements.push(ink(&[(0., 50.), (100., 50.)]));
    let q = pos2(50., 50.);
    assert_eq!(b.hit(q, 1.), Some((1, 0)));
    b.layers[1].locked = true;
    assert_eq!(b.hit(q, 1.), Some((0, 0)));
    b.layers[0].visible = false;
    assert_eq!(b.hit(q, 1.), None);
    b.erase(q, 30.);
    assert_eq!(b.visible().count(), 1);
    b.layers[1].locked = false;
    b.erase(q, 3.);
    assert_eq!(b.visible().count(), 0);
    assert_eq!(b.layers[0].elements.len(), 1);
}
#[test]
fn zoom_keeps_cursor_over_same_world_point() {
    let r = Rect::from_min_size(pos2(0., 60.), vec2(1200., 700.));
    let q = pos2(812., 531.);
    let mut v = View::default();
    v.center += vec2(3000., -4000.);
    let point = v.world(q, r);
    for factor in [2., 5., 0.1, 0.1, 50.] {
        v.zoom_at(q, r, factor);
        assert!(v.screen(point, r).distance(q) < 0.005);
    }
}
#[test]
fn recognition_groups_lines_and_converts_only_ink() {
    let mut b = Board::default();
    b.layers[0].elements = vec![
        ink(&[(0., 0.), (0., 60.)]),
        ink(&[(40., 0.), (40., 60.)]),
        ink(&[(0., 30.), (40., 30.)]),
        ink(&[(65., 0.), (65., 60.)]),
        arrow(),
        ink(&[(10., 110.), (10., 166.)]),
    ];
    let rows = recognition::read(&b, None, Alphabet::Letters);
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].text, "HI");
    let digits = recognition::read(&b, Some((0, 5)), Alphabet::Digits);
    assert_eq!(digits[0].text, "1");
    recognition::apply(&mut b, &rows);
    assert_eq!(b.visible().count(), 3);
    assert!(b.visible().any(|e| matches!(e.item, Item::Shape { .. })));
}
#[test]
fn save_load_embedded_image_and_reject_corrupt_files() {
    let dir = std::env::temp_dir().join(format!("redboard-test-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("roundtrip.redboard");
    let png = dir.join("image.png");
    image::RgbaImage::from_pixel(8, 8, image::Rgba([20, 87, 134, 255]))
        .save(&png)
        .unwrap();
    let mut board = Board::default();
    board.layers[0]
        .elements
        .push(Arc::new(storage::attach(&png, Pos2::ZERO, 1.).unwrap()));
    fs::remove_file(png).unwrap();
    storage::save(&board, &path).unwrap();
    board.brushes[7].style = board::Style::Dashed;
    storage::save(&board, &path).unwrap();
    let loaded = storage::load(&path).unwrap();
    assert_eq!(board, loaded);
    let pix = export::render(&loaded).unwrap();
    assert_eq!(pix.pixel(52, 52).unwrap().green(), 87);
    fs::write(&path, "bad").unwrap();
    assert!(storage::load(&path).is_err());
    fs::remove_file(&path).unwrap();
    fs::remove_dir(&dir).unwrap();
    board.spacing = 0.;
    assert!(board.validate().is_err());
    board.spacing = 20.;
    board.version = 77;
    assert!(board.validate().is_err());
}
#[test]
fn render_all_formats_and_validate_pdf_offsets() {
    let mut board = Board::default();
    board.layers[0].elements = vec![
        arrow(),
        ink(&[(14., 33.)]),
        element(Item::Text {
            at: pos2(-50., -100.),
            face: Face::Mono,
            text: "Hello\nRedboard".into(),
            size: 26.,
        }),
    ];
    for format in [Format::Png, Format::Jpg] {
        let bytes = export::encode(&board, format).unwrap();
        let img = image::load_from_memory(&bytes).unwrap();
        assert!(img.height() > 250 && img.width() > 200);
        assert!(img.to_rgb8().pixels().any(|p| p[1] > 220));
    }
    let pdf = export::encode(&board, Format::Pdf).unwrap();
    if let Some(dir) = std::env::var_os("REDBOARD_TEST_OUTPUT") {
        let dir = PathBuf::from(dir);
        fs::create_dir_all(&dir).unwrap();
        storage::save(&board, &dir.join("fixture.redboard")).unwrap();
        let reopened = storage::load(&dir.join("fixture.redboard")).unwrap();
        assert_eq!(board, reopened);
        for format in [Format::Png, Format::Jpg, Format::Pdf] {
            let dest = dir.join(format!("fixture.{}", format.ext()));
            storage::write(&dest, &export::encode(&reopened, format).unwrap()).unwrap();
        }
    }
    assert!(pdf.starts_with(b"%PDF-1.4"));
    let start = pdf.windows(5).rposition(|v| v == b"xref\n").unwrap();
    let n = std::str::from_utf8(&pdf[start + 5..])
        .unwrap()
        .lines()
        .next()
        .unwrap()
        .parse::<usize>()
        .unwrap();
    let table = std::str::from_utf8(&pdf[n..]).unwrap();
    assert!(table.starts_with("xref\n0 6"));
    for (idx, line) in table.lines().skip(3).take(5).enumerate() {
        let offset = line[..10].parse::<usize>().unwrap();
        assert!(pdf[offset..].starts_with(format!("{} 0 obj", idx + 1).as_bytes()));
    }
}

struct Harness {
    ctx: Context,
    app: Redboard,
    t: f64,
    size: Vec2,
}
impl Harness {
    fn new() -> Self {
        let mut h = Self {
            ctx: Context::default(),
            app: Redboard {
                recents: vec![],
                ..Default::default()
            },
            t: 0.,
            size: vec2(1320., 840.),
        };
        setup(&h.ctx);
        h.frame(vec![]);
        h
    }
    fn frame(&mut self, events: Vec<Event>) -> FullOutput {
        self.t += 0.02;
        let modifiers = events
            .iter()
            .find_map(|ev| match ev {
                Event::Key { modifiers, .. } => Some(*modifiers),
                _ => None,
            })
            .unwrap_or_default();
        let input = RawInput {
            modifiers,
            time: Some(self.t),
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, self.size)),
            events,
            ..Default::default()
        };
        self.ctx.run(input, |ctx| self.app.ui(ctx))
    }
    fn drag(&mut self, p: Pos2, q: Pos2, button: PointerButton) {
        let press = |pos, pressed| Event::PointerButton {
            pos,
            button,
            pressed,
            modifiers: Modifiers::NONE,
        };
        self.frame(vec![Event::PointerMoved(p)]);
        self.frame(vec![press(p, true)]);
        self.frame(vec![Event::PointerMoved(q)]);
        self.frame(vec![press(q, false)]);
        self.frame(vec![]);
    }
    fn click(&mut self, p: Pos2) {
        self.drag(p, p, PointerButton::Primary);
    }
}
#[test]
fn file_menu_shows_compiled_version() {
    let version = include_str!("../VERSION").trim();
    assert!(!version.is_empty() && version.lines().count() == 1);
    let expected = format!("Redboard v{version}");
    let mut h = Harness::new();
    h.click(pos2(90., 30.));
    let output = h.frame(vec![]);
    assert!(output
        .shapes
        .iter()
        .any(|s| { matches!(&s.shape, Shape::Text(label) if label.galley.text() == expected) }));
}

#[test]
fn keyboard_history_and_temporary_pan() {
    let mut h = Harness::new();
    let key = |key, pressed, modifiers| Event::Key {
        key,
        pressed,
        modifiers,
        repeat: false,
        physical_key: None,
    };
    let ctrl = Modifiers {
        command: true,
        ctrl: true,
        ..Default::default()
    };
    let (p, q) = (pos2(420., 230.), pos2(775., 459.));
    h.frame(vec![key(Key::Space, true, Modifiers::NONE)]);
    h.drag(p, q, PointerButton::Primary);
    assert_eq!(h.app.doc().view.center, Pos2::ZERO - (q - p));
    assert_eq!(h.app.doc().board.visible().count(), 0);
    h.frame(vec![key(Key::Space, false, Modifiers::NONE)]);
    h.drag(p, q, PointerButton::Primary);
    assert_eq!(h.app.doc().board.visible().count(), 1);
    h.frame(vec![key(Key::Z, true, ctrl)]);
    assert_eq!(h.app.doc().board.visible().count(), 0);
    h.frame(vec![key(Key::Y, true, ctrl)]);
    assert_eq!(h.app.doc().board.visible().count(), 1);
}
#[test]
fn ui_draw_move_erase_and_pan() {
    let mut h = Harness::new();
    let a = pos2(318., 310.);
    let b = pos2(600., 455.);
    h.drag(a, b, PointerButton::Primary);
    let original = h.app.doc().board.bounds();
    assert_eq!(h.app.doc().board.visible().count(), 1);
    h.click(pos2(48., 248.));
    assert_eq!(h.app.tool, Tool::Select);
    h.drag(b, b + vec2(80., 0.), PointerButton::Primary);
    assert_eq!(h.app.doc().board.bounds().left(), original.left() + 80.);
    h.app.history(true);
    assert_eq!(h.app.doc().board.bounds(), original);
    h.click(pos2(48., 388.));
    assert_eq!(h.app.tool, Tool::Eraser);
    h.drag(a, b, PointerButton::Primary);
    assert_eq!(h.app.doc().board.visible().count(), 0);
    h.app.history(true);
    h.drag(a, b, PointerButton::Middle);
    assert_eq!(h.app.doc().view.center, Pos2::ZERO - (b - a));
}
#[test]
fn ui_new_tab_close_and_handwriting_timeout() {
    let mut h = Harness::new();
    h.click(pos2(408., 30.));
    assert_eq!(h.app.docs.len(), 2);
    h.app.choose(Tool::Write);
    h.app.alphabet = Alphabet::Digits;
    h.drag(pos2(550., 250.), pos2(550., 345.), PointerButton::Primary);
    h.t += 1.5;
    h.frame(vec![]);
    assert!(
        matches!(&h.app.doc().board.layers[0].elements[0].item,Item::Text{text,..} if text=="1")
    );
    h.app.request_close(1);
    h.frame(vec![]);
    assert_eq!(h.app.close, Some(1));
    assert!(!h.app.docs[0].dirty());
}
#[test]
fn ui_insert_and_type_text() {
    let mut h = Harness::new();
    h.app.choose(Tool::Text);
    h.click(pos2(410., 373.));
    h.frame(vec![Event::Text("Hello".into())]);
    assert!(
        matches!(&h.app.doc().board.layers[0].elements[0].item,Item::Text{text,..} if text=="Hello")
    );
}
#[test]
fn ui_panels_open_without_making_marks() {
    let mut h = Harness::new();
    for p in [
        Panel::File,
        Panel::Export,
        Panel::Paper,
        Panel::Layers,
        Panel::Brush,
        Panel::Duck,
        Panel::Help,
        Panel::Shapes,
        Panel::Recognition,
    ] {
        h.app.panel = Some(p);
        h.frame(vec![]);
        h.frame(vec![]);
        let r = *h.app.blocked.last().unwrap();
        assert!(r.is_finite() && r.width() > 200.);
        assert!(r.bottom() < 841. && r.top() >= 0., "{p:?} {r:?}");
        h.click(r.left_top() + vec2(40., 25.));
        assert_eq!(h.app.doc().board.visible().count(), 0);
    }
}
#[test]
fn ui_duck_mischief_is_optional_and_reversible() {
    let mut h = Harness::new();
    h.app.doc_mut().board.layers[0]
        .elements
        .push(ink(&[(0., 0.)]));
    let before = h.app.doc().board.clone();
    let center = h.app.canvas.center();
    h.app.duck.set_enabled(true, h.t);
    h.app.duck.begin(Activity::Chase { nudged: false }, h.t, 3.);
    h.app.duck.mess = false;
    h.app.duck.pos = center;
    h.frame(vec![Event::PointerMoved(center + vec2(60., 0.))]);
    assert_eq!(h.app.doc().board, before);
    assert!(h.app.duck.velocity.x > 0.);
    h.app.duck.mess = true;
    h.frame(vec![]);
    assert_ne!(h.app.doc().board, before);
    h.app.history(true);
    assert_eq!(h.app.doc().board, before);
    h.app.duck.pos = center;
    h.frame(vec![]);
    assert_eq!(h.app.doc().board, before, "only one nudge per chase");
    h.t = h.app.duck.until;
    h.frame(vec![]);
    match h.app.duck.activity {
        Activity::Rest => assert!((5.0..=9.0).contains(&(h.app.duck.until - h.t))),
        Activity::Leaving(_) => assert!(h.app.canvas.contains(h.app.duck.pos)),
        _ => panic!("a chase must end with a nap or a run off the board"),
    }
}

#[test]
fn duck_naps_ignore_the_pointer() {
    let mut h = Harness::new();
    let center = h.app.canvas.center();
    h.app.doc_mut().board.layers[0]
        .elements
        .push(ink(&[(0., 0.)]));
    let before = h.app.doc().board.clone();
    h.app.duck.set_enabled(true, h.t);
    h.app.duck.pos = center;
    h.app.duck.begin(Activity::Rest, h.t, 6.);
    h.t += 5.;
    h.frame(vec![Event::PointerMoved(center + vec2(140., 0.))]);
    assert_eq!(h.app.duck.pos, center);
    assert_eq!(h.app.duck.velocity, Vec2::ZERO);
    assert_eq!(h.app.doc().board, before);
    h.t = h.app.duck.until;
    h.frame(vec![]);
    assert!(!matches!(h.app.duck.activity, Activity::Rest));
    h.app.duck.set_enabled(false, h.t);
    h.app.duck.set_enabled(true, h.t);
    assert!(matches!(h.app.duck.activity, Activity::Wander(_)));
}

#[test]
fn duck_runs_completely_out_before_waiting_and_back_in_without_edits() {
    for (side, sign) in [(Side::Left, -1.), (Side::Right, 1.)] {
        let mut h = Harness::new();
        let canvas = h.app.canvas;
        let center = canvas.center();
        h.app.doc_mut().board.layers[0]
            .elements
            .push(ink(&[(-600., 0.), (600., 0.)]));
        let before = h.app.doc().board.clone();
        h.app.duck.set_enabled(true, h.t);
        h.app.duck.pos = center;
        h.app
            .duck
            .begin(Activity::Leaving(side), h.t, f64::INFINITY);
        let mut partial = false;
        for _ in 0..200 {
            let x = h.app.duck.pos.x;
            h.frame(vec![Event::PointerMoved(center)]);
            let step = (h.app.duck.pos.x - x) * sign;
            assert!(step > 0. && step <= 22.51, "outgoing step {step}");
            let past_edge = (h.app.duck.pos.x - center.x) * sign - canvas.width() / 2.;
            partial |= (0.0..20.).contains(&past_edge);
            if matches!(h.app.duck.activity, Activity::Away(_)) {
                assert!(past_edge >= 26.);
                break;
            }
        }
        assert!(partial, "the duck must cross the edge gradually");
        assert!(matches!(h.app.duck.activity, Activity::Away(s) if s == side));
        assert!((h.t + 1.0..=h.t + 150.0).contains(&h.app.duck.until));
        let offscreen = h.app.duck.pos;
        h.t = h.app.duck.until - 0.05;
        h.frame(vec![Event::PointerMoved(center)]);
        assert_eq!(h.app.duck.pos, offscreen);
        assert_eq!(h.app.duck.velocity, Vec2::ZERO);
        assert_eq!(h.app.doc().board, before);

        h.size = vec2(1000., 660.);
        h.t = h.app.duck.until;
        h.frame(vec![]);
        let canvas = h.app.canvas;
        assert!(matches!(h.app.duck.activity, Activity::Returning(s) if s == side));
        assert!(!canvas.contains(h.app.duck.pos));
        let past_edge = (h.app.duck.pos.x - canvas.center().x) * sign - canvas.width() / 2.;
        assert!((0.0..32.).contains(&past_edge));
        for _ in 0..60 {
            let x = h.app.duck.pos.x;
            h.frame(vec![]);
            let step = (x - h.app.duck.pos.x) * sign;
            assert!(step > 0. && step <= 14.51, "incoming step {step}");
            if canvas.shrink(80.).contains(h.app.duck.pos) {
                break;
            }
        }
        assert!(canvas.shrink(80.).contains(h.app.duck.pos));
        assert_eq!(h.app.doc().board, before);
        for _ in 0..10 {
            h.frame(vec![]);
            if !matches!(h.app.duck.activity, Activity::Returning(_)) {
                break;
            }
        }
        assert!(matches!(
            h.app.duck.activity,
            Activity::Chase { .. } | Activity::Erase { .. } | Activity::Wander(_)
        ));
    }
}

#[test]
fn duck_approaches_one_drawing_ignoring_pointer_and_protected_layers() {
    let mut h = Harness::new();
    let center = h.app.canvas.center();
    let layers = &mut h.app.doc_mut().board.layers;
    layers[0].elements.push(ink(&[(0., 0.)]));
    layers[0].elements.push(ink(&[(4000., 0.)]));
    for i in 2..=3 {
        let mut l = Layer::new(i);
        l.visible = i != 2;
        l.locked = i == 3;
        l.elements.push(ink(&[(20., 0.)]));
        layers.push(l);
    }
    let before = h.app.doc().board.clone();
    let target = h.app.erase_target(h.app.canvas.shrink(32.)).unwrap();
    assert!(matches!(target, Activity::Erase { index: (0, 0), .. }));
    h.app.duck.set_enabled(true, h.t);
    h.app.duck.pos = center - vec2(180., 0.);
    h.app.duck.begin(target, h.t, 8.);
    h.frame(vec![Event::PointerMoved(center - vec2(360., 0.))]);
    assert!(h.app.duck.velocity.x > 0.);
    assert_eq!(h.app.doc().board, before);
    for _ in 0..100 {
        h.frame(vec![]);
        if !matches!(h.app.duck.activity, Activity::Erase { .. }) {
            break;
        }
    }
    assert_eq!(
        h.app.doc().board.layers[0].elements,
        &before.layers[0].elements[1..]
    );
    assert_eq!(h.app.doc().board.layers[1..], before.layers[1..]);
    assert!(matches!(
        h.app.duck.activity,
        Activity::Rest | Activity::Leaving(_)
    ));
    h.app.history(true);
    assert_eq!(h.app.doc().board, before);
}

#[test]
fn duck_abandons_an_erase_if_the_target_changes_or_edits_are_disabled() {
    let mut h = Harness::new();
    h.app.duck.set_enabled(true, h.t);
    h.app.duck.pos = h.app.canvas.center();
    h.app.doc_mut().board.layers[0]
        .elements
        .push(ink(&[(0., 0.)]));
    for change_target in [true, false] {
        let target = h.app.erase_target(h.app.canvas.shrink(32.)).unwrap();
        h.app.duck.begin(target, h.t, 8.);
        if change_target {
            h.app.doc_mut().board.layers[0].elements[0] = ink(&[(1., 0.)]);
        } else {
            h.app.duck.mess = false;
        }
        h.t += 1.;
        h.frame(vec![]);
        assert!(matches!(
            h.app.duck.activity,
            Activity::Rest | Activity::Leaving(_)
        ));
        assert_eq!(h.app.doc().board.visible().count(), 1);
    }
}
#[test]
fn review_preserves_omitted_rows_and_undo_restores_layers() {
    let mut h = Harness::new();
    let d = h.app.doc_mut();
    d.board.layers[0].elements = vec![ink(&[(0., 0.), (40., 45.)]), arrow()];
    for i in 2..5 {
        let mut l = Layer::new(i);
        l.locked = i == 3;
        l.visible = i != 4;
        l.elements.push(ink(&[(10., 10.), (30., 50.)]));
        d.board.layers.push(l);
    }
    let before = d.board.clone();
    h.app.scan();
    h.frame(vec![]);
    assert_eq!(h.app.preview.len(), 2);
    let mut rows = std::mem::take(&mut h.app.preview);
    rows[0].text = "Revised".into();
    rows[1].text.clear();
    h.app.apply_readings(&rows);
    let layers = &h.app.doc().board.layers;
    assert_eq!(layers[1..], before.layers[1..]);
    assert!(matches!(&layers[0].elements[0].item,Item::Text{text,..} if text=="Revised"));
    h.app.history(true);
    assert_eq!(h.app.doc().board, before);
}
#[test]
fn ui_draw_all_shapes_using_chosen_color() {
    let mut h = Harness::new();
    h.click(pos2(475., 796.));
    assert_eq!(h.app.doc().preset, 2);
    for kind in [
        Figure::Circle,
        Figure::Triangle,
        Figure::Rectangle,
        Figure::Arrow,
    ] {
        h.app.choose(Tool::Shape(kind));
        h.drag(pos2(275., 290.), pos2(476., 400.), PointerButton::Primary);
    }
    assert_eq!(h.app.doc().board.visible().count(), 4);
    for e in h.app.doc().board.visible() {
        assert_eq!(e.brush.color, COLORS[2]);
        assert!(e.bounds().width() >= 200.);
    }
}
#[test]
fn minimal_window_preserves_distinct_controls() {
    let mut h = Harness::new();
    for _ in 0..8 {
        h.app.new_tab();
    }
    let r = Rect::from_min_size(Pos2::ZERO, vec2(820., 610.));
    let input = RawInput {
        screen_rect: Some(r),
        ..Default::default()
    };
    let _ = h.ctx.run(input, |ctx| h.app.ui(ctx));
    for (i, a) in h.app.blocked.iter().enumerate() {
        assert!(r.contains_rect(*a));
        for b in &h.app.blocked[..i] {
            assert!(!a.intersects(*b));
        }
    }
}
