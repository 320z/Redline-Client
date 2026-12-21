// Redline HUD logic: the world readout and the full-screen HUD editor.
//
// Plain `//` and not `//!`: horizon-mixins rejects a module source that opens
// with a file attribute, and a `//!` doc comment is one.

use super::redline::{BADGE, BAR_OFF, BAR_ON, CHIP, CHIP_ON, MEDIA_ENABLED, inside, target_fps};
use super::redline_platform::{
    STATE, commit, current, ensure, is_redline_tab_entry, local_player_uuid, save,
};
use super::redline_maplogic::pretty_biome;
use super::redline_waypoints::draw_waypoint_markers;
use super::redline_settings::{
    ARMOR_DUR_HUD_HOME, COORDS_HUD_HOME, MEDIA_HUD_HOME, OFFHAND_DUR_HUD_HOME, SPRINT_HUD_HOME,
    Settings, corner_positions, tr,
};
use super::redline_theme::*;
use super::redline_ui::*;

/// A label's grab box in the full-screen canvas. The canvas *is* the screen:
/// what you drag here is where the label lands in game. The handle is as
/// tall as a world HUD line travels (`HUD_LINE_H`), so the canvas and the
/// world share one span.
pub(super) const HUD_HANDLE_H: f32 = HUD_LINE_H;

pub(super) fn hud_ms_line(game: &crate::game::Game<'_>, s: &Settings) -> String {
    let line = readout(game, s);
    if line.is_empty() {
        "0.0 ms".to_owned()
    } else {
        line
    }
}

/// Labels in the editor: FPS, 1% low, frame time, sprint, coordinates,
/// media. Their toggles live on the FPS/Media/Coordinates pages now, so
/// the canvas itself carries only Reset/Done floating chips.
const EDIT_ELEMENTS: usize = if MEDIA_ENABLED { 8 } else { 7 };

/// The media label's editor slot, or a slot no real element holds when
/// the module is built out — so the durability slots keep the indices
/// after it either way (armor 6, off-hand 7 in a personal build).
pub(super) const EDIT_MEDIA: usize = if MEDIA_ENABLED { 5 } else { usize::MAX };
/// The armor durability slots' editor slot.
pub(super) const EDIT_ARMOR: usize = if MEDIA_ENABLED { 6 } else { 5 };
/// The off-hand durability slot's editor slot.
pub(super) const EDIT_OFFHAND: usize = EDIT_ARMOR + 1;

/// One durability slot cell, GUI pixels: a 16 px item icon at its
/// top-left and the remaining-durability number right of it.
const DURABILITY_CELL_W: f32 = 40.0;
const DURABILITY_CELL_H: f32 = 22.0;
const DURABILITY_ICON_SIZE: f32 = 16.0;
const DURABILITY_ICON_DX: f32 = 3.0;
const DURABILITY_ICON_DY: f32 = 3.0;
/// Where the number starts: right of the icon, on its baseline row.
const DURABILITY_TEXT_DX: f32 = 22.0;
const DURABILITY_TEXT_DY: f32 = 7.0;
/// The vanilla hotbar strip the held-item number sits over: its width,
/// one slot's pitch, and how far above the strip the number floats.
const HOTBAR_W: f32 = 182.0;
const HOTBAR_SLOT_PITCH: f32 = 20.0;
const HOTBAR_H: f32 = 22.0;
const ITEM_DURABILITY_LIFT: f32 = 11.0;

pub(super) struct EditUi {
    pub(super) labels: [[f32; 4]; EDIT_ELEMENTS],
    reset: [f32; 4],
    done: [f32; 4],
}

/// The coordinates line: the enabled axes at block position, parts joined by
/// two spaces, and the biome appended as `/  Name` when it is shown. Empty
/// when nothing is enabled — the caller draws nothing then.
pub(super) fn coords_line(game: &crate::game::Game<'_>, s: &Settings) -> String {
    let Some(player) = game.native_player() else {
        return String::new();
    };
    let (x, y, z) = (
        player.x.floor() as i32,
        player.y.floor() as i32,
        player.z.floor() as i32,
    );
    let mut parts: Vec<String> = Vec::new();
    if s.coords_x {
        parts.push(format!("X {x}"));
    }
    if s.coords_y {
        parts.push(format!("Y {y}"));
    }
    if s.coords_z {
        parts.push(format!("Z {z}"));
    }
    if s.coords_biome {
        let biome = game
            .native_client_level()
            .and_then(|level| game.level_client_biome(level, [x, y, z]))
            .map(|name| pretty_biome(&name))
            .unwrap_or_else(|| tr(current().language == 1, "Unknown", "Неизвестно").to_owned());
        parts.push(format!("/  {biome}"));
    }
    parts.join("  ")
}

