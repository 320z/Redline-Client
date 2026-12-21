// Redline UI primitives: baked-font text, icons and flat shape fills.
//
// Plain `//` and not `//!`: horizon-mixins rejects a module source that opens
// with a file attribute, and a `//!` doc comment is one.

use super::redline::fontdata;
use super::redline::{BAR_OFF, BAR_ON, THUMB, piece};
use super::redline_theme::{INK_ARGB, INK_DIM_ARGB, INK_FAINT_ARGB, SHEET};

// Cooked at S texels per GUI pixel. This module is the single home of `S`
// and the `*_AT` sheet positions: `redline.rs` imports them from here to
// build the sheet, so the two cannot drift apart.
pub(super) const S: f32 = fontdata::ATLAS_SCALE;

// Where each painted mask sits in the sheet. S0 is a single strip
// painted white once; the Body/Dim/Faint faces below all sample it
// and differ only by their ARGB tint (see `Face::tint`).
pub(super) const BODY_AT: (u16, u16) = fontdata::S0_AT;
pub(super) const LABEL_AT: (u16, u16) = fontdata::S1_AT;
pub(super) const TITLE_AT: (u16, u16) = fontdata::S2_AT;
pub(super) const SCRIPT_AT: (u16, u16) = fontdata::S3_AT;
pub(super) const ICON_AT: (u16, u16) = fontdata::ICO_AT;
pub(super) const ICON_DIM_AT: (u16, u16) = fontdata::ICO_DIM_AT;

#[derive(Clone, Copy)]
pub struct Face {
    set: u8,
    bx: u16,
    by: u16,
    /// ARGB multiply applied to every glyph of this face on top of
    /// the strip's baked ink. S0's strip is baked pure white, so the
    /// three S0 faces are one strip distinguished only by this tint
    /// (the old DIM/FAINT strip copies). S1/S2 are baked in their
    /// ink (INK_DIM/INK) and S3 in white, so their tint is opaque
    /// white and a caller's tint multiplies the baked ink directly,
    /// exactly as before Option A.
    tint: u32,
}

pub const F_BODY: Face = Face { set: 0, bx: BODY_AT.0, by: BODY_AT.1, tint: INK_ARGB };
pub const F_DIM: Face = Face { set: 0, bx: BODY_AT.0, by: BODY_AT.1, tint: INK_DIM_ARGB };
pub const F_FAINT: Face = Face { set: 0, bx: BODY_AT.0, by: BODY_AT.1, tint: INK_FAINT_ARGB };
pub const F_LABEL: Face = Face { set: 1, bx: LABEL_AT.0, by: LABEL_AT.1, tint: 0xFFFF_FFFF };
pub const F_TITLE: Face = Face { set: 2, bx: TITLE_AT.0, by: TITLE_AT.1, tint: 0xFFFF_FFFF };
pub const F_SCRIPT: Face = Face { set: 3, bx: SCRIPT_AT.0, by: SCRIPT_AT.1, tint: 0xFFFF_FFFF };

/// Per-channel ARGB multiply with rounding (`(a * b + 127) / 255`):
/// how a face tint and a caller tint compose into the single tint
/// `native_sprite` takes.
fn mul_tint(a: u32, b: u32) -> u32 {
    let ch = |shift: u32| -> u32 {
        (((a >> shift) & 0xFF) * ((b >> shift) & 0xFF) + 127) / 255
    };
    (ch(24) << 24) | (ch(16) << 16) | (ch(8) << 8) | ch(0)
}

/// The tint a draw of `face` actually uses: the face tint, multiplied
/// by the caller's tint when it supplies one.
fn face_tint(face: Face, tint: Option<u32>) -> u32 {
    match tint {
        Some(t) => mul_tint(face.tint, t),
        None => face.tint,
    }
}

struct Glyph {
    x: u16,
    y: u16,
    w: f32,
    h: f32,
    dx: f32,
    dy: f32,
    adv: f32,
}

