use crate::board::*;
use crate::storage::{decode, err, Result};
use ab_glyph::{Font, ScaleFont};
use emath::{pos2, vec2, Pos2, Rect};
use std::io::Write;
use tiny_skia::{Color, Paint, PathBuilder, Pixmap, Stroke, Transform};

#[derive(Clone, Copy, PartialEq)]
pub enum Format {
    Png,
    Jpg,
    Pdf,
}
impl Format {
    pub fn ext(self) -> &'static str {
        match self {
            Self::Png => "png",
            Self::Jpg => "jpg",
            Self::Pdf => "pdf",
        }
    }
}

pub fn grid(board: &Board, view: View, canvas: Rect, mut line: impl FnMut(Pos2, Pos2, Rgb, u8)) {
    if board.grid == Grid::Plain {
        return;
    }
    let light = board.paper.iter().map(|&v| v as u32).sum::<u32>() > 420;
    let tint = if light { [0, 0, 0] } else { [255, 255, 255] };
    let origin = view.screen(Pos2::ZERO, canvas);
    let mut gap = board.spacing * view.zoom;
    while gap < 12. {
        gap *= 2.;
    }
    let start = pos2(
        canvas.left() + (origin.x - canvas.left()).rem_euclid(gap),
        canvas.top() + (origin.y - canvas.top()).rem_euclid(gap),
    );
    let mut x = start.x;
    while x < canvas.right() {
        if board.grid == Grid::Lines {
            line(pos2(x, canvas.top()), pos2(x, canvas.bottom()), tint, 19);
        } else {
            let mut y = start.y;
            while y < canvas.bottom() {
                line(pos2(x, y), pos2(x, y), tint, 63);
                y += gap;
            }
        }
        x += gap;
    }
    if board.grid == Grid::Lines {
        let mut y = start.y;
        while y < canvas.bottom() {
            line(pos2(canvas.left(), y), pos2(canvas.right(), y), tint, 19);
            y += gap;
        }
    }
}

fn path(map: &mut Pixmap, pts: &[Pos2], color: Rgb, alpha: u8, width: f32) {
    let mut paint = Paint::default();
    paint.set_color_rgba8(color[0], color[1], color[2], alpha);
    let t = Transform::identity();
    let first = pts[0];
    if pts.iter().all(|p| p.distance(first) < 0.01) {
        if let Some(p) = PathBuilder::from_circle(first.x, first.y, width / 2.) {
            map.fill_path(&p, &paint, tiny_skia::FillRule::Winding, t, None);
        }
    } else {
        let mut p = PathBuilder::new();
        p.move_to(first.x, first.y);
        for q in &pts[1..] {
            p.line_to(q.x, q.y);
        }
        let stroke = Stroke {
            width,
            line_cap: tiny_skia::LineCap::Round,
            line_join: tiny_skia::LineJoin::Round,
            ..Default::default()
        };
        if let Some(p) = p.finish() {
            map.stroke_path(&p, &paint, &stroke, t, None);
        }
    }
}

