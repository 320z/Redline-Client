// Redline menu logic: the panel, its module pages, and the waypoint
// create/manage windows.
//
// Plain `//` and not `//!`: horizon-mixins rejects a module source that opens
// with a file attribute, and a `//!` doc comment is one.

use super::redline::{
    BADGE, BAR_OFF, BAR_ON, CAPE_ACTIONS, CAPE_ACTIONS_RU, CAPE_LUNAR_ACTIONS, CAPE_LUNAR_ACTIONS_RU, CARD, CARD_HOT, CARD_ON, CATEGORIES,
    CHIP,
    CHIP_ON, GLASS,
    ENTITY_NAMES, ENTITY_VALUES, FIELD, HITBOX_COLOR_NAMES, HITBOX_COLOR_NAMES_RU, ID, I_BACK,
    I_CLOSE, I_GEAR, I_SEARCH, KEYS, KEY_FREECAM, KEY_HITBOX, KEY_MAP, KEY_MEDIA_NEXT,
    KEY_MEDIA_PLAY_PAUSE, KEY_MEDIA_PREV, KEY_MEDIA_STOP, KEY_SPRINT, KEY_WP_ADD, KEY_WP_LIST,
    KEY_WP_SHOW,
    FREECAM_ENABLED, MEDIA_ENABLED, PRESET_NAMES, PRESET_NAMES_RU, SHADOW, TARGET_NAMES, THUMB,
    UPSCALE_NAMES, UPSCALE_NAMES_RU, VERSION, View,
    TEXT_CHORD_MASK, active_modules,
    WEATHER_NAMES, WEATHER_NAMES_RU, WP_COLORS, WP_SYMBOLS, WP_SYMBOLS_RU, click_map, inside, piece,
    submit_create, target_fps, Category, Module,
};
use super::redline_platform::{
    CAPE_SPRITE, Field, Perf, STATE, Waypoint, cape_dir, cape_import_paste, cape_import_start,
    cape_preview_index, cape_preview_rect, commit, current, ease, ensure, save, scan_capes,
    tick_dt,
};
use super::redline_hudlogic::draw_hud_canvas;
use super::redline_maplogic::draw_map;
use super::redline_waypoints::{marker_color, marker_shape, surface_y, sync_waypoints};
use super::redline_settings::{
    CAPE_SPEED_MAX, CAPE_SPEED_MIN, FREECAM_SPEED_MAX, FREECAM_SPEED_MIN, FX_MAX, FX_MIN,
    HELD_MAX, HELD_MIN, HITBOX_MAX, HITBOX_MIN,
    SMALLEST_POP, WP_RANGE_MAX, WP_RANGE_MIN, Settings, plural_ru, tr,
};
use super::redline_theme::*;
use super::redline_ui::*;

use std::cell::Cell;

/// Waypoint pin icon cell (mirrors the private `I_PIN` in `redline.rs`;
/// the modal headers/empty state draw it directly).
const I_PIN: usize = 19;

thread_local! {
    /// True while a press holds the list's scrollbar thumb.
    static SCROLL_DRAG: Cell<bool> = Cell::new(false);
    /// Pointer offset inside the thumb when the drag started, so the
    /// thumb does not jump to the pointer on the first move.
    static SCROLL_GRAB_DY: Cell<f32> = Cell::new(0.0);
    /// Eased hover value for the currently-hovered options-page row
    /// (single slot: one row is hovered at a time), and its row key
    /// (`module.index() * ROWS_PER_MODULE + row`) so the fade-out
    /// stays on the row it belongs to when the pointer moves on.
    static PAGE_HOVER: Cell<f32> = Cell::new(0.0);
    static PAGE_HOVER_KEY: Cell<usize> = Cell::new(usize::MAX);
    /// Last `fx.time` the manage-list hover ease ran at (its draw has
    /// no `dt` parameter; `draw_menu` ticks the clock once per frame).
    static PAGE_HOVER_TIME: Cell<f32> = Cell::new(0.0);
}

/// One module card in the 3-column grid: the card rect plus its gear
/// (options-page) hit area and bottom state-bar rect, all laid out at
/// their fractional scroll position so draw, hover and click share
/// geometry.
struct Card {
    module: Module,
    rect: [f32; 4],
    gear: [f32; 4],
    bar: [f32; 4],
}

struct Layout {
    panel: [f32; 4],
    search: [f32; 4],
    close: [f32; 4],
    edit_hud: [f32; 4],
    /// The header's EN|RU language pill and its two clickable halves
    /// (left = EN, right = RU), laid out left of `edit_hud`.
    lang: [f32; 4],
    lang_en: [f32; 4],
    lang_ru: [f32; 4],
    back: [f32; 4],
    pills: Vec<(Category, [f32; 4])>,
    /// The cosmetic page's pill, far right: it is not a filter, so it
    /// does not join the category pills the list is filtered by.
    cape: [f32; 4],
    /// The Performance page's pill, immediately left of Cape
    /// (`Performance | Cape`): ditto, not a filter. Performance has
    /// its own tab instead of a grid card (see `visible`).
    perf_pill: [f32; 4],
    cards: Vec<Card>,
    /// The module list's clipped viewport (below the pills, above the
    /// footer) and how far it is scrolled within it.
    list_clip: [f32; 4],
    /// The eased display offset in rows (fractional, clamped to
    /// `0..scroll_max`): row geometry is laid out from this, so draw,
    /// hover and click all see the partially-scrolled positions.
    scroll: f32,
    /// The wheel/drag target in rows (fractional, clamped likewise):
    /// `scroll` eases toward it each frame in the draw path.
    scroll_target: f32,
    scroll_max: i32,
    /// Whole card rows that fit at full height, for the scrollbar
    /// thumb's size (the fractional layout also emits one partial row,
    /// which must not inflate the thumb).
    list_capacity: i32,
    list_total: usize,
}

/// How fast (per second) the list's display offset closes on its
/// target: `offset += diff * (1 - exp(-dt * SCROLL_EASE_RATE))`.
const SCROLL_EASE_RATE: f32 = 12.0;
/// Within this many rows of the target the offset snaps onto it, so a
/// settled list rests exactly on a row boundary instead of creeping.
const SCROLL_SNAP_ROWS: f32 = 0.005;

fn panel_rect(width: f32, height: f32) -> [f32; 4] {
    let w = PANEL_W.min(width - 24.0);
    let h = PANEL_H.min(height - 24.0);
    [((width - w) * 0.5).floor(), ((height - h) * 0.5).floor(), w, h]
}

fn visible(filter: Category, search: &str, ru: bool) -> Vec<Module> {
    let needle = search.trim().to_lowercase();
    active_modules()
        // Performance lives on its own top-right pill, not in the
        // grid: excluding it here leaves exactly 16 cards in
        // personal builds (6 rows of 3, the last holding one) and
        // keeps scroll/footer counts consistent.
        .filter(|m| *m != Module::Perf)
        .filter(|m| filter == Category::All || m.category() == filter)
        // Match the active language's title/hint *and* the other
        // language's: either script finds every module, whatever
        // keyboard layout produced the query (case-folding is
        // Unicode, so `ЗУМ` matches `зум`).
        .filter(|m| {
            needle.is_empty()
                || m.title_tr(ru).to_lowercase().contains(&needle)
                || m.title_tr(!ru).to_lowercase().contains(&needle)
                || m.hint_tr(ru).to_lowercase().contains(&needle)
                || m.hint_tr(!ru).to_lowercase().contains(&needle)
        })
        .collect()
}

/// The list layout as last drawn: no easing step, so hit-testing reads
/// the same geometry the player is looking at.
fn layout(width: f32, height: f32) -> Layout {
    layout_inner(width, height, None)
}

fn layout_inner(width: f32, height: f32, ease_dt: Option<f32>) -> Layout {
    let panel = panel_rect(width, height);
    let (filter, query, page, scroll_display, scroll_target_state, language) =
        STATE.with_borrow(|st| {
            (
                st.filter,
                st.search.clone(),
                st.page,
                st.menu_scroll_f,
                st.menu_scroll_target,
                st.settings.map_or(0, |s| s.language),
            )
        });
    let ru = language == 1;

    // Header controls share one height and sit on the top padding line,
    // so the wordmark, language pill, Edit HUD, search and close all
    // centre on the same row instead of each landing a pixel or two
    // off. The chain is right-anchored (close, search, Edit HUD, the
    // EN|RU pill); Edit HUD and both pill halves are measured from
    // their rendered labels, never fixed widths, so neither language
    // can overrun its neighbour. On a narrow panel the search field
    // shrinks toward SEARCH_MIN_W before the chain would reach the
    // wordmark at the left.
    let close = [
        panel[0] + panel[2] - PAD - HEADER_CONTROL_H,
        panel[1] + PAD,
        HEADER_CONTROL_H,
        HEADER_CONTROL_H,
    ];
    let edit_label = tr(ru, "Edit HUD", "Панель HUD");
    // Icon zone (icon at +8, 20px wide, 8px gap) + measured label +
    // right padding — the text draw offset in `draw_header` is +36.
    let edit_w = 36.0 + text_width(F_LABEL, edit_label) + 12.0;
    let lang_en_w = text_width(F_LABEL, "EN") + 16.0;
    let lang_ru_w = text_width(F_LABEL, "RU") + 16.0;
    let lang_w = lang_en_w + lang_ru_w;
    // The wordmark's right edge (script mark + version), mirroring
    // `draw_header`'s x = panel + PAD + 4 start.
    let wordmark_end = panel[0] + PAD + 4.0
        + text_width(F_SCRIPT, "Redline")
        + GAP
        + text_width(F_LABEL, VERSION);
    let mut search_w = SEARCH_W;
    let mut edit_x = close[0] - GAP - search_w - GAP - edit_w;
    let mut lang_x = edit_x - GAP - lang_w;
    if lang_x < wordmark_end + GAP {
        search_w = (search_w - (wordmark_end + GAP - lang_x)).max(SEARCH_MIN_W);
        edit_x = close[0] - GAP - search_w - GAP - edit_w;
        lang_x = edit_x - GAP - lang_w;
    }
    let search = [
        close[0] - GAP - search_w,
        panel[1] + PAD,
        search_w,
        HEADER_CONTROL_H,
    ];
    let edit_hud = [edit_x, search[1], edit_w, HEADER_CONTROL_H];
    let lang = [lang_x, search[1], lang_w, HEADER_CONTROL_H];
    let lang_en = [lang_x, search[1], lang_en_w, HEADER_CONTROL_H];
    let lang_ru = [lang_x + lang_en_w, search[1], lang_ru_w, HEADER_CONTROL_H];
    let body_top = panel[1] + HEADER_H;
    let list_top = body_top + PILL_ZONE_H + GAP;
    // The pills row belongs to the list view. On a module page it is
    // hidden and the back button sits just below the header, so the
    // page's vertical geometry (rows, cape preview) is preserved from
    // the rail composition. Horizontally the back button and page
    // content are full-width now (back at panel + PAD, previously
    // offset by the rail width), and category/Cape pills are
    // list-view only: switching from a page goes through Back first.
    let back = [
        panel[0] + PAD,
        if page.is_none() {
            list_top
        } else {
            body_top + GAP
        },
        HEADER_CONTROL_H,
        HEADER_CONTROL_H,
    ];

    // Category pills under the header, left-aligned; each pill's width
    // is its measured label plus symmetric padding (floored at
    // PILL_MIN_W so the selected pill's dot clears the centred label).
    // Labels centre in the full pill — active or not — so nothing jumps
    // when the sliding highlight arrives; only the highlight moves.
    let pill_w = |label: &str| (text_width(F_BODY, label) + PILL_PAD_X * 2.0).max(PILL_MIN_W);
    let pills_y = body_top + (PILL_ZONE_H - PILL_H) * 0.5;
    let mut pills = Vec::new();
    let mut pill_x = panel[0] + PAD;
    for c in CATEGORIES.iter() {
        let w = pill_w(c.label(ru));
        pills.push((*c, [pill_x, pills_y, w, PILL_H]));
        pill_x += w + GAP;
    }
    let cape_w = pill_w(Module::Cape.title_tr(ru));
    let cape = [
        panel[0] + panel[2] - PAD - cape_w,
        pills_y,
        cape_w,
        PILL_H,
    ];
    // Performance pill immediately left of Cape, measured the same
    // way, with the standard 8px GAP between them.
    let perf_w = pill_w(Module::Perf.title_tr(ru));
    let perf_pill = [cape[0] - GAP - perf_w, pills_y, perf_w, PILL_H];
    let mut cards = Vec::new();
    let list_x = panel[0] + PAD;
    let list_w = panel[2] - PAD * 2.0;
    let avail_h = panel[1] + panel[3] - FOOTER_H - GAP - list_top;
    let list_clip = [list_x, list_top, list_w, avail_h];
    let (mut scroll, mut scroll_target, mut scroll_max, mut list_total, mut list_capacity) =
        (0.0f32, 0.0f32, 0, 0usize, 0);
    // Computed once per layout: the cards below and the footer's
    // count both read this instead of re-filtering (and
    // re-lowercasing every title) more times per frame.
    let shown = visible(filter, &query, ru);
    list_total = shown.len();
    if page.is_none() {
        let intro = STATE.with_borrow(|st| st.fx.intro);
        let count = list_total as i32;
        // Full-height card rows, always: a grid that fits at full
        // height looks exactly as laid out; one that does not scrolls
        // instead of shrinking cards past readability. The scroll
        // offset is fractional in card rows: the wheel moves the
        // target, the display offset eases toward it (in this draw
        // path, once per frame), and cards are laid out at the
        // fractional position and emitted while they intersect the
        // list clip — the partial row at either edge is cut by the
        // clip at draw time, so draw, hover and click share the same
        // geometry and nothing paints over the footer.
        let stride = GRID_CARD_H + GRID_GAP;
        let capacity = (((avail_h + GRID_GAP) / stride).floor() as i32).max(1);
        list_capacity = capacity;
        let card_rows_total = (count + GRID_COLS as i32 - 1) / GRID_COLS as i32;
        scroll_max = (card_rows_total - list_capacity).max(0);
        let scroll_max_f = scroll_max as f32;
        // Ease the raw display offset toward the raw target. Raw (not
        // clamped) values are eased and kept, so a search that shrinks
        // the list clamps only the effective values below — clearing
        // the search returns to the pre-shrink position, as before.
        let mut display = scroll_display;
        if let Some(dt) = ease_dt {
            let diff = scroll_target_state - display;
            let eased = if diff.abs() < SCROLL_SNAP_ROWS {
                scroll_target_state
            } else {
                display + diff * (1.0 - (-dt * SCROLL_EASE_RATE).exp())
            };
            if eased != display {
                STATE.with_borrow_mut(|st| st.menu_scroll_f = eased);
                display = eased;
            }
        }
        scroll = display.clamp(0.0, scroll_max_f);
        scroll_target = scroll_target_state.clamp(0.0, scroll_max_f);
        let base = scroll.floor() as i32;
        let frac = scroll - base as f32;
        let list_bottom = list_top + avail_h;
        let cols = GRID_COLS as i32;
        let card_w = (list_w - (cols - 1) as f32 * GRID_GAP) / cols as f32;
        for (i, m) in shown.into_iter().enumerate() {
            // Card-row index relative to the scroll base, row-major.
            let vi = i as i32 / cols - base;
            if vi < 0 {
                continue;
            }
            let col = (i as i32 % cols) as f32;
            let x = list_x + col * (card_w + GRID_GAP);
            // Each card waits a little longer than the one before it.
            let t = ((intro - i as f32 * 0.015) / 0.55).clamp(0.0, 1.0);
            let rise = (1.0 - t) * (1.0 - t) * 10.0;
            // Shifted by the fractional offset along the card-row
            // pitch (card height + gap), so motion is continuous
            // across whole-row boundaries.
            let y = list_top + vi as f32 * stride - frac * stride + rise;
            if y >= list_bottom {
                break;
            }
            if y + GRID_CARD_H <= list_top {
                continue;
            }
            cards.push(Card {
                module: m,
                rect: [x, y, card_w, GRID_CARD_H],
                // Gear hit area: 24×24 inset 8px from the top-right.
                gear: [x + card_w - 8.0 - GEAR_BTN, y + 8.0, GEAR_BTN, GEAR_BTN],
                // Bottom state bar: inset 10px left/right, 22px tall,
                // its bottom edge 8px above the card's bottom.
                bar: [
                    x + 10.0,
                    y + GRID_CARD_H - 30.0,
                    card_w - 20.0,
                    22.0,
                ],
            });
        }
    }
    Layout {
        panel,
        search,
        close,
        edit_hud,
        lang,
        lang_en,
        lang_ru,
        back,
        pills,
        cape,
        perf_pill,
        cards,
        list_clip,
        scroll,
        scroll_target,
        scroll_max,
        list_capacity,
        list_total,
    }
}
struct CreateLayout {
    panel: [f32; 4],
    /// Offsets below are laid out for a 456 px panel and scaled on short
    /// screens; the hint and section labels use this to stay aligned.
    scale: f32,
    close: [f32; 4],
    name: [f32; 4],
    x: [f32; 4],
    y: [f32; 4],
    z: [f32; 4],
    beacon: [f32; 4],
    block: [f32; 4],
    colors: Vec<[f32; 4]>,
    symbols: Vec<[f32; 4]>,
    create: [f32; 4],
    cancel: [f32; 4],
}

const CREATE_PANEL_W: f32 = 440.0;

const CREATE_PANEL_H: f32 = 456.0;

const CREATE_PAD: f32 = 24.0;

fn create_layout(width: f32, height: f32) -> CreateLayout {
    let w = CREATE_PANEL_W.min(width - 24.0);
    let h = CREATE_PANEL_H.min(height - 24.0);
    let k = h / CREATE_PANEL_H;
    let panel = [((width - w) * 0.5).floor(), ((height - h) * 0.5).floor(), w, h];
    let y = |offset: f32| panel[1] + offset * k;
    let left = panel[0] + CREATE_PAD;
    let field_w = w - CREATE_PAD * 2.0;
    let close = [panel[0] + w - CREATE_PAD - 26.0, panel[1] + 18.0, 26.0, 26.0];
    let name = [left, y(104.0), field_w, 28.0];
    let third = (field_w - 24.0) / 3.0;
    let x = [left, y(154.0), third, 28.0];
    let y_field = [left + third + 12.0, y(154.0), third, 28.0];
    let z = [left + (third + 12.0) * 2.0, y(154.0), third, 28.0];
    // Two equal halves of one segmented control, spanning the fields above
    // so its right edge lines up with theirs instead of ending mid-panel.
    let marker_half = (field_w - 4.0) * 0.5;
    let beacon = [left, y(236.0), marker_half, 30.0];
    let block = [left + marker_half + 4.0, y(236.0), marker_half, 30.0];
    // Seven swatches in one compact row under their label, left-aligned
    // with the fields like every other row in the form.
    let diameter = 24.0;
    let gap = 14.0;
    let mut colors = Vec::new();
    for i in 0..WP_COLORS.len() {
        colors.push([
            left + i as f32 * (diameter + gap),
            y(290.0),
            diameter,
            diameter,
        ]);
    }
    // Five symbol tiles, evenly split, each with a live preview above its name.
    let symbol_gap = 6.0;
    let symbol_w = (field_w - symbol_gap * (WP_SYMBOLS.len() as f32 - 1.0))
        / WP_SYMBOLS.len() as f32;
    let mut symbols = Vec::new();
    for i in 0..WP_SYMBOLS.len() {
        symbols.push([
            left + i as f32 * (symbol_w + symbol_gap),
            y(338.0),
            symbol_w,
            46.0,
        ]);
    }
    let footer_y = panel[1] + h - CREATE_PAD - 32.0;
    let create = [panel[0] + w - CREATE_PAD - 112.0, footer_y, 112.0, 32.0];
    let cancel = [create[0] - 10.0 - 96.0, footer_y, 96.0, 32.0];
    CreateLayout {
        panel,
        scale: k,
        close,
        name,
        x,
        y: y_field,
        z,
        beacon,
        block,
        colors,
        symbols,
        create,
        cancel,
    }
}

