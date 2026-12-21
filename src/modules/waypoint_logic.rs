// Redline waypoint logic: per-world waypoint files, death marks, the world
// aurora and the HUD pins.
//
// Plain `//` and not `//!`: horizon-mixins rejects a module source that opens
// with a file attribute, and a `//!` doc comment is one.

use super::redline::{
    BADGE, BAR_OFF, ID, WP_COLORS, WP_DEATH_COLOR, WP_SYMBOLS, overlaps, push_waypoint, world_key,
};
use super::redline_platform::{STATE, Waypoint, Waypoints, current, ensure};
use super::redline_settings::{Settings, tr};
use super::redline_ui::*;

fn waypoint_path(game: &crate::game::Game<'_>, key: &str) -> std::path::PathBuf {
    let root = game.native_data_dir(ID);
    // "waypoints" is also a settings key, and set_setting writes it as
    // a FILE in this directory. Writing waypoint files under a folder of the
    // same name silently failed forever, so use our own folder name. Keep the
    // old location readable where it really was a directory.
    let legacy = root.join("waypoints").join(format!("{key}.txt"));
    if legacy.parent().is_some_and(|dir| dir.is_dir()) {
        return legacy;
    }
    root.join("wpdata").join(format!("{key}.txt"))
}

fn load_waypoints(game: &crate::game::Game<'_>, key: &str) -> Waypoints {
    let mut out = Waypoints {
        key: key.to_owned(),
        ..Waypoints::default()
    };
    let Ok(text) = std::fs::read_to_string(waypoint_path(game, key)) else {
        return out;
    };
    for line in text.lines() {
        let mut parts = line.split('\t');
        let (Some(id), Some(name), Some(x), Some(y), Some(z), Some(color), Some(symbol), Some(flags)) = (
            parts.next().and_then(|v| v.parse::<u64>().ok()),
            parts.next(),
            parts.next().and_then(|v| v.parse::<i32>().ok()),
            parts.next().and_then(|v| v.parse::<i32>().ok()),
            parts.next().and_then(|v| v.parse::<i32>().ok()),
            parts.next().and_then(|v| v.parse::<u8>().ok()),
            parts.next().and_then(|v| v.parse::<u8>().ok()),
            parts.next(),
        ) else {
            continue;
        };
        out.next_id = out.next_id.max(id + 1);
        out.items.push(Waypoint {
            id,
            name: name.to_owned(),
            x,
            y,
            z,
            color: color.min(WP_COLORS.len() as u8 - 1),
            symbol: symbol.min(WP_SYMBOLS.len() as u8 - 1),
            beacon: flags.contains('b'),
            death: flags.contains('d'),
        });
    }
    out
}

/// Keep the list in step with the world being played.
pub(super) fn sync_waypoints(game: &crate::game::Game<'_>) {
    let key = world_key(game);
    let stale = STATE.with_borrow(|st| st.wps.key != key);
    if stale {
        // The world id can settle a frame after a waypoint was added. Flush
        // those edits under the old key before switching lists, or they vanish.
        if STATE.with_borrow(|st| st.wps.dirty) {
            save_waypoints(game);
            STATE.with_borrow_mut(|st| st.wps.dirty = false);
        }
        let loaded = load_waypoints(game, &key);
        STATE.with_borrow_mut(|st| st.wps = loaded);
    }
}

pub(super) fn save_waypoints(game: &crate::game::Game<'_>) {
    // Dirty check first: this runs every frame, and cloning `items`
    // (and the key) on idle frames was pure allocation churn.
    if !STATE.with_borrow(|st| st.wps.dirty) {
        return;
    }
    let (key, items) = STATE.with_borrow(|st| (st.wps.key.clone(), st.wps.items.clone()));
    if key.is_empty() {
        return;
    }
    let path = waypoint_path(game, &key);
    if let Some(parent) = path.parent()
        && std::fs::create_dir_all(parent).is_err()
    {
        return;
    }
    let mut text = String::new();
    for wp in &items {
        let name = wp.name.replace(['\t', '\n', '\r'], " ");
        let flags = match (wp.beacon, wp.death) {
            (true, true) => "bd",
            (true, false) => "b",
            (false, true) => "d",
            (false, false) => "-",
        };
        text.push_str(&format!(
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
            wp.id, name, wp.x, wp.y, wp.z, wp.color, wp.symbol, flags
        ));
    }
    if std::fs::write(path, text).is_ok() {
        STATE.with_borrow_mut(|st| st.wps.dirty = false);
    }
}

/// The first block the player would stand on at `x, z`, from the top of the
/// world down. Leaves are passed through: a waypoint in a tree is not useful.
pub(super) fn surface_y(game: &crate::game::Game<'_>, x: i32, z: i32) -> i32 {
    let shape = game.world.shape;
    let facts = game.res.facts();
    let mut y = shape.min_y + shape.height - 1;
    while y > shape.min_y {
        let state = game.world.block(x, y, z);
        let block = facts.get(state);
        let leaves = block
            .classes
            .iter()
            .any(|class| class.contains("LeavesBlock"));
        if block.full_collision && block.fluid_level == 0 && !leaves {
            return y + 1;
        }
        y -= 1;
    }
    game.native_player()
        .map(|player| player.y.floor() as i32)
        .unwrap_or(shape.min_y)
}

fn add_death_waypoint(game: &crate::game::Game<'_>, at: [f64; 3]) {
    let (x, y, z) = (
        at[0].floor() as i32,
        at[1].floor() as i32,
        at[2].floor() as i32,
    );
    let ru = current().language == 1;
    let death_name = tr(ru, "Death", "Смерть").to_owned();
    let death_toast = tr(ru, "Death waypoint added", "Метка смерти добавлена").to_owned();
    STATE.with_borrow_mut(|st| {
        let wp = Waypoint {
            id: st.wps.next_id,
            name: death_name.clone(),
            x,
            y,
            z,
            color: WP_DEATH_COLOR,
            symbol: 3,
            beacon: true,
            death: true,
        };
        st.wps.next_id += 1;
        push_waypoint(st, wp);
        st.toast = Some((death_toast.clone(), 3.0));
    });
    save_waypoints(game);
}