pub fn render(board: &Board) -> Result<Pixmap> {
    let mut b = board.bounds().expand(48.);
    if !b.is_finite() {
        b = Rect::from_center_size(Pos2::ZERO, vec2(1280., 720.));
    }
    let zoom = (6144. / b.size().max_elem()).min(1.);
    let (w, h) = (
        (b.width() * zoom).ceil().max(1.) as u32,
        (b.height() * zoom).ceil().max(1.) as u32,
    );
    let canvas = Rect::from_min_size(Pos2::ZERO, vec2(w as f32, h as f32));
    let view = View {
        center: b.center(),
        zoom,
    };
    let project = |p: Pos2| view.screen(p, canvas);
    let mut map = Pixmap::new(w, h).ok_or("Cannot allocate export image")?;
    let [r, g, blue] = board.paper;
    map.fill(Color::from_rgba8(r, g, blue, 255));
    grid(board, view, canvas, |a, b, c, alpha| {
        path(&mut map, &[a, b], c, alpha, if a == b { 2.4 } else { 1. })
    });
    for e in board.visible() {
        let color = e.brush.color;
        let alpha = e.brush.alpha();
        match &e.item {
            Item::Text {
                at,
                text,
                face,
                size,
            } => {
                let font = face.font();
                let f = font.as_scaled(*size * zoom);
                let start = project(*at);
                for (line, s) in text.split('\n').enumerate() {
                    let mut x = start.x;
                    let y = start.y + line as f32 * size * zoom * 1.2 + f.ascent();
                    let mut previous = None;
                    for c in s.chars() {
                        let id = f.glyph_id(c);
                        if let Some(prev) = previous {
                            x += f.kern(prev, id);
                        }
                        let glyph = id.with_scale_and_position(*size * zoom, ab_glyph::point(x, y));
                        if let Some(outline) = font.outline_glyph(glyph) {
                            let min = outline.px_bounds().min;
                            outline.draw(|gx, gy, v| {
                                let px = min.x as i32 + gx as i32;
                                let py = min.y as i32 + gy as i32;
                                if px >= 0 && py >= 0 && px < w as i32 && py < h as i32 {
                                    let i = ((py as u32 * w + px as u32) * 4) as usize;
                                    let a = v * alpha as f32 / 255.;
                                    for (dest, &src) in
                                        map.data_mut()[i..i + 3].iter_mut().zip(&color)
                                    {
                                        *dest = (*dest as f32 * (1. - a) + src as f32 * a).round()
                                            as u8;
                                    }
                                }
                            });
                        }
                        previous = Some(id);
                        x += f.h_advance(id);
                    }
                }
            }
            Item::Picture { at, size, data } => {
                let src = decode(data)?;
                let p = project(*at);
                let mut pix = Pixmap::new(src.width(), src.height()).ok_or("Image too large")?;
                for (pixel, rgba) in pix.pixels_mut().iter_mut().zip(src.pixels()) {
                    *pixel = tiny_skia::ColorU8::from_rgba(rgba[0], rgba[1], rgba[2], rgba[3])
                        .premultiply();
                }
                let paint = tiny_skia::PixmapPaint {
                    opacity: alpha as f32 / 255.,
                    quality: tiny_skia::FilterQuality::Bilinear,
                    ..Default::default()
                };
                let t = Transform::from_scale(
                    size.x * zoom / src.width() as f32,
                    size.y * zoom / src.height() as f32,
                )
                .post_translate(p.x, p.y);
                map.draw_pixmap(0, 0, pix.as_ref(), &paint, t, None);
            }
            _ => {
                for mut pts in e.paths() {
                    pts.iter_mut().for_each(|p| *p = project(*p));
                    path(
                        &mut map,
                        &pts,
                        color,
                        alpha,
                        (e.brush.diameter() * zoom).max(0.5),
                    );
                }
            }
        }
    }
    Ok(map)
}
pub fn encode(board: &Board, format: Format) -> Result<Vec<u8>> {
    let map = render(board)?;
    if format == Format::Png {
        return map.encode_png().map_err(err);
    }
    let (w, h) = (map.width(), map.height());
    let rgb: Vec<u8> = map
        .data()
        .as_chunks::<4>()
        .0
        .iter()
        .flat_map(|p| p[..3].iter().copied())
        .collect();
    let mut jpg = vec![];
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpg, 95)
        .encode(&rgb, w, h, image::ExtendedColorType::Rgb8)
        .map_err(err)?;
    if format == Format::Jpg {
        Ok(jpg)
    } else {
        Ok(pdf(jpg, w, h))
    }
}

// A single image XObject fills one PDF page. Byte offsets include the binary stream.
fn pdf(jpg: Vec<u8>, w: u32, h: u32) -> Vec<u8> {
    let mut bytes = b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n".to_vec();
    let ops = format!("q {w} 0 0 {h} 0 0 cm /Board Do Q\n");
    let objects=[
        "<< /Type /Catalog /Pages 2 0 R >>".to_owned(),
        "<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_owned(),
        format!("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {w} {h}] /Resources << /XObject << /Board 4 0 R >> >> /Contents 5 0 R >>"),
        format!("<< /Type /XObject /Subtype /Image /Width {w} /Height {h} /ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter /DCTDecode /Length {} >>\nstream",jpg.len()),
        format!("<< /Length {} >>\nstream\n{ops}endstream",ops.len()),
    ];
    let mut offsets = vec![];
    for (i, obj) in objects.iter().enumerate() {
        offsets.push(bytes.len());
        writeln!(&mut bytes, "{} 0 obj\n{obj}", i + 1).unwrap();
        if i == 3 {
            bytes.extend_from_slice(&jpg);
            bytes.extend_from_slice(b"\nendstream\n");
        }
        bytes.extend_from_slice(b"endobj\n");
    }
    let xref = bytes.len();
    bytes.extend_from_slice(b"xref\n0 6\n0000000000 65535 f \n");
    for offset in offsets {
        writeln!(&mut bytes, "{offset:010} 00000 n ").unwrap();
    }
    writeln!(
        &mut bytes,
        "trailer\n<< /Size 6 /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF"
    )
    .unwrap();
    bytes
}