fn draw_field(
    game: &crate::game::Game<'_>,
    batch: &mut crate::hud::HudBatch,
    rect: [f32; 4],
    value: &str,
    placeholder: &str,
    active: bool,
) {
    nine_slice(game, batch, if active { CHIP_ON } else { FIELD }, 8.0, rect);
    let baseline = rect[1] + 19.0;
    let shown = if value.is_empty() { placeholder } else { value };
    let face = if value.is_empty() { F_FAINT } else { F_BODY };
    let end = rect[0] + 11.0 + text(game, batch, face, shown, rect[0] + 11.0, baseline);
    if active && (STATE.with_borrow(|st| st.fx.time) * 1.8) % 1.0 < 0.55 {
        game.native_fill(batch, [end + 2.0, rect[1] + 7.0, 1.0, 14.0], 0xD8E9EDF2);
    }
}

fn draw_create(
    game: &crate::game::Game<'_>,
    batch: &mut crate::hud::HudBatch,
    mouse: [f32; 2],
) {
    let (width, height) = (batch.width, batch.height);
    game.native_fill(batch, [0.0, 0.0, width, height], MODAL_BACKDROP);
    let l = create_layout(width, height);
    nine_slice(game, batch, GLASS, PANEL_RADIUS, l.panel);
    STATE.with_borrow_mut(|st| {
        let dt = (st.fx.time - st.create.anim_clock).clamp(0.0, 0.1);
        st.create.anim_clock = st.fx.time;
        let target = if st.create.beacon { 0.0 } else { 1.0 };
        st.create.anim += (target - st.create.anim) * (1.0 - (-dt * 12.0).exp());
        if (target - st.create.anim).abs() < 0.002 {
            st.create.anim = target;
        }
    });
    let form = STATE.with_borrow(|st| st.create.clone());
    let ru = current().language == 1;
    let title = if form.editing.is_some() {
        tr(ru, "Edit Waypoint", "Изменить метку")
    } else {
        tr(ru, "New Waypoint", "Новая метка")
    };
    // Waypoint identity badge beside the title, matching the page
    // headers: dark-coral BADGE + bright pin icon.
    let header_x = l.panel[0] + CREATE_PAD;
    let badge_rect = [header_x, l.panel[1] + 14.0, 30.0, 30.0];
    nine_slice_t(game, batch, BADGE, 8.0, badge_rect, Some(0xDC5A_2428));
    icon(
        game,
        batch,
        true,
        I_PIN,
        badge_rect[0] + 5.0,
        badge_rect[1] + 5.0,
    );
    let title_x = header_x + 40.0;
    text(game, batch, F_TITLE, title, title_x, l.panel[1] + 38.0);
    text(
        game,
        batch,
        F_FAINT,
        if form.at_y.is_some() {
            tr(ru, "Your position is filled in.", "Ваша позиция уже указана.")
        } else if form.editing.is_some() {
            tr(ru, "Leave Y blank for surface height.", "Оставьте Y пустым — будет высота поверхности.")
        } else {
            tr(ru, "Surface height is filled in automatically.", "Высота поверхности подставится автоматически.")
        },
        title_x,
        l.panel[1] + 58.0,
    );
    let close_hot = inside(l.close, mouse);
    nine_slice(
        game,
        batch,
        if close_hot { CHIP_ON } else { CHIP },
        7.0,
        l.close,
    );
    icon_in(game, batch, close_hot, I_CLOSE, l.close);

    text(game, batch, F_LABEL, tr(ru, "Name", "Название"), l.name[0], l.name[1] - 8.0);
    draw_field(
        game,
        batch,
        l.name,
        &form.name,
        tr(ru, "Waypoint", "Метка"),
        form.field == Field::Name,
    );
    text(game, batch, F_LABEL, "X", l.x[0], l.x[1] - 8.0);
    text(game, batch, F_LABEL, "Y", l.y[0], l.y[1] - 8.0);
    text(game, batch, F_LABEL, "Z", l.z[0], l.z[1] - 8.0);
    draw_field(game, batch, l.x, &form.x, "0", form.field == Field::X);
    draw_field(game, batch, l.y, &form.y, tr(ru, "auto", "авто"), form.field == Field::Y);
    draw_field(game, batch, l.z, &form.z, "0", form.field == Field::Z);

    // The read-only surface hint under the coordinates, clear of the
    // fields — only while Y is still automatic (blank field, no
    // at-my-position Y captured): the Y field itself says the rest.
    let surface_baseline = l.x[1] + 48.0 * l.scale;
    if form.y.trim().is_empty() && form.at_y.is_none() {
        let y = form
            .x
            .trim()
            .parse::<i32>()
            .ok()
            .zip(form.z.trim().parse::<i32>().ok())
            .map(|(x, z)| surface_y(game, x, z));
        let surface_label = tr(ru, "Surface Y", "Поверхность Y");
        text(game, batch, F_LABEL, surface_label, l.x[0], surface_baseline);
        let value = match y {
            Some(y) => y.to_string(),
            None => tr(ru, "found when you create it", "узнаем при создании").to_owned(),
        };
        text(
            game,
            batch,
            F_FAINT,
            &value,
            l.x[0] + text_width(F_LABEL, surface_label) + 8.0,
            surface_baseline,
        );
    }

    text(game, batch, F_LABEL, tr(ru, "Marker", "Тип метки"), l.beacon[0], l.beacon[1] - 9.0);
    let mut preview = Waypoint {
        id: 0,
        name: String::new(),
        x: 0,
        y: 0,
        z: 0,
        color: form.color,
        symbol: 1,
        beacon: form.beacon,
        death: false,
    };
    // The selection highlight slides between the halves instead of cutting
    // over in one frame. `anim` eases 0 (Aurora) toward 1 (Block).
    for (rect, on) in [(l.beacon, form.beacon), (l.block, !form.beacon)] {
        let hot = inside(rect, mouse);
        nine_slice(
            game,
            batch,
            if on || hot { CHIP_ON } else { CHIP },
            7.0,
            rect,
        );
    }
    let slide_x = l.beacon[0] + (l.block[0] - l.beacon[0]) * form.anim;
    nine_slice(
        game,
        batch,
        CHIP_ON,
        7.0,
        [slide_x, l.beacon[1], l.beacon[2], l.beacon[3]],
    );
    // Crisp 2px coral underline on the sliding highlight, matching
    // the category pills and option-page segmented rows.
    game.native_fill(
        batch,
        [
            slide_x + 7.0,
            l.beacon[1] + l.beacon[3] - 4.0,
            (l.beacon[2] - 14.0).max(0.0),
            2.0,
        ],
        with_alpha(ACCENT_RICH_ARGB, 0.85),
    );
    for (rect, label, on) in [
        (l.beacon, tr(ru, "Aurora", "Сияние"), form.beacon),
        (l.block, tr(ru, "Block", "Блок"), !form.beacon),
    ] {
        let face = if on { F_BODY } else { F_FAINT };
        let text_w = text_width(face, label);
        text(
            game,
            batch,
            face,
            label,
            rect[0] + (rect[2] - text_w) * 0.5,
            rect[1] + 20.0,
        );
    }

    text(
        game,
        batch,
        F_LABEL,
        tr(ru, "Colour", "Цвет"),
        l.panel[0] + CREATE_PAD,
        l.panel[1] + 282.0 * l.scale,
    );
    for (i, rect) in l.colors.iter().enumerate() {
        let selected = usize::from(form.color) == i;
        let centre = [rect[0] + rect[2] * 0.5, rect[1] + rect[3] * 0.5];
        // Baked BADGE slices tinted to the swatch colour: a crisp
        // 22px rounded-square chip (white texels × exact ARGB tint),
        // with a slate-white 26px halo behind the selected one. No
        // runtime discs — they read as blurry blobs at this size.
        if selected {
            nine_slice_t(
                game,
                batch,
                BADGE,
                8.0,
                [centre[0] - 13.0, centre[1] - 13.0, 26.0, 26.0],
                Some(0x59FF_FFFF),
            );
        }
        nine_slice_t(
            game,
            batch,
            BADGE,
            8.0,
            [centre[0] - 11.0, centre[1] - 11.0, 22.0, 22.0],
            Some(WP_COLORS[i]),
        );
    }

    text(
        game,
        batch,
        F_LABEL,
        tr(ru, "Symbol", "Символ"),
        l.panel[0] + CREATE_PAD,
        l.panel[1] + 330.0 * l.scale,
    );
    let symbols = if ru { &WP_SYMBOLS_RU } else { &WP_SYMBOLS };
    preview.symbol = form.symbol;
    for (i, rect) in l.symbols.iter().enumerate() {
        let on = usize::from(form.symbol) == i;
        let hot = inside(*rect, mouse);
        nine_slice(
            game,
            batch,
            if on || hot { CHIP_ON } else { CHIP },
            7.0,
            *rect,
        );
        if on {
            game.native_fill(
                batch,
                [rect[0] + 14.0, rect[1] + rect[3] - 4.0, (rect[2] - 28.0).max(0.0), 2.0],
                with_alpha(ACCENT_RICH_ARGB, 0.85),
            );
        }
        preview.symbol = i as u8;
        marker_shape(
            game,
            batch,
            &preview,
            [rect[0] + rect[2] * 0.5, rect[1] + 15.0],
            6.5,
            marker_color(&preview, 0.95),
        );
        // Every label in the same face and size; the tile background carries
        // the selection, so "Diamond" no longer swaps size (and spills)
        // when it becomes the selected symbol.
        let label_face = if on { F_BODY } else { F_LABEL };
        let label_w = text_width(label_face, symbols[i]);
        text(
            game,
            batch,
            label_face,
            symbols[i],
            rect[0] + (rect[2] - label_w) * 0.5,
            rect[1] + 37.0,
        );
    }

    for (rect, label, hot, primary) in [
        (l.cancel, tr(ru, "Cancel", "Отмена"), inside(l.cancel, mouse), false),
        (
            l.create,
            if form.editing.is_some() { tr(ru, "Save", "Сохранить") } else { tr(ru, "Create", "Создать") },
            inside(l.create, mouse),
            true,
        ),
    ] {
        if primary {
            // Coral primary: BAR_OFF base with BAR_ON brightened on
            // hover (tint alpha 0.82 → 1.0), matching the header pill.
            nine_slice(game, batch, BAR_OFF, 6.0, rect);
            nine_slice_t(
                game,
                batch,
                BAR_ON,
                6.0,
                rect,
                Some(with_alpha(0xFFFF_FFFF, if hot { 1.0 } else { 0.82 })),
            );
        } else {
            nine_slice(
                game,
                batch,
                if hot { CHIP_ON } else { CHIP },
                7.0,
                rect,
            );
        }
        chip_text(game, batch, F_BODY, label, rect);
    }
}

fn click_create(
    width: f32,
    height: f32,
    mouse: [f32; 2],
) -> bool {
    let l = create_layout(width, height);
    // X closes the whole Redline screen (the form can be opened from the
    // map, whose `back` view must not swallow the close); Cancel only
    // returns to wherever the form was opened from.
    if inside(l.close, mouse) {
        STATE.with_borrow_mut(|st| {
            st.close = true;
            st.create.field = Field::Name;
        });
        return true;
    }
    if inside(l.cancel, mouse) {
        STATE.with_borrow_mut(|st| {
            st.view = st.create.back;
            st.create.field = Field::Name;
        });
        return true;
    }
    if inside(l.create, mouse) {
        STATE.with_borrow_mut(|st| st.pending_submit = true);
        return true;
    }
    for (field, rect) in [
        (Field::Name, l.name),
        (Field::X, l.x),
        (Field::Y, l.y),
        (Field::Z, l.z),
    ] {
        if inside(rect, mouse) {
            STATE.with_borrow_mut(|st| st.create.field = field);
            return true;
        }
    }
    if inside(l.beacon, mouse) || inside(l.block, mouse) {
        let beacon = inside(l.beacon, mouse);
        STATE.with_borrow_mut(|st| st.create.beacon = beacon);
        return true;
    }
    for (i, rect) in l.colors.iter().enumerate() {
        if inside(*rect, mouse) {
            STATE.with_borrow_mut(|st| st.create.color = i as u8);
            return true;
        }
    }
    for (i, rect) in l.symbols.iter().enumerate() {
        if inside(*rect, mouse) {
            STATE.with_borrow_mut(|st| st.create.symbol = i as u8);
            return true;
        }
    }
    false
}

fn typed_char(name: &str, numeric: bool, modifiers: u32) -> Option<char> {
    match name {
        "space" => return (!numeric).then_some(' '),
        "minus" => return Some('-'),
        "period" => return (!numeric).then_some('.'),
        "underscore" => return (!numeric).then_some('_'),
        _ => {}
    }
    let mut chars = name.chars();
    let first = chars.next()?;
    if chars.next().is_some() {
        return None;
    }
    // Predicate for press-claiming in `create_key` (insertion is the
    // char hook's). Key events carry physical key names ("a"), never
    // characters, so case comes from the GLFW modifier bits:
    // Shift (1) XOR CapsLock (16) uppercases letters (digits unchanged).
    let upper = ((modifiers & 1) != 0) ^ ((modifiers & 16) != 0);
    if numeric {
        (first.is_ascii_digit() || first == '-').then_some(first)
    } else if first.is_ascii_alphabetic() {
        Some(if upper {
            first.to_ascii_uppercase()
        } else {
            first
        })
    } else {
        (first.is_ascii_digit() || first == ' ' || first == '-' || first == '_').then_some(first)
    }
}

pub(super) fn create_key(
    game: &mut crate::game::Game<'_>,
    key: &str,
    modifiers: u32,
) -> bool {
    let name = key.strip_prefix("key.keyboard.").unwrap_or(key);
    match name {
        "enter" | "numpadenter" => {
            submit_create(game);
            return true;
        }
        "tab" => {
            STATE.with_borrow_mut(|st| {
                st.create.field = match st.create.field {
                    Field::Name => Field::X,
                    Field::X => Field::Y,
                    Field::Y => Field::Z,
                    Field::Z | Field::CapeImport => Field::Name,
                };
            });
            return true;
        }
        "backspace" => {
            STATE.with_borrow_mut(|st| match st.create.field {
                Field::Name => {
                    st.create.name.pop();
                }
                Field::X => {
                    st.create.x.pop();
                }
                Field::Y => {
                    st.create.y.pop();
                }
                Field::Z => {
                    st.create.z.pop();
                }
                // The URL field is not this form's; it never routes here.
                Field::CapeImport => {}
            });
            return true;
        }
        _ => {}
    }
    let (field, numeric) = STATE.with_borrow(|st| {
        (
            st.create.field,
            st.create.field != Field::Name,
        )
    });
    // Characters are inserted by the char-typed hook (`char_typed`
    // in redline.rs); claiming the press here only keeps module
    // keys from seeing a keystroke meant for this form. Chords
    // (Ctrl/Alt/Super) stay unclaimed, as shortcuts, not text.
    // Numeric fields also claim the period key: coordinates carry
    // fractions, and the char hook accepts '.' there.
    if modifiers & TEXT_CHORD_MASK != 0 {
        return false;
    }
    typed_char(name, numeric, modifiers).is_some() || (numeric && name == "period")
}

struct ManageLayout {
    panel: [f32; 4],
    /// Offsets below are authored for a 520 px panel and scaled on short
    /// screens so nothing collides.
    scale: f32,
    close: [f32; 4],
    rows: Vec<[f32; 4]>,
    new: [f32; 4],
    edit: [f32; 4],
    delete: [f32; 4],
    back: [f32; 4],
}

const MANAGE_PANEL_W: f32 = 600.0;

const MANAGE_PANEL_H: f32 = 520.0;

const MANAGE_PAD: f32 = 24.0;

const MANAGE_ROWS: usize = 8;

fn manage_layout(width: f32, height: f32, count: usize) -> ManageLayout {
    let w = MANAGE_PANEL_W.min(width - 24.0);
    let count = count.min(MANAGE_ROWS);
    // A short list gets a short card: a fixed 520 px panel left a large dead
    // gap above the footer whenever the player had only a few waypoints.
    let needed = if count == 0 {
        268.0
    } else {
        188.0 + count as f32 * 40.0
    };
    let h = needed.min(MANAGE_PANEL_H).min(height - 24.0);
    let k = (h / needed).min(1.0);
    let panel = [((width - w) * 0.5).floor(), ((height - h) * 0.5).floor(), w, h];
    let y = |offset: f32| panel[1] + offset * k;
    let left = panel[0] + MANAGE_PAD;
    let right = panel[0] + w - MANAGE_PAD;
    let close = [right - 26.0, y(18.0), 26.0, 26.0];
    let mut rows = Vec::new();
    for i in 0..count {
        rows.push([left, y(108.0 + i as f32 * 40.0), right - left, 34.0 * k]);
    }
    let footer_y = panel[1] + h - MANAGE_PAD - 32.0;
    let new = [left, footer_y, 84.0, 32.0];
    let edit = [left + 92.0, footer_y, 84.0, 32.0];
    let delete = [left + 184.0, footer_y, 92.0, 32.0];
    let back = [right - 84.0, footer_y, 84.0, 32.0];
    ManageLayout {
        panel,
        scale: k,
        close,
        rows,
        new,
        edit,
        delete,
        back,
    }
}