/// Mark where the player died, once per death.
pub(super) fn detect_death(game: &crate::game::Game<'_>) {
    let dead = game.screen == crate::game::Screen::Dead;
    let settings = current();
    let player = game.native_player();
    if let Some(player) = player
        && !dead
    {
        STATE.with_borrow_mut(|st| {
            st.last_alive = Some([player.x, player.y, player.z]);
            st.death_armed = true;
        });
    }
    if !dead || !settings.waypoints || !settings.wp_death {
        return;
    }
    let mark = STATE.with_borrow_mut(|st| {
        if !st.death_armed {
            return None;
        }
        st.death_armed = false;
        st.last_alive
    });
    if let Some(at) = mark {
        add_death_waypoint(game, at);
    }
}

/// A monotonic clock for effects that must keep moving while the menu is
/// closed: `fx.time` only advances while the menu draws.
pub(super) fn anim_time() -> f32 {
    static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    START
        .get_or_init(std::time::Instant::now)
        .elapsed()
        .as_secs_f32()
}

pub(super) fn marker_color(wp: &Waypoint, alpha: f32) -> u32 {
    let a = (alpha.clamp(0.0, 1.0) * 255.0) as u32;
    (a << 24) | wp.rgb()
}

/// Supersampled marker rasteriser grid: one cell is 0.5 GUI pixels (one
/// screen pixel at GUI scale 2), so a pin edge steps at screen-pixel
/// resolution instead of the two-screen-pixel steps the old whole-GUI-pixel
/// tiers produced. All signed distances below are in GUI pixels (negative
/// inside the shape); `marker_shape` converts to subpixel units for its
/// coverage bands.
const MARKER_CELL_GUI: f32 = 0.5;
/// Half-width of the continuous rim->body edge zone, in subpixels: the mix
/// spans sd -1..+1 subpixels (1 subpixel = 0.5 GUI pixels, so 2 screen
/// pixels at GUI scale 2), and full body colour/alpha saturates at sd <= -1.
const MARKER_EDGE_HALF_WIDTH_SUBPX: f32 = 1.0;
/// Outer end of the rim-colour tail, in subpixels: the tail alpha falls to
/// zero at sd = +3 (1.5 GUI pixels beyond the geometric edge).
const MARKER_TAIL_OUTER_SUBPX: f32 = 3.0;
/// Bbox margin around the body+shadow union: the 1.5 GUI px tail plus
/// 0.25 GUI px of slack. The value is unchanged from v3, so the grid is.
const MARKER_MARGIN_GUI: f32 = 1.75;
/// Tail alpha at sd = +1, as a fraction of the pin's own alpha. It is also
/// the floor of the edge-zone alpha (see the band code in `marker_shape`),
/// which keeps alpha continuous across sd = +1 instead of jumping from
/// the edge zone's 0 there up to this fraction.
const MARKER_TAIL_ALPHA: f32 = 0.35;
/// Ground shadow: the old two discs (core at alpha/3, a faint disc 0.9 GUI
/// pixels wider at alpha/8), now feathered instead of hard-edged.
const MARKER_SHADOW_CORE_ALPHA: f32 = 1.0 / 3.0;
const MARKER_SHADOW_FAINT_ALPHA: f32 = 1.0 / 8.0;
const MARKER_SHADOW_FAINT_EXTRA_GUI: f32 = 0.9;
/// Specular highlight alpha (the old `alpha / 5` white disc, previews only).
const MARKER_HIGHLIGHT_ALPHA: f32 = 0.20;

fn marker_sd_disc(px: f32, py: f32, cx: f32, cy: f32, r: f32) -> f32 {
    ((px - cx) * (px - cx) + (py - cy) * (py - cy)).sqrt() - r
}

fn marker_sd_box(
    px: f32,
    py: f32,
    min_x: f32,
    min_y: f32,
    max_x: f32,
    max_y: f32,
) -> f32 {
    let qx = (px - (min_x + max_x) * 0.5).abs() - (max_x - min_x) * 0.5;
    let qy = (py - (min_y + max_y) * 0.5).abs() - (max_y - min_y) * 0.5;
    let outside = (qx.max(0.0) * qx.max(0.0) + qy.max(0.0) * qy.max(0.0)).sqrt();
    let inside = qx.max(qy).min(0.0);
    outside + inside
}

fn marker_sd_segment(px: f32, py: f32, a: [f32; 2], b: [f32; 2]) -> f32 {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let len_sq = dx * dx + dy * dy;
    let raw_t = if len_sq < 1e-6 {
        0.0
    } else {
        ((px - a[0]) * dx + (py - a[1]) * dy) / len_sq
    };
    let t = raw_t.clamp(0.0, 1.0);
    let (cx, cy) = (a[0] + dx * t, a[1] + dy * t);
    ((px - cx) * (px - cx) + (py - cy) * (py - cy)).sqrt()
}

/// Signed distance to a triangle: distance to the nearest edge segment,
/// negative when the point is inside (all three edge cross-products share a
/// sign). Exact on the boundary and along each edge; the sign test is what
/// the tail's diagonal edges need, where a row builder only ever stepped.
fn marker_sd_triangle(px: f32, py: f32, a: [f32; 2], b: [f32; 2], c: [f32; 2]) -> f32 {
    let dist = marker_sd_segment(px, py, a, b)
        .min(marker_sd_segment(px, py, b, c))
        .min(marker_sd_segment(px, py, c, a));
    let cross = |p: [f32; 2], q: [f32; 2], r: [f32; 2]| {
        (q[0] - p[0]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[0] - p[0])
    };
    let (c1, c2, c3) = (
        cross(a, b, [px, py]),
        cross(b, c, [px, py]),
        cross(c, a, [px, py]),
    );
    let inside = (c1 >= 0.0 && c2 >= 0.0 && c3 >= 0.0) || (c1 <= 0.0 && c2 <= 0.0 && c3 <= 0.0);
    if inside { -dist } else { dist }
}