fn glyph(set: u8, ch: char) -> Option<Glyph> {
    let rows: &[(u16, u16, u16, u8, u8, u16, i16, i16)] = match set {
        0 => &fontdata::S0_GLYPHS[..],
        1 => &fontdata::S1_GLYPHS[..],
        2 => &fontdata::S2_GLYPHS[..],
        _ => &fontdata::S3_GLYPHS[..],
    };
    // Tables are sorted ascending by code point (the generator emits
    // them that way), so lookup is a binary search. Code points past
    // U+FFFF cannot be in any table and miss cleanly.
    let code = u16::try_from(ch as u32).ok()?;
    // The table is in atlas texels; everything below draws in GUI pixels.
    rows.binary_search_by_key(&code, |r| r.0)
        .ok()
        .map(|i| &rows[i])
        .map(|r| Glyph {
            x: r.1,
            y: r.2,
            w: f32::from(r.3) / S,
            h: f32::from(r.4) / S,
            dx: f32::from(r.6) / S,
            dy: f32::from(r.7) / S,
            adv: f32::from(r.5) / (4.0 * S),
        })
}

/// Rounds a GUI-space coordinate onto the atlas grid, which is the grid the
/// framebuffer samples. Text and icons snap to it; boxes do not need to.
pub fn snap(v: f32) -> f32 {
    (v * S).round() / S
}

pub fn text_width(face: Face, text: &str) -> f32 {
    text.chars()
        .map(|ch| glyph(face.set, ch).map_or(6.0, |g| g.adv))
        .sum()
}

/// `text_width` plus `tracking` px between glyphs (never after the
/// last), matching `text_tracked`'s advance exactly.
pub fn tracked_width(face: Face, text: &str, tracking: f32) -> f32 {
    let n = text.chars().count();
    text_width(face, text) + tracking * (n.saturating_sub(1) as f32)
}

/// `text` with `tracking` GUI px added after each glyph's advance
/// (between glyphs only); glyph origins snap to the 0.5 grid exactly
/// as `text` does, tracking included before the snap. Colour comes
/// from the face's tint over its baked strip, like `text`.
pub(super) fn text_tracked(
    game: &crate::game::Game<'_>,
    batch: &mut crate::hud::HudBatch,
    face: Face,
    text: &str,
    x: f32,
    baseline: f32,
    tracking: f32,
) -> f32 {
    let n = text.chars().count();
    let mut pen = x;
    for (i, ch) in text.chars().enumerate() {
        let Some(g) = glyph(face.set, ch) else {
            pen += 6.0;
            if i + 1 < n {
                pen += tracking;
            }
            continue;
        };
        if g.w > 0.0 {
            let _ = game.native_sprite(
                batch,
                SHEET,
                [
                    f32::from(face.bx) + f32::from(g.x),
                    f32::from(face.by) + f32::from(g.y),
                    g.w * S,
                    g.h * S,
                ],
                [snap(pen + g.dx), snap(baseline + g.dy), g.w, g.h],
                Some(face.tint),
            );
        }
        pen += g.adv;
        if i + 1 < n {
            pen += tracking;
        }
    }
    pen - x
}

pub(super) fn text(
    game: &crate::game::Game<'_>,
    batch: &mut crate::hud::HudBatch,
    face: Face,
    text: &str,
    x: f32,
    baseline: f32,
) -> f32 {
    text_impl(game, batch, face, text, x, baseline, None)
}

/// `text` with every glyph multiplied by `tint` (`0xAARRGGBB`, as
/// `native_sprite` takes it; alpha included), composed with the
/// face's own tint (see `face_tint`): on the white S0 strip the
/// result is face-tint × caller-tint, on S1/S2 the baked ink × tint,
/// so it reads best over the bright faces.
pub(super) fn text_t(
    game: &crate::game::Game<'_>,
    batch: &mut crate::hud::HudBatch,
    face: Face,
    text: &str,
    x: f32,
    baseline: f32,
    tint: Option<u32>,
) -> f32 {
    text_impl(game, batch, face, text, x, baseline, tint)
}

