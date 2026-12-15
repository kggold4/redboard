//! Small vector icons share a 24-unit coordinate system.
use eframe::egui::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Icon {
    Select,
    Hand,
    Pen,
    Eraser,
    Text,
    Shapes,
    Arrow,
    Image,
    Write,
    Layers,
    Grid,
    Duck,
    Minus,
    Plus,
    Fit,
    Help,
    Undo,
    Redo,
    Save,
    Export,
    Close,
    Chevron,
    File,
    Folder,
    Tune,
    Drop,
    Rect,
    Circle,
    Triangle,
    Check,
    Scan,
    Back,
    Next,
}
pub const ACCENT: Color32 = Color32::from_rgb(255, 97, 87);
pub const TEXT: Color32 = Color32::from_rgb(239, 241, 245);
pub const MUTED: Color32 = Color32::from_rgb(177, 181, 194);
pub const PANEL: Color32 = Color32::from_rgb(27, 29, 34);
pub const BORDER: Color32 = Color32::from_rgb(66, 69, 78);
pub const HOVER: Color32 = Color32::from_rgb(53, 56, 65);

const MARK: [(f32, f32); 15] = [
    (6., 18.5),
    (10., 6.5),
    (7., 8.),
    (10., 6.),
    (13., 5.2),
    (16., 5.3),
    (17.5, 6.4),
    (17.8, 7.9),
    (16.8, 9.4),
    (14., 11.),
    (9., 12.3),
    (12., 13.5),
    (15., 16.8),
    (17., 18.),
    (19., 17.),
];

pub fn app_icon() -> IconData {
    let mut rgba = Vec::with_capacity(64 * 64 * 4);
    let points = MARK.map(|(x, y)| pos2(x, y));
    for y in 0..64 {
        for x in 0..64 {
            let p = pos2(x as f32 + 0.5, y as f32 + 0.5);
            let corner = ((p - pos2(32., 32.)).abs() - Vec2::splat(16.))
                .max(Vec2::ZERO)
                .length();
            let q = (p.to_vec2() * (24. / 64.)).to_pos2();
            let distance = points
                .windows(2)
                .map(|w| crate::board::segment_distance(q, w[0], w[1]))
                .fold(f32::INFINITY, f32::min);
            let coverage = ((1. - distance) * (64. / 24.) + 0.5).clamp(0., 1.);
            let tint = |v: u8| (v as f32 + (255 - v) as f32 * coverage) as u8;
            rgba.extend([
                255,
                tint(ACCENT.g()),
                tint(ACCENT.b()),
                ((16.5 - corner).clamp(0., 1.) * 255.) as u8,
            ]);
        }
    }
    IconData {
        rgba,
        width: 64,
        height: 64,
    }
}

pub fn logo(p: &Painter, c: Pos2, w: f32) {
    p.rect_filled(
        Rect::from_center_size(c, Vec2::splat(w)),
        (w * 0.27) as u8,
        ACCENT,
    );
    let q = |x: f32, y: f32| c + vec2(x - 12., y - 12.) * (w / 24.);
    let s = Stroke::new(w * 0.083, Color32::WHITE);
    p.add(Shape::line(
        MARK.into_iter().map(|(x, y)| q(x, y)).collect(),
        s,
    ));
    p.circle_filled(q(6., 18.5), s.width / 2., s.color);
    p.circle_filled(q(19., 17.), s.width / 2., s.color);
}