/// Signed distance to a convex quad given in perimeter order, same
/// convention as `marker_sd_triangle`. The diamond glyph needs this rather
/// than the min of its two old triangle halves: the halves only share an
/// edge, so each half reports distance ~0 along the shared seam and the min
/// would feather a stripe down the middle of the diamond.
fn marker_sd_quad(
    px: f32,
    py: f32,
    a: [f32; 2],
    b: [f32; 2],
    c: [f32; 2],
    d: [f32; 2],
) -> f32 {
    let dist = marker_sd_segment(px, py, a, b)
        .min(marker_sd_segment(px, py, b, c))
        .min(marker_sd_segment(px, py, c, d))
        .min(marker_sd_segment(px, py, d, a));
    let cross = |p: [f32; 2], q: [f32; 2], r: [f32; 2]| {
        (q[0] - p[0]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[0] - p[0])
    };
    let (c1, c2, c3, c4) = (
        cross(a, b, [px, py]),
        cross(b, c, [px, py]),
        cross(c, d, [px, py]),
        cross(d, a, [px, py]),
    );
    let inside = (c1 >= 0.0 && c2 >= 0.0 && c3 >= 0.0 && c4 >= 0.0)
        || (c1 <= 0.0 && c2 <= 0.0 && c3 <= 0.0 && c4 <= 0.0);
    if inside { -dist } else { dist }
}

/// One `over` compositing step over a non-premultiplied accumulator
/// `[r, g, b, a]`, each channel 0..1. `marker_shape` stacks shadow, the
/// continuous body band (rim->body ramp plus tail), highlight and glyph
/// this way per subpixel cell and emits the single resulting ARGB once, so
/// `native_fill` blending the cell over the world matches the old sequence
/// of translucent tier draws.
fn marker_over(acc: [f32; 4], rgb: [f32; 3], src_a: f32) -> [f32; 4] {
    if src_a <= 0.0 {
        return acc;
    }
    let out_a = src_a + acc[3] * (1.0 - src_a);
    if out_a <= 1e-6 {
        return [0.0, 0.0, 0.0, 0.0];
    }
    let under = acc[3] * (1.0 - src_a);
    [
        (rgb[0] * src_a + acc[0] * under) / out_a,
        (rgb[1] * src_a + acc[1] * under) / out_a,
        (rgb[2] * src_a + acc[2] * under) / out_a,
        out_a,
    ]
}

fn marker_rgb255(rgb: u32) -> [f32; 3] {
    [
        ((rgb >> 16) & 0xFF) as f32 / 255.0,
        ((rgb >> 8) & 0xFF) as f32 / 255.0,
        (rgb & 0xFF) as f32 / 255.0,
    ]
}