/// Draw one glyph fitted (aspect preserved, centred) into `dst`,
/// scaled down from its baked size — for mini-badges whose glyph
/// (e.g. the script `R`, baked 40×30.5 GUI px) can never fit at
/// natural text size.
pub(super) fn draw_glyph_fit(
    game: &crate::game::Game<'_>,
    batch: &mut crate::hud::HudBatch,
    face: Face,
    ch: char,
    dst: [f32; 4],
    tint: Option<u32>,
) {
    let Some(g) = glyph(face.set, ch) else {
        return;
    };
    if g.w <= 0.0 || g.h <= 0.0 {
        return;
    }
    let scale = (dst[2] / g.w).min(dst[3] / g.h);
    let w = g.w * scale;
    let h = g.h * scale;
    let _ = game.native_sprite(
        batch,
        SHEET,
        [
            f32::from(face.bx) + f32::from(g.x),
            f32::from(face.by) + f32::from(g.y),
            g.w * S,
            g.h * S,
        ],
        [
            snap(dst[0] + (dst[2] - w) * 0.5),
            snap(dst[1] + (dst[3] - h) * 0.5),
            w,
            h,
        ],
        Some(face_tint(face, tint)),
    );
}

fn text_impl(
    game: &crate::game::Game<'_>,
    batch: &mut crate::hud::HudBatch,
    face: Face,
    text: &str,
    x: f32,
    baseline: f32,
    tint: Option<u32>,
) -> f32 {
    let tint = Some(face_tint(face, tint));
    let mut pen = x;
    for ch in text.chars() {
        let Some(g) = glyph(face.set, ch) else {
            pen += 6.0;
            continue;
        };
        if g.w > 0.0 {
            let _ = game.native_sprite(
                batch,
                SHEET,
                [
                    f32::from(face.bx) + f32::from(g.x),
                    f32::from(face.by) + f32::from(g.y),
                    g.w * S,
                    g.h * S,
                ],
                [snap(pen + g.dx), snap(baseline + g.dy), g.w, g.h],
                tint,
            );
        }
        pen += g.adv;
    }
    pen - x
}

pub(super) fn icon(
    game: &crate::game::Game<'_>,
    batch: &mut crate::hud::HudBatch,
    ink: bool,
    index: usize,
    x: f32,
    y: f32,
) {
    icon_impl(game, batch, ink, index, x, y, None)
}

/// `icon` with the glyph multiplied by `tint` (see `text_t`). Over the
/// bright ink strip, a coral tint gives a coral icon; an alpha-only tint
/// (`0x??FFFFFF`) fades the glyph without touching its colour.
pub(super) fn icon_t(
    game: &crate::game::Game<'_>,
    batch: &mut crate::hud::HudBatch,
    ink: bool,
    index: usize,
    x: f32,
    y: f32,
    tint: Option<u32>,
) {
    icon_impl(game, batch, ink, index, x, y, tint)
}

/// `icon_t` scaled to fit inside `dst` (aspect preserved, centred):
/// the 40-texel cell is GPU-scaled to the fitted size (e.g. a 14×14
/// gear glyph inside a 24×24 hit area), snapped to the atlas grid like
/// `icon`. Downscaling the baked cell stays crisp; upscaling beyond
/// the natural 20px softens, so this is for smaller draws.
pub(super) fn icon_fit(
    game: &crate::game::Game<'_>,
    batch: &mut crate::hud::HudBatch,
    ink: bool,
    index: usize,
    dst: [f32; 4],
    tint: Option<u32>,
) {
    let Some(&(_, _, w, h)) = fontdata::ICO_RECTS.get(index) else {
        return;
    };
    let (gw, gh) = (f32::from(w) / S, f32::from(h) / S);
    if gw <= 0.0 || gh <= 0.0 || dst[2] <= 0.0 || dst[3] <= 0.0 {
        return;
    }
    let scale = (dst[2] / gw).min(dst[3] / gh);
    let (dw, dh) = (gw * scale, gh * scale);
    icon_core(
        game,
        batch,
        ink,
        index,
        [
            dst[0] + (dst[2] - dw) * 0.5,
            dst[1] + (dst[3] - dh) * 0.5,
            dw,
            dh,
        ],
        tint,
    );
}

