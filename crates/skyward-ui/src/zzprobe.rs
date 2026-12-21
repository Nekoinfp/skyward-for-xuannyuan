//! Temporary probe: how the About wordmark's sprite is sized and what its
//! coverage looks like row by row. Deleted once the fault is found.
#![allow(dead_code)]

use ab_glyph::Font;
use crate::color::Rgba;
use crate::font::Fonts;
use crate::sprite::Sprite;
use crate::theme::Theme;
use crate::canvas::Canvas;

pub fn report() -> String {
    let dir = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../resources/fonts"));
    let f = Fonts::load(dir.join("MiSansVF.ttf"), 0, dir.join("KirkMono-Regular.ttf")).unwrap();
    let t = Theme::light(1440, 3200, 3.5);
    let px = t.m.dp(37.8);
    let cap_top = t.m.dp(233.7);
    let face = &f.display;
    let mut out = String::new();
    out += &format!("theme w={} h={} ppd={} px={} cap_top={}\n", t.m.w, t.m.h, t.m.px_per_dp, px, cap_top);
    let cap = face.cap(px);
    let (asc, desc) = face.line(px);
    let baseline = cap_top + cap;
    out += &format!("cap={cap} line=({asc},{desc}) baseline={baseline}\n");
    out += &format!("lowest_ink(Skyward)={}\n", face.lowest_ink("Skyward", px));
    // Per-character ink extents.
    for ch in "Skyward".chars() {
        let g = face.font.glyph_id(ch).with_scale_and_position(face.scale(px), ab_glyph::point(0.0, 0.0));
        let og = face.font.outline_glyph(g).unwrap();
        let b = og.px_bounds();
        out += &format!("  {ch:?}: px_bounds y {}..{} x {}..{}\n", b.min.y, b.max.y, b.min.x, b.max.x);
    }
    // The sprite as wordmark() builds it now.
    let s = crate::widgets::wordmark(&t, &f, "Skyward", cap_top, px);
    out += &format!("sprite: x={} y={} w={} h={}\n", s.x, s.y, s.w, s.h);
    let w = s.w as usize;
    for row in 0..s.h as usize {
        let line = &s.cov[row * w..(row + 1) * w];
        let inked = line.iter().filter(|&&v| v > 0).count();
        let max = line.iter().copied().max().unwrap_or(0);
        let min_nonzero = line.iter().copied().filter(|&v| v > 0).min().unwrap_or(0);
        let full = line.iter().filter(|&&v| v == 255).count();
        if inked > 0 || row + 1 == s.h as usize || row == 0 {
            out += &format!("  row {row:3} (y={}) inked {inked:4} full255 {full:4} min {min_nonzero:3} max {max:3}\n", s.y as usize + row);
        }
    }
    out
}

/// The whole wordmark sprite's coverage drawn to a PNG, so it can be looked at.
pub fn png(sprite: &Sprite) -> Vec<u8> {
    let mut c = Canvas::new(sprite.w, sprite.h);
    c.clear(Rgba::rgb(255, 255, 255));
    sprite.draw(&mut c, -sprite.x, -sprite.y, Rgba::rgb(0, 0, 0), 1.0);
    let mut v = Vec::new();
    c.write_png(&mut v).unwrap();
    v
}