/// A waypoint marker: a teardrop pin with a contrasting symbol, or a headstone
/// for a death. `size` is the pin's half-width in GUI pixels. The dark rim
/// keeps it readable over both bright desert and dark caves, and the glyph is
/// what separates a diamond from a ring at four pixels.
///
/// Rasterisation is a supersampled coverage pass, not the old whole-pixel
/// alpha tiers: the silhouette (pin body or headstone) and the glyph are
/// signed-distance fields evaluated at the centre of each 0.5-GUI-pixel cell,
/// colour bands come from the body distance, and each cell's layers are
/// composited once into a single ARGB. Runs of equal ARGB along a row emit
/// one fractional `native_fill` (height 0.5 GUI px), so the edge steps at
/// screen-pixel resolution and the fill count drops several-fold. The shape
/// vertices are the old ones exactly (head disc, tail triangle through the
/// old body base corners, glyph sizes and minimums); only the rasteriser
/// changed. No snap: the fractional centre feeds the SDFs directly and the
/// grid is anchored at `floor(bbox * 2) / 2`, agreeing with the HUD caller's
/// halo and chip at the unsnapped spot.
pub(super) fn marker_shape(
    game: &crate::game::Game<'_>,
    batch: &mut crate::hud::HudBatch,
    wp: &Waypoint,
    at: [f32; 2],
    size: f32,
    color: u32,
) {
    if !(size > 0.0) {
        return;
    }
    let (x, y) = (at[0], at[1]);
    let s = size.max(3.0);
    // The 40/255 floor keeps a nearly faded pin from vanishing outright.
    let alpha_norm = ((color >> 24).max(40) as f32 / 255.0).min(1.0);
    let rgb = color & 0x00FF_FFFF;
    let body_rgb = marker_rgb255(rgb);
    let rim_rgb = marker_rgb255(0x0008_0A0E);
    // White glyphs vanish on a white waypoint. Choose ink by the body's
    // luminance so every colour keeps a readable symbol.
    let luma = 0.299 * f32::from((rgb >> 16) as u8)
        + 0.587 * f32::from((rgb >> 8) as u8)
        + 0.114 * f32::from(rgb as u8);
    let glyph_rgb_u32 = if luma > 148.0 { 0x0010_1418 } else { 0x00F7_FAFF };
    let glyph_rgb = marker_rgb255(glyph_rgb_u32);
    let is_death = wp.death;

    // Silhouette geometry, identical to the tier version. Pin: head disc plus
    // the tail triangle through the old body base corners (the old rim
    // triangle widened those corners by 1px; here that 1px is the rim band
    // of the SDF instead). Death: top disc plus the body rect.
    let head = [x, y - s * 0.52];
    let r = s * 0.92;
    let tip = [x, y + s * 1.18];
    let side = r * 0.66;
    let base = [head[0], head[1] + r * 0.62];
    let body_l = [base[0] - side, base[1]];
    let body_r = [base[0] + side, base[1]];
    let half_w = s * 1.7 * 0.5;
    let shoulder = y - s * 0.15;
    let bottom = y + s * 1.35;
    // The disc half of the body union, whichever silhouette is live.
    let (disc_c, disc_r) = if is_death {
        ([x, shoulder], half_w)
    } else {
        (head, r)
    };
    // Ground shadow disc, as before: only a shadow here, the HUD caller owns
    // the (pulsing) halo.
    let shadow_cy = y + s * 0.95;
    let shadow_r = s * 0.62;

    // Glyph geometry, identical to the tier version. The bbox only prunes
    // the per-cell SDF work; the shapes themselves are rebuilt per symbol in
    // the raster loop from the same numbers.
    let (hx, hy) = (head[0], head[1]);
    let g = (r * 0.58).max(2.8);
    // Death cross rects (drawn only at s >= 6, below that it is a smudge).
    let death_t = (s * 0.26).max(1.4);
    let death_cross_y = shoulder - half_w + s * 0.72;
    let (glyph_min_x, glyph_min_y, glyph_max_x, glyph_max_y, glyph_ink) = if is_death {
        (
            (x - s * 0.38).min(x - death_t * 0.5),
            death_cross_y,
            (x + s * 0.38).max(x + death_t * 0.5),
            death_cross_y + (s * 0.62).max(s * 0.18 + death_t),
            marker_rgb255(0x0010_1214),
        )
    } else {
        let pole_x = hx - g * 0.46;
        let bbox = match wp.symbol {
            1 | 2 | 3 => (hx - g, hy - g, hx + g, hy + g),
            4 => (pole_x, hy - g * 0.9, hx + g * 0.9, hy + g * 0.9),
            _ => {
                let dot_r = g * 0.62;
                (hx - dot_r, hy - dot_r, hx + dot_r, hy + dot_r)
            }
        };
        (bbox.0, bbox.1, bbox.2, bbox.3, glyph_rgb)
    };
    // With no death cross the glyph bbox is empty, so no cell enters it.
    let (glyph_min_x, glyph_min_y, glyph_max_x, glyph_max_y) = if is_death && s < 6.0 {
        (1.0, 1.0, -1.0, -1.0)
    } else {
        (glyph_min_x, glyph_min_y, glyph_max_x, glyph_max_y)
    };

    // Highlight disc (pin only), kept on the old r >= 6 gate: at HUD sizes
    // (r tops out at 5.98) it never drew, and a white smudge there eats the
    // glyph; only the larger manage preview qualifies.
    let hl_c = [head[0] - r * 0.34, head[1] - r * 0.36];
    let hl_r = r * 0.34;

    // Raster grid: body+shadow union expanded by the margin, snapped outward
    // to the 0.5 GUI px grid so cells never straddle the anchor.
    let (core_min_x, core_min_y, core_max_x, core_max_y) = if is_death {
        (x - half_w, shoulder - half_w, x + half_w, bottom)
    } else {
        (head[0] - r, head[1] - r, head[0] + r, tip[1])
    };
    let union_min_x = core_min_x.min(x - shadow_r);
    let union_max_x = core_max_x.max(x + shadow_r);
    let union_min_y = core_min_y.min(shadow_cy - shadow_r);
    let union_max_y = core_max_y.max(shadow_cy + shadow_r);
    let grid_x0 = ((union_min_x - MARKER_MARGIN_GUI) / MARKER_CELL_GUI).floor() * MARKER_CELL_GUI;
    let grid_y0 = ((union_min_y - MARKER_MARGIN_GUI) / MARKER_CELL_GUI).floor() * MARKER_CELL_GUI;
    let grid_x1 = ((union_max_x + MARKER_MARGIN_GUI) / MARKER_CELL_GUI).ceil() * MARKER_CELL_GUI;
    let grid_y1 = ((union_max_y + MARKER_MARGIN_GUI) / MARKER_CELL_GUI).ceil() * MARKER_CELL_GUI;
    let cols = ((grid_x1 - grid_x0) / MARKER_CELL_GUI + 0.5) as usize;
    let rows = ((grid_y1 - grid_y0) / MARKER_CELL_GUI + 0.5) as usize;
    // Coverage feather for a subpixel SDF, widened in v4 from the v3
    // `clamp(0.5 - sd, 0, 1)` (ramp sd -0.5..+0.5): 1 at sd <= -1, 0 at
    // sd >= +1, linear between, so a boundary fades over ~2 screen pixels
    // at GUI scale 2 instead of stepping within one. Every layer's own
    // boundary (body band, glyph, shadow, highlight) uses this.
    let cover = |sd_sub: f32| (0.5 - sd_sub * 0.5).clamp(0.0, 1.0);

    // Coverage rasterisation. Per cell centre the body SDF (subpixels,
    // negative inside) drives the continuous colour band below; layers
    // stack shadow -> band -> highlight -> glyph through `marker_over`,
    // and the quantized result is emitted once. The disc SDF saturates the
    // band at sd <= -1 subpixels (full body colour and alpha there), so
    // the triangle/rect half of the union is only evaluated outside that
    // (the min with it can only push the value lower).
    for row in 0..rows {
        let rect_y = grid_y0 + row as f32 * MARKER_CELL_GUI;
        let py = rect_y + MARKER_CELL_GUI * 0.5;
        let mut run: Option<(f32, u32, u32)> = None;
        for col in 0..=cols {
            let cell: Option<u32> = if col >= cols {
                None
            } else {
                let px = grid_x0 + (col as f32 + 0.5) * MARKER_CELL_GUI;
                let sd_disc_sub = marker_sd_disc(px, py, disc_c[0], disc_c[1], disc_r) * 2.0;
                let sd_body_sub = if sd_disc_sub <= -MARKER_EDGE_HALF_WIDTH_SUBPX {
                    sd_disc_sub
                } else if is_death {
                    sd_disc_sub.min(
                        marker_sd_box(px, py, x - half_w, shoulder, x + half_w, bottom) * 2.0,
                    )
                } else {
                    sd_disc_sub.min(marker_sd_triangle(px, py, tip, body_l, body_r) * 2.0)
                };
                let shadow_dist =
                    ((px - x) * (px - x) + (py - shadow_cy) * (py - shadow_cy)).sqrt();
                let sd_shadow_sub = (shadow_dist - shadow_r) * 2.0;
                let sd_shadow_faint_sub =
                    (shadow_dist - (shadow_r + MARKER_SHADOW_FAINT_EXTRA_GUI)) * 2.0;
                // The band tail is exactly 0 at sd >= +3 and the widened
                // shadow feathers are exactly 0 at sd >= +1 (the faint disc
                // is the outer shadow, so its sd >= +1 implies the core's
                // is too); only then may a cell skip every layer.
                if sd_body_sub >= MARKER_TAIL_OUTER_SUBPX && sd_shadow_faint_sub >= 1.0 {
                    None
                } else {
                    let mut acc = [0.0_f32; 4];
                    let faint_cover = cover(sd_shadow_faint_sub);
                    if faint_cover > 0.0 {
                        acc = marker_over(
                            acc,
                            [0.0, 0.0, 0.0],
                            alpha_norm * MARKER_SHADOW_FAINT_ALPHA * faint_cover,
                        );
                    }
                    let shadow_cover = cover(sd_shadow_sub);
                    if shadow_cover > 0.0 {
                        acc = marker_over(
                            acc,
                            [0.0, 0.0, 0.0],
                            alpha_norm * MARKER_SHADOW_CORE_ALPHA * shadow_cover,
                        );
                    }
                    // Continuous colour ramp (v4), one band layer driven by
                    // the body SDF, replacing the fringe/rim/body plateaus:
                    // inside sd <= -1 it is pure body colour at full pin
                    // alpha; across the edge zone -1 < sd < +1 the colour
                    // mixes rim -> body with smoothstep t (0 at sd = +1,
                    // 1 at sd = -1); outside +1 <= sd < +3 it is rim colour
                    // alone, alpha falling linearly to 0 at sd = +3. The
                    // death headstone shares this path: its union SDF is
                    // `sd_body_sub` just like the pin's.
                    //
                    // Alpha splice: `cover(sd)` alone is 0 at sd = +1, where
                    // the tail starts at MARKER_TAIL_ALPHA, so a literal
                    // pin_alpha * cover(sd) in the edge zone would jump
                    // 0 -> tail outward and draw a detached rim ring. The
                    // edge zone therefore uses
                    // TAIL + (1 - TAIL) * cover(sd): 1 at sd <= -1, TAIL at
                    // sd = +1, meeting the tail continuously. Every factor
                    // multiplies `alpha_norm`, so the distance fade (and its
                    // 40/255 floor) scales all of it proportionally.
                    let (band_rgb, band_alpha) =
                        if sd_body_sub < MARKER_EDGE_HALF_WIDTH_SUBPX {
                            let u = cover(sd_body_sub);
                            let t = u * u * (3.0 - 2.0 * u);
                            (
                                [
                                    rim_rgb[0] + (body_rgb[0] - rim_rgb[0]) * t,
                                    rim_rgb[1] + (body_rgb[1] - rim_rgb[1]) * t,
                                    rim_rgb[2] + (body_rgb[2] - rim_rgb[2]) * t,
                                ],
                                MARKER_TAIL_ALPHA + (1.0 - MARKER_TAIL_ALPHA) * u,
                            )
                        } else if sd_body_sub < MARKER_TAIL_OUTER_SUBPX {
                            let tail_t = (MARKER_TAIL_OUTER_SUBPX - sd_body_sub)
                                / (MARKER_TAIL_OUTER_SUBPX - MARKER_EDGE_HALF_WIDTH_SUBPX);
                            (rim_rgb, MARKER_TAIL_ALPHA * tail_t)
                        } else {
                            (rim_rgb, 0.0)
                        };
                    if band_alpha > 0.0 {
                        acc = marker_over(acc, band_rgb, alpha_norm * band_alpha);
                    }
                    if !is_death
                        && r >= 6.0
                        && px >= hl_c[0] - hl_r - 0.5
                        && px <= hl_c[0] + hl_r + 0.5
                        && py >= hl_c[1] - hl_r - 0.5
                        && py <= hl_c[1] + hl_r + 0.5
                    {
                        let sd_hl_sub = marker_sd_disc(px, py, hl_c[0], hl_c[1], hl_r) * 2.0;
                        // Already the widened feather in v3; now via `cover`.
                        let hl_cover = cover(sd_hl_sub);
                        if hl_cover > 0.0 {
                            acc = marker_over(
                                acc,
                                [1.0, 1.0, 1.0],
                                alpha_norm * MARKER_HIGHLIGHT_ALPHA * hl_cover,
                            );
                        }
                    }
                    // Prune widened from 0.25 to 0.5 GUI px (= 1 subpixel)
                    // so the widened glyph feather is not clipped at the
                    // bbox: a centre within 1 subpixel of the glyph shape
                    // lies within that expansion of its bbox.
                    if px >= glyph_min_x - 0.5
                        && px <= glyph_max_x + 0.5
                        && py >= glyph_min_y - 0.5
                        && py <= glyph_max_y + 0.5
                    {
                        let sd_glyph_gui = if is_death {
                            marker_sd_box(
                                px,
                                py,
                                x - death_t * 0.5,
                                death_cross_y,
                                x + death_t * 0.5,
                                death_cross_y + s * 0.62,
                            )
                            .min(marker_sd_box(
                                px,
                                py,
                                x - s * 0.38,
                                death_cross_y + s * 0.18,
                                x + s * 0.38,
                                death_cross_y + s * 0.18 + death_t,
                            ))
                        } else {
                            match wp.symbol {
                                // Diamond: the old two triangles as one quad
                                // (see `marker_sd_quad` for why not a min).
                                1 => marker_sd_quad(
                                    px,
                                    py,
                                    [hx, hy - g],
                                    [hx + g, hy],
                                    [hx, hy + g],
                                    [hx - g, hy],
                                ),
                                // Ring: outer disc minus the inner disc
                                // (the body's colour shows through the hole).
                                2 => marker_sd_disc(px, py, hx, hy, g)
                                    .max(-marker_sd_disc(px, py, hx, hy, g * 0.52)),
                                3 => {
                                    let t = (g * 0.42).max(1.4);
                                    marker_sd_box(px, py, hx - t * 0.5, hy - g, hx + t * 0.5, hy + g)
                                        .min(marker_sd_box(
                                            px,
                                            py,
                                            hx - g,
                                            hy - t * 0.5,
                                            hx + g,
                                            hy + t * 0.5,
                                        ))
                                }
                                4 => {
                                    let pole = (g * 0.30).max(1.4);
                                    let pole_x = hx - g * 0.46;
                                    marker_sd_box(
                                        px,
                                        py,
                                        pole_x,
                                        hy - g * 0.9,
                                        pole_x + pole,
                                        hy + g * 0.9,
                                    )
                                    .min(marker_sd_triangle(
                                        px,
                                        py,
                                        [pole_x, hy - g * 0.9],
                                        [hx + g * 0.9, hy - g * 0.45],
                                        [pole_x, hy],
                                    ))
                                }
                                _ => marker_sd_disc(px, py, hx, hy, g * 0.62),
                            }
                        };
                        let glyph_cover = cover(sd_glyph_gui * 2.0);
                        if glyph_cover > 0.0 {
                            acc = marker_over(acc, glyph_ink, alpha_norm * glyph_cover);
                        }
                    }
                    if acc[3] <= 0.0 {
                        None
                    } else {
                        let a_u8 = ((acc[3] * 255.0 + 0.5) as u32).min(255);
                        if a_u8 == 0 {
                            None
                        } else {
                            let r_u8 = ((acc[0] * 255.0 + 0.5) as u32).min(255);
                            let g_u8 = ((acc[1] * 255.0 + 0.5) as u32).min(255);
                            let b_u8 = ((acc[2] * 255.0 + 0.5) as u32).min(255);
                            Some((a_u8 << 24) | (r_u8 << 16) | (g_u8 << 8) | b_u8)
                        }
                    }
                }
            };
            match run {
                Some((run_x, run_color, run_cells)) if cell == Some(run_color) => {
                    run = Some((run_x, run_color, run_cells + 1));
                }
                _ => {
                    if let Some((run_x, run_color, run_cells)) = run {
                        game.native_fill(
                            batch,
                            [
                                run_x,
                                rect_y,
                                run_cells as f32 * MARKER_CELL_GUI,
                                MARKER_CELL_GUI,
                            ],
                            run_color,
                        );
                    }
                    run = cell.map(|c| (grid_x0 + col as f32 * MARKER_CELL_GUI, c, 1));
                }
            }
        }
    }
}