fn icon_impl(
    game: &crate::game::Game<'_>,
    batch: &mut crate::hud::HudBatch,
    ink: bool,
    index: usize,
    x: f32,
    y: f32,
    tint: Option<u32>,
) {
    let Some(&(_, _, w, h)) = fontdata::ICO_RECTS.get(index) else {
        return;
    };
    icon_core(
        game,
        batch,
        ink,
        index,
        [x, y, f32::from(w) / S, f32::from(h) / S],
        tint,
    );
}

fn icon_core(
    game: &crate::game::Game<'_>,
    batch: &mut crate::hud::HudBatch,
    ink: bool,
    index: usize,
    dst: [f32; 4],
    tint: Option<u32>,
) {
    let (bx, by) = if ink { ICON_AT } else { ICON_DIM_AT };
    let Some(&(gx, gy, w, h)) = fontdata::ICO_RECTS.get(index) else {
        return;
    };
    let _ = game.native_sprite(
        batch,
        SHEET,
        [f32::from(bx + gx), f32::from(by + gy), f32::from(w), f32::from(h)],
        [snap(dst[0]), snap(dst[1]), dst[2], dst[3]],
        tint,
    );
}

pub(super) fn nine_slice(
    game: &crate::game::Game<'_>,
    batch: &mut crate::hud::HudBatch,
    region: [u32; 4],
    edge: f32,
    dst: [f32; 4],
) {
    nine_slice_impl(game, batch, region, edge, dst, None)
}

/// `nine_slice` with every piece multiplied by `tint` (see `text_t`):
/// over a white baked fill (`CARD_ON`) an accent tint gives a coral wash
/// at the fill's baked alpha; an alpha tint fades the whole shape.
pub(super) fn nine_slice_t(
    game: &crate::game::Game<'_>,
    batch: &mut crate::hud::HudBatch,
    region: [u32; 4],
    edge: f32,
    dst: [f32; 4],
    tint: Option<u32>,
) {
    nine_slice_impl(game, batch, region, edge, dst, tint)
}

fn nine_slice_impl(
    game: &crate::game::Game<'_>,
    batch: &mut crate::hud::HudBatch,
    region: [u32; 4],
    edge: f32,
    dst: [f32; 4],
    tint: Option<u32>,
) {
    // `edge` is a GUI size; the corner it cuts in the sheet is that in texels.
    let c = edge.min(dst[2] * 0.5).min(dst[3] * 0.5);
    let ci = c * S;
    let (rw, rh) = (region[2] as f32, region[3] as f32);
    let src_x = [0.0, ci, rw - ci];
    let src_w = [ci, (rw - 2.0 * ci).max(0.0), ci];
    let dst_x = [dst[0], dst[0] + c, dst[0] + dst[2] - c];
    let dst_w = [c, (dst[2] - 2.0 * c).max(0.0), c];
    let src_y = [0.0, ci, rh - ci];
    let src_h = [ci, (rh - 2.0 * ci).max(0.0), ci];
    let dst_y = [dst[1], dst[1] + c, dst[1] + dst[3] - c];
    let dst_h = [c, (dst[3] - 2.0 * c).max(0.0), c];
    for j in 0..3 {
        if src_h[j] <= 0.0 || dst_h[j] <= 0.0 {
            continue;
        }
        for i in 0..3 {
            if src_w[i] <= 0.0 || dst_w[i] <= 0.0 {
                continue;
            }
            let _ = game.native_sprite(
                batch,
                SHEET,
                [
                    region[0] as f32 + src_x[i],
                    region[1] as f32 + src_y[j],
                    src_w[i],
                    src_h[j],
                ],
                [dst_x[i], dst_y[j], dst_w[i], dst_h[j]],
                tint,
            );
        }
    }
}

/// A baked icon's size in GUI pixels.
pub fn icon_size(index: usize) -> [f32; 2] {
    fontdata::ICO_RECTS
        .get(index)
        .map_or([0.0, 0.0], |&(_, _, w, h)| {
            [f32::from(w) / S, f32::from(h) / S]
        })
}