fn draw_manage(
    game: &crate::game::Game<'_>,
    batch: &mut crate::hud::HudBatch,
    mouse: [f32; 2],
) {
    let (width, height) = (batch.width, batch.height);
    game.native_fill(batch, [0.0, 0.0, width, height], MODAL_BACKDROP);
    let count = STATE.with_borrow(|st| st.wps.items.len());
    let l = manage_layout(width, height, count);
    nine_slice(game, batch, GLASS, PANEL_RADIUS, l.panel);

    let (items, selected) = STATE.with_borrow(|st| (st.wps.items.clone(), st.manage_sel));
    // Waypoint identity badge beside the title, matching the other
    // modal and page headers: dark-coral BADGE + bright pin icon.
    let badge_rect = [l.panel[0] + MANAGE_PAD, l.panel[1] + 14.0, 30.0, 30.0];
    nine_slice_t(game, batch, BADGE, 8.0, badge_rect, Some(0xDC5A_2428));
    icon(
        game,
        batch,
        true,
        I_PIN,
        badge_rect[0] + 5.0,
        badge_rect[1] + 5.0,
    );
    let ru = current().language == 1;
    let title_x = l.panel[0] + MANAGE_PAD + 40.0;
    text(game, batch, F_TITLE, tr(ru, "Waypoints", "Метки"), title_x, l.panel[1] + 38.0);
    let count = if ru {
        format!("{} {}", items.len(), plural_ru(items.len(), "метка", "метки", "меток"))
    } else {
        format!("{} saved", items.len())
    };
    text(game, batch, F_FAINT, &count, title_x, l.panel[1] + 58.0);

    let close_hot = inside(l.close, mouse);
    nine_slice(
        game,
        batch,
        if close_hot { CHIP_ON } else { CHIP },
        7.0,
        l.close,
    );
    icon_in(game, batch, close_hot, I_CLOSE, l.close);

    // No header rule or column captions: the sculpted CHIP rows read
    // on their own. These anchors still drive the row contents.
    let row_right = l
        .rows
        .first()
        .map_or(l.panel[0] + l.panel[2] - MANAGE_PAD, |r| r[0] + r[2]);
    let pos_right = row_right - 138.0;
    let marker_x = row_right - 112.0;

    if items.is_empty() {
        let cx = l.panel[0] + l.panel[2] * 0.5;
        let cy = l.panel[1] + l.panel[3] * 0.5 - 24.0;
        // Crisp baked BADGE halo (44×44, white α26) with the pin
        // centred in it, replacing the old `fill_circle` disc.
        nine_slice_t(
            game,
            batch,
            BADGE,
            8.0,
            [cx - 22.0, cy - 22.0, 44.0, 44.0],
            Some(0x1AFF_FFFF),
        );
        icon(game, batch, false, I_PIN, cx - 10.0, cy - 10.0);
        text(
            game,
            batch,
            F_DIM,
            tr(ru, "No waypoints yet", "Меток пока нет"),
            cx - text_width(F_DIM, tr(ru, "No waypoints yet", "Меток пока нет")) * 0.5,
            cy + 42.0,
        );
        text(
            game,
            batch,
            F_FAINT,
            tr(ru, "Press New, or right-click the map to mark a spot.", "Нажмите «Новая» или правый клик по карте."),
            cx - text_width(
                F_FAINT,
                tr(ru, "Press New, or right-click the map to mark a spot.", "Нажмите «Новая» или правый клик по карте."),
            ) * 0.5,
            cy + 60.0,
        );
    }

    // Eased row hover (single-slot PAGE_HOVER, keyed clear of the
    // options-page rows; dt derived from the `fx.time` tick above).
    let now = STATE.with_borrow(|st| st.fx.time);
    let mdt = (now - PAGE_HOVER_TIME.with(|c| c.get())).clamp(0.0, 0.05);
    PAGE_HOVER_TIME.with(|c| c.set(now));
    for (i, rect) in l.rows.iter().enumerate() {
        let Some(wp) = items.get(i) else {
            break;
        };
        let on = selected == Some(wp.id);
        let hot = inside(*rect, mouse);
        let row_key = 100_000 + i;
        let mut hv = PAGE_HOVER.with(|c| c.get());
        let last_key = PAGE_HOVER_KEY.with(|c| c.get());
        if hot && !on {
            PAGE_HOVER_KEY.with(|c| c.set(row_key));
            hv = ease(hv, 1.0, mdt);
            PAGE_HOVER.with(|c| c.set(hv));
        } else if row_key == last_key {
            hv = ease(hv, 0.0, mdt);
            PAGE_HOVER.with(|c| c.set(hv));
        }
        let hv = if row_key == PAGE_HOVER_KEY.with(|c| c.get()) { hv } else { 0.0 };
        nine_slice(game, batch, CHIP, 7.0, *rect);
        if on {
            nine_slice(game, batch, CHIP_ON, 7.0, *rect);
            // A colour accent on the selected row ties it to its map marker.
            rounded_fill(
                game,
                batch,
                [rect[0] + 4.0, rect[1] + 7.0, 2.0, rect[3] - 14.0],
                1.0,
                wp.color(),
            );
        } else if hv > 0.01 {
            nine_slice_t(
                game,
                batch,
                CHIP_ON,
                7.0,
                *rect,
                Some(with_alpha(0xFFFF_FFFF, hv)),
            );
        }
        let marker = [rect[0] + 21.0, rect[1] + rect[3] * 0.5];
        marker_shape(
            game,
            batch,
            wp,
            marker,
            7.0,
            marker_color(wp, if on || hv > 0.5 { 1.0 } else { 0.82 }),
        );
        let name = if wp.name.is_empty() {
            tr(ru, "Waypoint", "Метка")
        } else {
            &wp.name
        };
        let max_w = pos_right - (rect[0] + 40.0) - 16.0;
        let shown = ellipsize(F_BODY, name, max_w);
        text(game, batch, F_BODY, &shown, rect[0] + 40.0, rect[1] + rect[3] * 0.62);
        let coords = format!("{}  {}  {}", wp.x, wp.y, wp.z);
        text(
            game,
            batch,
            F_FAINT,
            &coords,
            pos_right - text_width(F_FAINT, &coords),
            rect[1] + rect[3] * 0.62,
        );
        let kind = if wp.beacon { tr(ru, "Aurora", "Сияние") } else { tr(ru, "Block", "Блок") };
        text(
            game,
            batch,
            if on { F_BODY } else { F_FAINT },
            kind,
            marker_x,
            rect[1] + rect[3] * 0.62,
        );
    }

    for (rect, label, hot, enabled, primary) in [
        (l.new, tr(ru, "New", "Новая"), inside(l.new, mouse), true, true),
        (l.edit, tr(ru, "Edit", "Изменить"), inside(l.edit, mouse), selected.is_some(), false),
        (l.delete, tr(ru, "Delete", "Удалить"), inside(l.delete, mouse), selected.is_some(), false),
        (l.back, tr(ru, "Map", "Карта"), inside(l.back, mouse), true, false),
    ] {
        if primary {
            // Coral primary, matching Create: BAR_OFF base with
            // BAR_ON brightening on hover.
            nine_slice(game, batch, BAR_OFF, 6.0, rect);
            nine_slice_t(
                game,
                batch,
                BAR_ON,
                6.0,
                rect,
                Some(with_alpha(0xFFFF_FFFF, if hot { 1.0 } else { 0.82 })),
            );
        } else if enabled {
            nine_slice(
                game,
                batch,
                if hot { CHIP_ON } else { CHIP },
                7.0,
                rect,
            );
        } else {
            // Disabled chips dim cleanly by tint, not just by text face.
            nine_slice_t(
                game,
                batch,
                CHIP,
                7.0,
                rect,
                Some(with_alpha(0xFFFF_FFFF, 0.55)),
            );
        }
        chip_text(
            game,
            batch,
            if enabled { F_BODY } else { F_FAINT },
            label,
            rect,
        );
    }
    text(
        game,
        batch,
        F_FAINT,
        if selected.is_some() {
            tr(ru, "Delete removes the selected waypoint.", "Удаление убирает выбранную метку.")
        } else {
            tr(ru, "Select a row to edit or delete it.", "Выберите строку, чтобы изменить или удалить.")
        },
        l.panel[0] + MANAGE_PAD,
        l.new[1] - 12.0,
    );
}

fn click_manage(
    width: f32,
    height: f32,
    mouse: [f32; 2],
) -> bool {
    let count = STATE.with_borrow(|st| st.wps.items.len());
    let l = manage_layout(width, height, count);
    let items = STATE.with_borrow(|st| st.wps.items.clone());
    if inside(l.close, mouse) {
        STATE.with_borrow_mut(|st| st.close = true);
        return true;
    }
    for (i, rect) in l.rows.iter().enumerate() {
        if inside(*rect, mouse) {
            if let Some(wp) = items.get(i) {
                STATE.with_borrow_mut(|st| st.manage_sel = Some(wp.id));
            }
            return true;
        }
    }
    if inside(l.new, mouse) {
        STATE.with_borrow_mut(|st| {
            st.pending_create = Some((0, 0, String::new(), String::new(), None, View::Manage));
        });
        return true;
    }
    if inside(l.edit, mouse) {
        let selected = STATE.with_borrow(|st| st.manage_sel);
        if let Some(wp) = selected.and_then(|id| items.iter().find(|wp| wp.id == id)).cloned() {
            STATE.with_borrow_mut(|st| {
                st.pending_create = Some((
                    wp.x,
                    wp.z,
                    wp.y.to_string(),
                    wp.name,
                    Some(wp.id),
                    View::Manage,
                ));
            });
        }
        return true;
    }
    if inside(l.delete, mouse) {
        STATE.with_borrow_mut(|st| st.pending_delete = true);
        return true;
    }
    if inside(l.back, mouse) {
        STATE.with_borrow_mut(|st| st.view = View::Map);
        return true;
    }
    false
}

/// Which target chip lights up: none while the module is off.
fn target_chip(target: u8) -> usize {
    match target {
        0 => usize::MAX,
        n => n as usize - 1,
    }
}

pub(super) fn draw_menu(
    game: &crate::game::Game<'_>,
    batch: &mut crate::hud::HudBatch,
    mouse: [f32; 2],
) {
    ensure(game);
    let dt = tick_dt();
    let (width, height) = (batch.width, batch.height);
    let view = STATE.with_borrow(|st| st.view);
    match view {
        View::Map => {
            draw_map(game, batch, mouse);
            return;
        }
        View::Create => {
            draw_create(game, batch, mouse);
            return;
        }
        View::Manage => {
            draw_manage(game, batch, mouse);
            return;
        }
        View::Menu => {}
    }
    // The one easing step per frame: the list's display offset moves
    // toward its wheel/drag target here, with this frame's `dt`.
    let l = layout_inner(width, height, Some(dt));
    let settings = current();
    let page = STATE.with_borrow(|st| st.page);

    animate(&l, mouse, &settings, dt);

    // No engine blur request: it costs a fullscreen copy + six
    // full-resolution blur passes every frame the menu is open, and
    // the near-opaque obsidian GLASS gradient + darker SCRIM carry
    // the depth over the sharp world behind instead.
    if STATE.with_borrow(|st| st.fx.edit) {
        // No panel: just the world behind a scrim and the labels you can move.
        game.native_fill(batch, [0.0, 0.0, width, height], HUD_EDITOR_SCRIM);
        draw_hud_canvas(game, batch, &settings, mouse);
        return;
    }
    game.native_fill(batch, [0.0, 0.0, width, height], SCRIM);

    let shadow = [l.panel[0] + 2.0, l.panel[1] + 8.0, l.panel[2], l.panel[3]];
    nine_slice(game, batch, SHADOW, SHADOW_RADIUS, shadow);
    draw_glass_panel(game, batch, l.panel);
    // No runtime rim/sheens over the glass: the baked GLASS SDF shape
    // carries clean corners and its own edge light, and the deeper
    // obsidian gradient (theme GLASS_GRAD_*/GLASS_ALPHA) provides the
    // depth over the backdrop.

    draw_header(game, batch, &l, mouse);
    if page.is_none() {
        draw_pills(game, batch, &l);
    }

    match page {
        None => draw_grid(game, batch, &l, &settings, mouse),
        Some(module) => draw_page(game, batch, &l, module, &settings, mouse, dt),
    }

    draw_footer(game, batch, &l, page);

    if STATE.with_borrow(|st| st.cape_delete_confirm) {
        draw_cape_delete_confirm(game, batch, width, height, mouse);
    }
}

/// Moves each switch's knob, each row's hover, the pill hovers and the active
/// page transition one step towards where the settings and mouse put them.
fn animate(l: &Layout, mouse: [f32; 2], settings: &Settings, dt: f32) {
    let k = 1.0 - (-dt * 18.0).exp();
    STATE.with_borrow_mut(|st| {
        st.fx.intro = (st.fx.intro + dt * 2.8).min(1.0);
        st.fx.page = (st.fx.page + dt * 4.5).min(1.0);
        for m in active_modules() {
            let target = if m.enabled(settings) { 1.0 } else { 0.0 };
            st.knob[m.index()] += (target - st.knob[m.index()]) * k;
        }
        for card in &l.cards {
            // A partial card's rect extends past the clip; only its
            // visible part (inside the clip) can hover.
            let hot = inside(l.list_clip, mouse) && inside(card.rect, mouse);
            let target = if hot { 1.0 } else { 0.0 };
            st.lift[card.module.index()] += (target - st.lift[card.module.index()]) * k;
        }
        for (i, (_, rect)) in l.pills.iter().enumerate() {
            let target = if inside(*rect, mouse) { 1.0 } else { 0.0 };
            st.fx.pill_hover[i] = ease(st.fx.pill_hover[i], target, dt);
        }
        let target = if inside(l.cape, mouse) { 1.0 } else { 0.0 };
        st.fx.pill_hover[CATEGORIES.len()] = ease(st.fx.pill_hover[CATEGORIES.len()], target, dt);
        let target = if inside(l.perf_pill, mouse) { 1.0 } else { 0.0 };
        st.fx.pill_hover[CATEGORIES.len() + 1] =
            ease(st.fx.pill_hover[CATEGORIES.len() + 1], target, dt);
        // The pills' highlight slides (and stretches) between pills
        // instead of jumping: the same ease the toggles use. On a
        // module page it stays on the active filter; on the cape and
        // performance pages it travels across to their pills.
        let target_rect = if st.page == Some(Module::Cape) {
            l.cape
        } else if st.page == Some(Module::Perf) {
            l.perf_pill
        } else {
            let idx = CATEGORIES
                .iter()
                .position(|c| *c == st.filter)
                .unwrap_or(0);
            l.pills[idx].1
        };
        if st.fx.pill_x < 0.0 {
            st.fx.pill_x = target_rect[0];
            st.fx.pill_w = target_rect[2];
        } else {
            st.fx.pill_x = ease(st.fx.pill_x, target_rect[0], dt);
            st.fx.pill_w = ease(st.fx.pill_w, target_rect[2], dt);
        }
    });
}

fn draw_header(
    game: &crate::game::Game<'_>,
    batch: &mut crate::hud::HudBatch,
    l: &Layout,
    mouse: [f32; 2],
) {
    // One baseline for the wordmark and the version; the old version sat
    // 6px higher, so the two never quite lined up.
    let x = l.panel[0] + PAD + 4.0;
    let baseline = l.panel[1] + HEADER_H - 18.0;
    text(game, batch, F_SCRIPT, "Redline", x, baseline);
    let mark = text_width(F_SCRIPT, "Redline");
    text(
        game,
        batch,
        F_LABEL,
        VERSION,
        x + mark + GAP,
        baseline,
    );

    // A dedicated button, not another module card: this one changes how the
    // whole menu is presented, so it sits in the header.
    let edit_hot = inside(l.edit_hud, mouse);
    nine_slice(
        game,
        batch,
        if edit_hot { CHIP_ON } else { CHIP },
        7.0,
        l.edit_hud,
    );
    icon(
        game,
        batch,
        edit_hot,
        I_GEAR,
        l.edit_hud[0] + 8.0,
        l.edit_hud[1] + (HEADER_CONTROL_H - 20.0) * 0.5,
    );
    text(
        game,
        batch,
        F_LABEL,
        tr(current().language == 1, "Edit HUD", "Панель HUD"),
        l.edit_hud[0] + 36.0,
        l.edit_hud[1] + HEADER_CONTROL_H * 0.5 + 4.0,
    );

    // The EN|RU language pill: language-neutral labels, both halves
    // always readable, the active half lit. Clicking a half switches
    // `settings.language` (see `click`); every draw reads `current()`
    // afresh, so the switch lands on the next frame.
    let ru = current().language == 1;
    nine_slice(game, batch, CHIP, 7.0, l.lang);
    let active = if ru { l.lang_ru } else { l.lang_en };
    nine_slice(
        game,
        batch,
        CHIP_ON,
        5.0,
        [active[0] + 2.0, active[1] + 2.0, active[2] - 4.0, active[3] - 4.0],
    );
    for (half, label, is_active) in [(l.lang_en, "EN", !ru), (l.lang_ru, "RU", ru)] {
        let face = if is_active || inside(half, mouse) {
            F_BODY
        } else {
            F_DIM
        };
        chip_text(game, batch, face, label, half);
    }

    // Search field. A query in it is an applied filter, so the field
    // takes the lit chip fill and the accent caret; empty, it rests.
    let (search, empty, time) = STATE.with_borrow(|st| {
        (st.search.clone(), st.search.is_empty(), st.fx.time)
    });
    nine_slice(
        game,
        batch,
        if empty { FIELD } else { CHIP_ON },
        FIELD_RADIUS,
        l.search,
    );
    icon(
        game,
        batch,
        !empty,
        I_SEARCH,
        l.search[0] + 8.0,
        l.search[1] + (HEADER_CONTROL_H - 20.0) * 0.5,
    );
    let text_x = l.search[0] + 36.0;
    let baseline = l.search[1] + HEADER_CONTROL_H * 0.5 + 4.0;
    if empty {
        text(game, batch, F_FAINT, tr(ru, "Search", "Поиск"), text_x, baseline);
    } else {
        // Show the query's tail: the field is narrow (and shrinks on
        // narrow panels), the caret sits at the end, so keep the end
        // visible and drop characters from the front — by char
        // boundaries only — until the shown text fits the field.
        let avail_w = l.search[2] - 36.0 - 12.0;
        let mut shown = search.as_str();
        while !shown.is_empty() && text_width(F_BODY, shown) > avail_w {
            shown = &shown[shown
                .char_indices()
                .nth(1)
                .map(|(i, _)| i)
                .unwrap_or(shown.len())..];
        }
        let end = text_x + text(game, batch, F_BODY, shown, text_x, baseline);
        if (time * 1.8) % 1.0 < 0.55 {
            game.native_fill(batch, [end + 2.0, baseline - 10.0, 1.0, 12.0], ACCENT_ARGB);
        }
    }

    let hot = inside(l.close, mouse);
    nine_slice(
        game,
        batch,
        if hot { CHIP_ON } else { CHIP },
        CHIP_RADIUS,
        l.close,
    );
    icon_in(game, batch, hot, I_CLOSE, l.close);

    // A plain full-width hairline. The travelling glint that used to run
    // along it read as decoration, not structure.
    let rule_y = l.panel[1] + HEADER_H - 1.0;
    game.native_fill(
        batch,
        [l.panel[0] + PAD, rule_y, l.panel[2] - PAD * 2.0, 1.0],
        HAIRLINE,
    );
}

/// The floating menu panel: the baked GLASS shape (translucent slate,
/// SDF-antialiased corners at PANEL_RADIUS, edge-lightened rim — the
/// rim carries the mockup's top hairline, so no runtime line is drawn
/// over it). The waypoint modals use the same GLASS shape. (The
/// runtime rect+disc composition this replaced showed visible disc
/// seams in the corners — task 6b.)
fn draw_glass_panel(
    game: &crate::game::Game<'_>,
    batch: &mut crate::hud::HudBatch,
    rect: [f32; 4],
) {
    nine_slice(game, batch, GLASS, PANEL_RADIUS, rect);
}
/// Category pills under the header (no rail in this composition):
/// All / Visual / Utility left-aligned, Cape far right. The selected
/// pill carries a lighter fill and the accent dot; the highlight
/// slides between pills (eased X/width in `animate`), dot included.
fn draw_pills(
    game: &crate::game::Game<'_>,
    batch: &mut crate::hud::HudBatch,
    l: &Layout,
) {
    let (filter, pill_hover, pill_x, pill_w, page) = STATE.with_borrow(|st| {
        (
            st.filter,
            st.fx.pill_hover,
            st.fx.pill_x,
            st.fx.pill_w,
            st.page,
        )
    });
    let capsule = PILL_H * 0.5;

    // Resting pills first, then the sliding highlight over whichever
    // pill is active, then the labels on top.
    for (_, rect) in l.pills.iter() {
        nine_slice(game, batch, CHIP, capsule, *rect);
    }
    nine_slice(game, batch, CHIP, capsule, l.cape);
    nine_slice(game, batch, CHIP, capsule, l.perf_pill);
    if pill_x >= 0.0 && !l.pills.is_empty() {
        let pill_y = l.pills[0].1[1];
        nine_slice(
            game,
            batch,
            CHIP_ON,
            capsule,
            [pill_x, pill_y, pill_w, PILL_H],
        );
        // Subtle 2px coral accent bar along the highlight's bottom
        // edge (inset by the capsule radius so it sits on the pill's
        // straight bottom run), sliding with the highlight.
        game.native_fill(
            batch,
            [
                pill_x + capsule,
                pill_y + PILL_H - 4.0,
                (pill_w - capsule * 2.0).max(0.0),
                2.0,
            ],
            with_alpha(ACCENT_RICH_ARGB, 0.85),
        );
    }

    let label_face = |active: bool, hover: f32| {
        if active || hover > 0.5 {
            F_BODY
        } else {
            F_DIM
        }
    };
    // Labels centre in the full pill, active or not, so no pill ever
    // reads off-centre; the sliding highlight fill + bottom accent
    // bar carry the selection.
    let ru = current().language == 1;
    for (i, (category, rect)) in l.pills.iter().enumerate() {
        let active = *category == filter
            && page != Some(Module::Cape)
            && page != Some(Module::Perf);
        let label = category.label(ru);
        let label_w = text_width(F_BODY, label);
        text(
            game,
            batch,
            label_face(active, pill_hover[i]),
            label,
            snap(rect[0] + (rect[2] - label_w) * 0.5),
            rect[1] + rect[3] * 0.5 + 4.0,
        );
    }
    let cape_active = page == Some(Module::Cape);
    let cape_label = Module::Cape.title_tr(ru);
    let cape_label_w = text_width(F_BODY, cape_label);
    text(
        game,
        batch,
        label_face(cape_active, pill_hover[CATEGORIES.len()]),
        cape_label,
        snap(l.cape[0] + (l.cape[2] - cape_label_w) * 0.5),
        l.cape[1] + l.cape[3] * 0.5 + 4.0,
    );
    let perf_active = page == Some(Module::Perf);
    let perf_label = Module::Perf.title_tr(ru);
    let perf_label_w = text_width(F_BODY, perf_label);
    text(
        game,
        batch,
        label_face(perf_active, pill_hover[CATEGORIES.len() + 1]),
        perf_label,
        snap(l.perf_pill[0] + (l.perf_pill[2] - perf_label_w) * 0.5),
        l.perf_pill[1] + l.perf_pill[3] * 0.5 + 4.0,
    );
}
/// A card's optional value line: the one non-boolean value that
/// explains the module (`180 fps`, `44%`, `Clear`), shown only while
/// the module is on. Boolean modules return `None` — the bottom bar
/// already shows Enabled/Disabled, so no redundant "On"/"Off" text.
/// Small Totem shows its size there, because a totem left at 100% is
/// the one thing that reads as "not working".
fn card_value(module: Module, on: bool, settings: &Settings) -> Option<String> {
    if !on {
        return None;
    }
    match module {
        Module::HeldItems => Some(format!("{}%", settings.held_totem)),
        Module::DecreasedFx => Some(format!("{}%", settings.fx_fire)),
        Module::Perf => target_fps(settings.perf_target).map(|fps| format!("{fps} fps")),
        Module::Weather => {
            Some((if settings.language == 1 { WEATHER_NAMES_RU } else { WEATHER_NAMES })[usize::from(settings.weather).min(3)].to_owned())
        }
        _ => None,
    }
}