/// The media line: artist and title of what the poll last saw playing,
/// the player standing in for a missing title. Empty when nobody is
/// playing (or nothing is known yet) — the caller draws nothing then.
fn media_line() -> String {
    if !MEDIA_ENABLED {
        return String::new();
    }
    STATE.with_borrow(|st| {
        let Some(now) = st.media_now.as_ref() else {
            return String::new();
        };
        if now.player.is_empty() || (now.title.is_empty() && now.artist.is_empty()) {
            return String::new();
        }
        let title = if now.title.is_empty() {
            now.player.as_str()
        } else {
            now.title.as_str()
        };
        if now.artist.is_empty() {
            title.to_owned()
        } else {
            format!("{} - {}", now.artist, title)
        }
    })
}

/// The sprint label's text, which the editor shows before you place it.
fn sprint_line() -> &'static str {
    if STATE.with_borrow(|st| st.sprint_on) {
        tr(current().language == 1, "Sprinting toggled", "Спринт включён")
    } else {
        tr(current().language == 1, "Sprint untoggled", "Спринт выключен")
    }
}

/// A stack's remaining durability and its capacity, when the stack can
/// take damage at all: a non-damageable or unbreakable stack has no
/// number to show, and an undamaged one still reports its full capacity
/// (unlike the advanced-tooltip line, which hides until damage is taken).
pub(super) fn durability_of(
    game: &crate::game::Game<'_>,
    stack: &crate::items::ItemStack,
) -> Option<(i32, i32)> {
    let info = game.res.items().get(&stack.item);
    if !horizon_items::properties::damageable(|id| stack.carries_component(info, id)) {
        return None;
    }
    let max = stack.max_damage(info);
    if max <= 0 {
        return None;
    }
    let damage = stack.effective_damage(info).clamp(0, max);
    Some((max - damage, max))
}

/// The colour a remaining durability wears, as an opaque ARGB packed the
/// way `native_text` takes it (`0xFFRRGGBB`): vanilla's own damage-bar
/// hue, green through yellow to red as the remaining fraction falls.
fn durability_color(remaining: i32, max: i32) -> u32 {
    let health = (remaining as f32 / max as f32).clamp(0.0, 1.0);
    horizon_core::color::hsv_to_argb(health / 3.0, 1.0, 1.0, 0xFF)
}

/// The pixel span a run of durability slots occupies.
fn durability_slots_size(count: usize, vertical: bool) -> (f32, f32) {
    if vertical {
        (DURABILITY_CELL_W, DURABILITY_CELL_H * count as f32)
    } else {
        (DURABILITY_CELL_W * count as f32, DURABILITY_CELL_H)
    }
}

/// One durability slot cell per stack, left-to-right (head to feet for
/// armor) or top-to-bottom when vertical: the packed chip box, the item
/// itself when the slot holds one, and its remaining durability right
/// of the icon, coloured by what is left. An empty slot is the box
/// alone, so a bare strip still reads as hotbar slots.
fn draw_durability_slots(
    game: &crate::game::Game<'_>,
    batch: &mut crate::hud::HudBatch,
    slots: &[Option<crate::items::ItemStack>],
    x: f32,
    y: f32,
    vertical: bool,
    hot: bool,
) {
    for (i, slot) in slots.iter().enumerate() {
        let cell_x = if vertical {
            x
        } else {
            x + DURABILITY_CELL_W * i as f32
        };
        let cell_y = if vertical {
            y + DURABILITY_CELL_H * i as f32
        } else {
            y
        };
        nine_slice(
            game,
            batch,
            if hot { CHIP_ON } else { CHIP },
            CHIP_RADIUS,
            [cell_x, cell_y, DURABILITY_CELL_W, DURABILITY_CELL_H],
        );
        let Some(stack) = slot.as_ref() else {
            continue;
        };
        let _ = game.native_item_stack(
            batch,
            stack,
            [cell_x + DURABILITY_ICON_DX, cell_y + DURABILITY_ICON_DY],
            DURABILITY_ICON_SIZE,
        );
        if let Some((remaining, max)) = durability_of(game, stack) {
            game.native_text(
                batch,
                &remaining.to_string(),
                [cell_x + DURABILITY_TEXT_DX, cell_y + DURABILITY_TEXT_DY],
                durability_color(remaining, max),
                true,
            );
        }
    }
}

