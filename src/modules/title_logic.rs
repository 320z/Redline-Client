// Redline title logic: the custom title screen painted over vanilla's —
// wallpaper photo, tracked welcome, centred script wordmark with its
// accent rule, ghost-dark buttons, and the wallpaper button.
//
// Plain `//` and not `//!`: horizon-mixins rejects a module source that opens
// with a file attribute, and a `//!` doc comment is one.
//
// The screen_render_post hook fires after vanilla has drawn the whole title
// (panorama, logo, splash, its own buttons, footer text), so an opaque
// wallpaper fill buries all of it; clicks are intercepted and cancelled on
// the title screen and the chosen action is carried to `frame` as a
// `TitleAction`, where the game is mutable. Wallpaper preset 6 is vanilla
// itself: only the cycle button is ours then, and clicks pass through
// everywhere else.

use super::redline::fontdata;
use super::redline::{
    CHIP, CHIP_ON, I_GRID, SHADOW, VERSION, inside, resolve_wallpaper_path,
};
use super::redline_platform::{
    STATE, TitleAction, commit, current, ensure, scan_title_wallpaper, tick_dt,
};
use super::redline_settings::tr;
use super::redline_theme::*;
use super::redline_ui::*;
use super::redline_waypoints::anim_time;

/// Wallpaper preset names, indexed by `Settings.title_wall`.
pub(super) const TITLE_WALL_NAMES: [&str; 7] =
    ["Snow", "Graphite", "Wave", "Horizon", "Panorama", "Custom", "Vanilla"];
pub(super) const TITLE_WALL_NAMES_RU: [&str; 7] =
    ["Снег", "Графит", "Волна", "Горизонт", "Панорама", "Свой", "Ванилла"];
/// The player's own photo preset (skipped by the cycle when the folder
/// has no photo yet) and the vanilla preset: our button sits on vanilla's
/// title, nothing else.
const TITLE_WALL_CUSTOM: u8 = 5;
const TITLE_WALL_VANILLA: u8 = 6;
/// The registered sprite for the sheet's wallpaper strip (registered in
/// `frame` from the sheet sprite's rect, the cape-sprite pattern).
pub(super) const TITLE_WALL_SPRITE: &str = "redline/wallpaper";
/// The wave preset's second, fainter stroke.
const TITLE_WAVE2_LEFT: u32 = 0x0AFF_FFFF;
const TITLE_WAVE2_RIGHT: u32 = 0x1AA8_5A5A;

/// Is the takeover_active: every preset except vanilla paints over and
/// swallows the whole title screen. The input shims ask this first.
pub(super) fn title_takeover() -> bool {
    current().title_wall != TITLE_WALL_VANILLA
}

/// The selected wallpaper preset as a full-window background, for the
/// menu-bg mixin (the title family's other screens). Vanilla (`>=
/// TITLE_WALL_VANILLA`) draws nothing, leaving the dirt background.
pub(super) fn draw_wallpaper_bg(game: &crate::game::Game<'_>, batch: &mut crate::hud::HudBatch) {
    let settings = current();
    if settings.title_wall >= TITLE_WALL_VANILLA {
        return;
    }
    draw_title_bg(
        game,
        batch,
        settings.title_wall,
        batch.width,
        batch.height,
        anim_time(),
    );
}

/// Everything the title draw and its clicks agree on. One `title_layout`
/// builds it, so a button can never be painted somewhere other than its
/// hit box (the `map_layout` pattern). `dy` is the entrance rise, shared
/// by both through `title_dy`.
struct TitleLayout {
    single: [f32; 4],
    multi: [f32; 4],
    options: [f32; 4],
    quit: [f32; 4],
    wallpaper: [f32; 4],
    wordmark_x: f32,
    wordmark_y: f32,
    wordmark_w: f32,
    wordmark_h: f32,
    welcome_baseline: f32,
    show_welcome: bool,
}