/// The module grid: 3-column cards under the pills, in the centred
/// anatomy (badge + icon, name, optional value, bottom state bar).
/// Surfaces come from the baked SDF shapes (`CARD`/`CARD_HOT`, their
/// alpha scaled by the eased `lift`/`knob` values) — no runtime
/// strokes or washes, which only read as jagged outlines. The enabled
/// state is carried by the badge and bottom bar lerping to coral with
/// the same eased `knob` value that animates the switch travel.
fn draw_grid(
    game: &crate::game::Game<'_>,
    batch: &mut crate::hud::HudBatch,
    l: &Layout,
    settings: &Settings,
    mouse: [f32; 2],
) {
    let knob = STATE.with_borrow(|st| st.knob);
    let lift = STATE.with_borrow(|st| st.lift);
    let intro = STATE.with_borrow(|st| st.fx.intro);

    if l.cards.is_empty() {
        // A search that matches nothing: say so in the list's place
        // instead of leaving a blank panel.
        let list_left = l.panel[0] + PAD;
        let list_right = l.panel[0] + l.panel[2] - PAD;
        let cx = (list_left + list_right) * 0.5;
        let cy = l.panel[1] + HEADER_H
            + (l.panel[3] - HEADER_H - FOOTER_H) * 0.5;
        let line = tr(settings.language == 1, "No modules match", "Ничего не найдено");
        text(
            game,
            batch,
            F_DIM,
            line,
            snap(cx - text_width(F_DIM, line) * 0.5),
            cy,
        );
        let line = tr(settings.language == 1, "Try a different search.", "Попробуйте другой запрос.");
        text(
            game,
            batch,
            F_FAINT,
            line,
            snap(cx - text_width(F_FAINT, line) * 0.5),
            cy + 20.0,
        );
        return;
    }

    // Cards are laid out at their fractional scroll position, so the
    // edge rows overhang the list clip by design. Everything drawn
    // for the cards is cut to the clip afterwards (HudBatch's
    // scissor, the same cut the game's own clipped screens make):
    // the partial row shows only its visible part and never paints
    // over the footer. The scrollbar below is drawn after the cut.
    let clip_start = batch.vertices.len();
    for card in &l.cards {
        let m = card.module;
        let on = m.enabled(settings);
        let hot = inside(l.list_clip, mouse) && inside(card.rect, mouse);
        let rect = card.rect;
        let hover = lift[m.index()];
        let on01 = knob[m.index()].clamp(0.0, 1.0);
        // Computed up here: the badge/title vertical balance depends
        // on whether this card carries a value line (see below).
        let value = card_value(m, on, settings);

        // Dark glass at rest and when on alike: the smooth baked SDF
        // fills only — CARD's elevation gradient with its specular
        // top rim, CARD_HOT faded in by the eased lift on hover (white
        // tint alpha = lift, scaling its baked alpha), and CARD_ON's
        // coral ambient veil (baked α26 at the top fading to 0) faded
        // in by the knob. No runtime stroke, wash or glow around the
        // card itself.
        nine_slice(game, batch, CARD, CARD_RADIUS, rect);
        if hover > 0.01 {
            nine_slice_t(
                game,
                batch,
                CARD_HOT,
                CARD_RADIUS,
                rect,
                Some(with_alpha(0xFFFF_FFFF, hover)),
            );
        }
        if on01 > 0.01 {
            nine_slice_t(
                game,
                batch,
                CARD_ON,
                CARD_RADIUS,
                rect,
                Some(with_alpha(0xFFFF_FFFF, on01)),
            );
        }

        // Top-centre icon badge: the baked opaque-white BADGE region
        // nine-sliced at its 8px radius and tint-lerped in a single
        // draw from recessed slate-white (α14) to refined dark coral
        // (`0xDC5A2428`, matching BAR_ON's deep tone) with the knob's
        // travel — the tint multiplies the white texels, so the lerp
        // happens in tint space at zero CPU sampling cost. The 20×20
        // module icon sits centred in it — bright white when on, dim
        // when off (brightening on hover). Vertical balance: cards
        // with a value line keep the badge at y+9 (name +57, value
        // +73); cards without one nudge badge and title down into
        // the centre space (badge y+14..44, title baseline y+60) so
        // no dead gap opens above the title.
        let badge_y = rect[1] + if value.is_some() { 9.0 } else { 14.0 };
        let badge = [rect[0] + (rect[2] - 30.0) * 0.5, badge_y, 30.0, 30.0];
        nine_slice_t(
            game,
            batch,
            BADGE,
            8.0,
            badge,
            Some(mix_argb(0x0EFF_FFFF, 0xDC5A_2428, on01)),
        );
        icon(
            game,
            batch,
            on || hot,
            m.icon(),
            badge[0] + 5.0,
            badge[1] + 5.0,
        );

        // Gear (options page): a quiet dim 14×14 `I_GEAR` centred in
        // its 24×24 hit area at rest with no box at all; the faint
        // chip backing and bright icon appear only while the gear
        // itself is hovered.
        let gear_hot = hot && inside(card.gear, mouse);
        if gear_hot {
            nine_slice(game, batch, CHIP_ON, CHIP_RADIUS, card.gear);
        }
        icon_fit(
            game,
            batch,
            gear_hot,
            I_GEAR,
            [
                card.gear[0] + (card.gear[2] - 14.0) * 0.5,
                card.gear[1] + (card.gear[3] - 14.0) * 0.5,
                14.0,
                14.0,
            ],
            None,
        );

        // Centred name (ellipsized to the card's inner width) and,
        // for valued modules, the quiet `F_LABEL` value line under
        // it. With no value the name alone centres between the badge
        // and the bottom bar; the bar itself carries On/Off, so no
        // redundant status text appears anywhere on the card.
        let name_face = if on || hot { F_BODY } else { F_DIM };
        let name = ellipsize(name_face, m.title_tr(settings.language == 1), rect[2] - GRID_CARD_PAD * 2.0);
        let name_x = snap(rect[0] + (rect[2] - text_width(name_face, &name)) * 0.5);
        let name_baseline = if value.is_some() {
            rect[1] + 57.0
        } else {
            rect[1] + 60.0
        };
        text(game, batch, name_face, &name, name_x, name_baseline);
        if let Some(value) = value {
            let v = ellipsize(F_LABEL, &value, rect[2] - GRID_CARD_PAD * 2.0);
            let vw = text_width(F_LABEL, &v);
            text(
                game,
                batch,
                F_LABEL,
                &v,
                snap(rect[0] + (rect[2] - vw) * 0.5),
                rect[1] + 73.0,
            );
        }

        // Bottom state bar: the baked BAR_OFF slate pill with the
        // deep-coral BAR_ON pill crossfaded over it by the knob's
        // travel (white tint alpha = on01 scales BAR_ON's baked
        // alpha) — two nine-slices, no per-frame sampling. Its
        // centred label flips at the knob's midpoint — bright
        // `F_BODY` "Enabled" (crisp white on dark coral) / muted
        // `F_DIM` "Disabled".
        let bar_on = on01 >= 0.5;
        nine_slice(game, batch, BAR_OFF, 6.0, card.bar);
        if on01 > 0.01 {
            nine_slice_t(
                game,
                batch,
                BAR_ON,
                6.0,
                card.bar,
                Some(with_alpha(0xFFFF_FFFF, on01)),
            );
        }
        chip_text(
            game,
            batch,
            if bar_on { F_BODY } else { F_DIM },
            if bar_on { tr(settings.language == 1, "Enabled", "Включено") } else { tr(settings.language == 1, "Disabled", "Выключено") },
            card.bar,
        );
    }
    // Clip only while geometry can overhang: mid-scroll (fractional
    // offset) or mid-intro (cards still rising). At idle the scroll
    // offset is an exact integer and the exact 3-row fit tiles the
    // viewport precisely, so clipping would clone every grid vertex
    // just to cut nothing — skip it and emit the cards directly.
    if l.scroll.fract() != 0.0 || intro < 1.0 {
        batch.clip_since(
            clip_start,
            l.list_clip[0],
            l.list_clip[1],
            l.list_clip[0] + l.list_clip[2],
            l.list_clip[1] + l.list_clip[3],
        );
    }

    // Scrollbar on the list's right edge, only when the list overflows:
    // a thin track down the clipped viewport, the thumb sized to the
    // visible fraction and placed by the scroll offset.
    if l.scroll_max > 0 && l.list_total > 0 {
        let track = scrollbar_track(&l);
        game.native_fill(batch, track, SCROLLBAR_TRACK_ARGB);
        let thumb_h = scrollbar_thumb_h(track, &l);
        let off = scrollbar_thumb_top(track, thumb_h, l.scroll, l.scroll_max);
        // Muted capsule at rest; a soft highlight while hovered or
        // being dragged.
        let thumb_hot = scrollbar_hit(l, mouse) || SCROLL_DRAG.with(|d| d.get());
        rounded_fill(
            game,
            batch,
            [track[0], track[1] + off, track[2], thumb_h],
            SCROLLBAR_W * 0.5,
            if thumb_hot {
                SCROLLBAR_THUMB_HOT_ARGB
            } else {
                SCROLLBAR_THUMB_ARGB
            },
        );
    }
}

/// The scrollbar rail's width, in the same pixels as the list geometry.
const SCROLLBAR_W: f32 = 3.0;

/// The smallest thumb, so a long list still leaves a grabbable handle.
const SCROLLBAR_THUMB_MIN: f32 = 12.0;

/// How far either side of the 3 px rail a press still grabs it.
const SCROLLBAR_GRAB_PAD: f32 = 6.0;

/// The grid's scrollbar rail: the 3 px strip centred in the panel's
/// right padding gutter, so it keeps a clean margin from the cards
/// instead of overlaying them. Draw, hit-test and drag all read it
/// from here so the grabbable area always matches what is painted.
fn scrollbar_track(l: &Layout) -> [f32; 4] {
    [
        l.panel[0] + l.panel[2] - PAD + (PAD - SCROLLBAR_W) * 0.5,
        l.list_clip[1],
        SCROLLBAR_W,
        l.list_clip[3],
    ]
}

/// The thumb height: the visible fraction of the grid, floored at the
/// minimum so a long list still leaves something to grab. Sized from
/// the whole-card-row capacity converted to cards, not the emitted
/// cards: mid-scroll the fractional layout also emits a partial row,
/// and the thumb must not grow and shrink as it crosses row boundaries.
fn scrollbar_thumb_h(track: [f32; 4], l: &Layout) -> f32 {
    let visible = (l.list_capacity.max(0) * GRID_COLS as i32).min(l.list_total as i32);
    (track[3] * visible as f32 / l.list_total as f32).max(SCROLLBAR_THUMB_MIN)
}

/// The thumb's top within the track, from the fractional scroll offset.
fn scrollbar_thumb_top(track: [f32; 4], thumb_h: f32, scroll: f32, scroll_max: i32) -> f32 {
    if scroll_max <= 0 {
        return 0.0;
    }
    let max_off = (track[3] - thumb_h).max(0.0);
    max_off * scroll / scroll_max as f32
}

/// Whether the pointer is on the list's scrollbar. The hit area reaches a
/// few pixels either side of the rail: 3 px is too thin to press reliably.
fn scrollbar_hit(l: &Layout, mouse: [f32; 2]) -> bool {
    if l.scroll_max <= 0 || l.list_total == 0 {
        return false;
    }
    let track = scrollbar_track(l);
    inside(
        [
            track[0] - SCROLLBAR_GRAB_PAD,
            track[1],
            track[2] + SCROLLBAR_GRAB_PAD * 2.0,
            track[3],
        ],
        mouse,
    )
}

/// A press on the list's scrollbar: remember where inside the thumb the
/// pointer landed and hold the drag from there.
fn scrollbar_start(l: &Layout, mouse: [f32; 2]) {
    let track = scrollbar_track(l);
    let thumb_h = scrollbar_thumb_h(track, l);
    let top = track[1] + scrollbar_thumb_top(track, thumb_h, l.scroll, l.scroll_max);
    SCROLL_GRAB_DY.with(|dy| dy.set((mouse[1] - top).clamp(0.0, thumb_h)));
    SCROLL_DRAG.with(|drag| drag.set(true));
}

/// Public probe for the click handler: is this press on the scrollbar?
pub(super) fn menu_scrollbar_hit(mouse: [f32; 2], rect: [f32; 4]) -> bool {
    let (view, page) = STATE.with_borrow(|st| (st.view, st.page));
    if view != View::Menu || page.is_some() {
        return false;
    }
    scrollbar_hit(&layout(rect[2], rect[3]), mouse)
}

/// Follow a held scrollbar thumb: the pointer's height over the track maps
/// to the scroll offset. Returns true while the drag owns the pointer.
pub(super) fn menu_scrollbar_drag(mouse: [f32; 2], rect: [f32; 4]) -> bool {
    if !SCROLL_DRAG.with(|drag| drag.get()) {
        return false;
    }
    let (view, page) = STATE.with_borrow(|st| (st.view, st.page));
    if view != View::Menu || page.is_some() {
        menu_scrollbar_release();
        return false;
    }
    let l = layout(rect[2], rect[3]);
    if l.scroll_max <= 0 {
        return true;
    }
    let track = scrollbar_track(&l);
    let thumb_h = scrollbar_thumb_h(track, &l);
    let max_off = (track[3] - thumb_h).max(0.0);
    if max_off <= 0.0 {
        return true;
    }
    let grab = SCROLL_GRAB_DY.with(|dy| dy.get());
    let off = (mouse[1] - track[1] - grab).clamp(0.0, max_off);
    // A drag sets both the target and the display offset (fractional,
    // no rounding): the list follows the thumb under the pointer
    // instead of easing after it and lagging a step behind.
    let scroll = (off / max_off * l.scroll_max as f32).clamp(0.0, l.scroll_max as f32);
    STATE.with_borrow_mut(|st| {
        st.menu_scroll_target = scroll;
        st.menu_scroll_f = scroll;
    });
    true
}

/// The scrollbar drag ended (button up, or the view changed under it).
pub(super) fn menu_scrollbar_release() {
    SCROLL_DRAG.with(|drag| drag.set(false));
}

/// The wheel over the module list: moves its scroll target by the
/// delta itself, clamped to the overflow; the display offset eases
/// toward the target in the draw path, so a burst of small trackpad
/// deltas (0.2 a step) and a single notch (~1.0) both land smoothly
/// instead of jumping a whole row per event. Returns true when
/// consumed (list view with the pointer over the clipped list area
/// and rows below the fold), so the caller can skip the map zoom —
/// which keeps its own gating in `map_zoom_at` for the map view.
pub(super) fn menu_scroll(direction: f32, mouse: [f32; 2], rect: [f32; 4]) -> bool {
    let (view, page) = STATE.with_borrow(|st| (st.view, st.page));
    if view != View::Menu || page.is_some() {
        return false;
    }
    let l = layout(rect[2], rect[3]);
    if l.scroll_max <= 0 || !inside(l.list_clip, mouse) {
        return false;
    }
    // A near-zero delta is compositor noise: swallow it without
    // disturbing the target.
    if direction.abs() < 0.01 {
        return true;
    }
    // Positive direction is a notch up, so it lowers the scroll
    // offset (the sign the whole-row stepping always used); 1.0 of
    // delta is half a card row, which keeps wheel steps smooth at
    // the taller card pitch. Basing on the clamped effective target
    // keeps a search-shrunk list's preserved offset from
    // reasserting itself past the end on the next notch.
    let target = (l.scroll_target - direction * 0.5).clamp(0.0, l.scroll_max as f32);
    STATE.with_borrow_mut(|st| st.menu_scroll_target = target);
    true
}

/// The page icon badge beside the back chip: 30×30, centred on the
/// back chip's row (the back chip is 28 tall, hence the -1).
fn page_badge_rect(l: &Layout) -> [f32; 4] {
    [l.back[0] + l.back[2] + GAP, l.back[1] - 1.0, 30.0, 30.0]
}

/// The title's x: right of the icon badge, so the title/hint block
/// sits beside badge + back chip as one header unit.
fn page_left(l: &Layout) -> f32 {
    let b = page_badge_rect(l);
    b[0] + b[2] + 10.0
}

/// The header Enabled/Disabled pill (92×24) at the far right of a
/// module page header, toggling the module itself. Cape (its own
/// Wear toggle row) and Performance (no single on/off) have none.
/// Single source for draw and click. 92px (was 80) so the Russian
/// "Выключено" (69.4px in F_BODY) keeps ~11px padding per side.
fn header_state_pill(l: &Layout, module: Module) -> Option<[f32; 4]> {
    if matches!(module, Module::Cape | Module::Perf) {
        return None;
    }
    Some([
        l.panel[0] + l.panel[2] - PAD - 14.0 - 92.0,
        l.back[1] + 2.0,
        92.0,
        24.0,
    ])
}

fn page_rows_top(l: &Layout) -> f32 {
    l.back[1] + PAGE_ROWS_DY
}

/// How far the page body still has to rise into place. A page opens with
/// `fx.page` at 0 and settles to 1 over ~220 ms; the body starts this many
/// pixels low and eases up as it completes, squared so it moves most at
/// first and lands softly. Added to `page_rows_top` at the draw, click and
/// drag sites so the hit areas track the drawn rows mid-animation. The
/// back chip, title and hint anchor to `l.back`, not the rows, so they
/// stay put.
const PAGE_RISE_PX: f32 = 6.0;

fn page_dy() -> f32 {
    let fade = STATE.with_borrow(|st| st.fx.page);
    let remaining = (1.0 - fade).clamp(0.0, 1.0);
    remaining * remaining * PAGE_RISE_PX
}