/// The width a handle's text will actually occupy: its line's world face
/// when shown (FPS title+label, the label lines in `F_LABEL`, coordinates
/// in the bright `F_BODY`), the faint body strip when hidden — the
/// placeholder that keeps an off line grabbable. `draw_hud_canvas` draws
/// exactly this, so the handle never clips or overhangs its text.
fn handle_text_width(index: usize, line: &str, fps: u32, shown: bool) -> f32 {
    if !shown {
        return text_width(F_FAINT, line);
    }
    match index {
        0 => {
            text_width(F_TITLE, &fps.to_string()) + text_width(F_LABEL, " FPS")
        }
        4 => text_width(F_BODY, line),
        _ => text_width(F_LABEL, line),
    }
}

pub(super) fn edit_ui(
    width: f32,
    height: f32,
    s: &Settings,
    fps: u32,
    low: u32,
    ms: &str,
    coords: &str,
) -> EditUi {
    let media = media_line();
    let mut lines = vec![
        format!("{fps} FPS"),
        format!("1% {low}"),
        ms.to_owned(),
        sprint_line().to_owned(),
        // Nothing to show yet (every part off): a placeholder so the handle
        // still has a label to grab in the editor.
        if coords.is_empty() {
            "X 0  Y 0  Z 0".to_owned()
        } else {
            coords.to_owned()
        },
    ];
    let mut positions = vec![
        s.hud_fps,
        s.hud_low,
        s.hud_ms,
        s.sprint_hud_pos,
        s.hud_coords,
    ];
    // Which lines the world would draw now, in the canvas's terms: a handle
    // previews its line in the line's world face, and a hidden line becomes
    // a faint schematic placeholder (see `handle_text_width`).
    let mut shown = vec![
        s.fps,
        s.fps_low,
        s.perf_readout,
        s.sprint_hud,
        s.coords && !coords.is_empty(),
    ];
    if MEDIA_ENABLED {
        lines.push(if media.is_empty() {
            tr(current().language == 1, "No media playing", "Ничего не играет").to_owned()
        } else {
            media.clone()
        });
        positions.push(s.hud_media);
        shown.push(s.media && !media.is_empty());
    }
    // The durability slots carry no line text: their handles are the
    // slot cells themselves (see below), sized exactly as the world
    // draws them, so the strings here are never measured or drawn.
    lines.push(tr(current().language == 1, "Armor", "Броня").to_owned());
    lines.push(tr(current().language == 1, "Offhand", "Вторая рука").to_owned());
    positions.push(s.hud_armor_dur);
    positions.push(s.hud_offhand_dur);
    shown.push(s.durability && s.durability_armor);
    shown.push(s.durability && s.durability_offhand);
    let mut labels = [[0.0; 4]; EDIT_ELEMENTS];
    // While an element is being dragged, its live float percent (see
    // `Fx.hud_drag_pos`) replaces the stored integer percent so the
    // handle tracks the pointer continuously instead of stepping.
    let (drag_idx, drag_pos) =
        STATE.with_borrow(|st| (st.fx.hud_drag, st.fx.hud_drag_pos));
    for i in 0..EDIT_ELEMENTS {
        let (w, h) = if i == EDIT_ARMOR {
            durability_slots_size(4, s.durability_armor_vertical)
        } else if i == EDIT_OFFHAND {
            durability_slots_size(1, false)
        } else {
            (
                handle_text_width(i, &lines[i], fps, shown[i]) + HUD_EDITOR_HANDLE_PAD_X * 2.0,
                HUD_HANDLE_H,
            )
        };
        labels[i] = if drag_idx == Some(i) && let Some((fx, fy)) = drag_pos {
            [
                hud_at_f(width, w, fx),
                hud_at_f(height, h, fy),
                w,
                h,
            ]
        } else {
            [
                hud_at(width, w, positions[i][0]),
                hud_at(height, h, positions[i][1]),
                w,
                h,
            ]
        };
    }

    // No bar any more: Reset floats at the bottom-left, Done at the
    // bottom-right — raised 26px clear of the bottom edge strip the
    // world readout and durability readouts occupy.
    let chip_y = height - PAD - HUD_EDITOR_CHIP_H - 26.0;
    let reset = [PAD, chip_y, HUD_EDITOR_RESET_W, HUD_EDITOR_CHIP_H];
    let done = [
        width - PAD - HUD_EDITOR_DONE_W,
        chip_y,
        HUD_EDITOR_DONE_W,
        HUD_EDITOR_CHIP_H,
    ];
    EditUi { labels, reset, done }
}