fn title_layout(w: f32, h: f32, dy: f32) -> TitleLayout {
    // Open left-anchored AAA layout: a 240px column at left_x,
    // vertically centred, with the wallpaper left open on the
    // centre/right. Stack top-to-bottom: welcome, wordmark (native
    // 48px), coral rule, Singleplayer 240×40, Multiplayer 240×38,
    // Options|Quit 116×36 halves + 8px gap (= 240 exactly).
    const COL_W: f32 = 240.0;
    const BTN_GAP: f32 = 8.0;
    let left_x = (w * 0.055).clamp(52.0, 60.0).floor();
    let col_w = COL_W.min((w - left_x - 8.0).max(160.0));
    let show_welcome = h >= 300.0;

    let wordmark_h = TITLE_WORDMARK_H;
    let wordmark_w = wordmark_h
        * (fontdata::WORDMARK_IMG_W as f32 / fontdata::WORDMARK_IMG_H as f32);

    // Stack offsets from the content top (welcome row collapses on
    // short screens, where show_welcome is false).
    let welcome_dy = 12.0;
    let wordmark_dy = if show_welcome { welcome_dy + 14.0 } else { 0.0 };
    let single_dy = wordmark_dy + wordmark_h + TITLE_RULE_GAP + TITLE_RULE_H + 16.0;
    let multi_dy = single_dy + 40.0 + BTN_GAP;
    let row3_dy = multi_dy + 38.0 + BTN_GAP;
    let stack_h = row3_dy + 36.0;

    let top = (((h - stack_h) * 0.5).floor() + dy).clamp(0.0, (h - stack_h).max(0.0));
    let half_w = (col_w - BTN_GAP) * 0.5;

    TitleLayout {
        single: [left_x, top + single_dy, col_w, 40.0],
        multi: [left_x, top + multi_dy, col_w, 38.0],
        options: [left_x, top + row3_dy, half_w, 36.0],
        quit: [left_x + half_w + BTN_GAP, top + row3_dy, half_w, 36.0],
        wallpaper: [w - 14.0 - 32.0, 14.0, 32.0, 32.0],
        wordmark_x: left_x,
        wordmark_y: top + wordmark_dy,
        wordmark_w,
        wordmark_h,
        welcome_baseline: top + welcome_dy,
        show_welcome,
    }
}

/// The entrance rise: 10 px of quadratic settle over the first 0.45 s,
/// from the clock `draw_title` stamps when the screen first appears.
fn title_dy() -> f32 {
    STATE.with_borrow(|st| st.title_since).map_or(0.0, |since| {
        let t = (since.elapsed().as_secs_f32() / 0.45).clamp(0.0, 1.0);
        (1.0 - t) * (1.0 - t) * 10.0
    })
}

