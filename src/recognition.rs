//! Offline inference for printed characters. The input is a centered 28x28
//! grayscale mask pooled to 14x14, matching the training pipeline.
use crate::board::*;
use emath::{pos2, Rect};
use std::sync::{Arc, OnceLock};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Alphabet {
    Mixed,
    Letters,
    Digits,
}

fn classify(input: &[f32; 196], alphabet: Alphabet) -> char {
    static WEIGHTS: OnceLock<Vec<f32>> = OnceLock::new();
    let w = WEIGHTS.get_or_init(|| {
        include_bytes!("handwriting.bin")
            .chunks_exact(4)
            .map(|b| f32::from_le_bytes(b.try_into().unwrap()))
            .collect()
    });
    let (w1, rest) = w.split_at(196 * 192);
    let (b1, rest) = rest.split_at(192);
    let (w2, b2) = rest.split_at(192 * 36);
    let dot = |a: &[f32], b: &[f32]| a.iter().zip(b).map(|(x, y)| x * y).sum::<f32>();
    let hidden: [f32; 192] =
        std::array::from_fn(|i| (dot(&w1[i * 196..][..196], input) + b1[i]).max(0.));
    let scores = |i: usize| dot(&w2[i * 192..][..192], &hidden) + b2[i];
    let range = match alphabet {
        Alphabet::Mixed => 0..36,
        Alphabet::Digits => 0..10,
        Alphabet::Letters => 10..36,
    };
    let i = range
        .max_by(|&a, &b| scores(a).total_cmp(&scores(b)))
        .unwrap();
    b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ"[i] as char
}

fn recognize(elems: &[Arc<Element>], ids: &[usize], alphabet: Alphabet) -> char {
    let mut bounds = Rect::NOTHING;
    for &i in ids {
        if let Item::Ink(p) = &elems[i].item {
            bounds = bounds.union(Rect::from_points(p));
        }
    }
    // A lowercase L and an unadorned capital I share the same stroke.
    // Prefer I for a nearly vertical single stroke in block-letter mode.
    if alphabet == Alphabet::Letters && ids.len() == 1 && bounds.width() < 0.08 * bounds.height() {
        return 'I';
    }
    let scale = 18. / bounds.size().max_elem().max(0.01);
    let project = |p: emath::Pos2| pos2(13.5, 13.5) + (p - bounds.center()) * scale;
    let mut pixels = [0f32; 784];
    for &i in ids {
        if let Item::Ink(p) = &elems[i].item {
            for j in 0..p.len() {
                let a = project(p[j.saturating_sub(1)]);
                let b = project(p[j]);
                let r = Rect::from_two_pos(a, b).expand(2.0);
                for y in r.top() as usize..=(r.bottom() as usize).min(27) {
                    for x in r.left() as usize..=(r.right() as usize).min(27) {
                        let d = segment_distance(pos2(x as f32, y as f32), a, b);
                        let pix = &mut pixels[y * 28 + x];
                        *pix = pix.max((1.95 - d).clamp(0., 1.));
                    }
                }
            }
        }
    }
    let pooled = std::array::from_fn(|i| {
        let p = i / 14 * 56 + i % 14 * 2;
        (pixels[p] + pixels[p + 1] + pixels[p + 28] + pixels[p + 29]) / 4.
    });
    classify(&pooled, alphabet)
}

#[derive(Debug)]
pub struct Reading {
    pub layer: usize,
    pub ids: Vec<usize>,
    pub text: String,
    pub bounds: Rect,
}

/// Group lines by vertical overlap, then collect strokes with overlapping
/// x intervals so, for example, both stems and the bar of H stay together.
pub fn read(board: &Board, only: Option<(usize, usize)>, alphabet: Alphabet) -> Vec<Reading> {
    let mut result = vec![];
    for (layer, l) in board.layers.iter().enumerate() {
        if !l.editable() || only.is_some_and(|(n, _)| n != layer) {
            continue;
        }
        let mut ink: Vec<_> = l
            .elements
            .iter()
            .enumerate()
            .skip(only.map_or(0, |v| v.1))
            .filter(|(_, e)| matches!(e.item, Item::Ink(_)))
            .map(|(i, e)| (i, e.bounds()))
            .collect();
        ink.sort_by(|a, b| a.1.top().total_cmp(&b.1.top()));
        let mut rows: Vec<(Rect, Vec<(usize, Rect)>)> = vec![];
        for (i, r) in ink {
            if let Some((bounds, ids)) = rows.last_mut() {
                if r.top() <= bounds.bottom() + bounds.height().max(r.height()) * 0.1 {
                    *bounds = bounds.union(r);
                    ids.push((i, r));
                    continue;
                }
            }
            rows.push((r, vec![(i, r)]));
        }
        for (bounds, mut strokes) in rows {
            strokes.sort_by(|a, b| a.1.left().total_cmp(&b.1.left()));
            let mut text = String::new();
            let mut glyph = vec![];
            let mut right = f32::NEG_INFINITY;
            for &(i, r) in &strokes {
                let gap = r.left() - right;
                if !glyph.is_empty() && gap > bounds.height() * 0.02 {
                    text.push(recognize(&l.elements, &glyph, alphabet));
                    if gap > bounds.height() * 0.6 {
                        text.push(' ')
                    }
                    glyph.clear();
                }
                glyph.push(i);
                right = right.max(r.right());
            }
            text.push(recognize(&l.elements, &glyph, alphabet));
            result.push(Reading {
                layer,
                ids: strokes.into_iter().map(|v| v.0).collect(),
                text,
                bounds,
            });
        }
    }
    result
}

pub fn apply(board: &mut Board, rows: &[Reading]) {
    // Resolve original indices before changing the length of any layer.
    for (n, l) in board.layers.iter_mut().enumerate() {
        let mut remove = vec![false; l.elements.len()];
        for row in rows
            .iter()
            .filter(|r| r.layer == n && !r.text.trim().is_empty())
        {
            let first = row.ids[0];
            for &i in &row.ids[1..] {
                remove[i] = true;
            }
            let e = Arc::make_mut(&mut l.elements[first]);
            e.item = Item::Text {
                at: row.bounds.min,
                text: row.text.clone(),
                face: Face::Sans,
                size: row.bounds.height().clamp(12., 128.),
            };
            e.brush.style = Style::Clean;
        }
        let mut flags = remove.into_iter();
        l.elements.retain(|_| !flags.next().unwrap());
    }
}