/// The menu is gone: the world, dimmed, with the labels laid out at their real
/// positions and Reset/Done chips floating at the bottom corners.
pub(super) fn draw_hud_canvas(
    game: &crate::game::Game<'_>,
    batch: &mut crate::hud::HudBatch,
    settings: &Settings,
    mouse: [f32; 2],
) {
    let (fps, _, low) = game.native_frame_rate();
    let ms = hud_ms_line(game, settings);
    let coords = coords_line(game, settings);
    let ui = edit_ui(batch.width, batch.height, settings, fps, low, &ms, &coords);
    let media = media_line();
    let mut lines = vec![
        format!("{fps} FPS"),
        format!("1% {low}"),
        ms,
        sprint_line().to_owned(),
        if coords.is_empty() {
            "X 0  Y 0  Z 0".to_owned()
        } else {
            coords.clone()
        },
    ];
    let mut shown = vec![
        settings.fps,
        settings.fps_low,
        settings.perf_readout,
        settings.sprint_hud,
        settings.coords && !coords.is_empty(),
    ];
    if MEDIA_ENABLED {
        lines.push(if media.is_empty() {
            tr(current().language == 1, "No media playing", "Ничего не играет").to_owned()
        } else {
            media.clone()
        });
        shown.push(settings.media && !media.is_empty());
    }
    lines.push(tr(current().language == 1, "Armor", "Броня").to_owned());
    lines.push(tr(current().language == 1, "Offhand", "Вторая рука").to_owned());
    shown.push(settings.durability && settings.durability_armor);
    shown.push(settings.durability && settings.durability_offhand);

    let title = tr(current().language == 1, "HUD LAYOUT", "РАСПОЛОЖЕНИЕ HUD");
    text(
        game,
        batch,
        F_TITLE,
        title,
        (batch.width - text_width(F_TITLE, title)) * 0.5,
        HUD_EDITOR_TITLE_DY,
    );
    let hint = tr(current().language == 1, "Drag a label anywhere. Click armor to flip it horizontal/vertical.", "Перетаскивайте подписи. Клик по броне — ориентация.");
    text(
        game,
        batch,
        F_DIM,
        hint,
        (batch.width - text_width(F_DIM, hint)) * 0.5,
        HUD_EDITOR_HINT_DY,
    );

    nine_slice(
        game,
        batch,
        if inside(ui.reset, mouse) { CHIP_ON } else { CHIP },
        CHIP_RADIUS,
        ui.reset,
    );
    chip_text(game, batch, F_BODY, tr(current().language == 1, "Reset", "Сброс"), ui.reset);
    // Done is the primary action: BAR_OFF base with BAR_ON
    // brightening on hover, matching the modal/page primaries.
    nine_slice(game, batch, BAR_OFF, 6.0, ui.done);
    nine_slice_t(
        game,
        batch,
        BAR_ON,
        6.0,
        ui.done,
        Some(with_alpha(
            0xFFFF_FFFF,
            if inside(ui.done, mouse) { 1.0 } else { 0.82 },
        )),
    );
    chip_text(game, batch, F_BODY, tr(current().language == 1, "Done", "Готово"), ui.done);

    // The labels come last so one that sits low, over a corner chip, stays
    // readable and grabbable while the chips are on screen.
    let drag = STATE.with_borrow(|st| st.fx.hud_drag);
    for i in 0..EDIT_ELEMENTS {
        let hot = drag == Some(i) || inside(ui.labels[i], mouse);
        // The durability handles are the slot cells themselves, drawn
        // exactly as the world draws them (pieces and all) whether the
        // readout is on or not, so they can be placed before it is.
        if i == EDIT_ARMOR {
            draw_durability_slots(
                game,
                batch,
                &game.armor,
                ui.labels[i][0],
                ui.labels[i][1],
                settings.durability_armor_vertical,
                hot,
            );
            continue;
        }
        if i == EDIT_OFFHAND {
            draw_durability_slots(
                game,
                batch,
                &[game.offhand.clone()],
                ui.labels[i][0],
                ui.labels[i][1],
                false,
                hot,
            );
            continue;
        }
        // Flat CHIP surfaces (the CARD gradient zebra-stripes at
        // 18px handle height), sliced as capsules at half height.
        nine_slice(
            game,
            batch,
            if hot { CHIP_ON } else { CHIP },
            HUD_LINE_H * 0.5,
            ui.labels[i],
        );
        let x = ui.labels[i][0] + HUD_EDITOR_HANDLE_PAD_X;
        let base = ui.labels[i][1] + HUD_BASELINE_DY;
        if !shown[i] {
            text(game, batch, F_FAINT, &lines[i], x, base);
        } else if i == 0 {
            // The world FPS line, as drawn: title count, label suffix.
            let count = fps.to_string();
            let w = text(game, batch, F_TITLE, &count, x, base);
            text(
                game,
                batch,
                F_LABEL,
                " FPS",
                x + w,
                ui.labels[i][1] + HUD_FPS_SUFFIX_DY,
            );
        } else if i == 4 {
            text(game, batch, F_BODY, &lines[i], x, base);
        } else {
            text(game, batch, F_LABEL, &lines[i], x, base);
        }
    }
}