pub(super) fn draw_title(
    game: &crate::game::Game<'_>,
    batch: &mut crate::hud::HudBatch,
    mouse: [f32; 2],
) {
    ensure(game);
    // `tick_dt` drives the toast countdown (and keeps `fx.time` honest);
    // the wave wallpaper runs on the wall clock (`anim_time`), which
    // also keeps moving while the menu is closed.
    let dt = tick_dt();
    STATE.with_borrow_mut(|st| {
        if st.title_since.is_none() {
            st.title_since = Some(std::time::Instant::now());
        }
        let done = match st.toast.as_mut() {
            Some((_, left)) => {
                *left -= dt;
                *left <= 0.0
            }
            None => false,
        };
        if done {
            st.toast = None;
        }
    });
    let settings = current();
    let (w, h) = (batch.width, batch.height);
    let time = anim_time();
    let l = title_layout(w, h, title_dy());
    let mp_enabled = game.title.as_ref().map_or(true, |t| t.allows_multiplayer);

    // Eased hover per control (~10/s exponential): drives fill/border/
    // shadow alphas and a 2 px lift of the drawn rect (hit rects stay
    // put). Runs before the vanilla branch so the wallpaper chip
    // animates there too.
    let hover_targets = [
        inside(l.single, mouse),
        mp_enabled && inside(l.multi, mouse),
        inside(l.options, mouse),
        inside(l.quit, mouse),
        inside(l.wallpaper, mouse),
    ];
    let hover = STATE.with_borrow_mut(|st| {
        let k = 1.0 - (-dt * 10.0).exp();
        for i in 0..5 {
            let target = if hover_targets[i] { 1.0 } else { 0.0 };
            st.title_hover[i] += (target - st.title_hover[i]) * k;
        }
        st.title_hover
    });

    // Cursor ownership: vanilla's hidden TitleScreen buttons still run
    // their hover logic under our paint and request the pointing hand
    // for *their* rects. Requests are last-wins per frame and this
    // draw runs after vanilla's, so re-request from our own hover
    // targets every frame: hand over our controls, arrow elsewhere.
    // In the vanilla preset our only control is the wallpaper chip;
    // anywhere else vanilla's own request stands.
    if title_takeover() {
        horizon_client::widgets::request_cursor(
            if hover_targets.iter().any(|h| *h) {
                horizon_client::widgets::Cursor::PointingHand
            } else {
                horizon_client::widgets::Cursor::Arrow
            },
        );
    } else if hover_targets[4] {
        horizon_client::widgets::request_cursor(horizon_client::widgets::Cursor::PointingHand);
    }

    if settings.title_wall >= TITLE_WALL_VANILLA {
        // Vanilla underneath, untouched: only our cycle button is drawn.
        draw_wallpaper_button(game, batch, &l, mouse, hover[4]);
        return;
    }

    // First-session hint: left-click picks a photo, right-click cycles.
    let tip = tr(
        settings.language == 1,
        "Tip: click the grid icon to pick a wallpaper photo",
        "Совет: нажмите значок сетки, чтобы выбрать фото",
    )
    .to_owned();
    STATE.with_borrow_mut(|st| {
        if !st.title_tip_shown && st.toast.is_none() {
            st.title_tip_shown = true;
            st.toast = Some((tip, 3.4));
        }
    });

    draw_title_bg(game, batch, settings.title_wall, w, h, time);

    // Left gradient scrim: 2px vertical strips (~200 across the fade)
    // easing quadratically from deep obsidian (α≈215 at the far-left
    // edge) to transparent at 44% width, with ±0.5 LSB alternating
    // dither on the float→u8 alpha conversion — no box, no borders,
    // no Mach banding, wallpaper stays open on the centre/right.
    {
        let scrim_w = w * 0.44;
        let mut x = 0.0f32;
        let mut i = 0u32;
        while x < scrim_w {
            let x_next = (x + 2.0).min(scrim_w);
            let t = ((x + x_next) * 0.5) / scrim_w;
            let a = 215.0 * (1.0 - t) * (1.0 - t);
            let dither = if i % 2 == 0 { 0.5 } else { -0.5 };
            let a = (a + dither).round().clamp(0.0, 255.0) as u32;
            if a > 0 {
                game.native_fill(batch, [x, 0.0, x_next - x, h], (a << 24) | (10 << 16) | (12 << 8) | 17);
            }
            x = x_next;
            i += 1;
        }
    }

    if l.show_welcome {
        // Normal (untracked) text like the ClickGUI, in a light slate
        // tint so the name stays crisp over the scrim's bright end.
        let line = welcome_line();
        text_t(
            game,
            batch,
            F_BODY,
            &line,
            l.wordmark_x,
            l.welcome_baseline,
            Some(0xFFD0_D6E0),
        );
    }

    // The baked hero wordmark (gen_font.py's WORDMARK strip, supersampled
    // alpha at native resolution — no scaled glyphs any more).
    let _ = game.native_sprite(
        batch,
        SHEET,
        [
            1.0,
            f32::from(fontdata::WORDMARK_AT.1) + 1.0,
            fontdata::WORDMARK_IMG_W as f32,
            fontdata::WORDMARK_IMG_H as f32,
        ],
        [l.wordmark_x, l.wordmark_y, l.wordmark_w, l.wordmark_h],
        None,
    );
    // The thin accent rule under the wordmark, left-aligned with it.
    game.native_fill(
        batch,
        [
            l.wordmark_x,
            l.wordmark_y + l.wordmark_h + TITLE_RULE_GAP,
            TITLE_RULE_W,
            TITLE_RULE_H,
        ],
        ACCENT_ARGB,
    );

    // Drawn rects lift 2 px at full hover; hit rects (click_title's
    // layout) never move.
    let lifted = |rect: [f32; 4], p: f32| [rect[0], rect[1] - 2.0 * p, rect[2], rect[3]];
    title_button(game, batch, lifted(l.single, hover[0]), tr(settings.language == 1, "Singleplayer", "Одиночная игра"), hover[0], true, TITLE_TRACK_LABEL, true);
    title_button(game, batch, lifted(l.multi, hover[1]), tr(settings.language == 1, "Multiplayer", "Сетевая игра"), hover[1], mp_enabled, TITLE_TRACK_LABEL, false);
    title_button(game, batch, lifted(l.options, hover[2]), tr(settings.language == 1, "Options", "Настройки"), hover[2], true, TITLE_TRACK_SPLIT, false);
    title_button(game, batch, lifted(l.quit, hover[3]), tr(settings.language == 1, "Quit", "Выйти"), hover[3], true, TITLE_TRACK_SPLIT, false);

    draw_wallpaper_button(game, batch, &l, mouse, hover[4]);

    let footer = format!("Redline {VERSION}");
    text(game, batch, F_DIM, &footer, l.single[0], h - 18.0);

    if let Some((line, _)) = STATE.with_borrow(|st| st.toast.clone()) {
        let toast_w = text_width(F_LABEL, &line);
        let rect = [14.0, h - 52.0, toast_w + 16.0, 18.0];
        rounded_fill(game, batch, rect, 9.0, 0xA6000000);
        text(game, batch, F_LABEL, &line, 22.0, rect[1] + 13.0);
    }
}

