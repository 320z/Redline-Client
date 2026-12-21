// Redline's capes: GIF, APNG and PNG pictures, laid out as a vanilla cape.
//
// The game's cape model reads the top-left 22x17 texels of a 64x32 cape
// texture, so every frame here is a 64*s by 32*s picture with that 22*s by
// 17*s region in its top-left corner, and the padding past the corner is
// never sampled. The scale `s` is uniform and chosen per cape by frame
// count (`choose_scale`): a single-frame cape fills the free strip at
// 12x (see `STATIC_SCALE`), a few-frame cape takes the largest of
// 8/6/5 whose 22*s by 17*s corners shelf-pack into the sheet's verified
// free rects (`free_rects`), and a many-frame cape falls back to the
// legacy 4x slot layout (`frame_at`). Every cape records its frame
// origins at load (`Frames::origins`); paint and sprite registration
// place frames there, never by recomputing a layout.
//
// A picture whose size is a known cape sheet (`CAPE_SHEETS`: 22x17, 64x32,
// 88x68 and their 2x/4x/8x siblings) keeps its own layout. Any other picture
// is treated as the design itself and wrapped round the cape's back, front and
// edges — including one that merely happens to be about 2:1 wide.
//
// Plain `//` and not `//!`: horizon-mixins rejects a module source that opens
// with a file attribute.

/// The visible 22x17 net at 4x, and the 2:1 frame that holds it. This is
/// now only the fallback scale: capes too many-framed for a larger tier
/// keep this scale and its exact legacy slot layout (`frame_at`).
const SCALE: usize = 4;
pub const FRAME_W: usize = 256;
pub const FRAME_H: usize = 128;
pub const VIS_W: usize = 22 * SCALE;
pub const VIS_H: usize = 17 * SCALE;
/// The back/front design, also at 4x: 10x16 vanilla texels.
const DESIGN_W: usize = 10 * SCALE;
const DESIGN_H: usize = 16 * SCALE;

/// Single-frame capes get the largest rect in the sheet's free strip:
/// (0,256) 448x212 (below PANEL, left of GLASS at x448, above the icons
/// at y468). The visible net is 22 by 17 vanilla texels, so a uniform
/// scale is capped at 448/22 = 20 across and 212/17 = 12 down: 12 fits
/// (264x204 visible, 120x192 back design — triple the animated scale).
/// The scale must stay uniform: the model maps the net's texels onto
/// its planes at their vanilla proportions, so a wider-than-tall scale
/// would stretch the artwork horizontally on the worn cape.
/// The sprite frame (64*s by 32*s texels) is only a UV mapping: the
/// cape model samples its top-left 22/64 by 17/32, which is exactly the
/// painted 264x204 corner, so the frame extending past the strip into
/// other sprites' texels is never sampled.
pub const STATIC_SCALE: usize = 12;
pub const STATIC_VIS_W: usize = 22 * STATIC_SCALE;
pub const STATIC_VIS_H: usize = 17 * STATIC_SCALE;
pub const STATIC_FRAME_W: usize = 64 * STATIC_SCALE;
pub const STATIC_FRAME_H: usize = 32 * STATIC_SCALE;
pub const STATIC_DESIGN_W: usize = 10 * STATIC_SCALE;
pub const STATIC_DESIGN_H: usize = 16 * STATIC_SCALE;
/// The static corner must fit the free strip it is painted into (slot 0
/// at (0,256), 448 wide to GLASS, 212 down to the icon strip at y468).
const _: () = assert!(STATIC_VIS_W <= 448 && STATIC_VIS_H <= 212);
/// Frames the free rects have room for, packed at the sampled-corner
/// stride (see `frame_at`): 15 + 6 + 5 + 2 + 1 slots.
pub const MAX_FRAMES: usize = 29;

// Verified free rects of the baked sheet, as (x, y, w, h) texels, per
// animated scale. Every edge below is a neighbour in the fontdata sheet
// layout (redline.rs `fontdata`, all [x, y, w, h]) or the sheet edge, so
// no rect touches a painted sprite: build_image paints SHADOW
// [0,0,192,192], PANEL [192,0,256,256], GLASS [448,204,256,256], CARD
// [448,0,128,128], CARD_HOT [576,0,128,128], CARD_ON [704,0,128,128],
// FIELD [832,0,96,96], CHIP [832,96,96,96], CHIP_ON [832,192,96,96],
// KNOB_OFF [520,128,28,28], KNOB_ON [520,160,28,28], THUMB
// [552,128,24,24], then the full-width icon strip at ICON_AT (0,468)
// and the glyph strips at y>=468. All rects here end at or above y468
// and inside the 1024-wide uploaded band (theme IMAGE_W/IMAGE_UPLOAD_H).
// Within one scale's list the rects are disjoint (touching edges only);
// across scales they are alternative partitions of the same free space.
//
// 12x: (0,256,448,212) — top y256 = PANEL's bottom, right x448 = GLASS's
// left, bottom y468 = ICO_AT. One 264x204 corner fits; geometry (no
// second free 264-wide run: the right-hand free runs are 320x180 at best)
// caps animated 12x at a single frame, so only the static path uses it.
const FREE_12: [(u32, u32, u32, u32); 1] = [(0, 256, 448, 212)];
// 8x (176x136 corners): the left column (0,192,192,276) — top y192 =
// SHADOW's bottom, right x192 = PANEL's left (above y256) and the
// partition line to the next rect (below it) — holds a stacked pair the
// plain strip would miss; (192,256,256,212) is the strip's right part,
// top = PANEL's bottom, right = GLASS's left; (704,288,320,180) — left
// x704 = GLASS's right (448+256), top y288 = CHIP_ON's bottom for its
// middle, right = sheet edge. 2 + 1 + 1 = 4 corners.
const FREE_8: [(u32, u32, u32, u32); 3] = [
    (0, 192, 192, 276),
    (192, 256, 256, 212),
    (704, 288, 320, 180),
];
// 6x (132x102 corners): the whole strip (448 wide fits 3 across, versus
// 2 columns in the 8x partition) plus the same bottom-right wide rect.
// 6 + 2 = 8 corners.
const FREE_6: [(u32, u32, u32, u32); 2] = [(0, 256, 448, 212), (704, 288, 320, 180)];
// 5x (110x85 corners): the strip (8), the tall column (704,128,128,340)
// — top y128 = CARD_ON's bottom, left x704 = GLASS's right, right x832
// = FIELD/CHIP/CHIP_ON's left — 4 stacked (85*4 = 340 exactly), and
// (832,288,192,180) below CHIP_ON to the sheet edge (2). 8 + 4 + 2 = 14.
const FREE_5: [(u32, u32, u32, u32); 3] = [
    (0, 256, 448, 212),
    (704, 128, 128, 340),
    (832, 288, 192, 180),
];