/// An icon centred in a chip, the way a button's icon should sit.
pub(super) fn icon_in(
    game: &crate::game::Game<'_>,
    batch: &mut crate::hud::HudBatch,
    ink: bool,
    index: usize,
    rect: [f32; 4],
) {
    let [w, h] = icon_size(index);
    icon(
        game,
        batch,
        ink,
        index,
        snap(rect[0] + (rect[2] - w) * 0.5),
        snap(rect[1] + (rect[3] - h) * 0.5),
    );
}

/// A label centred in a chip, horizontally and on its cap height.
pub(super) fn chip_text(
    game: &crate::game::Game<'_>,
    batch: &mut crate::hud::HudBatch,
    face: Face,
    label: &str,
    rect: [f32; 4],
) {
    let w = text_width(face, label);
    // The title face has a taller cap, so it needs a little more lift to sit
    // on the same optical centre as the body faces.
    let lift = if face.set == F_TITLE.set { 5.0 } else { 3.5 };
    text(
        game,
        batch,
        face,
        label,
        snap(rect[0] + (rect[2] - w) * 0.5),
        snap(rect[1] + rect[3] * 0.5 + lift),
    );
}

/// A filled triangle, row by row. Used for the player arrow, the view cone and
/// the waypoint edge arrows; the HUD only has axis-aligned rectangles.
pub(super) fn fill_triangle(
    game: &crate::game::Game<'_>,
    batch: &mut crate::hud::HudBatch,
    a: [f32; 2],
    b: [f32; 2],
    c: [f32; 2],
    color: u32,
) {
    let top = a[1].min(b[1]).min(c[1]).floor().max(0.0) as i32;
    let bottom = a[1]
        .max(b[1])
        .max(c[1])
        .ceil()
        .min(batch.height) as i32;
    for y in top..bottom {
        let scan = y as f32 + 0.5;
        let mut lo = f32::INFINITY;
        let mut hi = f32::NEG_INFINITY;
        for (p, q) in [(a, b), (b, c), (c, a)] {
            if (p[1] <= scan && scan <= q[1]) || (q[1] <= scan && scan <= p[1]) {
                let t = if (q[1] - p[1]).abs() < 1e-5 {
                    0.0
                } else {
                    (scan - p[1]) / (q[1] - p[1])
                };
                let x = p[0] + (q[0] - p[0]) * t;
                lo = lo.min(x);
                hi = hi.max(x);
            }
        }
        let x0 = lo.max(0.0);
        let x1 = hi.min(batch.width);
        if x1 > x0 {
            game.native_fill(batch, [x0, y as f32, x1 - x0, 1.0], color);
        }
    }
}

pub(super) fn fill_circle(
    game: &crate::game::Game<'_>,
    batch: &mut crate::hud::HudBatch,
    centre: [f32; 2],
    radius: f32,
    color: u32,
) {
    if radius < 5.0 {
        disc_rows(game, batch, centre, radius, color, false);
        return;
    }
    // Larger discs (swatches, pin heads, halos) get an anti-aliased rim:
    // two faint oversized discs under a core drawn at half-pixel rows.
    // A single hard-edged disc is what read as pixelated next to the
    // baked atlas panels.
    let alpha = color >> 24;
    let rgb = color & 0x00FF_FFFF;
    disc_rows(
        game,
        batch,
        centre,
        radius * 1.10,
        alpha * 18 / 100 << 24 | rgb,
        true,
    );
    disc_rows(
        game,
        batch,
        centre,
        radius * 1.04,
        alpha * 45 / 100 << 24 | rgb,
        true,
    );
    disc_rows(game, batch, centre, radius, color, true);
}

fn disc_rows(
    game: &crate::game::Game<'_>,
    batch: &mut crate::hud::HudBatch,
    centre: [f32; 2],
    radius: f32,
    color: u32,
    half_step: bool,
) {
    let step = if half_step { 0.5 } else { 1.0 };
    let mut y = ((centre[1] - radius) / step).floor() * step;
    while y < centre[1] + radius && y < batch.height {
        let dy = y + step * 0.5 - centre[1];
        let half = (radius * radius - dy * dy).max(0.0).sqrt();
        if half > 0.0 && y + step > 0.0 {
            game.native_fill(
                batch,
                [centre[0] - half, y.max(0.0), half * 2.0, step],
                color,
            );
        }
        y += step;
    }
}