/// The world-space half of waypoints: an aurora of drifting ribbons for an
/// aurora waypoint, or a highlighted block. Both are depth tested, so terrain
/// hides them instead of drawing them through walls.
pub(super) fn draw_world(
    game: &crate::game::Game<'_>,
    primitives: &mut crate::world_primitives::WorldPrimitives,
) {
    ensure(game);
    let settings = current();
    if !settings.waypoints || game.native_player().is_none() {
        return;
    }
    sync_waypoints(game);
    let Some(player) = game.native_player() else {
        return;
    };
    let range = f64::from(settings.wp_range) * 10.0;
    let time = anim_time();
    let items = STATE.with_borrow(|st| st.wps.items.clone());
    for wp in items {
        let dx = f64::from(wp.x) + 0.5 - player.x;
        let dy = f64::from(wp.y) + 0.5 - player.y;
        let dz = f64::from(wp.z) + 0.5 - player.z;
        let distance = (dx * dx + dy * dy + dz * dz).sqrt();
        if distance > range {
            continue;
        }
        let near = 0.18 + 0.82 * smoothstep(6.0, 40.0, distance);
        let far = 1.0 - smoothstep(range * 0.72, range, distance);
        let fade = near * far;
        if wp.beacon && settings.wp_beams {
            let base = [
                f64::from(wp.x) + 0.5,
                f64::from(wp.y),
                f64::from(wp.z) + 0.5,
            ];
            draw_aurora(primitives, base, wp.rgb(), fade, time);
        }
        if !wp.beacon && settings.wp_blocks {
            let alpha = (fade * 0.9 * 255.0) as u32;
            if alpha > 4 {
                let min = [f64::from(wp.x), f64::from(wp.y), f64::from(wp.z)];
                let max = [min[0] + 1.0, min[1] + 1.0, min[2] + 1.0];
                primitives.filled_box(min, max, (alpha / 7) << 24 | wp.rgb());
                primitives.box_outline(min, max, (alpha << 24) | wp.rgb(), 2.0);
            }
        }
    }
}