/// The verified free rects a scale's corners shelf-pack into. The 4x
/// fallback has none here: it keeps the legacy `frame_at` slots exactly.
const fn free_rects(s: usize) -> &'static [(u32, u32, u32, u32)] {
    match s {
        12 => &FREE_12,
        8 => &FREE_8,
        6 => &FREE_6,
        5 => &FREE_5,
        _ => &[],
    }
}

/// How many 22*s by 17*s corners shelf-pack into `free_rects(s)`.
const fn pack_capacity(s: usize) -> usize {
    let (tw, th) = (22 * s as u32, 17 * s as u32);
    let mut total = 0usize;
    let mut i = 0;
    while i < free_rects(s).len() {
        let (_, _, w, h) = free_rects(s)[i];
        total += (w / tw) as usize * (h / th) as usize;
        i += 1;
    }
    total
}

/// Shelf-pack `n` corners of scale `s` into `free_rects(s)`, in rect
/// order: `None` when they do not all fit. Rects are filled left to
/// right, top to bottom, at the corner stride.
fn pack_origins(n: usize, s: usize) -> Option<Vec<(u32, u32)>> {
    if n > pack_capacity(s) {
        return None;
    }
    let (tw, th) = (22 * s as u32, 17 * s as u32);
    let mut origins = Vec::with_capacity(n);
    for &(x, y, w, h) in free_rects(s) {
        for row in 0..h / th {
            for col in 0..w / tw {
                origins.push((x + col * tw, y + row * th));
                if origins.len() == n {
                    return Some(origins);
                }
            }
        }
    }
    (origins.len() == n).then_some(origins)
}

/// The uniform scale for an animated cape of `n` frames: the largest of
/// 12/8/6/5 whose corners pack (capacities: 12→1, 8→4, 6→8, 5→14), else
/// the 4x legacy fallback. Static (n == 1) never reaches here; `load`
/// gives it `STATIC_SCALE` directly.
fn choose_scale(n: usize) -> usize {
    for s in [12, 8, 6, 5] {
        if n <= pack_capacity(s) {
            return s;
        }
    }
    SCALE
}

// The tier table, proven at compile time against the rects above.
const _: () = assert!(
    pack_capacity(12) == 1
        && pack_capacity(8) == 4
        && pack_capacity(6) == 8
        && pack_capacity(5) == 14
);

/// The exact sizes a cape sheet comes in: the 22x17 net, vanilla's 64x32
/// sheet, the 88x68 HD cloak, and their integer multiples. A picture that is
/// only roughly 2:1 is *not* a sheet — corner-cropping it would zoom a design
/// that happens to be wide, so it takes the design-wrap path instead.
const CAPE_SHEETS: [(usize, usize); 8] = [
    (22, 17),
    (44, 34),
    (64, 32),
    (88, 68),
    (128, 64),
    (176, 136),
    (256, 128),
    (512, 256),
];

#[derive(Clone)]
pub struct Frames {
    pub pixels: Vec<Vec<u8>>,
    pub delays: Vec<u32>,
    /// Texel size of one frame buffer (64*s by 32*s for its scale) and
    /// of the sampled corner at its top-left (22*s by 17*s), plus the
    /// back design's rect inside the frame as (x, y, w, h). All follow
    /// the cape's uniform `scale` (12 static, the chosen animated tier,
    /// or 4 for the legacy fallback and the baked default cape).
    pub frame_w: usize,
    pub frame_h: usize,
    pub vis_w: usize,
    pub vis_h: usize,
    pub design: [usize; 4],
    /// The cape's uniform scale `s` (see above).
    pub scale: usize,
    /// Absolute sheet texel position of each frame's sampled corner,
    /// recorded at load from this cape's own packing (`pack_origins`
    /// for a tiered scale, the legacy `frame_at` slots at 4x). Paint
    /// and sprite registration consume this verbatim, so a cape's
    /// layout is fixed the moment it loads.
    pub origins: Vec<(u32, u32)>,
}

/// Which frame a clock at `ms` milliseconds shows. The delays are the
/// picture's own, so a 12 fps GIF and a 30 fps one both keep their pace.
pub fn frame_index(frames: &Frames, ms: f64) -> usize {
    let total: u64 = frames.delays.iter().map(|d| u64::from(*d)).sum();
    if total == 0 || frames.pixels.is_empty() {
        return 0;
    }
    let mut t = (ms.max(0.0) as u64) % total;
    for (i, delay) in frames.delays.iter().enumerate() {
        let delay = u64::from(*delay);
        if t < delay {
            return i;
        }
        t -= delay;
    }
    0
}