/// A rect with rounded corners as one `native_fill` strip per GUI row,
/// after snapping the rect to whole pixels. The corner inset comes from
/// the corner-circle equation, quantized to whole pixels, so the corners
/// are a crisp staircase and every strip carries the same ARGB (callers
/// scaling alpha for a fade keep working). `fill_circle` corner discs
/// cannot do this: their anti-aliased oversized discs fringe past the
/// corner and read as scalloped, bumpy edges.
pub(super) fn rounded_fill(
    game: &crate::game::Game<'_>,
    batch: &mut crate::hud::HudBatch,
    rect: [f32; 4],
    radius: f32,
    argb: u32,
) {
    let left = rect[0].round();
    let top = rect[1].round();
    let width = (rect[0] + rect[2]).round() - left;
    let height = (rect[1] + rect[3]).round() - top;
    if width <= 0.0 || height <= 0.0 {
        return;
    }
    let radius = radius.clamp(0.0, width.min(height) * 0.5);
    if radius <= 0.0 {
        game.native_fill(batch, [left, top, width, height], argb);
        return;
    }
    let rows = height as i32;
    for row in 0..rows {
        // Rows near the top/bottom edges take the corner inset; rows
        // between the corners are full width. Mirroring the row index
        // makes the bottom corners match the top ones.
        let from_edge = row.min(rows - 1 - row) as f32;
        let inset = if from_edge + 0.5 >= radius {
            0.0
        } else {
            let dy = radius - from_edge - 0.5;
            let half = (radius * radius - dy * dy).max(0.0).sqrt();
            (radius - half.floor()).floor().max(0.0)
        };
        let row_w = width - inset * 2.0;
        if row_w > 0.0 {
            game.native_fill(batch, [left + inset, top + row as f32, row_w, 1.0], argb);
        }
    }
}

/// A rounded rect filled at supersampled resolution: a 0.5 GUI px grid
/// (one screen px at GUI scale 2) sampled against the rounded-box SDF,
/// coverage ramping across `feather` GUI px either side of the edge,
/// runs of equal alpha merged into single `native_fill` strips. The
/// smooth-edges sibling of `rounded_fill` (whose whole-pixel staircase
/// reads pixelated on large shapes like the title buttons); interior
/// rows merge to one fill each, so the cost is the perimeter, not area.
pub(super) fn rounded_fill_ss(
    game: &crate::game::Game<'_>,
    batch: &mut crate::hud::HudBatch,
    rect: [f32; 4],
    radius: f32,
    argb: u32,
    feather: f32,
) {
    if rect[2] <= 0.0 || rect[3] <= 0.0 {
        return;
    }
    let cell = 0.5;
    let r = radius.clamp(0.0, rect[2].min(rect[3]) * 0.5);
    let (cx, cy) = (rect[0] + rect[2] * 0.5, rect[1] + rect[3] * 0.5);
    let (hx, hy) = (rect[2] * 0.5 - r, rect[3] * 0.5 - r);
    let gx0 = ((rect[0] - feather) / cell).floor() * cell;
    let gy0 = ((rect[1] - feather) / cell).floor() * cell;
    let gx1 = ((rect[0] + rect[2] + feather) / cell).ceil() * cell;
    let gy1 = ((rect[1] + rect[3] + feather) / cell).ceil() * cell;
    let cols = ((gx1 - gx0) / cell) as usize;
    let rows = ((gy1 - gy0) / cell) as usize;
    let base_alpha = argb >> 24;
    let rgb = argb & 0x00FF_FFFF;
    let feather2 = (2.0 * feather).max(f32::MIN_POSITIVE);
    for row in 0..rows {
        let py = gy0 + (row as f32 + 0.5) * cell;
        let mut run: Option<(f32, u32)> = None;
        for col in 0..cols {
            let px = gx0 + (col as f32 + 0.5) * cell;
            let qx = (px - cx).abs() - hx;
            let qy = (py - cy).abs() - hy;
            let sd = (qx.max(0.0) * qx.max(0.0) + qy.max(0.0) * qy.max(0.0)).sqrt()
                + qx.max(qy).min(0.0)
                - r;
            let cov = ((feather - sd) / feather2).clamp(0.0, 1.0);
            let a = (base_alpha as f32 * cov).round() as u32;
            let x = gx0 + col as f32 * cell;
            match run {
                Some((run_x, run_a)) if a == run_a && a > 0 => {}
                Some((run_x, run_a)) => {
                    game.native_fill(
                        batch,
                        [run_x, gy0 + row as f32 * cell, x - run_x, cell],
                        (run_a << 24) | rgb,
                    );
                    run = if a > 0 { Some((x, a)) } else { None };
                }
                None => run = if a > 0 { Some((x, a)) } else { None },
            }
        }
        if let Some((run_x, run_a)) = run {
            game.native_fill(
                batch,
                [run_x, gy0 + row as f32 * cell, gx1 - run_x, cell],
                (run_a << 24) | rgb,
            );
        }
    }
}