/// The welcome line: the cached name (printable Unicode — control
/// characters dropped, so Cyrillic names render instead of
/// vanishing), trimmed to fit the top-centre band. All counting is
/// in chars, never bytes.
fn welcome_line() -> String {
    let raw = STATE
        .with_borrow(|st| st.title_name.clone())
        .unwrap_or_default();
    let name: String = raw
        .chars()
        .filter(|c| !c.is_control())
        .take(24)
        .collect();
    let name = name.trim();
    if name.is_empty() {
        return tr(current().language == 1, "Welcome back", "С возвращением").to_owned();
    }
    let mut line = if current().language == 1 {
        format!("С возвращением, {name}")
    } else {
        format!("Welcome back, {name}")
    };
    while line.chars().count() > 10 && tracked_width(F_DIM, &line, TITLE_TRACK_WIDE) > 420.0 {
        line.pop();
    }
    line
}

fn lerp_u32(a: u32, b: u32, t: f32) -> u32 {
    (a as f32 + (b as f32 - a as f32) * t).round() as u32
}

fn with_alpha(argb: u32, alpha: u32) -> u32 {
    (alpha << 24) | (argb & 0x00FF_FFFF)
}

/// A title button's backing: the soft baked SHADOW dropped behind,
/// then solid supersampled fills (1px border layer + fill, both
/// lerped by hover progress) — deep coral for the primary, dark
/// obsidian for secondaries. Baked BAR/CARD slices pinch or
/// double-corner at 36–40px button heights, hence the runtime SDF
/// here (4 buttons on a static screen). A faint top-inner highlight
/// line finishes both. `radius` is the button corner radius.
fn ghost_backing(
    game: &crate::game::Game<'_>,
    batch: &mut crate::hud::HudBatch,
    rect: [f32; 4],
    radius: f32,
    progress: f32,
    enabled: bool,
    primary: bool,
) {
    let p = progress.clamp(0.0, 1.0);
    let shadow_a = lerp_u32(TITLE_SHADOW_A, TITLE_SHADOW_A_HOT, p);
    nine_slice_t(
        game,
        batch,
        SHADOW,
        radius + 3.0,
        [rect[0] - 3.0, rect[1] + 5.0, rect[2] + 6.0, rect[3] + 6.0],
        Some(with_alpha(0xFFFF_FFFF, shadow_a)),
    );
    // Solid rounded fills (supersampled SDF, 4 buttons on a static
    // title screen — no baked asset fits 36–40px heights without
    // pinching or double corners): a 1px-expanded border layer, then
    // the fill, both lerped by hover progress. Primary is deep coral
    // matching BAR_ON's tone; secondaries are dark obsidian glass.
    let (border, fill) = if primary {
        if enabled {
            (
                mix_argb(0x8CD8_514C, 0xC8D8_514C, p),
                mix_argb(0xD758_2024, 0xF084_302C, p),
            )
        } else {
            (0x59D8_514C, 0xB058_2024)
        }
    } else if enabled {
        (
            mix_argb(0x32FF_FFFF, 0x6EFF_FFFF, p),
            mix_argb(0xE014_1720, 0xF026_2F40, p),
        )
    } else {
        (0x29FF_FFFF, 0xB814_1720)
    };
    rounded_fill_ss(
        game,
        batch,
        [rect[0] - 1.0, rect[1] - 1.0, rect[2] + 2.0, rect[3] + 2.0],
        radius + 1.0,
        border,
        1.0,
    );
    rounded_fill_ss(game, batch, rect, radius, fill, 1.0);
    let hilite_w = rect[2] - 2.0 * radius;
    if hilite_w > 0.0 {
        let a = lerp_u32(16, 36, p);
        game.native_fill(
            batch,
            [rect[0] + radius, rect[1] + 1.0, hilite_w, 1.0],
            with_alpha(0x00FF_FFFF, a),
        );
    }
}