/// Where frame `i`'s sampled corner sits in the sheet, absolute texels:
/// the legacy 4x slot layout, kept byte-identical as the many-frame
/// fallback (and for the baked default cape). Packed at the VIS stride
/// across the free rects in the uploaded rows, so only each frame's
/// top-left corner is laid down; the model never samples past it
/// (22/64 by 17/32 of the frame). Indices past the last slot clamp to
/// it: every caller caps by `MAX_FRAMES`, this just keeps the function
/// total. Tiered scales do not use this; their origins come from
/// `pack_origins` at load.
pub fn frame_at(i: usize) -> (u32, u32) {
    let (w, h) = (VIS_W as u32, VIS_H as u32);
    let i = i.min(MAX_FRAMES - 1);
    match i {
        0..=14 => {
            let j = i as u32;
            ((j % 5) * w, 256 + (j / 5) * h)
        }
        15..=20 => (928, (i - 15) as u32 * h),
        21..=25 => (704, 128 + (i - 21) as u32 * h),
        26..=27 => (832, 288 + (i - 26) as u32 * h),
        _ => (576, 128),
    }
}

pub struct Raw {
    pub w: usize,
    pub h: usize,
    pub rgba: Vec<u8>,
    pub delay: u32,
}

pub fn load(path: &std::path::Path) -> Result<Frames, String> {
    let data = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let raws = if data.starts_with(b"GIF8") {
        decode_gif(&data)?
    } else {
        decode_png(&data)?
    };
    // A one-frame picture is a static cape: it alone gets the sheet's
    // big free strip at the static scale, unchanged. An animated cape
    // takes the largest uniform scale whose corners pack by frame
    // count (`choose_scale`), falling back to the legacy 4x slots.
    let mut scale = if raws.len() == 1 {
        STATIC_SCALE
    } else {
        choose_scale(raws.len())
    };
    let mut pixels: Vec<Vec<u8>> = raws
        .iter()
        .map(|r| to_cape(r.w, r.h, &r.rgba, scale))
        .collect();
    // A tier above 4x is a privilege of the free rects, not a
    // requirement: if its frames could not be built at that size (the
    // static strip fit itself is a const assert on `STATIC_*`), rebuild
    // at the animated 4x, whose slots always have room.
    let frame_len = |s: usize| 64 * s * 32 * s * 4;
    if scale != SCALE && pixels.iter().any(|p| p.len() != frame_len(scale)) {
        scale = SCALE;
        pixels = raws
            .iter()
            .map(|r| to_cape(r.w, r.h, &r.rgba, scale))
            .collect();
    }
    let mut delays: Vec<u32> = raws
        .iter()
        .map(|r| r.delay.clamp(20, 2000))
        .collect();
    if pixels.is_empty() {
        return Err("no frames".into());
    }
    if pixels.len() > MAX_FRAMES {
        // Keep the whole loop: take every step-th frame and add up the
        // delays it skipped, so the animation runs at the picture's pace.
        let step = pixels.len().div_ceil(MAX_FRAMES);
        let mut kept = Vec::with_capacity(MAX_FRAMES);
        let mut times = Vec::with_capacity(MAX_FRAMES);
        let mut i = 0;
        while i < pixels.len() {
            let end = (i + step).min(pixels.len());
            kept.push(pixels[i].clone());
            times.push(delays[i..end].iter().sum::<u32>().max(20));
            i += step;
        }
        pixels = kept;
        delays = times;
    }
    // Record where each kept frame's corner sits in the sheet, for this
    // cape's final scale and frame count. The 4x fallback records the
    // legacy `frame_at` slots verbatim; a tiered scale records its
    // shelf packing (a stepped cape is necessarily 4x: every count
    // above `MAX_FRAMES` steps down to more frames than any tier
    // holds, so `pack_origins` cannot fail here — the legacy slots
    // are only a defensive fallback).
    let origins = if scale == SCALE {
        (0..pixels.len()).map(frame_at).collect()
    } else {
        pack_origins(pixels.len(), scale)
            .unwrap_or_else(|| (0..pixels.len()).map(frame_at).collect())
    };
    Ok(Frames {
        pixels,
        delays,
        frame_w: 64 * scale,
        frame_h: 32 * scale,
        vis_w: 22 * scale,
        vis_h: 17 * scale,
        design: [scale, scale, 10 * scale, 16 * scale],
        scale,
        origins,
    })
}

/// The cape Redline wears until the player picks a picture: a cyan field with
/// a gold apple in the middle, a slow light sweep and a breathing glow.
pub fn default_frames() -> Frames {
    let mut pixels = Vec::with_capacity(MAX_FRAMES);
    let mut delays = Vec::with_capacity(MAX_FRAMES);
    for f in 0..MAX_FRAMES {
        let back = scale_design(&default_back(f), 20, 32, DESIGN_W, DESIGN_H);
        let mut vis = vec![0u8; VIS_W * VIS_H * 4];
        compose(&back, &mut vis, SCALE);
        pixels.push(frame_from_vis(&vis, SCALE));
        delays.push(80);
    }
    Frames {
        pixels,
        delays,
        frame_w: FRAME_W,
        frame_h: FRAME_H,
        vis_w: VIS_W,
        vis_h: VIS_H,
        design: [SCALE, SCALE, DESIGN_W, DESIGN_H],
        scale: SCALE,
        // The baked cape is a many-frame 4x cape: its recorded origins
        // are the legacy slots, exactly as paint used to recompute.
        origins: (0..MAX_FRAMES).map(frame_at).collect(),
    }
}