pub(super) fn editing() -> bool {
    STATE.with_borrow(|st| st.fx.edit)
}

/// Clicks in the full-screen canvas, in the same order things are drawn.
pub(super) fn edit_click(game: &crate::game::Game<'_>, rect: [f32; 4], mouse: [f32; 2]) {
    let s = current();
    let (fps, _, low) = game.native_frame_rate();
    let ui = edit_ui(
        rect[2],
        rect[3],
        &s,
        fps,
        low,
        &hud_ms_line(game, &s),
        &coords_line(game, &s),
    );

    for i in (0..EDIT_ELEMENTS).rev() {
        if inside(ui.labels[i], mouse) {
            let grab = [
                mouse[0] - ui.labels[i][0],
                mouse[1] - ui.labels[i][1],
            ];
            STATE.with_borrow_mut(|st| {
                st.fx.hud_drag = Some(i);
                st.fx.hud_drag_grab = Some(grab);
                // Remembered so the release can tell a click on this
                // element from a drag of it (see `release` in redline.rs).
                st.fx.hud_press = Some(mouse);
            });
            return;
        }
    }
    if inside(ui.done, mouse) {
        STATE.with_borrow_mut(|st| st.fx.edit = false);
        save(game, &s);
        return;
    }
    if inside(ui.reset, mouse) {
        let mut s = s;
        let (fps, low, ms) = corner_positions(0);
        s.hud_fps = fps;
        s.hud_low = low;
        s.hud_ms = ms;
        s.sprint_hud_pos = SPRINT_HUD_HOME;
        s.hud_coords = COORDS_HUD_HOME;
        s.hud_media = MEDIA_HUD_HOME;
        s.hud_armor_dur = ARMOR_DUR_HUD_HOME;
        s.hud_offhand_dur = OFFHAND_DUR_HUD_HOME;
        commit(game, s);
    }
}