fn title_button(
    game: &crate::game::Game<'_>,
    batch: &mut crate::hud::HudBatch,
    rect: [f32; 4],
    label: &str,
    progress: f32,
    enabled: bool,
    tracking: f32,
    primary: bool,
) {
    ghost_backing(game, batch, rect, CHIP_RADIUS, progress, enabled, primary);
    let _ = tracking;
    let face = if enabled { F_BODY } else { F_FAINT };
    chip_text(game, batch, face, label, rect);
}

fn draw_wallpaper_button(
    game: &crate::game::Game<'_>,
    batch: &mut crate::hud::HudBatch,
    l: &TitleLayout,
    mouse: [f32; 2],
    progress: f32,
) {
    let hot = inside(l.wallpaper, mouse);
    let rect = [
        l.wallpaper[0],
        l.wallpaper[1] - 2.0 * progress,
        l.wallpaper[2],
        l.wallpaper[3],
    ];
    // Clean CHIP slices only — no shadow/backing layers beneath it
    // (the old ghost backing's offset shadow read as a misaligned
    // dark shape), and no BAR at 32px (the 18px-tall BAR assets
    // pinch into an hourglass when stretched that tall).
    nine_slice(game, batch, CHIP, 7.0, rect);
    if progress > 0.01 {
        nine_slice_t(
            game,
            batch,
            CHIP_ON,
            7.0,
            rect,
            Some(with_alpha(0xFFFF_FFFF, (progress * 255.0) as u32)),
        );
    }
    icon_in(game, batch, hot, I_GRID, rect);
}


/// The wanted key for a photo preset: the baked snow image, or the
/// custom folder's filename. Matches `title_wall_frame`'s worker keying.
fn photo_key(wall: u8) -> Option<String> {
    match wall {
        0 => Some("snow".to_owned()),
        TITLE_WALL_CUSTOM => STATE.with_borrow(|st| st.title_wall_custom.clone()),
        _ => None,
    }
}

/// Is the decoded photo for this preset loaded (and tiled into the
/// `horizon/map` slots by `title_wall_frame`)? The photo travels via
/// those slots, not the sheet strip, so it is independent of the rows
/// Nov 22's mod-image slot accepts (IMAGE_UPLOAD_H).
fn photo_ready(wall: u8) -> bool {
    let Some(key) = photo_key(wall) else {
        return false;
    };
    STATE.with_borrow(|st| {
        st.title_wall_px.is_some() && st.title_wall_loaded.as_deref() == Some(key.as_str())
    })
}