fn default_back(f: usize) -> Vec<u8> {
    let t = f as f32 / MAX_FRAMES as f32 * std::f32::consts::TAU;
    let mut px = vec![0u8; 20 * 32 * 4];
    for y in 0..32 {
        for x in 0..20 {
            let wave = ((x as f32 * 0.30 + y as f32 * 0.18 - t).sin() * 0.5 + 0.5) * 12.0;
            let mut c = [
                4.0 + wave * 0.3,
                82.0 + y as f32 * 2.2 + wave,
                102.0 + y as f32 * 2.8 + wave,
            ];
            // A hairline of gold round the edge keeps the cape readable.
            if x == 0 || x == 19 || y == 0 || y == 31 {
                c = [198.0, 154.0, 54.0];
            }
            let d = (y * 20 + x) * 4;
            px[d] = c[0].min(255.0) as u8;
            px[d + 1] = c[1].min(255.0) as u8;
            px[d + 2] = c[2].min(255.0) as u8;
            px[d + 3] = 255;
        }
    }

    let (cx, cy) = (10.0, 17.0);
    let pulse = 1.0 + 0.06 * (t * 2.0).sin();
    let r = 4.6 * pulse;
    for y in 0..32 {
        for x in 0..20 {
            let dx = x as f32 + 0.5 - cx;
            let dy = y as f32 + 0.5 - cy;
            let dist = (dx * dx + dy * dy).sqrt();
            let d = (y * 20 + x) * 4;
            if dist < r {
                let light = (1.0 - dist / r).clamp(0.0, 1.0);
                let hl = (-((dx + 1.6) * (dx + 1.6) + (dy + 1.6) * (dy + 1.6)) / 6.0).exp();
                px[d] = (225.0 + 30.0 * hl).min(255.0) as u8;
                px[d + 1] = (160.0 + 70.0 * hl + 25.0 * light).min(255.0) as u8;
                px[d + 2] = (40.0 + 40.0 * hl).min(255.0) as u8;
            } else if dist < r + 2.5 {
                let a = (1.0 - (dist - r) / 2.5).clamp(0.0, 1.0) * 0.45;
                px[d] = (px[d] as f32 * (1.0 - a) + 255.0 * a) as u8;
                px[d + 1] = (px[d + 1] as f32 * (1.0 - a) + 205.0 * a) as u8;
                px[d + 2] = (px[d + 2] as f32 * (1.0 - a) + 80.0 * a) as u8;
            }
        }
    }

    // Stem and a small leaf, so the emblem reads as an apple.
    for y in 9..12 {
        let d = (y * 20 + 10) * 4;
        px[d] = 122;
        px[d + 1] = 86;
        px[d + 2] = 30;
    }
    for (x, y) in [
        (12, 9),
        (13, 9),
        (12, 10),
        (13, 10),
        (14, 10),
        (11, 10),
    ] {
        let d = (y * 20 + x) * 4;
        px[d] = 120;
        px[d + 1] = 200;
        px[d + 2] = 90;
    }

    // A slow sheen travelling up the cape.
    for y in 0..32 {
        for x in 0..20 {
            let phase =
                ((x as f32 + y as f32 * 0.55 - (t * 14.0).rem_euclid(60.0)) + 60.0).rem_euclid(60.0);
            if phase < 3.0 {
                let d = (y * 20 + x) * 4;
                let a = (1.0 - phase / 3.0) * 0.35;
                px[d] = (px[d] as f32 * (1.0 - a) + 255.0 * a) as u8;
                px[d + 1] = (px[d + 1] as f32 * (1.0 - a) + 255.0 * a) as u8;
                px[d + 2] = (px[d + 2] as f32 * (1.0 - a) + 255.0 * a) as u8;
            }
        }
    }
    px
}

fn frame_from_vis(vis: &[u8], s: usize) -> Vec<u8> {
    let (frame_w, frame_h) = (64 * s, 32 * s);
    let (vis_w, vis_h) = (22 * s, 17 * s);
    let mut frame = vec![0u8; frame_w * frame_h * 4];
    for y in 0..vis_h {
        let s = y * vis_w * 4;
        let d = y * frame_w * 4;
        frame[d..d + vis_w * 4].copy_from_slice(&vis[s..s + vis_w * 4]);
    }
    frame
}

fn to_cape(w: usize, h: usize, rgba: &[u8], s: usize) -> Vec<u8> {
    let (vis_w, vis_h) = (22 * s, 17 * s);
    let (design_w, design_h) = (10 * s, 16 * s);
    let vis = if CAPE_SHEETS.contains(&(w, h)) {
        // A vanilla cape sheet: crop its visible 22x17 corner, then scale.
        // The 22x17-shaped sheets are the net itself; the 2:1 ones carry it
        // in their top-left 22/64 by 17/32. An integer crop like that is
        // already nearest-equivalent, so no resampler choice is needed.
        let (cw, ch) = if w * 17 == h * 22 {
            (w as f32, h as f32)
        } else {
            (w as f32 * 22.0 / 64.0, h as f32 * 17.0 / 32.0)
        };
        sample(rgba, w, h, (0.0, 0.0, cw, ch), vis_w, vis_h)
    } else {
        // The design itself, wrapped round the cape. Pixel art stays crisp,
        // photos stay smooth: `is_pixel_art` picks the resampler.
        let back = if is_pixel_art(w, h, rgba) {
            cover_nearest(rgba, w, h, design_w, design_h)
        } else {
            cover(rgba, w, h, design_w, design_h)
        };
        let mut vis = vec![0u8; vis_w * vis_h * 4];
        compose(&back, &mut vis, s);
        vis
    };
    frame_from_vis(&vis, s)
}