pub(super) fn draw_hud(
    game: &crate::game::Game<'_>,
    batch: &mut crate::hud::HudBatch,
    gui_hidden: bool,
) {
    ensure(game);
    let settings = current();
    // Hidden whenever any in-game screen is open (ESC/pause, inventory,
    // containers, chat, death…): `playing()` is exactly "screen ==
    // Playing with nothing over the world". The Edit HUD canvas is a
    // separate path (`draw_hud_canvas` via `draw_menu`), unaffected.
    if gui_hidden
        || game.native_player().is_none()
        || game.mod_screen().is_some()
        || (!editing() && !game.playing())
    {
        return;
    }
    // Waypoint pins belong over the world, not over game menus: inventory,
    // chat, pause and the death screen all drop `playing`.
    if game.playing() {
        draw_waypoint_markers(game, batch, &settings);
        // After Horizon's tab list (this pass is gui_render_post):
        // badges land on top of its rows.
        draw_tab_badges(game, batch);
    }
    let sprint_hud = settings.sprint && settings.sprint_hud;
    let coords = if settings.coords {
        coords_line(game, &settings)
    } else {
        String::new()
    };
    let media = if MEDIA_ENABLED && settings.media {
        media_line()
    } else {
        String::new()
    };
    let durability_shown = settings.durability
        && (settings.durability_armor
            || settings.durability_offhand
            || settings.durability_item);
    if !settings.fps
        && !settings.fps_low
        && !settings.perf_readout
        && !sprint_hud
        && coords.is_empty()
        && media.is_empty()
        && !durability_shown
    {
        return;
    }
    let (fps, _, low) = game.native_frame_rate();
    let count = fps.to_string();
    let count_w = text_width(F_TITLE, &count);
    let wide = count_w + text_width(F_LABEL, " FPS");
    let (width, height) = (batch.width, batch.height);

    if settings.fps {
        let x = hud_at(width, wide, settings.hud_fps[0]);
        let y = hud_at(height, HUD_LINE_H, settings.hud_fps[1]);
        text(game, batch, F_TITLE, &count, x, y + HUD_BASELINE_DY);
        text(
            game,
            batch,
            F_LABEL,
            " FPS",
            x + count_w,
            y + HUD_FPS_SUFFIX_DY,
        );
    }
    if settings.fps_low {
        let line = format!("1% {}", low);
        let x = hud_at(width, text_width(F_LABEL, &line), settings.hud_low[0]);
        let y = hud_at(height, HUD_LINE_H, settings.hud_low[1]);
        text(game, batch, F_LABEL, &line, x, y + HUD_BASELINE_DY);
    }
    // Suppressed while editing: the editor canvas owns the corners
    // (and Done no longer sits on top of this line).
    if settings.perf_readout && !editing() {
        let line = readout(game, &settings);
        if !line.is_empty() {
            let x = hud_at(width, text_width(F_LABEL, &line), settings.hud_ms[0]);
            let y = hud_at(height, HUD_LINE_H, settings.hud_ms[1]);
            text(game, batch, F_LABEL, &line, x, y + HUD_BASELINE_DY);
        }
    }
    if sprint_hud {
        let on = STATE.with_borrow(|st| st.sprint_on);
        let line = if on {
            tr(current().language == 1, "Sprinting toggled", "Спринт включён")
        } else {
            tr(current().language == 1, "Sprint untoggled", "Спринт выключен")
        };
        // Label face, measured and drawn in the same face (the span was
        // already the label width; the brighter body strips it used to be
        // drawn in overhung that span). On/off reads from the words.
        let x = hud_at(
            width,
            text_width(F_LABEL, line),
            settings.sprint_hud_pos[0],
        );
        let y = hud_at(height, HUD_LINE_H, settings.sprint_hud_pos[1]);
        text(game, batch, F_LABEL, line, x, y + HUD_BASELINE_DY);
    }
    if !coords.is_empty() {
        // Primary bright face, not the label face: the line sits over the
        // bright sky as often as over the ground, and the label face washed
        // out there. A faint strip one pixel down-right first keeps the
        // white letters readable against pale sky, where a bare white
        // line on its own nearly disappears.
        let x = hud_at(width, text_width(F_BODY, &coords), settings.hud_coords[0]);
        let y = hud_at(height, HUD_LINE_H, settings.hud_coords[1]);
        text(
            game,
            batch,
            F_FAINT,
            &coords,
            x + HUD_COORDS_SHADOW_DX,
            y + HUD_BASELINE_DY + HUD_COORDS_SHADOW_DY,
        );
        text(game, batch, F_BODY, &coords, x, y + HUD_BASELINE_DY);
    }
    if !media.is_empty() {
        let x = hud_at(width, text_width(F_LABEL, &media), settings.hud_media[0]);
        let y = hud_at(height, HUD_LINE_H, settings.hud_media[1]);
        text(game, batch, F_LABEL, &media, x, y + HUD_BASELINE_DY);
    }
    if settings.durability && settings.durability_armor {
        let vertical = settings.durability_armor_vertical;
        let (w, h) = durability_slots_size(4, vertical);
        let x = hud_at(width, w, settings.hud_armor_dur[0]);
        let y = hud_at(height, h, settings.hud_armor_dur[1]);
        draw_durability_slots(game, batch, &game.armor, x, y, vertical, false);
    }
    if settings.durability && settings.durability_offhand {
        let (w, h) = durability_slots_size(1, false);
        let x = hud_at(width, w, settings.hud_offhand_dur[0]);
        let y = hud_at(height, h, settings.hud_offhand_dur[1]);
        draw_durability_slots(
            game,
            batch,
            &[game.offhand.clone()],
            x,
            y,
            false,
            false,
        );
    }
    if settings.durability && settings.durability_item && game.playing() {
        if let Some(stack) = game
            .inventory
            .get(game.selected)
            .and_then(|held| held.as_ref())
        {
            if let Some((remaining, max)) = durability_of(game, stack) {
                let label = remaining.to_string();
                let label_w = game.gui.atlas.font.width(&label);
                let centre_x = width * 0.5 - HOTBAR_W * 0.5
                    + HOTBAR_SLOT_PITCH * game.selected as f32
                    + HOTBAR_SLOT_PITCH * 0.5;
                game.native_text(
                    batch,
                    &label,
                    [
                        centre_x - label_w * 0.5,
                        height - HOTBAR_H - ITEM_DURABILITY_LIFT,
                    ],
                    durability_color(remaining, max),
                    true,
                );
            }
        }
    }
}

