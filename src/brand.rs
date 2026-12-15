//! Shared Redboard mark for the app, Windows resources and Linux launcher.
use emath::{pos2, Vec2};

pub const GREEN: u8 = 97;
pub const BLUE: u8 = 87;

pub const MARK: [(f32, f32); 15] = [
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

pub fn rgba(side: u32) -> Vec<u8> {
    let mut rgba = Vec::with_capacity((side * side * 4) as usize);
    let points = MARK.map(|(x, y)| pos2(x, y));
    let radius = side as f32 / 4.;
    let center = pos2(radius * 2., radius * 2.);
    for y in 0..side {
        for x in 0..side {
            let p = pos2(x as f32 + 0.5, y as f32 + 0.5);
            let corner = ((p - center).abs() - Vec2::splat(radius))
                .max(Vec2::ZERO)
                .length();
            let q = (p.to_vec2() * (24. / side as f32)).to_pos2();
            let distance = points
                .windows(2)
                .map(|w| {
                    let v = w[1] - w[0];
                    let t = (q - w[0]).dot(v) / v.length_sq();
                    q.distance(w[0] + v * t.clamp(0., 1.))
                })
                .fold(f32::INFINITY, f32::min);
            let coverage = ((1. - distance) * (side as f32 / 24.) + 0.5).clamp(0., 1.);
            let tint = |v: u8| (v as f32 + (255 - v) as f32 * coverage) as u8;
            rgba.extend([
                255,
                tint(GREEN),
                tint(BLUE),
                ((radius + 0.5 - corner).clamp(0., 1.) * 255.) as u8,
            ]);
        }
    }
    rgba
}