/// Whether a design should be resampled nearest (crisp) rather than box-
/// averaged (smooth). A picture no bigger than twice the 4x design cannot
/// hold more detail than that anyway, and one with at most 256 distinct
/// opaque colours is pixel art — so both stay crisp. Everything else is a
/// photo and keeps the box filter. The size threshold is absolute (the
/// animated scale's design, 80x128): how large a frame the picture will
/// be composed into — a static cape's is triple — must not reclassify a
/// small photo as pixel art.
fn is_pixel_art(w: usize, h: usize, rgba: &[u8]) -> bool {
    if w == 0 || h == 0 || (w <= 2 * DESIGN_W && h <= 2 * DESIGN_H) {
        return true;
    }
    const GRID: usize = 64;
    const MAX_COLOURS: usize = 256;
    let mut seen: Vec<u32> = Vec::with_capacity(MAX_COLOURS + 1);
    for gy in 0..GRID {
        let y = (gy * h / GRID).min(h - 1);
        for gx in 0..GRID {
            let x = (gx * w / GRID).min(w - 1);
            let d = (y * w + x) * 4;
            if d + 3 >= rgba.len() || rgba[d + 3] == 0 {
                continue;
            }
            let colour =
                u32::from(rgba[d]) << 16 | u32::from(rgba[d + 1]) << 8 | u32::from(rgba[d + 2]);
            if !seen.contains(&colour) {
                if seen.len() >= MAX_COLOURS {
                    return false;
                }
                seen.push(colour);
            }
        }
    }
    true
}

/// Wrap a `10*s` by `16*s` design round the cape: back and mirrored
/// front, side columns, and the strip the model reads from the top.
fn compose(back: &[u8], vis: &mut [u8], s: usize) {
    let vis_w = 22 * s;
    let design_w = 10 * s;
    let design_h = 16 * s;
    let put = |vis: &mut [u8], x: usize, y: usize, p: &[u8]| {
        let d = (y * vis_w + x) * 4;
        vis[d..d + 4].copy_from_slice(p);
    };
    // Vanilla's 64x32 cape sheet at this scale: the left edge, the back,
    // the right edge and the front fill x 0..22*s; the top strip shares
    // y 0..s.
    for y in 0..design_h {
        for x in 0..design_w {
            let src = (y * design_w + x) * 4;
            put(vis, s + x, s + y, &back[src..src + 4]);
            put(vis, 12 * s + (design_w - 1 - x), s + y, &back[src..src + 4]);
        }
    }
    for y in 0..design_h {
        let l = (y * design_w) * 4;
        let r = (y * design_w + design_w - 1) * 4;
        for k in 0..s {
            put(vis, k, s + y, &back[l..l + 4]);
            put(vis, 11 * s + k, s + y, &back[r..r + 4]);
        }
    }
    for x in 0..design_w {
        let t = x * 4;
        let b = ((design_h - 1) * design_w + x) * 4;
        for k in 0..s {
            put(vis, s + x, k, &back[t..t + 4]);
            put(vis, 11 * s + x, k, &back[b..b + 4]);
        }
    }
    // The two corners the strip leaves over.
    for (x, px_x) in [(0usize, 0usize), (vis_w - s, design_w - 1)] {
        let src = px_x * 4;
        for y in 0..s {
            for xx in 0..s {
                put(vis, x + xx, y, &back[src..src + 4]);
            }
        }
    }
}

/// Nearest-neighbour scale for the baked design (20x32 to DESIGN_WxDESIGN_H).
fn scale_design(src: &[u8], sw: usize, sh: usize, dw: usize, dh: usize) -> Vec<u8> {
    let mut out = vec![0u8; dw * dh * 4];
    for y in 0..dh {
        let sy = y * sh / dh;
        for x in 0..dw {
            let sx = x * sw / dw;
            let s = (sy * sw + sx) * 4;
            let d = (y * dw + x) * 4;
            out[d..d + 4].copy_from_slice(&src[s..s + 4]);
        }
    }
    out
}

/// The centred crop of `sw` by `sh` that fills `dw` by `dh` at cover scale:
/// the largest rect of the source with the destination's aspect. Both
/// offsets are half the slack, so neither axis is edge-biased: a tall
/// source (e.g. a warped 110x201 preview frame into a 10*s by 16*s
/// design, aspect 0.547 against 0.625) keeps its full width (cw = sw,
/// x = 0) and crops symmetrically top and bottom (ch = 176, y = 12.5);
/// a wide source keeps its full height and crops left and right alike.
fn cover_rect(sw: usize, sh: usize, dw: usize, dh: usize) -> (f32, f32, f32, f32) {
    let scale = (dw as f32 / sw as f32).max(dh as f32 / sh as f32);
    let cw = dw as f32 / scale;
    let ch = dh as f32 / scale;
    ((sw as f32 - cw) * 0.5, (sh as f32 - ch) * 0.5, cw, ch)
}

fn cover(src: &[u8], sw: usize, sh: usize, dw: usize, dh: usize) -> Vec<u8> {
    if sw == 0 || sh == 0 {
        return vec![0u8; dw * dh * 4];
    }
    sample(src, sw, sh, cover_rect(sw, sh, dw, dh), dw, dh)
}

/// `cover` for pixel art: the same aspect crop, but each output pixel takes
/// the source pixel under its centre, so hard edges stay hard.
fn cover_nearest(src: &[u8], sw: usize, sh: usize, dw: usize, dh: usize) -> Vec<u8> {
    if sw == 0 || sh == 0 {
        return vec![0u8; dw * dh * 4];
    }
    nearest(src, sw, sh, cover_rect(sw, sh, dw, dh), dw, dh)
}