pub fn icon(p: &Painter, c: Pos2, i: Icon, w: f32, color: Color32) {
    let k = w / 24.;
    let q = |x: f32, y: f32| c + vec2(x - 12., y - 12.) * k;
    let s = Stroke::new(1.85 * k, color);
    let line = |v: &[(f32, f32)]| {
        let pts: Vec<_> = v.iter().map(|&(x, y)| q(x, y)).collect();
        p.circle_filled(pts[0], s.width / 2., color);
        p.circle_filled(*pts.last().unwrap(), s.width / 2., color);
        p.add(Shape::line(pts, s));
    };
    let rect = |x: f32, y: f32, a: f32, b: f32| {
        p.rect_stroke(
            eframe::egui::Rect::from_two_pos(q(x, y), q(a, b)),
            2,
            s,
            StrokeKind::Middle,
        );
    };
    use Icon::*;
    match i {
        Select => {
            line(&[(4., 3.), (20., 10.), (13., 12.7), (10., 20.), (4., 3.)]);
            line(&[(13., 13.), (19., 19.)]);
        }
        Hand => line(&[
            (7., 12.),
            (7., 5.),
            (8., 4.),
            (10., 5.),
            (10., 10.),
            (10., 3.),
            (11.5, 2.),
            (13., 3.),
            (13., 10.),
            (13., 4.),
            (14.5, 3.),
            (16., 4.),
            (16., 11.),
            (16., 7.),
            (17.5, 6.),
            (19., 7.),
            (19., 15.),
            (18., 18.),
            (16., 21.),
            (9., 21.),
            (3., 13.),
            (3., 11.),
            (4.5, 10.),
            (7., 13.),
        ]),
        Pen => {
            line(&[
                (3., 21.),
                (4., 15.8),
                (16., 3.8),
                (18., 3.),
                (21., 6.),
                (20.2, 8.),
                (8.2, 20.),
                (3., 21.),
            ]);
            line(&[(13.5, 6.5), (17.5, 10.5)]);
            line(&[(4., 16.), (8., 20.)]);
        }
        Eraser => {
            line(&[
                (8., 20.),
                (3., 15.),
                (3., 13.),
                (13., 3.),
                (15., 3.),
                (21., 9.),
                (21., 11.),
                (12., 20.),
                (8., 20.),
            ]);
            line(&[(7., 9.), (15., 17.)]);
            line(&[(11., 20.), (21., 20.)]);
        }
        Text => {
            line(&[(4., 8.), (4., 5.), (20., 5.), (20., 8.)]);
            line(&[(12., 5.), (12., 20.)]);
            line(&[(8.5, 20.), (15.5, 20.)]);
        }
        Shapes => {
            line(&[(15., 9.), (15., 4.), (4., 4.), (4., 15.), (9., 15.)]);
            p.circle_stroke(q(15., 15.), 6. * k, s);
        }
        Arrow => {
            line(&[(4., 20.), (20., 4.)]);
            line(&[(7., 4.), (20., 4.), (20., 17.)]);
        }
        Image => {
            rect(3., 4., 21., 20.);
            p.circle_stroke(q(8., 9.), 1.5 * k, s);
            line(&[(3., 17.), (8., 13.), (11., 16.), (16., 10.), (21., 15.)]);
        }
        Write => {
            line(&[(3., 17.), (9., 5.), (15., 17.)]);
            line(&[(5., 13.), (13., 13.)]);
            line(&[
                (18., 3.),
                (19., 6.),
                (22., 7.),
                (19., 8.),
                (18., 11.),
                (17., 8.),
                (14., 7.),
                (17., 6.),
                (18., 3.),
            ]);
            line(&[(3., 21.), (19., 21.)]);
        }
        Layers => {
            line(&[(2., 8.), (12., 3.), (22., 8.), (12., 13.), (2., 8.)]);
            line(&[(2., 12.), (12., 17.), (22., 12.)]);
            line(&[(2., 16.), (12., 21.), (22., 16.)]);
        }
        Grid => {
            rect(3., 3., 21., 21.);
            for a in [9., 15.] {
                line(&[(a, 3.), (a, 21.)]);
                line(&[(3., a), (21., a)]);
            }
        }
        Duck => duck(p, c, w * 1.16, 1., 0., false, false),
        Minus | Plus => {
            line(&[(5., 12.), (19., 12.)]);
            if i == Plus {
                line(&[(12., 5.), (12., 19.)]);
            }
        }
        Fit => {
            for (x, y) in [(1., 1.), (-1., 1.), (1., -1.), (-1., -1.)] {
                line(&[
                    (12. + x * 3., 12. + y * 8.),
                    (12. + x * 8., 12. + y * 8.),
                    (12. + x * 8., 12. + y * 3.),
                ]);
            }
        }
        Help => {
            p.circle_stroke(c, 9.5 * k, s);
            line(&[
                (9., 9.),
                (10., 7.),
                (12., 6.5),
                (14., 7.),
                (15., 9.),
                (14., 11.),
                (12., 12.5),
                (12., 13.5),
            ]);
            p.circle_filled(q(12., 17.), 1.2 * k, color);
        }
        Undo | Redo => {
            let a = if i == Undo { 1. } else { -1. };
            let x = |v: f32| 12. + (v - 12.) * a;
            line(&[(x(9.), 4.), (x(4.), 9.), (x(9.), 14.)]);
            line(&[
                (x(4.), 9.),
                (x(14.), 9.),
                (x(17.), 10.),
                (x(19.), 12.),
                (x(20.), 15.),
                (x(20.), 19.),
            ]);
        }
        Save => {
            line(&[
                (4., 3.),
                (16., 3.),
                (21., 8.),
                (21., 20.),
                (20., 21.),
                (4., 21.),
                (3., 20.),
                (3., 4.),
                (4., 3.),
            ]);
            line(&[(7., 21.), (7., 14.), (17., 14.), (17., 21.)]);
            line(&[(8., 3.), (8., 9.), (15., 9.), (15., 3.)]);
        }
        Export => {
            line(&[(4., 14.), (4., 20.), (20., 20.), (20., 14.)]);
            line(&[(7., 9.), (12., 4.), (17., 9.)]);
            line(&[(12., 4.), (12., 15.)]);
        }
        Close => {
            line(&[(5., 5.), (19., 19.)]);
            line(&[(19., 5.), (5., 19.)]);
        }
        Chevron => line(&[(5., 9.), (12., 16.), (19., 9.)]),
        File => {
            line(&[
                (5., 3.),
                (14., 3.),
                (19., 8.),
                (19., 21.),
                (5., 21.),
                (5., 3.),
            ]);
            line(&[(14., 3.), (14., 8.), (19., 8.)]);
        }
        Folder => line(&[
            (3., 5.),
            (10., 5.),
            (12., 8.),
            (21., 8.),
            (21., 19.),
            (3., 19.),
            (3., 5.),
        ]),
        Tune => {
            for (x, y) in [(9., 7.), (16., 17.)] {
                line(&[(3., y), (x - 3., y)]);
                line(&[(x + 3., y), (21., y)]);
                p.circle_stroke(q(x, y), 3. * k, s);
            }
        }
        Drop => line(&[
            (12., 3.),
            (6., 12.),
            (5.5, 15.),
            (6.5, 18.),
            (9., 20.),
            (12., 21.),
            (15., 20.),
            (17.5, 18.),
            (18.5, 15.),
            (18., 12.),
            (12., 3.),
        ]),
        Rect => rect(3., 5., 21., 19.),
        Circle => {
            p.circle_stroke(c, k * 9., s);
        }
        Triangle => line(&[(12., 3.), (22., 20.), (2., 20.), (12., 3.)]),
        Check => line(&[(4., 12.), (10., 18.), (20., 6.)]),
        Scan => {
            icon(p, c, Fit, w, color);
            line(&[(2., 12.), (22., 12.)]);
        }
        Back => line(&[(15., 5.), (8., 12.), (15., 19.)]),
        Next => line(&[(9., 5.), (16., 12.), (9., 19.)]),
    }
}