/// Bottom edge of a module page's row viewport: `GAP` above the
/// footer rule — the same pad the grid's `list_clip` keeps
/// (`avail_h` subtracts it) — so a page's last row card (inset 3px
/// inside its row) clears the rule by GAP+3 even when rows are
/// fit-scaled to end exactly here.
fn page_viewport_bottom(l: &Layout) -> f32 {
    l.panel[1] + l.panel[3] - FOOTER_H - GAP
}

/// Total height a page's rows occupy at their natural heights,
/// including the Cape import block's advance after its Folder row.
/// The fit-scale divides the viewport by this, so that block is
/// accounted for instead of only the row count.
fn page_content_height(module: Module, rows: &[(&'static str, Ctl)]) -> f32 {
    rows.iter()
        .enumerate()
        .map(|(i, (_, ctl))| row_height(module, ctl) + cape_import_advance(module, i))
        .sum()
}

/// A page row's height, fit-scaled so the whole page ends at
/// `page_viewport_bottom` instead of crossing the footer rule.
/// Pages that already fit keep `row_height` exactly (Waypoints'
/// 9×36 ends well above the rule); Performance's 10 rows shrink
/// 36 → 34.4 at a full panel (344px viewport / 360px content), so
/// Low Latency sits fully visible above the rule with no scrolling
/// to reach it. `rows_top` includes `page_dy`, so the fit (and the
/// geometry draw, click and drag all recompute from it) holds
/// mid-intro too. Below `PAGE_ROW_H_FLOOR` the floor wins and any
/// remainder is handled by the draw clip + hit-test gate instead.
fn page_fitted_row_height(
    l: &Layout,
    module: Module,
    ctl: &Ctl,
    content_h: f32,
    rows_top: f32,
) -> f32 {
    let base = row_height(module, ctl);
    if content_h <= 0.0 {
        return base;
    }
    let avail = page_viewport_bottom(l) - rows_top;
    let fitted = base * (avail / content_h);
    base.min(fitted.max(PAGE_ROW_H_FLOOR))
}

/// The full-width band the page rows and their hairlines span: the same
/// inset the menu list uses.
fn page_band(l: &Layout) -> [f32; 2] {
    [l.panel[0] + PAD, l.panel[2] - PAD * 2.0]
}

/// A slider's track area (full row height for hit-testing): the track
/// sits left of the reserved, right-aligned value readout.
fn slider_rect(right: f32, y: f32, height: f32) -> [f32; 4] {
    let x = right - PAGE_SLIDER_VALUE_W - LIST_GAP - PAGE_SLIDER_W;
    [x, y, PAGE_SLIDER_W, height]
}

/// Segmented/action chip rects: measured label widths (see `chip_row`),
/// pill height, centred in the row, right-aligned as a group.
fn chip_rects(options: &[&str], y: f32, height: f32, right: f32) -> Vec<[f32; 4]> {
    let (widths, total) = chip_row(options);
    // Safety guard: a chip never grows past `height - 8`, so it can
    // never poke out of its row card's top/bottom borders on a short
    // row (the old fixed 28px chip did exactly that at 32px rows).
    let chip_h = PILL_H.min((height - 8.0).max(1.0));
    let chip_y = y + (height - chip_h) * 0.5;
    let mut cx = right - total;
    let mut rects = Vec::with_capacity(widths.len());
    for chip_w in widths {
        rects.push([cx, chip_y, chip_w, chip_h]);
        cx += chip_w + CHIP_GAP;
    }
    rects
}

/// A key-binding chip: measured label plus padding, pill height
/// (guarded like `chip_rects`), centred in its row.
fn key_chip_rect(label: &str, right: f32, y: f32, height: f32) -> [f32; 4] {
    let w = text_width(F_BODY, label) + PAGE_KEY_PAD_X * 2.0;
    let chip_h = PILL_H.min((height - 8.0).max(1.0));
    [right - w, y + (height - chip_h) * 0.5, w, chip_h]
}

/// Shorten `text` to fit `max_w`, replacing the cut end with "...".
/// The Cape page's caption needs it: picture names run well past the
/// width of the column they sit under.
fn ellipsize(face: Face, text: &str, max_w: f32) -> String {
    if text_width(face, text) <= max_w {
        return text.to_owned();
    }
    let dots_w = text_width(face, "...");
    if dots_w > max_w {
        return String::new();
    }
    let mut out = String::new();
    let mut w = dots_w;
    for ch in text.chars() {
        let cw = text_width(face, &ch.to_string());
        if w + cw > max_w {
            break;
        }
        out.push(ch);
        w += cw;
    }
    out.push_str("...");
    out
}

/// The URL-import block under the Cape page's Folder row (row 2): a text
/// field, a Download chip beside it and the outcome line under it. Its
/// height is what the rows below shift down by — draw, click and drag all
/// advance by `cape_import_advance` after that row, so the three stay in
/// step by construction.
const CAPE_IMPORT_TOP_PAD: f32 = 6.0;
const CAPE_IMPORT_FIELD_H: f32 = 28.0;
const CAPE_IMPORT_BLOCK_H: f32 = CAPE_IMPORT_TOP_PAD + CAPE_IMPORT_FIELD_H + 20.0;
/// The Folder row's index in `rows_for`'s Cape arm.
const CAPE_FOLDER_ROW: usize = 2;

fn cape_import_advance(module: Module, row: usize) -> f32 {
    if module == Module::Cape && row == CAPE_FOLDER_ROW {
        CAPE_IMPORT_BLOCK_H
    } else {
        0.0
    }
}

/// The import field, its Paste and Download chips (field takes what is
/// left) and the status baseline, given the column edges and the Folder
/// row's bottom.
fn cape_import_rects(
    left: f32,
    right: f32,
    row_bottom: f32,
    ru: bool,
) -> ([f32; 4], [f32; 4], [f32; 4], f32) {
    let top = row_bottom + CAPE_IMPORT_TOP_PAD;
    let chip_w = |label: &str| text_width(F_BODY, label) + PAGE_KEY_PAD_X * 2.0;
    let (paste_w, download_w) = (
        chip_w(tr(ru, "Paste", "Вставить")),
        chip_w(tr(ru, "Download", "Скачать")),
    );
    let chip_y = top + (CAPE_IMPORT_FIELD_H - PILL_H) * 0.5;
    let download = [right - download_w, chip_y, download_w, PILL_H];
    let paste = [download[0] - GAP - paste_w, chip_y, paste_w, PILL_H];
    let field = [left, top, (paste[0] - GAP - left).max(0.0), CAPE_IMPORT_FIELD_H];
    (field, paste, download, top + CAPE_IMPORT_FIELD_H + 16.0)
}

fn draw_cape_import(
    game: &crate::game::Game<'_>,
    batch: &mut crate::hud::HudBatch,
    left: f32,
    right: f32,
    row_bottom: f32,
    mouse: [f32; 2],
) {
    let ru = current().language == 1;
    let (field, paste, download, status_baseline) = cape_import_rects(left, right, row_bottom, ru);
    let (url, status, focused) = STATE.with_borrow(|st| {
        (
            st.cape_import_url.clone(),
            st.cape_import_status.clone(),
            st.create.field == Field::CapeImport,
        )
    });
    let shown = ellipsize(F_BODY, &url, (field[2] - 22.0).max(0.0));
    draw_field(game, batch, field, &shown, tr(ru, "Paste image URL...", "Вставьте URL изображения…"), focused);
    for (rect, label) in [(paste, tr(ru, "Paste", "Вставить")), (download, tr(ru, "Download", "Скачать"))] {
        let hot = inside(rect, mouse);
        nine_slice(
            game,
            batch,
            if hot { CHIP_ON } else { CHIP },
            PILL_H * 0.5,
            rect,
        );
        chip_text(game, batch, F_BODY, label, rect);
    }
    if let Some(status) = status {
        let shown = ellipsize(F_DIM, &status, (right - left).max(0.0));
        text(game, batch, F_DIM, &shown, left, status_baseline);
    }
}

/// Baseline of the Cape caption's second (dim count) line below the
/// rows' bottom; the name line sits 18px below the rows.
const CAPE_CAPTION_DIM_DY: f32 = 36.0;
/// Below the dim caption line, with this gap, sits the Delete Capes
/// button (right-aligned in the cape column).
const CAPE_DELETE_BUTTON_GAP: f32 = 8.0;
fn cape_delete_label(ru: bool) -> &'static str {
    tr(ru, "Delete Capes", "Удалить плащи")
}
fn cape_delete_confirm_label(ru: bool) -> &'static str {
    tr(ru, "Delete capes", "Удалить")
}
fn cape_delete_cancel_label(ru: bool) -> &'static str {
    tr(ru, "Cancel", "Отмена")
}
/// Full-screen dim behind the delete confirmation modal.
const CAPE_DELETE_DIM_ARGB: u32 = 0xB0000000;
/// The confirmation card, centred on the screen.
const CAPE_DELETE_CARD_W: f32 = 360.0;
const CAPE_DELETE_CARD_H: f32 = 178.0;

/// The Delete Capes button rect given the column's right edge, the
/// rows' bottom and the footer rule's y. None when the button would
/// cross the footer (short panels hide it, like the dim caption line).
fn cape_delete_button_rect(
    right: f32,
    rows_bottom: f32,
    footer_top: f32,
    ru: bool,
) -> Option<[f32; 4]> {
    let w = text_width(F_BODY, cape_delete_label(ru)) + PAGE_KEY_PAD_X * 2.0;
    let top = rows_bottom + CAPE_CAPTION_DIM_DY + CAPE_DELETE_BUTTON_GAP;
    let rect = [right - w, top, w, PILL_H];
    (rect[1] + rect[3] <= footer_top).then_some(rect)
}

/// The confirmation card and its Delete/Cancel button rects, centred
/// on a screen of the given size. Shared by the modal's draw and the
/// click gate, so the hit areas are the drawn buttons by construction.
fn cape_delete_confirm_rects(width: f32, height: f32, ru: bool) -> ([f32; 4], [f32; 4], [f32; 4]) {
    let w = CAPE_DELETE_CARD_W.min((width - 24.0).max(0.0));
    let h = CAPE_DELETE_CARD_H.min((height - 24.0).max(0.0));
    let card = [((width - w) * 0.5).floor(), ((height - h) * 0.5).floor(), w, h];
    let delete_w =
        text_width(F_BODY, cape_delete_confirm_label(ru)) + PAGE_KEY_PAD_X * 2.0;
    let cancel_w = text_width(F_BODY, cape_delete_cancel_label(ru)) + PAGE_KEY_PAD_X * 2.0;
    let btn_y = card[1] + card[3] - PAD - PILL_H;
    let delete = [card[0] + card[2] - PAD - delete_w, btn_y, delete_w, PILL_H];
    let cancel = [delete[0] - GAP - cancel_w, btn_y, cancel_w, PILL_H];
    (card, delete, cancel)
}

/// The face of both danger buttons (the page's Delete Capes and the
/// modal's Delete): the baked `CHIP_ON` capsule slice tinted to the
/// danger colours — one nine-slice, no per-frame sampling. Hover
/// lifts the tint toward the lighter danger, as `CHIP_ON` lifts the
/// neighbouring chips.
fn draw_cape_delete_button(
    game: &crate::game::Game<'_>,
    batch: &mut crate::hud::HudBatch,
    rect: [f32; 4],
    mouse: [f32; 2],
) {
    let fill = if inside(rect, mouse) {
        DANGER_HOT_ARGB
    } else {
        DANGER_ARGB
    };
    nine_slice_t(game, batch, CHIP_ON, PILL_H * 0.5, rect, Some(fill));
}

/// The delete-all confirmation modal: a dim over the whole screen, a
/// centred card warning that the deletion is permanent, and the
/// Delete/Cancel buttons. Drawn last in `draw_menu`, over the footer.
fn draw_cape_delete_confirm(
    game: &crate::game::Game<'_>,
    batch: &mut crate::hud::HudBatch,
    width: f32,
    height: f32,
    mouse: [f32; 2],
) {
    let count = STATE.with_borrow(|st| st.cape_names.len());
    let ru = current().language == 1;
    game.native_fill(batch, [0.0, 0.0, width, height], CAPE_DELETE_DIM_ARGB);
    let (card, delete, cancel) = cape_delete_confirm_rects(width, height, ru);
    nine_slice(game, batch, CARD, CARD_RADIUS, card);
    let x = card[0] + PAD;
    text(game, batch, F_TITLE, tr(ru, "Delete all capes?", "Удалить все плащи?"), x, card[1] + 30.0);
    let lines: Vec<String> = if ru {
        vec![
            "Это навсегда удалит все картинки плащей".to_owned(),
            format!(
                "из папки capes ({} {}).",
                count,
                plural_ru(count, "файл", "файла", "файлов")
            ),
            "Отменить удаление будет нельзя.".to_owned(),
        ]
    } else {
        let files = if count == 1 { "file" } else { "files" };
        vec![
            "This permanently deletes every cape picture".to_owned(),
            format!("in the capes folder ({count} {files}). This cannot be"),
            "undone - deleted capes cannot be backed up".to_owned(),
            "or recovered.".to_owned(),
        ]
    };
    for (i, line) in lines.iter().enumerate() {
        text(
            game,
            batch,
            F_BODY,
            line,
            x,
            card[1] + 58.0 + i as f32 * 18.0,
        );
    }
    let cancel_hot = inside(cancel, mouse);
    nine_slice(
        game,
        batch,
        if cancel_hot { CHIP_ON } else { CHIP },
        PILL_H * 0.5,
        cancel,
    );
    chip_text(game, batch, F_BODY, cape_delete_cancel_label(ru), cancel);
    draw_cape_delete_button(game, batch, delete, mouse);
    chip_text(game, batch, F_BODY, cape_delete_confirm_label(ru), delete);
}

/// Delete every cape picture in the capes folder (the scan set the
/// Cape page shows), reset the selection to the baked default and
/// close the modal. There is no backup or undo. An empty folder is a
/// no-op that only closes the modal.
fn execute_cape_delete(game: &crate::game::Game<'_>) {
    let names = scan_capes(game);
    if names.is_empty() {
        STATE.with_borrow_mut(|st| st.cape_delete_confirm = false);
        return;
    }
    let dir = cape_dir(game);
    let mut removed = 0usize;
    for name in &names {
        if std::fs::remove_file(dir.join(name)).is_ok() {
            removed += 1;
        }
    }
    let mut s = current();
    s.cape_file = 0;
    commit(game, s);
    STATE.with_borrow_mut(|st| {
        st.cape_import_want = None;
        st.dirty = true;
        st.cape_reload = true;
        st.cape_delete_confirm = false;
    });
    log::info!(
        "Redline capes: deleted {removed} cape picture(s) from {}",
        dir.display()
    );
}