/// Nearest-neighbour sample of a rectangle of `src` into a `dw` by `dh` RGBA
/// image. Alpha is copied with the colour, so a transparent pixel stays
/// transparent instead of bleeding into its neighbours.
fn nearest(
    src: &[u8],
    sw: usize,
    sh: usize,
    rect: (f32, f32, f32, f32),
    dw: usize,
    dh: usize,
) -> Vec<u8> {
    let (rx, ry, rw, rh) = rect;
    let mut out = vec![0u8; dw * dh * 4];
    if sw == 0 || sh == 0 {
        return out;
    }
    for y in 0..dh {
        let sy = ((ry + (y as f32 + 0.5) * rh / dh as f32).floor().max(0.0) as usize).min(sh - 1);
        for x in 0..dw {
            let sx =
                ((rx + (x as f32 + 0.5) * rw / dw as f32).floor().max(0.0) as usize).min(sw - 1);
            let s = (sy * sw + sx) * 4;
            if s + 4 > src.len() {
                continue;
            }
            let d = (y * dw + x) * 4;
            out[d..d + 4].copy_from_slice(&src[s..s + 4]);
        }
    }
    out
}

/// Box-sample a rectangle of `src` into a `dw` by `dh` RGBA image. Averaging
/// in premultiplied alpha keeps a transparent edge from turning black.
fn sample(
    src: &[u8],
    sw: usize,
    sh: usize,
    rect: (f32, f32, f32, f32),
    dw: usize,
    dh: usize,
) -> Vec<u8> {
    let (rx, ry, rw, rh) = rect;
    let mut out = vec![0u8; dw * dh * 4];
    if sw == 0 || sh == 0 {
        return out;
    }
    for y in 0..dh {
        let y0 = ry + y as f32 * rh / dh as f32;
        let y1 = ry + (y + 1) as f32 * rh / dh as f32;
        let iy0 = (y0.floor().max(0.0) as usize).min(sh - 1);
        let iy1 = ((y1.ceil() as usize).min(sh)).max(iy0 + 1);
        for x in 0..dw {
            let x0 = rx + x as f32 * rw / dw as f32;
            let x1 = rx + (x + 1) as f32 * rw / dw as f32;
            let ix0 = (x0.floor().max(0.0) as usize).min(sw - 1);
            let ix1 = ((x1.ceil() as usize).min(sw)).max(ix0 + 1);
            let (mut r, mut g, mut b, mut a, mut n) = (0.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32);
            for sy in iy0..iy1 {
                for sx in ix0..ix1 {
                    let s = (sy * sw + sx) * 4;
                    if s + 3 >= src.len() {
                        continue;
                    }
                    let sa = src[s + 3] as f32 / 255.0;
                    r += src[s] as f32 * sa;
                    g += src[s + 1] as f32 * sa;
                    b += src[s + 2] as f32 * sa;
                    a += sa;
                    n += 1.0;
                }
            }
            let d = (y * dw + x) * 4;
            if a > 0.0 && n > 0.0 {
                out[d] = (r / a) as u8;
                out[d + 1] = (g / a) as u8;
                out[d + 2] = (b / a) as u8;
                out[d + 3] = (a / n * 255.0).clamp(0.0, 255.0) as u8;
            }
        }
    }
    out
}

// ------------------------------------------------------------------- PNG

pub fn decode_png(data: &[u8]) -> Result<Vec<Raw>, String> {
    let mut dec = png::Decoder::new(std::io::Cursor::new(data));
    dec.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = dec.read_info().map_err(|e| format!("PNG: {e}"))?;
    let (cw, ch) = {
        let info = reader.info();
        (info.width as usize, info.height as usize)
    };
    if cw == 0 || ch == 0 || cw > 8192 || ch > 8192 {
        return Err("PNG is too large".into());
    }
    let mut canvas = vec![0u8; cw * ch * 4];
    let mut out = Vec::new();
    let mut prev_dispose = png::DisposeOp::None;
    let mut prev_rect = (0usize, 0usize, 0usize, 0usize);
    let mut prev_snapshot: Option<Vec<u8>> = None;
    loop {
        let Some(size) = reader.output_buffer_size() else {
            break;
        };
        let mut buf = vec![0u8; size];
        let frame = match reader.next_frame(&mut buf) {
            Ok(f) => f,
            Err(_) => break,
        };
        let control = reader.info().frame_control.clone();
        match prev_dispose {
            png::DisposeOp::Background => clear_rect(&mut canvas, cw, ch, prev_rect),
            png::DisposeOp::Previous => {
                if let Some(s) = prev_snapshot.take() {
                    canvas = s;
                }
            }
            png::DisposeOp::None => {}
        }
        let snapshot = control
            .as_ref()
            .is_some_and(|c| c.dispose_op == png::DisposeOp::Previous)
            .then(|| canvas.clone());
        let (ox, oy) = control
            .as_ref()
            .map(|c| (c.x_offset as usize, c.y_offset as usize))
            .unwrap_or((0, 0));
        let (fw, fh) = (frame.width as usize, frame.height as usize);
        let rgba = to_rgba(
            &buf,
            frame.line_size,
            fw,
            fh,
            frame.color_type,
        );
        let blend = control
            .as_ref()
            .map(|c| c.blend_op)
            .unwrap_or(png::BlendOp::Source);
        blend_into(&mut canvas, cw, ch, ox, oy, fw, fh, &rgba, blend);
        let delay = control
            .as_ref()
            .map(|c| {
                let den = if c.delay_den == 0 {
                    100
                } else {
                    c.delay_den as u32
                };
                (c.delay_num as u32 * 1000 / den).max(20)
            })
            .unwrap_or(100);
        out.push(Raw {
            w: cw,
            h: ch,
            rgba: canvas.clone(),
            delay,
        });
        prev_dispose = control
            .as_ref()
            .map(|c| c.dispose_op)
            .unwrap_or(png::DisposeOp::None);
        prev_rect = (ox, oy, fw, fh);
        prev_snapshot = snapshot;
    }
    if out.is_empty() {
        return Err("PNG has no image".into());
    }
    Ok(out)
}