/// A soft dark band at the top and bottom of the full-screen map, so the
/// floating chips keep their contrast over bright terrain.
pub(super) fn edge_scrim(
    game: &crate::game::Game<'_>,
    batch: &mut crate::hud::HudBatch,
    width: f32,
    height: f32,
) {
    let strips = 12;
    let strip = 7.0;
    for i in 0..strips {
        let t = i as f32 / strips as f32;
        let alpha = ((1.0 - t) * (1.0 - t) * 120.0) as u32;
        let y = i as f32 * strip;
        game.native_fill(batch, [0.0, y, width, strip], alpha << 24);
        game.native_fill(
            batch,
            [0.0, height - y - strip, width, strip],
            alpha << 24,
        );
    }
}

/// `argb` with its alpha channel replaced by `alpha` (0..=1, clamped).
pub(super) fn with_alpha(argb: u32, alpha: f32) -> u32 {
    let a = (alpha.clamp(0.0, 1.0) * 255.0).round() as u32;
    (a << 24) | (argb & 0x00FF_FFFF)
}

/// Per-channel linear interpolation between two ARGB colours (`t` clamped
/// to 0..=1; alpha interpolated like every other channel).
pub(super) fn mix_argb(a: u32, b: u32, t: f32) -> u32 {
    let t = t.clamp(0.0, 1.0);
    let ch = |shift: u32| -> u32 {
        let x = ((a >> shift) & 0xFF) as f32;
        let y = ((b >> shift) & 0xFF) as f32;
        ((x + (y - x) * t).round().clamp(0.0, 255.0) as u32) << shift
    };
    ch(24) | ch(16) | ch(8) | ch(0)
}

/// Corner inset for one row of a rounded rect, from that row's distance
/// to the nearer horizontal edge — the same quantization `rounded_fill`
/// uses, factored out for the row-based primitives below.
fn rounded_row_inset(from_edge: f32, radius: f32) -> f32 {
    if radius <= 0.0 || from_edge + 0.5 >= radius {
        0.0
    } else {
        let dy = radius - from_edge - 0.5;
        let half = (radius * radius - dy * dy).max(0.0).sqrt();
        (radius - half.floor()).floor().max(0.0)
    }
}