/// An aurora: two drifting vertical ribbons fading from the waypoint's colour
/// through cyan into violet, plus a slowly turning rune ring on the ground.
/// Everything is depth tested; nothing here is a beacon beam.
fn draw_aurora(
    primitives: &mut crate::world_primitives::WorldPrimitives,
    base: [f64; 3],
    rgb: u32,
    fade: f64,
    time: f32,
) {
    const SEGMENTS: usize = 7;
    const HEIGHT: f64 = 22.0;
    let phase = (base[0] * 0.7 + base[2] * 0.31) as f32;
    let segment = HEIGHT / SEGMENTS as f64;
    for strand in 0..2 {
        let angle = phase + strand as f32 * 2.3;
        let (sa, ca) = angle.sin_cos();
        let offset = [f64::from(sa) * 0.45, f64::from(ca) * 0.45];
        let drift = phase + strand as f32 * 1.7;
        for i in 0..SEGMENTS {
            let t0 = i as f32 / SEGMENTS as f32;
            let t1 = (i + 1) as f32 / SEGMENTS as f32;
            let sway = |t: f32, step: usize| {
                let wave = (time * 0.55 + drift + step as f32 * 0.85).sin();
                f64::from(wave) * (0.10 + 0.26 * f64::from(t))
            };
            let low = [
                base[0] + offset[0] + sway(t0, i),
                base[1] + segment * i as f64,
                base[2] + offset[1],
            ];
            let high = [
                base[0] + offset[0] + sway(t1, i + 1),
                base[1] + segment * (i + 1) as f64,
                base[2] + offset[1],
            ];
            let alpha = fade * (0.58 - 0.34 * f64::from(t0));
            primitives.line(
                low,
                high,
                aurora_color(rgb, t0, alpha as f32),
                3.4 - 1.8 * t0,
            );
            // A wider, fainter twin gives the ribbon a soft edge.
            let side = [offset[1] * 0.22, 0.0, -offset[0] * 0.22];
            primitives.line(
                [low[0] + side[0], low[1], low[2] + side[2]],
                [high[0] + side[0], high[1], high[2] + side[2]],
                aurora_color(rgb, t0, (alpha * 0.35) as f32),
                5.6 - 2.6 * t0,
            );
        }
    }

    let ring_y = base[1] + 0.06;
    let steps = 24;
    let spin = time * 0.35 + phase;
    for k in 0..steps {
        let a0 = spin + k as f32 * std::f32::consts::TAU / steps as f32;
        let a1 = spin + (k + 1) as f32 * std::f32::consts::TAU / steps as f32;
        let point = |a: f32| {
            [
                base[0] + f64::from(a.sin()) * 1.15,
                ring_y,
                base[2] + f64::from(a.cos()) * 1.15,
            ]
        };
        let shimmer = 0.55 + 0.45 * (a0 * 2.0).sin().abs();
        primitives.line(
            point(a0),
            point(a1),
            aurora_color(rgb, 0.2, (fade * f64::from(shimmer)) as f32),
            2.2,
        );
    }
}