fn to_rgba(
    buf: &[u8],
    line_size: usize,
    w: usize,
    h: usize,
    ct: png::ColorType,
) -> Vec<u8> {
    use png::ColorType::*;
    let bpp = match ct {
        Grayscale => 1,
        GrayscaleAlpha => 2,
        Rgb => 3,
        Rgba => 4,
        _ => 4,
    };
    let mut out = vec![0u8; w * h * 4];
    for y in 0..h {
        let row = &buf[y * line_size..(y * line_size + w * bpp).min(buf.len())];
        for x in 0..w {
            let s = x * bpp;
            if s + bpp > row.len() {
                break;
            }
            let d = (y * w + x) * 4;
            match ct {
                Grayscale => {
                    let g = row[s];
                    out[d..d + 4].copy_from_slice(&[g, g, g, 255]);
                }
                GrayscaleAlpha => {
                    let g = row[s];
                    out[d..d + 4].copy_from_slice(&[g, g, g, row[s + 1]]);
                }
                Rgb => {
                    out[d..d + 3].copy_from_slice(&row[s..s + 3]);
                    out[d + 3] = 255;
                }
                Rgba => out[d..d + 4].copy_from_slice(&row[s..s + 4]),
                _ => out[d + 3] = 255,
            }
        }
    }
    out
}

fn blend_into(
    dst: &mut [u8],
    dw: usize,
    dh: usize,
    ox: usize,
    oy: usize,
    w: usize,
    h: usize,
    src: &[u8],
    blend: png::BlendOp,
) {
    for y in 0..h {
        let dy = oy + y;
        if dy >= dh {
            continue;
        }
        for x in 0..w {
            let dx = ox + x;
            if dx >= dw {
                continue;
            }
            let s = (y * w + x) * 4;
            let d = (dy * dw + dx) * 4;
            if s + 4 > src.len() || d + 4 > dst.len() {
                continue;
            }
            match blend {
                png::BlendOp::Source => dst[d..d + 4].copy_from_slice(&src[s..s + 4]),
                png::BlendOp::Over => alpha_over(&mut dst[d..d + 4], &src[s..s + 4]),
            }
        }
    }
}

fn alpha_over(d: &mut [u8], s: &[u8]) {
    let sa = s[3] as u32;
    if sa == 255 {
        d.copy_from_slice(s);
        return;
    }
    if sa == 0 {
        return;
    }
    let da = d[3] as u32;
    let out_a = sa + da * (255 - sa) / 255;
    if out_a == 0 {
        d.copy_from_slice(&[0, 0, 0, 0]);
        return;
    }
    for i in 0..3 {
        let sc = s[i] as u32;
        let dc = d[i] as u32;
        d[i] = ((sc * sa + dc * da * (255 - sa) / 255) / out_a) as u8;
    }
    d[3] = out_a as u8;
}

fn clear_rect(dst: &mut [u8], dw: usize, dh: usize, rect: (usize, usize, usize, usize)) {
    let (x0, y0, w, h) = rect;
    for y in y0..(y0 + h).min(dh) {
        for x in x0..(x0 + w).min(dw) {
            let d = (y * dw + x) * 4;
            if d + 4 <= dst.len() {
                dst[d..d + 4].copy_from_slice(&[0, 0, 0, 0]);
            }
        }
    }
}

// ------------------------------------------------------------------- GIF