fn draw_page(
    game: &crate::game::Game<'_>,
    batch: &mut crate::hud::HudBatch,
    l: &Layout,
    module: Module,
    settings: &Settings,
    mouse: [f32; 2],
    dt: f32,
) {
    let back_hot = inside(l.back, mouse);
    nine_slice(
        game,
        batch,
        if back_hot { CHIP_ON } else { CHIP },
        CHIP_RADIUS,
        l.back,
    );
    icon_in(game, batch, back_hot, I_BACK, l.back);

    // Page icon badge beside the back chip: the same tint-lerped
    // BADGE + module icon as the grid cards. Cape's knob slot never
    // eases (it is not in `active_modules`), so its badge follows the
    // enabled flag directly; every other module rides its knob.
    let on = module.enabled(settings);
    let knob01 = if module == Module::Cape {
        if on { 1.0 } else { 0.0 }
    } else {
        STATE.with_borrow(|st| st.knob[module.index()]).clamp(0.0, 1.0)
    };
    let badge_rect = page_badge_rect(l);
    nine_slice_t(
        game,
        batch,
        BADGE,
        8.0,
        badge_rect,
        Some(mix_argb(0x0EFF_FFFF, 0xDC5A_2428, knob01)),
    );
    icon(
        game,
        batch,
        on || inside(badge_rect, mouse),
        module.icon(),
        badge_rect[0] + 5.0,
        badge_rect[1] + 5.0,
    );

    let left = page_left(l);
    text(
        game,
        batch,
        F_TITLE,
        module.title_tr(settings.language == 1),
        left,
        l.back[1] + PAGE_TITLE_DY,
    );
    let hint = if module == Module::Cape {
        STATE.with_borrow(|st| st.cape_note.clone())
            .unwrap_or_else(|| module.hint_tr(settings.language == 1).to_owned())
    } else {
        module.hint_tr(settings.language == 1).to_owned()
    };
    text(game, batch, F_DIM, &hint, left, l.back[1] + PAGE_HINT_DY);

    // Header state pill (toggleable modules only): the baked
    // BAR_OFF/BAR_ON crossfade, knob-eased like the grid cards.
    if let Some(pill) = header_state_pill(l, module) {
        nine_slice(game, batch, BAR_OFF, 6.0, pill);
        if knob01 > 0.01 {
            nine_slice_t(
                game,
                batch,
                BAR_ON,
                6.0,
                pill,
                Some(with_alpha(0xFFFF_FFFF, knob01)),
            );
        }
        let pill_on = knob01 >= 0.5;
        chip_text(
            game,
            batch,
            if pill_on { F_BODY } else { F_DIM },
            if pill_on { tr(settings.language == 1, "Enabled", "Включено") } else { tr(settings.language == 1, "Disabled", "Выключено") },
            pill,
        );
    }

    let rows = rows_for(game, module, settings);
    let right = l.panel[0] + l.panel[2] - PAD;
    // The Cape page splits into two columns: the worn cape's preview
    // card on the left (drawn below), its rows in the column to its
    // right. The band and the row labels follow the column; controls
    // stay right-aligned on `right`, so click and drag hit-testing
    // (which only ever anchor to that right edge) are unchanged.
    let cape_col_x = l.panel[0] + PAD + CAPE_CARD_W + CAPE_COL_GAP;
    let (band_x, band_w) = if module == Module::Cape {
        (cape_col_x, right - cape_col_x)
    } else {
        let band = page_band(l);
        (band[0], band[1])
    };
    // Row controls anchor 14px inside the option cards' right edge;
    // labels sit 14px inside their left edge. Click and drag use the
    // same control_right (see there), so hit rects match the draw.
    let control_right = right - 14.0;
    let label_x = band_x + 14.0;
    // Every row is its own flat CHIP surface, inset 3px top and
    // bottom within its row height (6px gaps between cards) — no
    // hairline dividers and no square hover bar anywhere on the page.
    // Row y/heights are unchanged, so click/drag geometry is intact.
    let rows_top = page_rows_top(l) + page_dy();
    let viewport_bottom = page_viewport_bottom(l);
    let content_h = page_content_height(module, &rows);
    let clip_start = batch.vertices.len();
    let mut y = rows_top;
    for (row, (label, ctl)) in rows.iter().enumerate() {
        let height = page_fitted_row_height(l, module, ctl, content_h, rows_top);
        let key = module.index() * ROWS_PER_MODULE + row;
        let card_rect = [band_x, y + 3.0, band_w, height - 6.0];
        // Flat, calm CHIP surface at rest (CARD's steep elevation
        // gradient zebra-stripes on stacked ~30px rows).
        nine_slice(game, batch, CHIP, 7.0, card_rect);
        // Eased hover: CHIP_ON crossfaded in by the single-slot
        // PAGE_HOVER ease (fades out on the row it last belonged to).
        let row_key = module.index() * ROWS_PER_MODULE + row;
        let row_hot = inside(card_rect, mouse) && mouse[1] < viewport_bottom;
        let mut hv = PAGE_HOVER.with(|c| c.get());
        let last_key = PAGE_HOVER_KEY.with(|c| c.get());
        if row_hot {
            PAGE_HOVER_KEY.with(|c| c.set(row_key));
            hv = ease(hv, 1.0, dt);
            PAGE_HOVER.with(|c| c.set(hv));
        } else if row_key == last_key {
            hv = ease(hv, 0.0, dt);
            PAGE_HOVER.with(|c| c.set(hv));
        }
        if row_key == PAGE_HOVER_KEY.with(|c| c.get()) && hv > 0.01 {
            nine_slice_t(
                game,
                batch,
                CHIP_ON,
                7.0,
                card_rect,
                Some(with_alpha(0xFFFF_FFFF, hv)),
            );
        }
        text(
            game,
            batch,
            F_BODY,
            label,
            label_x,
            y + height * 0.5 + 4.0,
        );
        match ctl {
            Ctl::Toggle(on) => {
                let target = if *on { 1.0 } else { 0.0 };
                let pos = ease(STATE.with_borrow(|st| st.fx.toggles[key]), target, dt);
                STATE.with_borrow_mut(|st| st.fx.toggles[key] = pos);
                draw_switch_baked(
                    game,
                    batch,
                    pos,
                    [control_right - SW_W, y + (height - SW_H) * 0.5, SW_W, SW_H],
                );
            }
            Ctl::Slider { value, min, max } => {
                let track = slider_rect(control_right, y, height);
                let target = f32::from(value.saturating_sub(*min))
                    / f32::from((*max).saturating_sub(*min).max(1));
                let t = ease(STATE.with_borrow(|st| st.fx.sliders[key]), target, dt);
                STATE.with_borrow_mut(|st| st.fx.sliders[key] = t);
                // Clean 4px rounded track (radius 2): recessed dark
                // groove full length, muted-coral fill running to the
                // THUMB's centre at the eased value, baked THUMB on
                // top. (The 18px-tall BAR pills pinched into pointed
                // ovals when squished to slider height.)
                let line_y = y + (height - 4.0) * 0.5;
                rounded_fill(
                    game,
                    batch,
                    [track[0], line_y, track[2], 4.0],
                    2.0,
                    0xFF14_171F,
                );
                let fill_w = (track[2] - PAGE_THUMB_SIZE) * t + PAGE_THUMB_SIZE * 0.5;
                if fill_w > 2.0 {
                    rounded_fill(
                        game,
                        batch,
                        [track[0], line_y, fill_w, 4.0],
                        2.0,
                        0xFFB8_4745,
                    );
                }
                piece(
                    game,
                    batch,
                    THUMB,
                    [
                        track[0] + (track[2] - PAGE_THUMB_SIZE) * t,
                        y + (height - PAGE_THUMB_SIZE) * 0.5,
                    ],
                );
                // The readout owns the reserved zone at the right edge,
                // right-aligned in the secondary tier.
                let shown = format!("{value}%");
                text(
                    game,
                    batch,
                    F_LABEL,
                    &shown,
                    control_right - text_width(F_LABEL, &shown),
                    y + height * 0.5 + 4.0,
                );
            }
            Ctl::Chips { options, selected } => {
                draw_chip_row(
                    game,
                    batch,
                    options,
                    Some(*selected),
                    y,
                    height,
                    control_right,
                    mouse,
                    key,
                    dt,
                );
            }
            Ctl::Actions { options } => {
                draw_chip_row(game, batch, options, None, y, height, control_right, mouse, key, dt);
            }
            Ctl::Key(index) => {
                let binding = STATE.with_borrow(|st| st.fx.binding) == Some(*index);
                let bound = game
                    .mod_key(ID, KEYS[*index].0)
                    .map(|(key, _)| key)
                    .unwrap_or_else(|| KEYS[*index].2.to_owned());
                let label = if binding {
                    tr(settings.language == 1, "Press a key...", "Нажмите клавишу…").to_owned()
                } else {
                    key_label(&bound, settings.language == 1)
                };
                let rect = key_chip_rect(&label, control_right, y, height);
                let hot = binding || inside(rect, mouse);
                nine_slice(
                    game,
                    batch,
                    if hot { CHIP_ON } else { CHIP },
                    CHIP_RADIUS,
                    rect,
                );
                chip_text(game, batch, F_BODY, &label, rect);
            }
        }
        y += height;
        if module == Module::Cape && row == CAPE_FOLDER_ROW {
            draw_cape_import(game, batch, label_x, right, y, mouse);
            y += cape_import_advance(module, row);
        }
    }
    // Cut any overhang — only possible when the row floor binds on a
    // short panel — to the page viewport above the footer rule, the
    // same HudBatch scissor the grid uses for its edge rows. At a
    // normal panel height the fit-scaled rows end at (or above) the
    // viewport bottom and nothing is cloned.
    if y > viewport_bottom {
        batch.clip_since(
            clip_start,
            l.panel[0] + PAD,
            page_rows_top(l),
            l.panel[0] + l.panel[2] - PAD,
            viewport_bottom,
        );
    }

    if module == Module::Cape {
        let (name, count, frames) = STATE.with_borrow(|st| {
            let name = if settings.cape_file == 0 {
                tr(settings.language == 1, "Default gold apple", "Золотое яблоко").to_owned()
            } else {
                st.cape_names
                    .get(usize::from(settings.cape_file) - 1)
                    .cloned()
                    .unwrap_or_else(|| tr(settings.language == 1, "Missing picture", "Нет картинки").to_owned())
            };
            let frames = st.cape.as_ref().map(|f| f.pixels.len());
            (name, st.cape_names.len(), frames)
        });
        // Caption under the rows, in the right column: the picture's
        // name (cut to the column if it overruns), then how many
        // pictures the folder holds and how many frames this one plays.
        let shown_name = ellipsize(F_BODY, &name, right - cape_col_x);
        text(game, batch, F_BODY, &shown_name, cape_col_x, y + 18.0);
        // The second line drops out on a short panel rather than
        // crossing the footer rule; the name line above stays.
        let dim_baseline = y + CAPE_CAPTION_DIM_DY;
        if dim_baseline <= l.panel[1] + l.panel[3] - FOOTER_H {
            let line = if count == 0 {
                tr(settings.language == 1, "drop PNG or GIF in redline/capes/", "PNG или GIF — в папку redline/capes/").to_owned()
            } else if settings.language == 1 {
                match frames {
                    Some(1) => format!("{count} в redline/capes/ — 1 кадр"),
                    Some(n) => format!(
                        "{count} в redline/capes/ — {n} {}",
                        plural_ru(n, "кадр", "кадра", "кадров")
                    ),
                    None => format!("{count} в redline/capes/"),
                }
            } else {
                match frames {
                    Some(1) => format!("{count} in redline/capes/  -  1 frame"),
                    Some(n) => format!("{count} in redline/capes/  -  {n} frames"),
                    None => format!("{count} in redline/capes/"),
                }
            };
            text(game, batch, F_DIM, &line, cape_col_x, dim_baseline);
        }

        // Delete Capes, right-aligned in this column under the caption:
        // it opens the confirmation modal instead of acting at once.
        // Hidden with no pictures to delete, and when it would cross
        // the footer rule on a short panel.
        if count > 0 {
            let footer_top = l.panel[1] + l.panel[3] - FOOTER_H;
            if let Some(rect) = cape_delete_button_rect(right, y, footer_top, settings.language == 1) {
                draw_cape_delete_button(game, batch, rect, mouse);
                chip_text(game, batch, F_BODY, cape_delete_label(settings.language == 1), rect);
            }
        }

        // The worn cape's back, large in its card left of the rows: the
        // same animated preview sprite as before, at twice the size.
        // The card's top aligns with the header hairline above the
        // rows. It hides when it would cross the footer rule (short
        // windows); the caption above still names the picture.
        let pad_y = 12.0;
        let index_dy = 20.0;
        let card_y = rows_top - GAP;
        let card_h = pad_y + CAPE_PREVIEW_H + index_dy + pad_y;
        if card_y + card_h <= l.panel[1] + l.panel[3] - FOOTER_H {
            let card_x = l.panel[0] + PAD;
            nine_slice(
                game,
                batch,
                CARD,
                CARD_RADIUS,
                [card_x, card_y, CAPE_CARD_W, card_h],
            );
            let img_x = card_x + (CAPE_CARD_W - CAPE_PREVIEW_W) * 0.5;
            let img_y = card_y + pad_y;
            let idx = cape_preview_index(settings);
            let sprite = format!("{CAPE_SPRITE}{idx}");
            // The frame's real back-design rect: the animated scale's
            // 40x64 at (4,4), or a static cape's full 120x192 at (12,12)
            // — never a stretched top-left crop of a bigger frame.
            let _ = game.native_sprite(
                batch,
                &sprite,
                cape_preview_rect(),
                [img_x, img_y, CAPE_PREVIEW_W, CAPE_PREVIEW_H],
                None,
            );
            // Position among the folder's pictures: cape_file 0 is the
            // built-in Default, 1..=count are the files in order, so
            // the last file reads "count / count".
            let index = format!("{} / {count}", settings.cape_file);
            let index_x = card_x + (CAPE_CARD_W - text_width(F_DIM, &index)) * 0.5;
            text(
                game,
                batch,
                F_DIM,
                &index,
                index_x,
                img_y + CAPE_PREVIEW_H + index_dy,
            );
        }
    }
}

/// A segmented row (or a row of one-shot actions): resting indented
/// chips under a highlight that slides and stretches between the
/// selected chip, exactly like the category pills — eased X/width in
/// `Fx.seg_x`/`seg_w`, labels never jump because chip widths are
/// measured. Actions have no selection to slide to; only the hovered
/// chip lights. The slice edge is half the chip height, softening the
/// baked chip corners toward a capsule as the pills do.
fn draw_chip_row(
    game: &crate::game::Game<'_>,
    batch: &mut crate::hud::HudBatch,
    options: &[&str],
    selected: Option<usize>,
    y: f32,
    height: f32,
    right: f32,
    mouse: [f32; 2],
    key: usize,
    dt: f32,
) {
    let rects = chip_rects(options, y, height, right);
    // Capsule edge derives from the actual chip height (the guard in
    // `chip_rects` may have shrunk it below PILL_H on a short row).
    let capsule = rects.first().map_or(PILL_H * 0.5, |r| r[3] * 0.5);
    // `selected` can be out of range (Performance's target-off): then
    // nothing is highlighted, exactly as no pill is active.
    let selected = selected.filter(|&i| i < options.len());

    for rect in &rects {
        nine_slice(game, batch, CHIP, capsule, *rect);
    }
    if let Some(on) = selected {
        let target = rects[on];
        let (sx, sw) = STATE.with_borrow_mut(|st| {
            if st.fx.seg_x[key] < 0.0 {
                st.fx.seg_x[key] = target[0];
                st.fx.seg_w[key] = target[2];
            } else {
                st.fx.seg_x[key] = ease(st.fx.seg_x[key], target[0], dt);
                st.fx.seg_w[key] = ease(st.fx.seg_w[key], target[2], dt);
            }
            (st.fx.seg_x[key], st.fx.seg_w[key])
        });
        nine_slice(
            game,
            batch,
            CHIP_ON,
            capsule,
            [sx, target[1], sw, target[3]],
        );
        // Crisp 2px coral underline on the sliding highlight, matching
        // the top category pills (inset by the capsule radius).
        game.native_fill(
            batch,
            [
                sx + capsule,
                target[1] + target[3] - 4.0,
                (sw - capsule * 2.0).max(0.0),
                2.0,
            ],
            with_alpha(ACCENT_RICH_ARGB, 0.85),
        );
    } else {
        // No selection to return to: the next one snaps into place.
        STATE.with_borrow_mut(|st| st.fx.seg_x[key] = -1.0);
        for rect in &rects {
            if inside(*rect, mouse) {
                nine_slice(game, batch, CHIP_ON, capsule, *rect);
                game.native_fill(
                    batch,
                    [
                        rect[0] + capsule,
                        rect[1] + rect[3] - 4.0,
                        (rect[2] - capsule * 2.0).max(0.0),
                        2.0,
                    ],
                    with_alpha(ACCENT_RICH_ARGB, 0.85),
                );
            }
        }
    }

    for (i, (rect, name)) in rects.iter().zip(options.iter()).enumerate() {
        let face = if selected == Some(i) || inside(*rect, mouse) {
            F_BODY
        } else {
            F_DIM
        };
        chip_text(game, batch, face, name, *rect);
    }
}

/// Keep a held slider under the pointer. The value lands in the settings
/// without a save per frame: `release` writes it once.
pub(super) fn drag_slider(
    game: &crate::game::Game<'_>,
    rect: [f32; 4],
    mouse: [f32; 2],
    module: Module,
    row: usize,
) {
    if STATE.with_borrow(|st| st.page) != Some(module) {
        return;
    }
    let l = layout(rect[2], rect[3]);
    // Controls anchor 14px inside the option cards (matches draw_page).
    let right = l.panel[0] + l.panel[2] - PAD - 14.0;
    let rows = rows_for(game, module, &current());
    let rows_top = page_rows_top(&l) + page_dy();
    let viewport_bottom = page_viewport_bottom(&l);
    let content_h = page_content_height(module, &rows);
    let mut y = rows_top;
    for (i, (_, ctl)) in rows.iter().enumerate() {
        let height = page_fitted_row_height(&l, module, ctl, content_h, rows_top);
        if i == row {
            // Below the viewport (footer zone) a drag never moves a
            // slider — the same gate the click path applies.
            if mouse[1] >= viewport_bottom {
                return;
            }
            if let Ctl::Slider { min, max, .. } = ctl {
                let track = slider_rect(right, y, height);
                let t = ((mouse[0] - track[0]) / track[2]).clamp(0.0, 1.0);
                let span = f32::from((*max).saturating_sub(*min));
                let v = f32::from(*min) + t * span;
                let mut s = current();
                apply(game, module, row, Act::Value(v.round() as u8), &mut s);
                STATE.with_borrow_mut(|st| {
                    st.settings = Some(s);
                    for m in active_modules() {
                        st.knob[m.index()] = if m.enabled(&s) { 1.0 } else { 0.0 };
                    }
                });
            }
            return;
        }
        y += height;
        y += cape_import_advance(module, i);
    }
}

fn draw_footer(
    game: &crate::game::Game<'_>,
    batch: &mut crate::hud::HudBatch,
    l: &Layout,
    page: Option<Module>,
) {
    // One baseline for everything in the footer, under one hairline.
    let baseline = l.panel[1] + l.panel[3] - PAD;
    game.native_fill(
        batch,
        [
            l.panel[0] + PAD,
            l.panel[1] + l.panel[3] - FOOTER_H,
            l.panel[2] - PAD * 2.0,
            1.0,
        ],
        HAIRLINE,
    );
    let ru = current().language == 1;
    let hint = match page {
        None => tr(ru, "Click to toggle | Gear / right-click for options", "Клик — вкл/выкл | шестерня — настройки"),
        Some(_) => tr(ru, "Click or drag a control to change it", "Клик или перетаскивание меняет настройку"),
    };
    // The count that used to sit in the rail's foot now follows the
    // hint: the footer is the only place left for it, and on one line
    // it stays out of the way.
    // `list_total` is this layout's `visible()` count, computed once
    // in `layout_inner`; the grand total is the same filter with no
    // query (Performance excluded, see `visible`), counted directly
    // instead of allocating a second filtered list every frame.
    let shown = l.list_total;
    let total = active_modules().filter(|m| *m != Module::Perf).count();
    let caption = if shown == total {
        if ru {
            format!("{total} {}", plural_ru(total, "модуль", "модуля", "модулей"))
        } else {
            format!("{total} modules")
        }
    } else if ru {
        format!("Показано: {shown}")
    } else {
        format!("{shown} shown")
    };
    text(
        game,
        batch,
        F_FAINT,
        &format!("{hint}   {caption}"),
        l.panel[0] + PAD,
        baseline,
    );

    let (fps, _, _) = game.native_frame_rate();
    let stat = format!(
        "{fps} fps   {}",
        tr(ru, "Esc closes", "Esc — закрыть")
    );
    let stat_w = text_width(F_FAINT, &stat);
    text(
        game,
        batch,
        F_FAINT,
        &stat,
        snap(l.panel[0] + l.panel[2] - PAD - stat_w),
        baseline,
    );
}

enum Ctl {
    Toggle(bool),
    Slider { value: u8, min: u8, max: u8 },
    Chips { options: &'static [&'static str], selected: usize },
    /// Chips that run something once: nothing stays lit.
    Actions { options: &'static [&'static str] },
    /// A key binding: shows the key, and takes the next one pressed.
    Key(usize),
}

/// A chip is as wide as its own label plus this padding, and never narrower.
/// Sharing the widest label's width made long rows run into the row's label.
const CHIP_PAD: f32 = 14.0;

const CHIP_MIN_W: f32 = 32.0;

const CHIP_GAP: f32 = 4.0;

/// Each chip's width, and the row's total: sized to its own label.
fn chip_row(options: &[&str]) -> (Vec<f32>, f32) {
    let widths: Vec<f32> = options
        .iter()
        .map(|name| (text_width(F_BODY, name) + CHIP_PAD).max(CHIP_MIN_W))
        .collect();
    let total = widths.iter().sum::<f32>() + CHIP_GAP * options.len().saturating_sub(1) as f32;
    (widths, total)
}

/// What the engine is set to, as the Performance page reads it: these live in
/// Horizon's own settings, so the page never keeps a second copy.
struct Live {
    upscale: usize,
    entities: usize,
}

fn live(game: &crate::game::Game<'_>) -> Live {
    use crate::graphics::Upscaling;
    let h = &game.settings.horizon;
    let upscale = match h.upscaling {
        Upscaling::Native => 0,
        Upscaling::Quality => 1,
        Upscaling::Balanced => 2,
        Upscaling::Performance => 3,
        Upscaling::UltraPerformance => 4,
    };
    let distance = game.settings.entity_distance;
    let entities = ENTITY_VALUES
        .iter()
        .enumerate()
        .min_by(|a, b| (a.1 - distance).abs().total_cmp(&(b.1 - distance).abs()))
        .map(|(i, _)| i)
        .unwrap_or(2);
    Live { upscale, entities }
}

/// One row's height, every row on a page the same: the tall pages
/// (eight or more rows) tighten so they stay inside the panel, and
/// the Cape page tightens so its preview card clears the footer rule.
fn row_height(module: Module, _ctl: &Ctl) -> f32 {
    if matches!(
        module,
        Module::HeldItems | Module::DecreasedFx | Module::Waypoints | Module::Cape
    ) {
        PAGE_ROW_H_TIGHT
    } else {
        PAGE_ROW_H
    }
}