/// A rounded rect filled with a top-to-bottom ARGB gradient, drawn as
/// horizontal bands of `rounded_fill`-style rows (2 GUI px bands, colour
/// lerped per band centre; radius 0 gives a plain square gradient). The
/// cheap sibling of `rounded_fill_ss`: O(height) fills, whole-pixel
/// staircase corners — for panel-scale shapes (sheens, panel washes)
/// where supersampling the whole bounding box would be wasted work.
/// Reserve `rounded_fill_ss` for small elements that need feathered AA.
pub(super) fn rounded_gradient_rows(
    game: &crate::game::Game<'_>,
    batch: &mut crate::hud::HudBatch,
    rect: [f32; 4],
    radius: f32,
    top: u32,
    bottom: u32,
) {
    let left = rect[0].round();
    let top_y = rect[1].round();
    let width = (rect[0] + rect[2]).round() - left;
    let height = (rect[1] + rect[3]).round() - top_y;
    if width <= 0.0 || height <= 0.0 {
        return;
    }
    let radius = radius.clamp(0.0, width.min(height) * 0.5);
    let rows = height as i32;
    const BAND_H: f32 = 2.0;
    let mut band_y = 0.0f32;
    while band_y < height {
        let band_h = BAND_H.min(height - band_y);
        let row0 = band_y as i32;
        let from_edge = row0.min(rows - 1 - row0) as f32;
        let inset = rounded_row_inset(from_edge, radius);
        let row_w = width - inset * 2.0;
        if row_w > 0.0 {
            let t = if height <= 1.0 {
                0.0
            } else {
                (band_y + band_h * 0.5) / height
            };
            game.native_fill(
                batch,
                [left + inset, top_y + band_y, row_w, band_h],
                mix_argb(top, bottom, t),
            );
        }
        band_y += band_h;
    }
}

/// A rounded-rect stroke of `stroke` GUI px (1..=3 in practice): full
/// top/bottom bands plus per-row side segments following the corner
/// inset, all in one flat ARGB — callers lerp the colour per state with
/// `mix_argb`/`with_alpha` for eased border fades. Corners share
/// `rounded_fill`'s whole-pixel staircase.
pub(super) fn stroke_rounded_rows(
    game: &crate::game::Game<'_>,
    batch: &mut crate::hud::HudBatch,
    rect: [f32; 4],
    radius: f32,
    stroke: f32,
    color: u32,
) {
    if stroke <= 0.0 {
        return;
    }
    let left = rect[0].round();
    let top_y = rect[1].round();
    let width = (rect[0] + rect[2]).round() - left;
    let height = (rect[1] + rect[3]).round() - top_y;
    if width <= 0.0 || height <= 0.0 {
        return;
    }
    let radius = radius.clamp(0.0, width.min(height) * 0.5);
    let rows = height as i32;
    let stroke_rows = (stroke.ceil() as i32).clamp(1, rows.max(1));
    for row in 0..rows {
        let from_edge = row.min(rows - 1 - row) as f32;
        let inset = rounded_row_inset(from_edge, radius);
        let row_w = width - inset * 2.0;
        if row_w <= 0.0 {
            continue;
        }
        let y = top_y + row as f32;
        if row < stroke_rows || row >= rows - stroke_rows || row_w <= stroke * 2.0 {
            game.native_fill(batch, [left + inset, y, row_w, 1.0], color);
        } else {
            game.native_fill(batch, [left + inset, y, stroke, 1.0], color);
            game.native_fill(
                batch,
                [left + inset + row_w - stroke, y, stroke, 1.0],
                color,
            );
        }
    }
}

/// Toggle switch on the baked BAR assets: `BAR_OFF` slate pill with
/// `BAR_ON` deep-coral crossfaded over it by the eased knob value
/// (`on` 0..=1), and the baked white `THUMB` sliding inside. This is
/// the same crossfade as the header Enabled pill, so switches and
/// pills read as one design system — and at the BAR source's native
/// 18px height there is no vertical stretching, unlike the old
/// runtime `fill_circle` track whose discs haloed at small sizes.
pub(super) fn draw_switch_baked(
    game: &crate::game::Game<'_>,
    batch: &mut crate::hud::HudBatch,
    on: f32,
    rect: [f32; 4],
) {
    let on = on.clamp(0.0, 1.0);
    nine_slice(game, batch, BAR_OFF, 6.0, rect);
    if on > 0.01 {
        nine_slice_t(
            game,
            batch,
            BAR_ON,
            6.0,
            rect,
            Some(with_alpha(0xFFFF_FFFF, on)),
        );
    }
    let knob = 12.0;
    let travel = (rect[2] - 4.0 - knob).max(0.0);
    piece(
        game,
        batch,
        THUMB,
        [
            rect[0] + 2.0 + travel * on,
            rect[1] + (rect[3] - knob) * 0.5,
        ],
    );
}