/// The wallpaper presets. Photo presets (snow/custom) cover the screen
/// with the tiled 16:9 photo, cover-fitted (centred, overflow cropped
/// by the screen edges; gradient+vignette baked at decode); until the
/// decode lands they (and graphite) start from the graphite fill, which
/// is also what buries vanilla. Panorama draws no fill, only the veil, so the
/// panorama shows through — with opaque corner strips burying vanilla's
/// version and copyright text where our footer sits.
/// Draw the wallpaper photo into `dst` as tiles: the decoded
/// 2048×1152 cover crop is split into 128×128 tiles in
/// `horizon/map` slots 64..208 (minimap tiling uses slots 0..64, so
/// there is no conflict) and uploaded as atlas patches by
/// `title_wall_frame` — the sheet strip sits above the uploaded band
/// and never reaches the atlas. False when the first tile's sprite is
/// not in the atlas yet, so the caller falls back to the opaque fill.
fn draw_wallpaper_photo(
    game: &crate::game::Game<'_>,
    batch: &mut crate::hud::HudBatch,
    dst: [f32; 4],
) -> bool {
    let Some(first) = crate::hud::map_slot_sprite(64) else {
        return false;
    };
    if !game.gui.atlas.sprites.contains_key(first) {
        return false;
    }
    // One tile is 128×128 texels of the 2048×1152 photo; `dst` is the
    // same photo cover-fitted, so subdividing it by the tile grid
    // (16 across, 9 down — 1152 is an exact multiple of 128, no
    // half row) lines every tile's texels up with its screen subrect.
    let cols = (TITLE_WALL_W / 128) as usize;
    let rows = (TITLE_WALL_H / 128) as usize;
    let tile_w = dst[2] / cols as f32;
    let row_h = dst[3] * 128.0 / TITLE_WALL_H as f32;
    for ty in 0..rows {
        for tx in 0..cols {
            let slot = 64 + ty * cols + tx;
            let Some(name) = crate::hud::map_slot_sprite(slot) else {
                continue;
            };
            let _ = game.native_sprite(
                batch,
                name,
                [0.0, 0.0, 128.0, 128.0],
                [
                    dst[0] + tx as f32 * tile_w,
                    dst[1] + ty as f32 * row_h,
                    tile_w,
                    row_h,
                ],
                None,
            );
        }
    }
    true
}

fn draw_title_bg(
    game: &crate::game::Game<'_>,
    batch: &mut crate::hud::HudBatch,
    wall: u8,
    w: f32,
    h: f32,
    time: f32,
) {
    if wall == 0 || wall == TITLE_WALL_CUSTOM {
        if photo_ready(wall) {
            // Cover-fit by aspect: dst is the screen-covering 16:9 rect
            // (dw = max(w, h·16/9), dh = dw·9/16), computed from the
            // aspect literal rather than the strip tokens so the framing
            // can never skew if a token value changes. At 960×540 this
            // is exactly [0, 0, 960, 540].
            let dw = w.max(h * (16.0 / 9.0));
            let dh = dw * (9.0 / 16.0);
            let dst = [(w - dw) * 0.5, (h - dh) * 0.5, dw, dh];
            let drew = draw_wallpaper_photo(game, batch, dst);
            if drew {
                // No flat overlay any more: the gradient dim is baked
                // into the photo at decode time (redline.rs).
                return;
            }
        }
        game.native_fill(batch, [0.0, 0.0, w, h], TITLE_BG);
        return;
    }
    if wall == 4 {
        game.native_fill(batch, [0.0, 0.0, w, h], TITLE_VEIL);
        game.native_fill(batch, [0.0, h - 26.0, 240.0, 26.0], TITLE_BG);
        game.native_fill(batch, [w - 360.0, h - 26.0, 360.0, 26.0], TITLE_BG);
        return;
    }
    game.native_fill(batch, [0.0, 0.0, w, h], TITLE_BG);
    match wall {
        2 => draw_title_wave(game, batch, w, h, time),
        3 => draw_title_horizon(game, batch, w, h),
        _ => {}
    }
}

/// Two slow sine strokes along the lower third, split white/accent at the
/// centre like the logo's hard wave. Segments are 9 px fills.
fn draw_title_wave(
    game: &crate::game::Game<'_>,
    batch: &mut crate::hud::HudBatch,
    w: f32,
    h: f32,
    time: f32,
) {
    let base_y = h * 0.72;
    let mut x = 0.0;
    while x < w {
        let y1 = base_y + (x * 0.011 + time * 0.35).sin() * 16.0;
        let y2 = base_y + 22.0 + (x * 0.009 + time * 0.35 + 2.1).sin() * 11.0;
        let (c1, c2) = if x < w * 0.5 {
            (TITLE_WAVE_LEFT, TITLE_WAVE2_LEFT)
        } else {
            (TITLE_WAVE_RIGHT, TITLE_WAVE2_RIGHT)
        };
        game.native_fill(batch, [x, y1, 9.0, 2.0], c1);
        game.native_fill(batch, [x, y2, 9.0, 2.0], c2);
        x += 9.0;
    }
}