fn rows_for(
    game: &crate::game::Game<'_>,
    module: Module,
    s: &Settings,
) -> Vec<(&'static str, Ctl)> {
    let ru = s.language == 1;
    match module {
        Module::Fullbright => vec![(tr(ru, "Full brightness", "Полная яркость"), Ctl::Toggle(s.fullbright))],
        Module::NoHurtCam => vec![
            (tr(ru, "No damage shake", "Без тряски от урона"), Ctl::Toggle(s.no_shake)),
            (tr(ru, "No view bobbing", "Без покачивания камеры"), Ctl::Toggle(s.no_bob)),
        ],
        // No Frame-doubling row: Horizon's FSR 3.1 generation halves
        // real FPS here, and every Preset below forces it Off anyway.
        Module::Perf => {
            let live = live(game);
            // Live readback of the engine culling/latency knobs: these
            // rows write through `perf_apply`, like the rows above.
            let hz = &game.settings.horizon;
            let gpu_culling = match hz.gpu_culling {
                crate::graphics::GpuCullingMode::Auto => 1,
                crate::graphics::GpuCullingMode::On => 2,
                crate::graphics::GpuCullingMode::Off => 0,
            };
            // Off = entity/particle culling Off + leaves Off; Max =
            // Solid leaf shell (SolidAggressive, set manually in the
            // engine UI, reads as Max too); Fast = Hidden leaves (or
            // any other in-between state). FarDetail does not
            // participate: it only affects LOD tiles, none of which
            // exist at lod_distance 0.
            let scene_culling = if matches!(hz.entity_culling, crate::graphics::EntityCullingMode::Off)
                && matches!(hz.particle_culling, crate::graphics::ParticleCullingMode::Off)
                && matches!(hz.leaf_culling, crate::graphics::LeafCullingMode::Off)
            {
                0
            } else if matches!(
                hz.leaf_culling,
                crate::graphics::LeafCullingMode::Solid
                    | crate::graphics::LeafCullingMode::SolidAggressive
            ) {
                2
            } else if matches!(hz.leaf_culling, crate::graphics::LeafCullingMode::Hidden) {
                1
            } else {
                1
            };
            // Exact pair written by the `Perf::ChunkSmoothing` toggle
            // in `redline.rs` (presets now reset budgets to 0/0).
            let chunk_smoothing = hz.chunk_updates == 10 && hz.upload_budget_kib == 3072;
            let low_latency =
                matches!(hz.present_mode, crate::graphics::PresentMode::Mailbox);
            vec![
                (tr(ru, "Preset", "Пресет"), Ctl::Actions { options: if ru { &PRESET_NAMES_RU } else { &PRESET_NAMES } }),
                (
                    tr(ru, "Target fps", "Целевой FPS"),
                    Ctl::Chips {
                        options: &TARGET_NAMES,
                        selected: target_chip(s.perf_target),
                    },
                ),
                (
                    tr(ru, "Upscaling", "Апскейлинг"),
                    Ctl::Chips {
                        options: if ru { &UPSCALE_NAMES_RU } else { &UPSCALE_NAMES },
                        selected: live.upscale,
                    },
                ),
                (
                    tr(ru, "Entities", "Сущности"),
                    Ctl::Chips {
                        options: &ENTITY_NAMES,
                        selected: live.entities,
                    },
                ),
                (tr(ru, "Frame time", "Время кадра"), Ctl::Toggle(s.perf_readout)),
                (tr(ru, "Auto resolution", "Авторазрешение"), Ctl::Toggle(s.perf_auto)),
                (
                    tr(ru, "GPU Culling", "GPU-отсечение"),
                    Ctl::Chips {
                        options: if ru { &["Выкл", "Авто", "Вкл"] } else { &["Off", "Auto", "On"] },
                        selected: gpu_culling,
                    },
                ),
                (
                    tr(ru, "Scene Culling", "Отсечение сцены"),
                    Ctl::Chips {
                        options: if ru { &["Выкл", "Быстр.", "Макс."] } else { &["Off", "Fast", "Max"] },
                        selected: scene_culling,
                    },
                ),
                (tr(ru, "Chunk Smoothing", "Плавные чанки"), Ctl::Toggle(chunk_smoothing)),
                (tr(ru, "Low Latency", "Низкая задержка"), Ctl::Toggle(low_latency)),
            ]
        }
        Module::HeldItems => vec![
            (tr(ru, "Shrink held items", "Уменьшать предметы в руке"), Ctl::Toggle(s.held)),
            (
                tr(ru, "All items", "Все предметы"),
                Ctl::Slider {
                    value: s.held_all,
                    min: HELD_MIN,
                    max: HELD_MAX,
                },
            ),
            (
                tr(ru, "Totem", "Тотем"),
                Ctl::Slider {
                    value: s.held_totem,
                    min: HELD_MIN,
                    max: HELD_MAX,
                },
            ),
            (
                tr(ru, "Sword", "Меч"),
                Ctl::Slider {
                    value: s.held_sword,
                    min: HELD_MIN,
                    max: HELD_MAX,
                },
            ),
            (
                tr(ru, "Axe", "Топор"),
                Ctl::Slider {
                    value: s.held_axe,
                    min: HELD_MIN,
                    max: HELD_MAX,
                },
            ),
            (
                tr(ru, "Shield", "Щит"),
                Ctl::Slider {
                    value: s.held_shield,
                    min: HELD_MIN,
                    max: HELD_MAX,
                },
            ),
            (
                tr(ru, "Utility", "Расходники"),
                Ctl::Slider {
                    value: s.held_util,
                    min: HELD_MIN,
                    max: HELD_MAX,
                },
            ),
            (
                tr(ru, "Totem pop", "Анимация тотема"),
                Ctl::Slider {
                    value: s.totem_pop,
                    min: SMALLEST_POP,
                    max: 100,
                },
            ),
        ],
        Module::ToggleSprint => vec![
            (tr(ru, "Toggle sprint", "Автоспринт"), Ctl::Toggle(s.sprint)),
            (tr(ru, "Key", "Клавиша"), Ctl::Key(KEY_SPRINT)),
            (tr(ru, "HUD label", "Подпись HUD"), Ctl::Toggle(s.sprint_hud)),
        ],
        Module::DecreasedFx => vec![
            (tr(ru, "Turn down effects", "Снижать эффекты"), Ctl::Toggle(s.fx)),
            (
                tr(ru, "All effects", "Все эффекты"),
                Ctl::Slider {
                    value: s.fx_all,
                    min: FX_MIN,
                    max: FX_MAX,
                },
            ),
            (
                tr(ru, "Fire", "Огонь"),
                Ctl::Slider {
                    value: s.fx_fire,
                    min: FX_MIN,
                    max: FX_MAX,
                },
            ),
            (
                tr(ru, "Block overlay", "Оверлей блоков"),
                Ctl::Slider {
                    value: s.fx_block,
                    min: FX_MIN,
                    max: FX_MAX,
                },
            ),
            (
                tr(ru, "Water", "Вода"),
                Ctl::Slider {
                    value: s.fx_water,
                    min: FX_MIN,
                    max: FX_MAX,
                },
            ),
            (
                tr(ru, "Pumpkin", "Тыква"),
                Ctl::Slider {
                    value: s.fx_pumpkin,
                    min: FX_MIN,
                    max: FX_MAX,
                },
            ),
            (
                tr(ru, "Portal", "Портал"),
                Ctl::Slider {
                    value: s.fx_portal,
                    min: FX_MIN,
                    max: FX_MAX,
                },
            ),
            (
                tr(ru, "Vignette", "Виньетка"),
                Ctl::Slider {
                    value: s.fx_vignette,
                    min: FX_MIN,
                    max: FX_MAX,
                },
            ),
            (
                tr(ru, "Powder snow", "Рыхлый снег"),
                Ctl::Slider {
                    value: s.fx_powder,
                    min: FX_MIN,
                    max: FX_MAX,
                },
            ),
        ],
        Module::BetterHitbox => vec![
            (tr(ru, "Show hitboxes", "Показывать хитбоксы"), Ctl::Toggle(s.hitbox)),
            (tr(ru, "Key", "Клавиша"), Ctl::Key(KEY_HITBOX)),
            (tr(ru, "Eye line", "Линия глаз"), Ctl::Toggle(s.hitbox_eye)),
            (tr(ru, "View arrow", "Стрелка взгляда"), Ctl::Toggle(s.hitbox_arrow)),
            (
                tr(ru, "Thickness", "Толщина"),
                Ctl::Slider {
                    value: s.hitbox_width,
                    min: HITBOX_MIN,
                    max: HITBOX_MAX,
                },
            ),
            (
                tr(ru, "Colour", "Цвет"),
                Ctl::Chips {
                    options: if ru { &HITBOX_COLOR_NAMES_RU } else { &HITBOX_COLOR_NAMES },
                    selected: s.hitbox_color as usize,
                },
            ),
        ],
        Module::Weather => vec![(
            tr(ru, "Sky you see", "Небо вокруг вас"),
            Ctl::Chips {
                options: if ru { &WEATHER_NAMES_RU } else { &WEATHER_NAMES },
                selected: s.weather as usize,
            },
        )],
        Module::Zoom => vec![
            (tr(ru, "Hold to zoom", "Держать для зума"), Ctl::Toggle(s.zoom)),
            (
                tr(ru, "Zoom level", "Уровень зума"),
                Ctl::Slider {
                    value: s.zoom_level,
                    min: 2,
                    max: 10,
                },
            ),
            (tr(ru, "Smooth", "Плавно"), Ctl::Toggle(s.zoom_smooth)),
            (tr(ru, "Wheel adjusts zoom", "Колесо мыши — зум"), Ctl::Toggle(s.zoom_wheel)),
        ],
        Module::Map => vec![
            (tr(ru, "Show map", "Показывать карту"), Ctl::Toggle(s.map)),
            (tr(ru, "Key", "Клавиша"), Ctl::Key(KEY_MAP)),
            (tr(ru, "Smooth zoom", "Плавный зум"), Ctl::Toggle(s.map_smooth)),
            (tr(ru, "Block grid", "Сетка блоков"), Ctl::Toggle(s.map_grid)),
            (tr(ru, "Waypoints on map", "Метки на карте"), Ctl::Toggle(s.map_wp)),
            (tr(ru, "Open map", "Открыть карту"), Ctl::Actions { options: if ru { &["Открыть"] } else { &["Open"] } }),
        ],
        Module::Waypoints => vec![
            (tr(ru, "Show waypoints", "Показывать метки"), Ctl::Toggle(s.waypoints)),
            (tr(ru, "Key: add here", "Клавиша: добавить здесь"), Ctl::Key(KEY_WP_ADD)),
            (tr(ru, "Key: show/hide", "Клавиша: показать/скрыть"), Ctl::Key(KEY_WP_SHOW)),
            (tr(ru, "Key: manage", "Клавиша: список меток"), Ctl::Key(KEY_WP_LIST)),
            (tr(ru, "Manage waypoints", "Управление метками"), Ctl::Actions { options: if ru { &["Открыть"] } else { &["Open"] } }),
            (tr(ru, "Death waypoint", "Метка смерти"), Ctl::Toggle(s.wp_death)),
            (tr(ru, "Aurora ribbons", "Световые лучи"), Ctl::Toggle(s.wp_beams)),
            (tr(ru, "Block markers", "Метки блоков"), Ctl::Toggle(s.wp_blocks)),
            (
                tr(ru, "Range", "Дальность"),
                Ctl::Slider {
                    value: s.wp_range,
                    min: WP_RANGE_MIN,
                    max: WP_RANGE_MAX,
                },
            ),
        ],
        Module::FreeCam => {
            if !FREECAM_ENABLED {
                return Vec::new();
            }
            vec![
                (tr(ru, "Free camera", "Свободный обзор"), Ctl::Toggle(s.freecam)),
                (tr(ru, "Key", "Клавиша"), Ctl::Key(KEY_FREECAM)),
                (
                    tr(ru, "Speed", "Скорость"),
                    Ctl::Slider {
                        value: s.freecam_speed,
                        min: FREECAM_SPEED_MIN,
                        max: FREECAM_SPEED_MAX,
                    },
                ),
            ]
        }
        Module::Coordinates => vec![
            (tr(ru, "Show coordinates", "Показывать координаты"), Ctl::Toggle(s.coords)),
            (tr(ru, "Show X", "Показать X"), Ctl::Toggle(s.coords_x)),
            (tr(ru, "Show Y", "Показать Y"), Ctl::Toggle(s.coords_y)),
            (tr(ru, "Show Z", "Показать Z"), Ctl::Toggle(s.coords_z)),
            (tr(ru, "Show Biome", "Показать биом"), Ctl::Toggle(s.coords_biome)),
        ],
        Module::Media => {
            if !MEDIA_ENABLED {
                return Vec::new();
            }
            vec![
                (tr(ru, "Media controls", "Управление медиа"), Ctl::Toggle(s.media)),
                (tr(ru, "Key: previous", "Клавиша: назад"), Ctl::Key(KEY_MEDIA_PREV)),
                (tr(ru, "Key: play/pause", "Клавиша: играть/пауза"), Ctl::Key(KEY_MEDIA_PLAY_PAUSE)),
                (tr(ru, "Key: next", "Клавиша: вперёд"), Ctl::Key(KEY_MEDIA_NEXT)),
                (tr(ru, "Key: stop", "Клавиша: стоп"), Ctl::Key(KEY_MEDIA_STOP)),
            ]
        }
        Module::Fps => vec![
            ("FPS", Ctl::Toggle(s.fps)),
            ("1% low", Ctl::Toggle(s.fps_low)),
            (tr(ru, "Frame time", "Время кадра"), Ctl::Toggle(s.perf_readout)),
            (tr(ru, "Snap to grid", "Прилипание к сетке"), Ctl::Toggle(s.hud_snap)),
            (tr(ru, "Edit HUD layout", "Настроить HUD"), Ctl::Actions { options: if ru { &["Открыть"] } else { &["Open"] } }),
        ],
        Module::Durability => vec![
            (tr(ru, "Show durability", "Показывать прочность"), Ctl::Toggle(s.durability)),
            (tr(ru, "Armor durability", "Прочность брони"), Ctl::Toggle(s.durability_armor)),
            (tr(ru, "Item durability", "Прочность предмета"), Ctl::Toggle(s.durability_item)),
            (tr(ru, "On-hover durability", "Прочность при наведении"), Ctl::Toggle(s.durability_hover)),
            (tr(ru, "Off-hand durability", "Прочность второй руки"), Ctl::Toggle(s.durability_offhand)),
        ],
        Module::MotionBlur => vec![
            (
                tr(ru, "Intensity", "Интенсивность"),
                Ctl::Slider {
                    value: s.motion_blur_intensity,
                    min: 10,
                    max: 200,
                },
            ),
            (
                tr(ru, "Max Blur", "Макс. размытие"),
                Ctl::Slider {
                    value: s.motion_blur_max,
                    min: 1,
                    max: 10,
                },
            ),
            (
                tr(ru, "Samples", "Сэмплы"),
                Ctl::Chips {
                    options: &["4", "8", "12", "16"],
                    selected: s.motion_blur_samples as usize,
                },
            ),
            (
                tr(ru, "Min Speed", "Мин. скорость"),
                Ctl::Slider {
                    value: s.motion_blur_min_speed,
                    min: 0,
                    max: 20,
                },
            ),
            (tr(ru, "Disable in Menus", "Откл. в меню"), Ctl::Toggle(s.motion_blur_no_gui)),
        ],
        Module::Cape => vec![
            (tr(ru, "Wear cape", "Носить плащ"), Ctl::Toggle(s.cape)),
            (tr(ru, "Picture", "Файл"), Ctl::Actions { options: if ru { &CAPE_ACTIONS_RU } else { &CAPE_ACTIONS } }),
            (tr(ru, "Folder", "Папка"), Ctl::Actions { options: if ru { &["Открыть папку плащей"] } else { &["Open capes folder"] } }),
            (
                tr(ru, "Speed", "Скорость"),
                Ctl::Slider {
                    value: s.cape_speed,
                    min: CAPE_SPEED_MIN,
                    max: CAPE_SPEED_MAX,
                },
            ),
            (tr(ru, "Cloth physics", "Физика ткани"), Ctl::Toggle(s.cape_flow)),
            (
                tr(ru, "Lunar import", "Импорт с Lunar"),
                Ctl::Actions {
                    options: if ru { &CAPE_LUNAR_ACTIONS_RU } else { &CAPE_LUNAR_ACTIONS },
                },
            ),
        ],
    }
}