pub fn duck(p: &Painter, c: Pos2, w: f32, dir: f32, t: f32, attack: bool, asleep: bool) {
    let q = |x: f32, y: f32| c + vec2((x - 12.) * dir, y - 12.) * (w / 24.);
    let fill = |x: f32, y: f32, a: f32, b: f32, col| {
        p.add(Shape::ellipse_filled(q(x, y), vec2(a, b) * (w / 24.), col));
    };
    let gold = Color32::from_rgb(255, 207, 58);
    let beak = Color32::from_rgb(255, 132, 47);
    if w > 30. {
        fill(11., 21., 8., 1.2, Color32::from_black_alpha(42));
        fill(9. + t.sin(), 20., 2., 1., beak);
        fill(14. - t.sin(), 20., 2., 1., beak);
    }
    p.add(Shape::convex_polygon(
        vec![q(2., 10.), q(4., 17.), q(11., 13.)],
        gold,
        Stroke::NONE,
    ));
    fill(10.5, 14.8, 8., 5.2, gold);
    fill(15.7, 9.3, 5.3, 5.5, gold);
    fill(
        9.5,
        14.9 + t.sin() * 0.6,
        4.8,
        2.8,
        Color32::from_rgb(255, 231, 115),
    );
    let eye = Color32::from_rgb(49, 38, 30);
    if asleep {
        p.add(Shape::line(
            vec![q(16.7, 8.5), q(18., 9.1), q(19.3, 8.5)],
            Stroke::new(w / 32., eye),
        ));
    } else {
        fill(18., 8.5, 0.96, 1.18, eye);
    }
    fill(15.4, 11., 1.3, 0.75, Color32::from_rgb(255, 163, 75));
    fill(21., 10., 2.9, 1.2, beak);
    if attack {
        fill(21., 12.6, 2.7, 0.9, beak);
        p.line_segment([q(16., 6.2), q(19., 7.3)], Stroke::new(w / 28., PANEL));
    }
}