/// A stored percentage is where the element's top-left sits within the space
/// it can actually move in — the same fraction the editor's preview shows.
fn hud_at(viewport: f32, span: f32, percent: u8) -> f32 {
    (viewport - span).max(0.0) * f32::from(percent) / 100.0
}

/// Float-percent twin of `hud_at`, for the live drag position (stored
/// percents are integers and step ~1% of travel per frame of motion).
fn hud_at_f(viewport: f32, span: f32, percent: f32) -> f32 {
    (viewport - span).max(0.0) * percent / 100.0
}

/// "16.7 ms  GPU  auto 84%": what a frame costs, what is in the way, and how
/// much of the screen the adaptive resolution is spending to hold the target.
fn readout(game: &crate::game::Game<'_>, settings: &Settings) -> String {
    let ms = game
        .native_client_frame_stats()
        .and_then(|s| s.frame_time_ns)
        .map_or(0.0, |ns| ns as f32 / 1e6);
    if ms <= 0.0 {
        return String::new();
    }
    let mut line = format!("{ms:.1} ms");
    let gpu = game.gpu_utilization;
    if gpu > 90.0 {
        line.push_str("  GPU");
    } else if gpu > 0.0 && gpu < 60.0 {
        line.push_str("  CPU");
    }
    if target_fps(settings.perf_target).is_some() {
        let factor = STATE.with_borrow(|st| st.auto.factor);
        // Only worth saying while the adaptive resolution is holding back.
        if factor < 0.995 {
            let percent = (game.settings.horizon.resolution_scale as f32 * factor).round();
            line.push_str(&format!("  {} {percent:.0}%", tr(settings.language == 1, "auto", "авто")));
        }
    }
    line
}