/// A click in the menu: returns true when a setting changed.
pub(super) fn click(
    game: &crate::game::Game<'_>,
    rect: [f32; 4],
    mouse: [f32; 2],
    button: i32,
) -> bool {
    ensure(game);
    sync_waypoints(game);
    // The delete-all confirmation modal owns every click while it is
    // open: its Delete button deletes, anything else (Cancel included)
    // only closes it, and nothing reaches the GUI underneath.
    if STATE.with_borrow(|st| st.cape_delete_confirm) {
        let (_, delete, _) =
            cape_delete_confirm_rects(rect[2], rect[3], current().language == 1);
        if button == 0 && inside(delete, mouse) {
            execute_cape_delete(game);
        } else {
            STATE.with_borrow_mut(|st| st.cape_delete_confirm = false);
        }
        return true;
    }
    let view = STATE.with_borrow(|st| st.view);
    if view == View::Map {
        return click_map(rect[2], rect[3], mouse, button);
    }
    // Left button everywhere; right-click (button 1) only on the Menu
    // list itself, where it opens a card's options page (routed in the
    // card loop below). Create/Manage and module pages stay left-only.
    let on_menu_list =
        view == View::Menu && STATE.with_borrow(|st| st.page).is_none();
    if button != 0 && !(button == 1 && on_menu_list) {
        return false;
    }
    match view {
        View::Create => return click_create(rect[2], rect[3], mouse),
        View::Manage => return click_manage(rect[2], rect[3], mouse),
        View::Menu | View::Map => {}
    }
    let l = layout(rect[2], rect[3]);
    let page = STATE.with_borrow(|st| st.page);

    // A press on the grid's scrollbar grabs the thumb (left button
    // only); it must not fall through to the card it covers.
    if button == 0 && page.is_none() && menu_scrollbar_hit(mouse, rect) {
        scrollbar_start(&l, mouse);
        return true;
    }

    if inside(l.close, mouse) {
        if STATE.with_borrow_mut(|st| st.fx.hud_drag.take()).is_some() {
            save(game, &current());
        }
        STATE.with_borrow_mut(|st| st.close = true);
        return true;
    }

    if inside(l.edit_hud, mouse) {
        STATE.with_borrow_mut(|st| {
            st.fx.edit = true;
            st.fx.hud_drag = None;
        });
        return true;
    }

    // The EN|RU pill sets the interface language; `commit` marks the
    // settings dirty and the frame flush persists the diff, and every
    // draw reads `current()` so all localized strings switch live.
    if inside(l.lang_en, mouse) || inside(l.lang_ru, mouse) {
        let target = if inside(l.lang_ru, mouse) { 1 } else { 0 };
        let mut s = current();
        if s.language != target {
            s.language = target;
            commit(game, s);
        }
        return true;
    }

    // The pills belong to the list view; module pages reach it again
    // through the back button.
    for (category, r) in l.pills.iter().filter(|_| page.is_none()) {
        if inside(*r, mouse) {
            STATE.with_borrow_mut(|st| {
                st.filter = *category;
                st.page = None;
                st.menu_scroll_f = 0.0;
                st.menu_scroll_target = 0.0;
                st.fx.page = 0.0;
                st.fx.intro = 0.0;
            });
            return true;
        }
    }

    if page.is_none() && inside(l.perf_pill, mouse) {
        STATE.with_borrow_mut(|st| {
            st.page = Some(Module::Perf);
            st.menu_scroll_f = 0.0;
            st.menu_scroll_target = 0.0;
            st.fx.page = 0.0;
        });
        return true;
    }

    if page.is_none() && inside(l.cape, mouse) {
        STATE.with_borrow_mut(|st| {
            st.page = Some(Module::Cape);
            st.menu_scroll_f = 0.0;
            st.menu_scroll_target = 0.0;
            st.fx.page = 0.0;
        });
        return true;
    }

    if page.is_none() {
        // Cards are laid out fractionally and their rects can extend
        // past the list clip (the partial edge rows); only the part
        // inside the clip — the part drawn — is clickable. Left-click
        // anywhere on a card toggles it (the toggle pill is an
        // indicator only); left-click on its Gear button or a
        // right-click anywhere on it opens its options page.
        let in_list = inside(l.list_clip, mouse);
        for card in &l.cards {
            if !in_list || !inside(card.rect, mouse) {
                continue;
            }
            if button == 1 || inside(card.gear, mouse) {
                STATE.with_borrow_mut(|st| {
                    st.page = Some(card.module);
                    st.menu_scroll_f = 0.0;
                    st.menu_scroll_target = 0.0;
                    st.fx.page = 0.0;
                });
                return true;
            }
            let mut s = current();
            card.module.toggle(&mut s);
            commit(game, s);
            return true;
        }
        return false;
    }

    let Some(module) = page else { return false };
    if inside(l.back, mouse) {
        STATE.with_borrow_mut(|st| {
            st.page = None;
            st.menu_scroll_f = 0.0;
            st.menu_scroll_target = 0.0;
            st.create.field = Field::Name;
            st.fx.page = 0.0;
            st.fx.intro = 0.0;
        });
        return true;
    }
    // Header state pill toggles the module itself (Cape/Perf have none).
    if let Some(pill) = header_state_pill(&l, module)
        && inside(pill, mouse)
    {
        let mut s = current();
        module.toggle(&mut s);
        commit(game, s);
        return true;
    }
    let rows = rows_for(game, module, &current());
    // `right` is the band edge (cape import/delete anchor there);
    // row controls anchor 14px inside it, matching draw_page.
    let right = l.panel[0] + l.panel[2] - PAD;
    let control_right = right - 14.0;
    let rows_top = page_rows_top(&l) + page_dy();
    let viewport_bottom = page_viewport_bottom(&l);
    let content_h = page_content_height(module, &rows);
    let mut y = rows_top;
    for (i, (_, ctl)) in rows.iter().enumerate() {
        let height = page_fitted_row_height(&l, module, ctl, content_h, rows_top);
        let mut change = None;
        match ctl {
            Ctl::Toggle(_) => {
                let r = [control_right - SW_W, y, SW_W, height];
                if inside(r, mouse) {
                    change = Some(Act::Flip);
                }
            }
            Ctl::Slider { value, min, max } => {
                let r = slider_rect(control_right, y, height);
                if inside(r, mouse) {
                    let t = ((mouse[0] - r[0]) / r[2]).clamp(0.0, 1.0);
                    let span = f32::from((*max).saturating_sub(*min));
                    let v = f32::from(*min) + t * span;
                    let _ = value;
                    // Holding the button keeps the slider on the pointer, so a
                    // drag sets one value the whole way instead of just where
                    // the press landed.
                    STATE.with_borrow_mut(|st| st.fx.slider_grab = Some((module, i)));
                    change = Some(Act::Value(v.round() as u8));
                }
            }
            Ctl::Chips { options, .. } | Ctl::Actions { options } => {
                for (k, rect) in chip_rects(options, y, height, control_right).iter().enumerate() {
                    if inside(*rect, mouse) {
                        change = Some(Act::Chip(k));
                        break;
                    }
                }
            }
            Ctl::Key(index) => {
                // The same label the row draws, so the hit rect is the
                // chip on screen even mid-capture ("Press a key...").
                let binding = STATE.with_borrow(|st| st.fx.binding) == Some(*index);
                let bound = game
                    .mod_key(ID, KEYS[*index].0)
                    .map(|(key, _)| key)
                    .unwrap_or_else(|| KEYS[*index].2.to_owned());
                let ru = current().language == 1;
                let label = if binding {
                    tr(ru, "Press a key...", "Нажмите клавишу…").to_owned()
                } else {
                    key_label(&bound, ru)
                };
                if inside(key_chip_rect(&label, control_right, y, height), mouse) {
                    change = Some(Act::Bind);
                }
            }
        }
        // A click in the footer zone (at/below the page viewport
        // bottom) never actuates a row, even if a floor-bound row's
        // rect extends under the pointer there — hit-testing stops
        // at exactly the edge the draw clips to.
        let change = if mouse[1] < viewport_bottom { change } else { None };
        if let Some(act) = change {
            // A row took the click: the URL field gives up the focus.
            STATE.with_borrow_mut(|st| st.create.field = Field::Name);
            let mut s = current();
            apply(game, module, i, act, &mut s);
            commit(game, s);
            return true;
        }
        y += height;
        if module == Module::Cape && i == CAPE_FOLDER_ROW {
            let left = l.panel[0] + PAD + CAPE_CARD_W + CAPE_COL_GAP + 14.0;
            let (field, paste, download, _) =
                cape_import_rects(left, right, y, current().language == 1);
            if inside(field, mouse) && mouse[1] < viewport_bottom {
                STATE.with_borrow_mut(|st| st.create.field = Field::CapeImport);
                return true;
            }
            if inside(paste, mouse) && mouse[1] < viewport_bottom {
                cape_import_paste();
                return true;
            }
            if inside(download, mouse) && mouse[1] < viewport_bottom {
                cape_import_start(game);
                return true;
            }
            y += cape_import_advance(module, i);
        }
    }
    // The Delete Capes button under the caption: it only opens the
    // confirmation modal. `y` here is the rows' bottom, exactly as in
    // the draw, so the rect is the drawn button's.
    if module == Module::Cape
        && STATE.with_borrow(|st| !st.cape_names.is_empty())
    {
        let footer_top = l.panel[1] + l.panel[3] - FOOTER_H;
        if let Some(rect) =
            cape_delete_button_rect(right, y, footer_top, current().language == 1)
            && inside(rect, mouse)
        {
            STATE.with_borrow_mut(|st| st.cape_delete_confirm = true);
            return true;
        }
    }
    false
}

enum Act {
    Flip,
    Value(u8),
    Chip(usize),
    /// Start listening for the key a row should be bound to.
    Bind,
}

fn apply(
    game: &crate::game::Game<'_>,
    module: Module,
    row: usize,
    act: Act,
    s: &mut Settings,
) {
    match (module, row) {
        (Module::FreeCam, _) if !FREECAM_ENABLED => {}
        (Module::Media, _) if !MEDIA_ENABLED => {}
        (Module::Fullbright, 0) => s.fullbright = !s.fullbright,
        (Module::NoHurtCam, 0) => s.no_shake = !s.no_shake,
        (Module::NoHurtCam, 1) => s.no_bob = !s.no_bob,
        (Module::Perf, 0) => {
            if let Act::Chip(k) = act {
                STATE.with_borrow_mut(|st| st.perf = Some(Perf::Preset(k)));
            }
        }
        (Module::Perf, 1) => {
            if let Act::Chip(k) = act {
                s.perf_target = k as u8 + 1;
                STATE.with_borrow_mut(|st| st.perf = Some(Perf::Target));
            }
        }
        (Module::Perf, 2) => {
            if let Act::Chip(k) = act {
                STATE.with_borrow_mut(|st| st.perf = Some(Perf::Upscale(k)));
            }
        }
        (Module::Perf, 3) => {
            if let Act::Chip(k) = act {
                STATE.with_borrow_mut(|st| st.perf = Some(Perf::Entities(k)));
            }
        }
        (Module::Perf, 4) => s.perf_readout = !s.perf_readout,
        (Module::Perf, 5) => s.perf_auto = !s.perf_auto,
        (Module::Perf, 6) => {
            if let Act::Chip(k) = act {
                STATE.with_borrow_mut(|st| st.perf = Some(Perf::GpuCulling(k as u8)));
            }
        }
        (Module::Perf, 7) => {
            if let Act::Chip(k) = act {
                STATE.with_borrow_mut(|st| st.perf = Some(Perf::SceneCulling(k as u8)));
            }
        }
        (Module::Perf, 8) => {
            // Toggle means our exact smoothed pair (see readback).
            let h = &game.settings.horizon;
            let on = !(h.chunk_updates == 10 && h.upload_budget_kib == 3072);
            STATE.with_borrow_mut(|st| st.perf = Some(Perf::ChunkSmoothing(on)));
        }
        (Module::Perf, 9) => {
            let on = !matches!(
                game.settings.horizon.present_mode,
                crate::graphics::PresentMode::Mailbox
            );
            STATE.with_borrow_mut(|st| st.perf = Some(Perf::LowLatency(on)));
        }
        (Module::HeldItems, 0) => s.held = !s.held,
        (Module::HeldItems, 1) => {
            // "All items" sets every kind, so one drag shrinks everything.
            if let Act::Value(v) = act {
                let v = v.clamp(HELD_MIN, HELD_MAX);
                s.held_all = v;
                s.held_totem = v;
                s.held_sword = v;
                s.held_axe = v;
                s.held_shield = v;
                s.held_util = v;
            }
        }
        (Module::HeldItems, 2) => {
            if let Act::Value(v) = act {
                s.held_totem = v.clamp(HELD_MIN, HELD_MAX);
            }
        }
        (Module::HeldItems, 3) => {
            if let Act::Value(v) = act {
                s.held_sword = v.clamp(HELD_MIN, HELD_MAX);
            }
        }
        (Module::HeldItems, 4) => {
            if let Act::Value(v) = act {
                s.held_axe = v.clamp(HELD_MIN, HELD_MAX);
            }
        }
        (Module::HeldItems, 5) => {
            if let Act::Value(v) = act {
                s.held_shield = v.clamp(HELD_MIN, HELD_MAX);
            }
        }
        (Module::HeldItems, 6) => {
            if let Act::Value(v) = act {
                s.held_util = v.clamp(HELD_MIN, HELD_MAX);
            }
        }
        (Module::HeldItems, 7) => {
            if let Act::Value(v) = act {
                s.totem_pop = v.clamp(SMALLEST_POP, 100);
            }
        }
        (Module::ToggleSprint, 0) => s.sprint = !s.sprint,
        (Module::ToggleSprint, 1) => {
            if let Act::Bind = act {
                STATE.with_borrow_mut(|st| st.fx.binding = Some(KEY_SPRINT));
            }
        }
        (Module::ToggleSprint, 2) => s.sprint_hud = !s.sprint_hud,
        (Module::DecreasedFx, 0) => s.fx = !s.fx,
        (Module::DecreasedFx, 1) => {
            // "All effects" sets every kind, so one drag calms the whole screen.
            if let Act::Value(v) = act {
                let v = v.clamp(FX_MIN, FX_MAX);
                s.fx_all = v;
                s.fx_fire = v;
                s.fx_block = v;
                s.fx_water = v;
                s.fx_pumpkin = v;
                s.fx_portal = v;
                s.fx_vignette = v;
                s.fx_powder = v;
            }
        }
        (Module::DecreasedFx, 2) => {
            if let Act::Value(v) = act {
                s.fx_fire = v.clamp(FX_MIN, FX_MAX);
            }
        }
        (Module::DecreasedFx, 3) => {
            if let Act::Value(v) = act {
                s.fx_block = v.clamp(FX_MIN, FX_MAX);
            }
        }
        (Module::DecreasedFx, 4) => {
            if let Act::Value(v) = act {
                s.fx_water = v.clamp(FX_MIN, FX_MAX);
            }
        }
        (Module::DecreasedFx, 5) => {
            if let Act::Value(v) = act {
                s.fx_pumpkin = v.clamp(FX_MIN, FX_MAX);
            }
        }
        (Module::DecreasedFx, 6) => {
            if let Act::Value(v) = act {
                s.fx_portal = v.clamp(FX_MIN, FX_MAX);
            }
        }
        (Module::DecreasedFx, 7) => {
            if let Act::Value(v) = act {
                s.fx_vignette = v.clamp(FX_MIN, FX_MAX);
            }
        }
        (Module::DecreasedFx, 8) => {
            if let Act::Value(v) = act {
                s.fx_powder = v.clamp(FX_MIN, FX_MAX);
            }
        }
        (Module::BetterHitbox, 0) => s.hitbox = !s.hitbox,
        (Module::BetterHitbox, 1) => {
            if let Act::Bind = act {
                STATE.with_borrow_mut(|st| st.fx.binding = Some(KEY_HITBOX));
            }
        }
        (Module::BetterHitbox, 2) => s.hitbox_eye = !s.hitbox_eye,
        (Module::BetterHitbox, 3) => s.hitbox_arrow = !s.hitbox_arrow,
        (Module::BetterHitbox, 4) => {
            if let Act::Value(v) = act {
                s.hitbox_width = v.clamp(HITBOX_MIN, HITBOX_MAX);
            }
        }
        (Module::BetterHitbox, 5) => {
            if let Act::Chip(k) = act {
                s.hitbox_color = (k as u8).min(3);
            }
        }
        (Module::Weather, 0) => {
            if let Act::Chip(k) = act {
                s.weather = k as u8;
            }
        }
        (Module::Zoom, 0) => s.zoom = !s.zoom,
        (Module::Zoom, 1) => {
            if let Act::Value(v) = act {
                s.zoom_level = v.clamp(2, 10);
            }
        }
        (Module::Zoom, 2) => s.zoom_smooth = !s.zoom_smooth,
        (Module::Zoom, 3) => s.zoom_wheel = !s.zoom_wheel,
        (Module::FreeCam, 0) => s.freecam = !s.freecam,
        (Module::FreeCam, 1) => {
            if let Act::Bind = act {
                STATE.with_borrow_mut(|st| st.fx.binding = Some(KEY_FREECAM));
            }
        }
        (Module::FreeCam, 2) => {
            if let Act::Value(v) = act {
                s.freecam_speed = v.clamp(FREECAM_SPEED_MIN, FREECAM_SPEED_MAX);
            }
        }
        (Module::Coordinates, 0) => s.coords = !s.coords,
        (Module::Coordinates, 1) => s.coords_x = !s.coords_x,
        (Module::Coordinates, 2) => s.coords_y = !s.coords_y,
        (Module::Coordinates, 3) => s.coords_z = !s.coords_z,
        (Module::Coordinates, 4) => s.coords_biome = !s.coords_biome,
        (Module::Fps, 0) => s.fps = !s.fps,
        (Module::Fps, 1) => s.fps_low = !s.fps_low,
        (Module::Fps, 2) => s.perf_readout = !s.perf_readout,
        (Module::Fps, 3) => s.hud_snap = !s.hud_snap,
        (Module::Fps, 4) => {
            if let Act::Chip(0) = act {
                STATE.with_borrow_mut(|st| st.fx.edit = true);
            }
        }
        (Module::Durability, 0) => s.durability = !s.durability,
        (Module::Durability, 1) => s.durability_armor = !s.durability_armor,
        (Module::Durability, 2) => s.durability_item = !s.durability_item,
        (Module::Durability, 3) => s.durability_hover = !s.durability_hover,
        (Module::Durability, 4) => s.durability_offhand = !s.durability_offhand,
        (Module::MotionBlur, 0) => {
            if let Act::Value(v) = act {
                s.motion_blur_intensity = v.clamp(10, 200);
            }
        }
        (Module::MotionBlur, 1) => {
            if let Act::Value(v) = act {
                s.motion_blur_max = v.clamp(1, 10);
            }
        }
        (Module::MotionBlur, 2) => {
            if let Act::Chip(k) = act {
                if k < 4 {
                    s.motion_blur_samples = k as u8;
                }
            }
        }
        (Module::MotionBlur, 3) => {
            if let Act::Value(v) = act {
                s.motion_blur_min_speed = v.min(20);
            }
        }
        (Module::MotionBlur, 4) => s.motion_blur_no_gui = !s.motion_blur_no_gui,
        (Module::Media, 0) => s.media = !s.media,
        (Module::Media, 1) => {
            if let Act::Bind = act {
                STATE.with_borrow_mut(|st| st.fx.binding = Some(KEY_MEDIA_PREV));
            }
        }
        (Module::Media, 2) => {
            if let Act::Bind = act {
                STATE.with_borrow_mut(|st| st.fx.binding = Some(KEY_MEDIA_PLAY_PAUSE));
            }
        }
        (Module::Media, 3) => {
            if let Act::Bind = act {
                STATE.with_borrow_mut(|st| st.fx.binding = Some(KEY_MEDIA_NEXT));
            }
        }
        (Module::Media, 4) => {
            if let Act::Bind = act {
                STATE.with_borrow_mut(|st| st.fx.binding = Some(KEY_MEDIA_STOP));
            }
        }
        (Module::Cape, 0) => s.cape = !s.cape,
        (Module::Cape, 1) => {
            if let Act::Chip(k) = act {
                // Entries are Default (0) then each picture in the
                // folder; Prev and Next wrap round the whole set. With
                // an empty folder the set is just Default, so both stay.
                let total = STATE.with_borrow(|st| st.cape_names.len()) as u16 + 1;
                match k {
                    0 => s.cape_file = ((u16::from(s.cape_file) + total - 1) % total) as u8,
                    1 => s.cape_file = ((u16::from(s.cape_file) + 1) % total) as u8,
                    2 => s.cape_file = 0,
                    3 => STATE.with_borrow_mut(|st| st.cape_reload = true),
                    _ => {}
                }
            }
        }
        (Module::Cape, 2) => {
            if let Act::Chip(0) = act {
                STATE.with_borrow_mut(|st| st.cape_reload = true);
                let _ = std::process::Command::new("xdg-open")
                    .arg(cape_dir(game))
                    .spawn();
            }
        }
        (Module::Cape, 3) => {
            if let Act::Value(v) = act {
                s.cape_speed = v.clamp(CAPE_SPEED_MIN, CAPE_SPEED_MAX);
            }
        }
        (Module::Cape, 4) => s.cape_flow = !s.cape_flow,
        (Module::Cape, 5) => {
            if let Act::Chip(k) = act {
                STATE.with_borrow_mut(|st| st.lunar = Some(k == 0));
            }
        }
        (Module::Map, 0) => s.map = !s.map,
        (Module::Map, 1) => {
            if let Act::Bind = act {
                STATE.with_borrow_mut(|st| st.fx.binding = Some(KEY_MAP));
            }
        }
        (Module::Map, 2) => s.map_smooth = !s.map_smooth,
        (Module::Map, 3) => s.map_grid = !s.map_grid,
        (Module::Map, 4) => s.map_wp = !s.map_wp,
        (Module::Map, 5) => {
            if let Act::Chip(0) = act {
                STATE.with_borrow_mut(|st| st.pending_view = Some(View::Map));
            }
        }
        (Module::Waypoints, 0) => s.waypoints = !s.waypoints,
        (Module::Waypoints, 1) => {
            if let Act::Bind = act {
                STATE.with_borrow_mut(|st| st.fx.binding = Some(KEY_WP_ADD));
            }
        }
        (Module::Waypoints, 2) => {
            if let Act::Bind = act {
                STATE.with_borrow_mut(|st| st.fx.binding = Some(KEY_WP_SHOW));
            }
        }
        (Module::Waypoints, 3) => {
            if let Act::Bind = act {
                STATE.with_borrow_mut(|st| st.fx.binding = Some(KEY_WP_LIST));
            }
        }
        (Module::Waypoints, 4) => {
            if let Act::Chip(0) = act {
                STATE.with_borrow_mut(|st| st.pending_view = Some(View::Manage));
            }
        }
        (Module::Waypoints, 5) => s.wp_death = !s.wp_death,
        (Module::Waypoints, 6) => s.wp_beams = !s.wp_beams,
        (Module::Waypoints, 7) => s.wp_blocks = !s.wp_blocks,
        (Module::Waypoints, 8) => {
            if let Act::Value(v) = act {
                s.wp_range = v.clamp(WP_RANGE_MIN, WP_RANGE_MAX);
            }
        }
        _ => {}
    }
}

/// A binding's short name: `key.keyboard.right.shift` reads "RShift".
fn key_label(key: &str, ru: bool) -> String {
    let name = key.strip_prefix("key.keyboard.").unwrap_or(key);
    if let Some(button) = name.strip_prefix("key.mouse.") {
        let mut chars = button.chars();
        let first = chars.next().map(|c| c.to_ascii_uppercase()).unwrap_or('?');
        return format!("{} {first}{}", tr(ru, "Mouse", "Мышь"), chars.as_str());
    }
    match name {
        "right.shift" => "RShift".to_owned(),
        "left.shift" => "LShift".to_owned(),
        "left.control" => "LCtrl".to_owned(),
        "right.control" => "RCtrl".to_owned(),
        "left.alt" => "LAlt".to_owned(),
        "right.alt" => "RAlt".to_owned(),
        "space" => tr(ru, "Space", "Пробел").to_owned(),
        "escape" => "Esc".to_owned(),
        "tab" => "Tab".to_owned(),
        "enter" => "Enter".to_owned(),
        "backspace" => "Backspace".to_owned(),
        other => other.to_uppercase(),
    }
}