fn decode_gif(data: &[u8]) -> Result<Vec<Raw>, String> {
    if data.len() < 13 {
        return Err("GIF is too short".into());
    }
    let w = u16::from_le_bytes([data[6], data[7]]) as usize;
    let h = u16::from_le_bytes([data[8], data[9]]) as usize;
    if w == 0 || h == 0 || w > 4096 || h > 4096 {
        return Err("GIF is too large".into());
    }
    let packed = data[10];
    let mut p = 13;
    let mut gct: Option<Vec<[u8; 3]>> = None;
    if packed & 0x80 != 0 {
        let n = 3 * (1usize << ((packed & 7) + 1));
        if p + n > data.len() {
            return Err("GIF palette is cut short".into());
        }
        gct = Some(palette(&data[p..p + n]));
        p += n;
    }
    let mut canvas = vec![0u8; w * h * 4];
    let mut frames: Vec<Raw> = Vec::new();
    let mut delay = 10u32;
    let mut transparent: Option<u8> = None;
    let mut disposal = 0u8;
    let mut pending: Option<(u8, (usize, usize, usize, usize))> = None;
    let mut snapshot: Option<Vec<u8>> = None;

    while p < data.len() {
        match data[p] {
            0x21 => {
                p += 1;
                if p >= data.len() {
                    break;
                }
                let label = data[p];
                p += 1;
                if label == 0xF9 {
                    if p >= data.len() {
                        break;
                    }
                    let size = data[p] as usize;
                    if size < 4 || p + 1 + size > data.len() {
                        break;
                    }
                    let flags = data[p + 1];
                    disposal = (flags >> 2) & 7;
                    let has_transparent = flags & 1 != 0;
                    let d = u16::from_le_bytes([data[p + 2], data[p + 3]]);
                    delay = if d == 0 { 10 } else { d as u32 };
                    transparent = if has_transparent {
                        Some(data[p + 4])
                    } else {
                        None
                    };
                    p += 1 + size;
                    while p < data.len() && data[p] != 0 {
                        p += 1 + data[p] as usize;
                    }
                    if p < data.len() {
                        p += 1;
                    }
                } else {
                    // Any other extension is a chain of sub-blocks; its first
                    // block is the identifier, not a length to skip by hand.
                    while p < data.len() && data[p] != 0 {
                        p += 1 + data[p] as usize;
                    }
                    if p < data.len() {
                        p += 1;
                    }
                }
            }
            0x2C => {
                if p + 10 > data.len() {
                    break;
                }
                let left = u16::from_le_bytes([data[p + 1], data[p + 2]]) as usize;
                let top = u16::from_le_bytes([data[p + 3], data[p + 4]]) as usize;
                let iw = u16::from_le_bytes([data[p + 5], data[p + 6]]) as usize;
                let ih = u16::from_le_bytes([data[p + 7], data[p + 8]]) as usize;
                let ip = data[p + 9];
                p += 10;
                let mut lct: Option<Vec<[u8; 3]>> = None;
                if ip & 0x80 != 0 {
                    let n = 3 * (1usize << ((ip & 7) + 1));
                    if p + n > data.len() {
                        break;
                    }
                    lct = Some(palette(&data[p..p + n]));
                    p += n;
                }
                if p >= data.len() {
                    break;
                }
                let min = data[p].max(2);
                p += 1;
                let mut comp = Vec::new();
                while p < data.len() && data[p] != 0 {
                    let n = data[p] as usize;
                    p += 1;
                    if p + n > data.len() {
                        break;
                    }
                    comp.extend_from_slice(&data[p..p + n]);
                    p += n;
                }
                if p < data.len() {
                    p += 1;
                }
                let count = iw.saturating_mul(ih);
                let mut idx = lzw(min, &comp, count);
                if idx.len() < count {
                    idx.resize(count, 0);
                }
                if ip & 0x40 != 0 {
                    idx = deinterlace(&idx, iw, ih);
                }
                if let Some((disp, rect)) = pending.take() {
                    match disp {
                        2 => clear_rect(&mut canvas, w, h, rect),
                        3 => {
                            if let Some(s) = snapshot.take() {
                                canvas = s;
                            }
                        }
                        _ => {}
                    }
                }
                snapshot = (disposal == 3).then(|| canvas.clone());
                let pal = lct.as_ref().or(gct.as_ref());
                let Some(pal) = pal else {
                    return Err("GIF has no palette".into());
                };
                for y in 0..ih {
                    let cy = top + y;
                    if cy >= h {
                        continue;
                    }
                    for x in 0..iw {
                        let cx = left + x;
                        if cx >= w {
                            continue;
                        }
                        let i = idx[y * iw + x];
                        if Some(i) == transparent {
                            continue;
                        }
                        let c = pal.get(i as usize).copied().unwrap_or([0, 0, 0]);
                        let d = (cy * w + cx) * 4;
                        canvas[d..d + 3].copy_from_slice(&c);
                        canvas[d + 3] = 255;
                    }
                }
                frames.push(Raw {
                    w,
                    h,
                    rgba: canvas.clone(),
                    delay: delay * 10,
                });
                pending = Some((disposal, (left, top, iw, ih)));
                delay = 10;
                transparent = None;
                disposal = 0;
            }
            0x3B => break,
            _ => p += 1,
        }
    }
    if frames.is_empty() {
        return Err("GIF has no frames".into());
    }
    Ok(frames)
}

fn palette(bytes: &[u8]) -> Vec<[u8; 3]> {
    bytes
        .chunks_exact(3)
        .map(|c| [c[0], c[1], c[2]])
        .collect()
}

fn deinterlace(idx: &[u8], w: usize, h: usize) -> Vec<u8> {
    let mut out = vec![0u8; w * h];
    let mut src = 0;
    for (start, step) in [(0usize, 8usize), (4, 8), (2, 4), (1, 2)] {
        let mut y = start;
        while y < h {
            if src + w > idx.len() {
                return out;
            }
            out[y * w..(y + 1) * w].copy_from_slice(&idx[src..src + w]);
            src += w;
            y += step;
        }
    }
    out
}

fn lzw(min: u8, data: &[u8], expected: usize) -> Vec<u8> {
    let clear = 1usize << min;
    let end = clear + 1;
    let mut dict: Vec<Vec<u8>> = (0..clear).map(|i| vec![i as u8]).collect();
    dict.push(Vec::new());
    dict.push(Vec::new());
    let mut next = end + 1;
    let mut code_size = min as u32 + 1;
    let mut prev: Option<usize> = None;
    let mut out = Vec::with_capacity(expected);
    let mut bit = 0usize;

    loop {
        let code = match read_code(data, &mut bit, code_size) {
            Some(c) => c as usize,
            None => break,
        };
        if code == clear {
            dict.truncate(end + 1);
            next = end + 1;
            code_size = min as u32 + 1;
            prev = None;
            continue;
        }
        if code == end {
            break;
        }
        let entry = if code < next && code < dict.len() {
            dict[code].clone()
        } else if let Some(p) = prev {
            if p >= dict.len() {
                break;
            }
            let mut e = dict[p].clone();
            if let Some(&first) = e.first() {
                e.push(first);
            }
            e
        } else {
            break;
        };
        out.extend_from_slice(&entry);
        if let Some(p) = prev {
            if p < dict.len() {
                let mut e = dict[p].clone();
                if let Some(&first) = entry.first() {
                    e.push(first);
                }
                if next < dict.len() {
                    dict[next] = e;
                } else {
                    dict.push(e);
                }
                next += 1;
                if next == (1usize << code_size) && code_size < 12 {
                    code_size += 1;
                }
            }
        }
        prev = Some(code);
        if out.len() >= expected {
            break;
        }
    }
    out.truncate(expected);
    out
}

fn read_code(data: &[u8], bit: &mut usize, size: u32) -> Option<u32> {
    let mut value = 0u32;
    for shift in 0..size {
        let byte = *data.get(*bit / 8)?;
        value |= (((byte >> (*bit % 8)) & 1) as u32) << shift;
        *bit += 1;
    }
    Some(value)
}