/// Stepped hairlines sinking toward a horizon near the bottom.
fn draw_title_horizon(
    game: &crate::game::Game<'_>,
    batch: &mut crate::hud::HudBatch,
    w: f32,
    h: f32,
) {
    for (frac, thick, color) in [
        (0.60, 2.0, 0x0DFF_FFFF),
        (0.72, 2.0, 0x14FF_FFFF),
        (0.84, 3.0, 0x1FFF_FFFF),
        (0.90, 1.0, 0x33FF_FFFF),
    ] {
        game.native_fill(batch, [0.0, h * frac, w, thick], color);
    }
}

/// A click on the title screen. Returns whether the press was consumed:
/// in a takeover preset always (even off-button, so no invisible vanilla
/// button can fire); in the vanilla preset only on our wallpaper button,
/// everything else passes to vanilla untouched.
pub(super) fn click_title(
    game: &crate::game::Game<'_>,
    rect: [f32; 4],
    mouse: [f32; 2],
    button: i32,
) -> bool {
    let l = title_layout(rect[2], rect[3], title_dy());
    let on_wallpaper = inside(l.wallpaper, mouse);

    // The wallpaper button's gestures, in every preset including vanilla:
    // left-click (0) picks a photo from the PC (zenity, polled in
    // `frame`), right-click (1) cycles the presets.
    if on_wallpaper && button == 0 {
        STATE.with_borrow_mut(|st| st.title_pick_want = true);
        return true;
    }
    if on_wallpaper && button == 1 {
        cycle_wallpaper(game);
        return true;
    }

    if !title_takeover() {
        return false;
    }

    if button == 0 {
        if inside(l.single, mouse) {
            queue_title_action(TitleAction::Singleplayer);
        } else if inside(l.multi, mouse) {
            let enabled = game.title.as_ref().map_or(true, |t| t.allows_multiplayer);
            if enabled {
                queue_title_action(TitleAction::Multiplayer);
            }
        } else if inside(l.options, mouse) {
            queue_title_action(TitleAction::Options);
        } else if inside(l.quit, mouse) {
            queue_title_action(TitleAction::Quit);
        }
    }
    true
}

fn queue_title_action(action: TitleAction) {
    STATE.with_borrow_mut(|st| st.pending_title = Some(action));
}

fn cycle_wallpaper(game: &crate::game::Game<'_>) {
    // Rescan at click time: a photo dropped into the folder since the
    // startup scan joins the cycle immediately. Custom is skipped while
    // the folder has no photo. A picked file that still exists is kept
    // (the `title_wall_scan_frame` rule) — never clobbered by whichever
    // file sorts first.
    let current_custom = STATE.with_borrow(|st| st.title_wall_custom.clone());
    let custom = match &current_custom {
        Some(cur) if resolve_wallpaper_path(game, cur).is_file() => Some(cur.clone()),
        _ => scan_title_wallpaper(game),
    };
    STATE.with_borrow_mut(|st| {
        st.title_wall_scanned = true;
        st.title_wall_custom = custom.clone();
    });
    let mut s = current();
    let mut next = (s.title_wall + 1) % 7;
    if next == TITLE_WALL_CUSTOM && custom.is_none() {
        next = TITLE_WALL_VANILLA;
    }
    s.title_wall = next;
    commit(game, s);
    let name = wall_name(next, &custom);
    let toast = format!("{}: {name}", tr(current().language == 1, "Wallpaper", "Обои"));
    STATE.with_borrow_mut(|st| {
        st.toast = Some((toast, 2.2));
    });
}

/// A preset's toast name; the custom preset names its file, middle-
/// ellipsised to fit the toast chip.
fn wall_name(wall: u8, custom: &Option<String>) -> String {
    let names = if current().language == 1 {
        &TITLE_WALL_NAMES_RU
    } else {
        &TITLE_WALL_NAMES
    };
    if wall != TITLE_WALL_CUSTOM {
        return names[wall as usize].to_owned();
    }
    let Some(name) = custom else {
        return names[wall as usize].to_owned();
    };
    let chars: Vec<char> = name.chars().collect();
    let shown: String = if chars.len() > 22 {
        let head: String = chars[..8].iter().collect();
        let tail: String = chars[chars.len() - 8..].iter().collect();
        format!("{head}...{tail}")
    } else {
        name.clone()
    };
    format!("{} ({shown})", tr(current().language == 1, "Custom", "Свой"))
}