/// Coral `R` badges beside Redline users' tab-list entries, drawn
/// from `draw_hud` (gui_render_post runs after Horizon paints the
/// list; a RETURN mixin on `draw_tab_list` itself is refused by the
/// patcher over macro inputs in that body). Geometry replicates
/// `tab_list::layout` (pinned build):
/// 9px row pitch, 5px column gutter, head+name+score slot widths —
/// minus the score-objective width, which only shifts columns when a
/// `list` objective is actually displayed. The 9×9 badge sits right
/// of the entry's name (exactly one row pitch tall: the 8px band
/// plus its 1px gap), clamped clear of the ping bars.
pub(super) fn draw_tab_badges(game: &crate::game::Game<'_>, batch: &mut crate::hud::HudBatch) {
    if !STATE.with_borrow(|st| st.fx.tab_held) {
        return;
    }
    //entries + their order, mirroring draw_tab_list's two sources.
    // `head` is the 9px face width when heads are shown: always in
    // integrated worlds, otherwise iff entries carry skins (online
    // sessions fill them from profiles; offline servers leave them
    // empty — assuming 9 there misplaces every column by ~5px).
    let (players, head) = match game.remote.as_ref() {
        Some(remote) => {
            let players = remote.listed_tab_players();
            let head = if players.iter().any(|p| !p.skin.is_empty()) { 9 } else { 0 };
            (players, head)
        }
        None => {
            let uuid = local_player_uuid(game);
            if uuid == 0 {
                return;
            }
            let name = STATE
                .with_borrow(|st| st.title_name.clone())
                .unwrap_or_else(|| tr(current().language == 1, "Player", "Игрок").to_owned());
            (vec![horizon_client::tab_list::TabPlayer::new(uuid, name)], 9)
        }
    };
    if players.is_empty() {
        return;
    }
    let board = &game.score.board;
    let sorted = horizon_client::tab_list::sorted_players(&players, board);
    let font = &game.gui.atlas.font;
    let width_of = |p: &&horizon_client::tab_list::TabPlayer| {
        font.width_text(&horizon_client::tab_list::name_for_display(*p, board).resolve_legacy())
            as i32
    };
    let widths: Vec<i32> = sorted.iter().map(&width_of).collect();
    let max_name = widths.iter().copied().max().unwrap_or(0);
    let sw = batch.width as i32;
    const MAX_ROWS: i32 = 20;
    let slots = sorted.len() as i32;
    let mut rows = slots;
    let mut cols = 1;
    while rows > MAX_ROWS {
        cols += 1;
        rows = (slots + cols - 1) / cols;
    }
    let slot_width = (cols * (head + max_name + 13)).min(sw - 50) / cols;
    let xxo = sw / 2 - (slot_width * cols + (cols - 1) * 5) / 2;
    let mut yyo = 10;
    // Header lines push the entry band down (footer doesn't affect it).
    if let Some(header) = game.tab_list.header.as_ref() {
        let lines = font.split_lines(&header.resolve_legacy(), (sw - 50) as f32);
        yyo += lines.len() as i32 * 9 + 1;
    }
    for (n, p) in sorted.iter().enumerate() {
        if !is_redline_tab_entry(game, p.uuid, &p.name) {
            continue;
        }
        let n = n as i32;
        let (col, row) = (n / rows, n % rows);
        let xo = xxo + col * slot_width + col * 5;
        let yo = yyo + row * 9;
        // Standalone cursive logo right after the name (no pill
        // background — a solid block reads as a flag): the bake's
        // real script `R` (S3 strip) sprite-fitted into 9×8, coral
        // tint, with a 1px dark drop shadow copy beneath for contrast
        // on any name color. Row geometry: the entry band is 8px
        // tall on a 9px pitch, so the glyph at yo..yo+8 sits strictly
        // inside the band. Always drawn: clamped to end before the
        // ping bars (slot's last 11px) even on narrow columns, where
        // it may sit tight against the name's last glyph.
        let name_x = xo + head;
        let name_w = widths[n as usize];
        let ping_x = xo + slot_width - 11;
        let mut bx = name_x + name_w + 3;
        if bx + 9 > ping_x - 2 {
            bx = ping_x - 2 - 9;
        }
        let dst = [bx as f32, yo as f32, 9.0, 8.0];
        draw_glyph_fit(
            game,
            batch,
            F_SCRIPT,
            'R',
            [dst[0] + 1.0, dst[1] + 1.0, dst[2], dst[3]],
            Some(0x8000_0000),
        );
        draw_glyph_fit(game, batch, F_SCRIPT, 'R', dst, Some(0xFFD8_514C));
    }
}