/// The aurora's colour at height fraction `t`: the waypoint's colour rising
/// into a cold cyan, then a violet crown.
fn aurora_color(rgb: u32, t: f32, alpha: f32) -> u32 {
    let mix = |a: u32, b: u32, k: f32| {
        (a as f32 + (b as f32 - a as f32) * k.clamp(0.0, 1.0)) as u32
    };
    let (r0, g0, b0) = (rgb >> 16 & 255, rgb >> 8 & 255, rgb & 255);
    let (r1, g1, b1) = (0x7F, 0xE8, 0xFF);
    let (r2, g2, b2) = (0xB3, 0x88, 0xFF);
    let (r, g, b) = if t < 0.6 {
        let k = t / 0.6;
        (mix(r0, r1, k), mix(g0, g1, k), mix(b0, b1, k))
    } else {
        let k = (t - 0.6) / 0.4;
        (mix(r1, r2, k), mix(g1, g2, k), mix(b1, b2, k))
    };
    let a = (alpha.clamp(0.0, 1.0) * 255.0) as u32;
    a << 24 | r << 16 | g << 8 | b
}

fn smoothstep(edge0: f64, edge1: f64, x: f64) -> f64 {
    if edge1 <= edge0 {
        return if x >= edge1 { 1.0 } else { 0.0 };
    }
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Project a world point through the frame's camera. Returns GUI pixels and
/// the distance in front of the camera.
fn project_world(
    camera: &::mod_api::Camera,
    point: [f64; 3],
    width: f32,
    height: f32,
) -> Option<[f32; 3]> {
    let rel = [
        (point[0] - camera.position[0]) as f32,
        (point[1] - camera.position[1]) as f32,
        (point[2] - camera.position[2]) as f32,
        1.0,
    ];
    let view = mul4(&camera.view, rel);
    let clip = mul4(&camera.projection, view);
    if clip[3] <= 0.001 {
        return None;
    }
    let ndc = [clip[0] / clip[3], clip[1] / clip[3], clip[2] / clip[3]];
    Some([
        (ndc[0] * 0.5 + 0.5) * width,
        (0.5 - ndc[1] * 0.5) * height,
        clip[3],
    ])
}

fn mul4(matrix: &[f32; 16], vector: [f32; 4]) -> [f32; 4] {
    let mut out = [0.0; 4];
    for (row, slot) in out.iter_mut().enumerate() {
        *slot = matrix[row] * vector[0]
            + matrix[4 + row] * vector[1]
            + matrix[8 + row] * vector[2]
            + matrix[12 + row] * vector[3];
    }
    out
}

/// Project a world point from an explicit camera pose (position, yaw, pitch,
/// vertical FOV in degrees, Minecraft conventions: yaw 0 faces south, pitch
/// positive looks down). This is the fallback for when `camera()`
/// has no frame: Horizon only fills that frame when an external trait mod
/// is installed, and a mixin mod is not one, so it is `None` here. The pose
/// comes from `locator_camera` (last frame's true camera, third-person
/// offsets included) or, failing that, the player.
fn project_pose(
    pose: ([f64; 3], f32, f32, f32),
    point: [f64; 3],
    width: f32,
    height: f32,
) -> Option<[f32; 3]> {
    let (position, yaw, pitch, fov_degrees) = pose;
    let (yaw, pitch) = (
        f64::from(yaw).to_radians(),
        f64::from(pitch).to_radians(),
    );
    let (sin_yaw, cos_yaw) = yaw.sin_cos();
    let (sin_pitch, cos_pitch) = pitch.sin_cos();
    // Forward, screen-right and screen-up. Facing south, screen-right is
    // west (-X); facing west (-X), it is north (-Z). Hence
    // right = forward x world-up = (-cos(yaw), 0, -sin(yaw)), and up is
    // right x forward, which has +cos(pitch) as its Y component.
    let forward = [-sin_yaw * cos_pitch, -sin_pitch, cos_yaw * cos_pitch];
    let right = [-cos_yaw, 0.0, -sin_yaw];
    let up = [
        right[1] * forward[2] - right[2] * forward[1],
        right[2] * forward[0] - right[0] * forward[2],
        right[0] * forward[1] - right[1] * forward[0],
    ];
    let rel = [
        point[0] - position[0],
        point[1] - position[1],
        point[2] - position[2],
    ];
    let depth = rel[0] * forward[0] + rel[1] * forward[1] + rel[2] * forward[2];
    if depth <= 0.1 {
        return None;
    }
    let tan_half = (f64::from(fov_degrees).to_radians() * 0.5).tan();
    let aspect = f64::from(width / height.max(1.0));
    let ndc_x = (rel[0] * right[0] + rel[1] * right[1] + rel[2] * right[2])
        / (depth * tan_half * aspect);
    let ndc_y = (rel[0] * up[0] + rel[1] * up[1] + rel[2] * up[2]) / (depth * tan_half);
    Some([
        (ndc_x as f32 * 0.5 + 0.5) * width,
        (0.5 - ndc_y as f32 * 0.5) * height,
        depth as f32,
    ])
}

/// Waypoint markers over the world: a shape, a name and the distance, drawn
/// only when the waypoint is actually in view. Off-screen waypoints get no
/// screen-edge arrow (removed: they ignored pitch/elevation and nagged).
/// How far the HUD keeps a waypoint marker alive. This is deliberately much
/// wider than the aurora range: the map can show a waypoint thousands of
/// blocks away, so its pin must not vanish at the edge of the aurora radius.
const WP_MARKER_RANGE: f32 = 12_000.0;

/// Waypoint markers over the world: a pin at the projected spot and a solid
/// name chip above it, both only while the waypoint is on screen.
pub(super) fn draw_waypoint_markers(
    game: &crate::game::Game<'_>,
    batch: &mut crate::hud::HudBatch,
    settings: &Settings,
) {
    if !settings.waypoints || !settings.wp_show {
        return;
    }
    let Some(player) = game.native_player() else {
        return;
    };
    // `camera()` is this frame's exact camera (bob and spin
    // included) but only when an external trait mod is installed; with
    // none, Horizon never fills the frame. Fall back to the camera the
    // locator bar used last frame, then to the player's own pose.
    let camera = game.camera();
    let pose = camera
        .as_ref()
        .map(|c| (c.position, c.yaw, c.pitch, c.fov_degrees))
        .or(game.locator_camera)
        .unwrap_or_else(|| {
            (
                [player.x, player.y + 1.62, player.z],
                player.yaw,
                player.pitch,
                game.settings.fov,
            )
        });
    sync_waypoints(game);
    let items = STATE.with_borrow(|st| st.wps.items.clone());
    let ru = current().language == 1;
    if items.is_empty() {
        return;
    }
    let time = anim_time();
    let (width, height) = (batch.width, batch.height);
    // Keep labels clear of the hotbar at the bottom of the screen.
    let safe_bottom = height - 30.0;
    let margin = 20.0;
    let mut occupied: Vec<[f32; 4]> = Vec::new();

    for wp in items {
        let point = [
            f64::from(wp.x) + 0.5,
            f64::from(wp.y) + 0.5,
            f64::from(wp.z) + 0.5,
        ];
        let dx = f64::from(wp.x) + 0.5 - player.x;
        let dy = f64::from(wp.y) + 0.5 - player.y;
        let dz = f64::from(wp.z) + 0.5 - player.z;
        let distance = (dx * dx + dy * dy + dz * dz).sqrt() as f32;
        // Stay fully readable for a long way, then ease out only at the very
        // edge of the marker range so distant points never crowd the HUD.
        let alpha = (1.0
            - smoothstep(
                f64::from(WP_MARKER_RANGE) * 0.85,
                f64::from(WP_MARKER_RANGE),
                f64::from(distance),
            ) as f32)
            .clamp(0.0, 1.0);
        if alpha < 0.04 {
            continue;
        }
        let name = if wp.name.is_empty() {
            tr(ru, "Waypoint", "Метка").to_owned()
        } else {
            wp.name.clone()
        };
        let distance_text = if distance < 1_000.0 {
            format!("{distance:.0}{}", tr(ru, "m", " м"))
        } else if distance < 10_000.0 {
            format!("{:.2} {}", distance / 1_000.0, tr(ru, "km", "км"))
        } else {
            format!("{:.1} {}", distance / 1_000.0, tr(ru, "km", "км"))
        };
        let pulse = 0.5 + 0.5 * (time * 2.4 + (wp.id % 19) as f32).sin();
        let color = marker_color(&wp, alpha);

        let projected = match &camera {
            Some(camera) => project_world(camera, point, width, height),
            None => project_pose(pose, point, width, height),
        };
        let on_screen = projected.is_some_and(|[sx, sy, _]| {
            sx >= margin && sx <= width - margin && sy >= margin && sy <= height - margin
        });
        if let Some([sx, sy, _]) = projected.filter(|_| on_screen) {
            // 6.5px near easing to the 5.0px floor by ~1.8km: enough for
            // the head (r 5.98 near, 4.6 far) and its glyph tiers to read,
            // well below the sizes that looked like huge blobs before.
            let size = (6.5 - (distance / 1200.0).clamp(0.0, 1.5)).max(5.0);
            // A halo that breathes, then the shape itself (its own rim is
            // inside marker_shape; a second static rim disc here doubled it).
            // Kept tight and faint: at the old size/alpha it read as a
            // visible ring around close pins.
            fill_circle(
                game,
                batch,
                [sx, sy],
                size + 2.5 + pulse * 1.5,
                ((alpha * 0.07 * 255.0) as u32) << 24 | (color & 0x00FF_FFFF),
            );
            marker_shape(game, batch, &wp, [sx, sy], size, color);

            // The baked text cannot fade with the backing, so below half
            // alpha the pin travels alone rather than leaving bright type
            // on a vanishing chip.
            if alpha < 0.5 {
                continue;
            }

            // The label floats above the pin; the pin itself already points at
            // the spot, so no stem runs through it.
            const CHIP_H: f32 = 22.0;
            const CHIP_PAD: f32 = 10.0;
            const CHIP_RADIUS: f32 = 6.0;
            const DOT_RADIUS: f32 = 2.5;
            const DOT_GAP: f32 = 8.0;
            const TEXT_GAP: f32 = 8.0;
            let name_w = text_width(F_BODY, &name);
            let dist_w = text_width(F_LABEL, &distance_text);
            let chip_w =
                CHIP_PAD * 2.0 + DOT_RADIUS * 2.0 + DOT_GAP + name_w + TEXT_GAP + dist_w;
            // The -27 keeps the old gap above the pin now the chip is
            // 22px tall: its bottom edge stays where it was.
            let mut chip = [
                sx - chip_w * 0.5,
                sy - size * 1.6 - 27.0,
                chip_w,
                CHIP_H,
            ];
            chip[0] = chip[0].clamp(6.0, (width - chip[2] - 6.0).max(6.0));
            chip[1] = chip[1].clamp(6.0, (safe_bottom - chip[3]).max(6.0));
            if occupied.iter().any(|r| overlaps(*r, chip)) {
                chip[1] = sy + size + 14.0;
            }
            if chip[1] + chip[3] > safe_bottom
                || occupied.iter().any(|r| overlaps(*r, chip))
            {
                continue;
            }
            occupied.push(chip);
            // Smooth baked pill backdrop: the BAR_OFF nine-slice
            // (dark slate, SDF corners) tinted by the distance fade —
            // crisp curves with no per-row staircase and no CPU cost
            // beyond the slice's quads.
            nine_slice_t(
                game,
                batch,
                BAR_OFF,
                CHIP_RADIUS,
                chip,
                Some(with_alpha(0xFFFF_FFFF, alpha)),
            );
            // A waypoint-colour dot, then the name in the body face
            // and the distance quieter, in the label face, both on
            // one baseline. The dot is a 7x7 BADGE slice tinted to
            // the waypoint colour (crisp SDF corners, no disc halo).
            let dot_centre = [chip[0] + CHIP_PAD + DOT_RADIUS, chip[1] + chip[3] * 0.5];
            nine_slice_t(
                game,
                batch,
                BADGE,
                3.5,
                [dot_centre[0] - 3.5, dot_centre[1] - 3.5, 7.0, 7.0],
                Some(color),
            );
            let baseline = chip[1] + chip[3] * 0.5 + 3.2;
            let name_x = dot_centre[0] + DOT_RADIUS + DOT_GAP;
            text(game, batch, F_BODY, &name, name_x, baseline);
            text(
                game,
                batch,
                F_LABEL,
                &distance_text,
                name_x + name_w + TEXT_GAP,
                baseline,
            );
            continue;
        }

        // Off screen or behind the camera: nothing. Screen-edge arrows were
        // removed on purpose — they ignored pitch and elevation, parked
        // themselves in the sky over downhill waypoints, and nagged the
        // player to look somewhere. Look around and the pin is there.
    }
}
