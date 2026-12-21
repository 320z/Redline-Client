// Redline theme tokens: colours, sizes, spacing and radii.
//
// Plain `//` and not `//!`: horizon-mixins rejects a module source that opens
// with a file attribute, and a `//!` doc comment is one.
//
// DESIGN.md is the human-readable copy of this file; the values here are
// the ones the code uses. Change a token here, not a literal in a screen.

/// Primary text and the on-knob: `#F2F4F8`.
pub const INK: [u8; 3] = [242, 244, 248];
/// Secondary text and icons: `#9299A5`.
pub const INK_DIM: [u8; 3] = [146, 153, 165];
/// Captions, placeholders and the footer: `#60676F`.
pub const INK_FAINT: [u8; 3] = [96, 102, 111];

/// The one accent: a muted, desaturated red, `#A85A5A`. Active and
/// selected states only — on-switch tracks, the pill dot, the search
/// caret. Never text (the baked strips hold only the three ink tiers)
/// and never a large fill.
pub const ACCENT: [u8; 3] = [168, 90, 90];
/// `ACCENT` as an `native_fill` ARGB colour.
pub const ACCENT_ARGB: u32 = 0xFFA85A5A;
/// Danger-action fill (e.g. the cape-delete confirm button): a stronger
/// red than the muted accent, reserved for destructive actions.
pub const DANGER_ARGB: u32 = 0xFFC23333;
/// `DANGER_ARGB` mixed ~12% toward white: the danger buttons' hover
/// fill, the lift `CHIP_ON` gives the neighbouring chips on hover.
pub const DANGER_HOT_ARGB: u32 = 0xFFC94C4C;
/// Rich coral for a module card's enabled bottom bar (`#D8514C`) — the
/// saturated counterpart to the muted `ACCENT`, used only for that one
/// small bar (lerped from `CARD_INSET_ARGB` by the knob's travel).
pub const ACCENT_RICH_ARGB: u32 = 0xFFD8514C;
/// Recessed inset fill for a card's icon badge and bottom bar at rest:
/// white at ~5% alpha (12) over the dark card glass.
pub const CARD_INSET_ARGB: u32 = 0x0CFF_FFFF;
/// Dark-coral badge fill at full enable (α140): the `mix_argb` target
/// the badge colour lerps to as the knob travels, under the white icon.
pub const CARD_BADGE_ON_ARGB: u32 = 0x8C9E3A36;
/// Grid scrollbar in the panel's right gutter: a faint track and a
/// muted capsule thumb that brightens on hover/drag (in `draw_grid`).
pub const SCROLLBAR_TRACK_ARGB: u32 = 0x14FF_FFFF;
pub const SCROLLBAR_THUMB_ARGB: u32 = 0x59FF_FFFF;
pub const SCROLLBAR_THUMB_HOT_ARGB: u32 = 0x9EFF_FFFF;
/// `INK` as an ARGB colour (the S0 Body face tint / `native_sprite` tint).
pub const INK_ARGB: u32 = 0xFFF2F4F8;
/// `INK_DIM` as an ARGB colour (the S0 Dim face tint).
pub const INK_DIM_ARGB: u32 = 0xFF9299A5;
/// `INK_FAINT` as an `native_fill` ARGB colour.
pub const INK_FAINT_ARGB: u32 = 0xFF60676F;
/// Hairline rules: white at 15%. Full rules only; the pilot dropped the
/// travelling glint and the partial top-of-card line.
pub const HAIRLINE: u32 = 0x26FFFFFF;
/// Full-screen scrim behind the panel: black at ~35%. Darker than the
/// old 25% now that the menu no longer requests the engine blur
/// (Step B): the scrim + near-opaque glass gradient carry the depth
/// over the sharp world behind instead.
pub const SCRIM: u32 = 0x59000000;
/// Waypoint modal backdrop (Create/Manage over the map or menu):
/// black at ~69%, dimmer than `SCRIM` so the modal keeps focus over
/// the bright terrain behind it.
pub const MODAL_BACKDROP: u32 = 0xB0000000;
/// The floating menu panel's baked glass gradient, top to bottom
/// (`build_image` mixes these like the PANEL gradient): rich obsidian
/// at alpha 228 (~89%) over the backdrop — the baked PANEL piece is
/// near-opaque. Deep enough that bright terrain behind the menu
/// cannot muddy the cards, with the edge-lightened rim kept crisp.
// GLASS_ARGB (the runtime-fill version) is retired: nothing else
// used it once the shape was baked (task 6b).
pub const GLASS_GRAD_TOP: [f32; 3] = [20.0, 23.0, 32.0];
pub const GLASS_GRAD_BOTTOM: [f32; 3] = [11.0, 13.0, 19.0];
pub const GLASS_ALPHA: f32 = 228.0;

/// Switch track at rest, `#2E3238`: the runtime pill blends from this to
/// `ACCENT` as the knob travels, so the colour change is a fade driven
/// by the same ease, not a snap at the midpoint.
pub const TRACK_OFF_RGB: [u8; 3] = [46, 50, 56];
/// Switch knob colours, baked into the knob pieces: rest `#9AA3AD`,
/// on `#F5F6F8`. Both light, so the on/off read comes from the track.
pub const KNOB_OFF_RGB: [u8; 3] = [154, 163, 173];
pub const KNOB_ON_RGB: [u8; 3] = [245, 246, 248];

/// Baked panel gradient, top to bottom (alpha 244 in `build_image`).
pub const PANEL_GRADIENT_TOP: [f32; 3] = [20.0, 21.0, 25.0];
pub const PANEL_GRADIENT_BOTTOM: [f32; 3] = [9.0, 10.0, 12.0];
/// Baked white-alpha fills (see DESIGN.md): chip rest/on, field rest.
/// Card fills are vertical elevation gradients in `build_image`:
/// interior alpha lerps top→bottom between these pairs (the baked
/// edge band adds its specular rim on top), so cards read as raised
/// dark-glass tiles over the panel instead of flat fills.
pub const CARD_GRAD_TOP: f32 = 24.0;
pub const CARD_GRAD_BOTTOM: f32 = 10.0;
pub const CARD_HOT_GRAD_TOP: f32 = 36.0;
pub const CARD_HOT_GRAD_BOTTOM: f32 = 16.0;
/// Enabled-card ambient: coral alpha at the card top, fading to zero
/// by `CARD_ON_FADE_V` of the card height (baked into CARD_ON).
pub const CARD_ON_TOP_ALPHA: f32 = 26.0;
pub const CARD_ON_FADE_V: f32 = 0.55;
pub const CHIP_ALPHA: f32 = 9.0;
pub const CHIP_ON_ALPHA: f32 = 30.0;
pub const FIELD_ALPHA: f32 = 14.0;

// The panel's layout, in GUI pixels, on the 4px spacing grid.
pub const PANEL_W: f32 = 660.0;
// Header 56 + pills zone 44 + list top gap 8 + grid viewport 348
// (exactly three 108px card rows + two 12px gaps, see GRID_CARD_H) +
// bottom gap 8 + footer zone 32 = 496. The panel is clamped to
// screen − 24, so margins stay ≥12px on every side.
pub const PANEL_H: f32 = 496.0;
pub const PAD: f32 = 16.0;
pub const HEADER_H: f32 = 56.0;
/// The footer zone below its hairline: rule at `panel_bottom − FOOTER_H`,
/// text baseline at `panel_bottom − PAD`.
pub const FOOTER_H: f32 = 32.0;
pub const GAP: f32 = 8.0;
// Category pills under the header (pilot v3): All / Visual / Utility
// left-aligned, Cape far right. Zone height includes the padding above
// and below the pills, centred on PILL_H.
pub const PILL_H: f32 = 28.0;
pub const PILL_ZONE_H: f32 = 44.0;
pub const PILL_PAD_X: f32 = 16.0;
/// Smallest pill width, so short labels ("All", "Cape") keep the same
/// clean proportions as the longer ones; labels centre in the full
/// pill and the active pill is marked by its fill + bottom accent bar.
pub const PILL_MIN_W: f32 = 62.0;

// The module list (pilot v3 composition, see DESIGN.md): one row per
// module, full panel width, hairline separators, no per-row boxes.
// Row height = min(LIST_ROW_H, available / row count), floored at
// LIST_ROW_H_MIN. The floor binds once the panel drops below ≈334px
// (GUI height below ≈358): rows then hold 16px and spill past the
// footer rule — there is no scrolling to fall back on. At GUI 360
// (720p) rows run ≈16.2px and still fit; at very short heights they
// compress below the icon size, where the centred icon glyph's own
// margins absorb the overlap.
pub const LIST_ROW_H: f32 = 36.0;
pub const LIST_ROW_H_MIN: f32 = 16.0;
/// Baked icon footprint in GUI px (20px cells).
pub const LIST_ICON: f32 = 20.0;
/// Row side padding: icon inset from the row edge, switch inset at right.
pub const LIST_PAD_X: f32 = 12.0;
/// Gap between icon and name, name/status and chevron.
pub const LIST_GAP: f32 = 8.0;
/// Gap between a row's measured status text and the chevron anchored
/// after it. Wider than LIST_GAP: the longest status ("On 240 fps")
/// otherwise ends a few pixels from the chevron's stroke.
pub const LIST_STATUS_GAP: f32 = 16.0;
/// Separator between rows; colour is HAIRLINE.
pub const LIST_SEP_H: f32 = 1.0;
/// Hover fill: white at this alpha (0-255), scaled by the row's eased
/// hover value. A lighten only — no box, no lift.
pub const LIST_HOVER_ALPHA: u32 = 18;
// The 3-column module-card grid (Phase 2 `menu_logic`): cards are sized
// from the panel width at layout time ((panel − 2·PAD − 2·GRID_GAP) / 3),
// so only the count, gap, card height and inset are tokens here.
pub const GRID_COLS: usize = 3;
pub const GRID_GAP: f32 = 12.0;
pub const GRID_CARD_H: f32 = 108.0;
pub const GRID_CARD_PAD: f32 = 12.0;
/// Side of a card's gear (options) button.
pub const GEAR_BTN: f32 = 24.0;
/// Header controls: one height, sitting on the top padding line.
pub const HEADER_CONTROL_H: f32 = 28.0;
/// Desired search-field width; the header layout shrinks it toward
/// this floor on narrow panels so the wordmark, language pill and
/// Edit HUD button never overlap (see `layout_inner`).
pub const SEARCH_W: f32 = 176.0;
pub const SEARCH_MIN_W: f32 = 72.0;
pub const SW_W: f32 = 32.0;
pub const SW_H: f32 = 18.0;
/// The baked knob piece is 28 texels = 14 GUI px; the travel in
/// `draw_switch` is derived from this, so the two cannot drift.
pub const KNOB: f32 = 14.0;
/// Rows one module's page may have; the animation arrays are sized by it.
/// Performance uses 10 (preset/target/upscale/entities/readout/auto plus
/// culling/latency/smoothing); 12 leaves headroom without resizing arrays
/// per module — every slot allocates the same capacity either way.
pub const ROWS_PER_MODULE: usize = 12;

// Module pages (task 6-i): quiet hairline-separated list rows on the same
// glass panel as the menu list. Label left, control right, one row height.
pub const PAGE_ROW_H: f32 = 36.0;
/// Dense pages once tightened to 32, but the 28px chips then poked
/// past their row cards' borders; at the unified 36 most pages fit
/// with room to spare (Waypoints 9×36 ends panel+436, Cape 6×36 +
/// import block ends +382 — footer rule at +464). The densest page,
/// Performance (10 rows), is fit-scaled by `menu_logic`'s
/// `page_fitted_row_height` so its last row ends 8px above the rule
/// instead of crossing it.
pub const PAGE_ROW_H_TIGHT: f32 = 36.0;
/// Floor for that fit-scale: below 24px rows the 28px chips and 18px
/// switches stop reading as controls. On a panel too short for the
/// floor, rows keep it, the draw clips to the page viewport, and
/// hit-testing stops at the viewport bottom (see `menu_logic`).
pub const PAGE_ROW_H_FLOOR: f32 = 24.0;
/// Rows start this far below the back chip's top: back chip + title/hint
/// header line, then the rows. Vertical geometry is the pre-v3 page's.
pub const PAGE_ROWS_DY: f32 = 48.0;
/// Title, hint and row labels sit this far right of the back chip's left
/// edge (chip 28 + 6 gap), so labels line up under the title.
pub const PAGE_TITLE_X: f32 = 34.0;
/// Title and hint baselines below the back chip's top.
pub const PAGE_TITLE_DY: f32 = 16.0;
pub const PAGE_HINT_DY: f32 = 32.0;
/// Slider track width; the value readout gets its own reserved zone to
/// the track's right, right-aligned, so digits never move the track.
pub const PAGE_SLIDER_W: f32 = 144.0;
pub const PAGE_SLIDER_VALUE_W: f32 = 40.0;
/// The slider's line: rest track below, accent fill to the value.
pub const PAGE_SLIDER_TRACK_H: f32 = 4.0;
pub const PAGE_SLIDER_TRACK_ARGB: u32 = 0x3AFF_FFFF;
/// The baked THUMB piece is 24 texels = 12 GUI px square (radius 6).
pub const PAGE_THUMB_SIZE: f32 = 12.0;
/// Key-bind chip padding, each side of its measured label.
pub const PAGE_KEY_PAD_X: f32 = 12.0;
/// Cape page featured picker: the worn cape's back, large in a card on
/// the page's left, with the page's rows in the column to its right.
/// The card is CAPE_CARD_W wide (the preview centres in it, leaving
/// (CAPE_CARD_W − CAPE_PREVIEW_W)/2 ≈ 14px each side); the column
/// starts CAPE_COL_GAP past the card and runs to the panel's right pad.
pub const CAPE_CARD_W: f32 = 168.0;
pub const CAPE_PREVIEW_W: f32 = 140.0;
pub const CAPE_PREVIEW_H: f32 = 224.0;
pub const CAPE_COL_GAP: f32 = 16.0;

// HUD lines and the HUD editor (task 6-ii, see DESIGN.md "HUD"): every
// world line travels in the same 18px box — that height is the `hud_at`
// span and the editor handle height, so the stored percents mean the same
// thing in both. Baselines are offsets below the line's top.
pub const HUD_LINE_H: f32 = 18.0;
/// Baseline below the line top: title count, label lines, body coords.
pub const HUD_BASELINE_DY: f32 = 15.0;
/// The ` FPS` label suffix sits 1px above the title count's baseline.
pub const HUD_FPS_SUFFIX_DY: f32 = 14.0;
/// Coordinates legibility pass (task 6c): a faint strip one pixel
/// down-right of the bright body text, so the line reads over bright sky.
pub const HUD_COORDS_SHADOW_DX: f32 = 1.0;
/// Shadow baseline offset from the bright line's baseline.
pub const HUD_COORDS_SHADOW_DY: f32 = 1.0;
/// Editor canvas dim over the world, drawn in `draw_menu` before the
/// canvas. Unchanged by the restyle.
pub const HUD_EDITOR_SCRIM: u32 = 0x8C00_0000;
/// Editor title/hint baselines below the top edge.
pub const HUD_EDITOR_TITLE_DY: f32 = 36.0;
pub const HUD_EDITOR_HINT_DY: f32 = 54.0;
/// Reset/Done floating chips at the editor's bottom corners, sliced at
/// `CHIP_RADIUS` like the pilot chips and centred with `chip_text`.
pub const HUD_EDITOR_CHIP_H: f32 = 22.0;
pub const HUD_EDITOR_RESET_W: f32 = 84.0;
pub const HUD_EDITOR_DONE_W: f32 = 72.0;
/// Editor handle text inset, each side: handle width is its drawn text
/// plus twice this, and the handle height is `HUD_LINE_H`.
pub const HUD_EDITOR_HANDLE_PAD_X: f32 = 8.0;

// The baked picture: one 1024x3072 sheet. Shapes sit in the top left corner,
// the glyph and icon masks below them, painted in their own colour. Cape
// frames are painted into verified free rects inside the uploaded top band
// (see cape.rs); the rows below `IMAGE_UPLOAD_H` are not uploaded and no
// longer carry a cape strip or the wallpaper photo.
pub const IMAGE_W: u32 = 1024;
pub const IMAGE_H: u32 = 3072;
// Rows actually uploaded to the game's mod-image slot. Nov 22's slot is
// 1024 rows tall (`hud::MOD_IMAGE_SIZE`); the old stage patch that enlarged
// it to 3072 has no native-mod equivalent, so only the top UI band (shapes,
// glyphs, icons, wordmark and the cape frames packed into its free rects)
// is uploaded. The lower rows stay unuploaded; the title wallpaper reaches
// the atlas as `horizon/map` tiles instead (see `TITLE_WALL_W/H`).
pub const IMAGE_UPLOAD_H: u32 = 1024;
/// Legacy first row of the title wallpaper strip in the sheet. It lies above
/// `IMAGE_UPLOAD_H`, so `register_title_wallpaper_sprite` refuses to register
/// the strip; the photo is delivered as `horizon/map` tiles (see
/// `TITLE_WALL_W/H`).
pub const TITLE_WALL_Y: u32 = 2048;
/// The wallpaper photo's size: 16:9, cover-cropped to fill the screen.
/// The photo reaches the atlas as 128x128 tiles in `horizon/map` slots
/// 64..208 (2048x1152 = 144 tiles: 16 across, 9 down), pushed as atlas
/// patches by `title_wall_frame`; there is no sheet-strip copy.
pub const TITLE_WALL_W: u32 = 2048;
pub const TITLE_WALL_H: u32 = 1152;
pub const SHEET: &str = "horizon/modimage";

// Corner radii, in GUI pixels. CHIP_RADIUS/FIELD_RADIUS are the baked
// texel radii (CHIP_R 14, FIELD_R 18) halved at S=2: the GUI radius the
// baked shapes were drawn with, and the nine-slice edge chip/field
// slices are cut at. Pills and page segmented controls are the stated
// exception — their slice edge is half the control height, which
// softens the same baked corners toward a capsule (see DESIGN.md).
pub const SHADOW_RADIUS: f32 = 22.0;
pub const PANEL_RADIUS: f32 = 16.0;
pub const CARD_RADIUS: f32 = 12.0;
pub const CHIP_RADIUS: f32 = 7.0;
pub const FIELD_RADIUS: f32 = 9.0;

// The custom title screen (title_logic.rs, centred layout): photo
// wallpapers painted over the vanilla title, tracked welcome, the baked
// script wordmark with its accent rule, ghost-dark buttons, and the
// wallpaper button. Preset indices live in Settings (titleWall 0..=6;
// 6 is vanilla).
/// Graphite wallpaper fill: near-black, a touch blue-grey so the baked
/// chips separate from it.
pub const TITLE_BG: u32 = 0xFF0B0C0F;
/// Panorama preset veil: black at 90%, so the panorama breathes through
/// under our text without vanilla's buttons reading through.
pub const TITLE_VEIL: u32 = 0xE6000000;
/// Wave preset strokes: the logo-v3 split (white left, accent right) at
/// whisper alpha — thin lines, never a large fill.
pub const TITLE_WAVE_LEFT: u32 = 0x14FF_FFFF;
pub const TITLE_WAVE_RIGHT: u32 = 0x2EA85A5A;
/// Centred button column width bounds in GUI px (the layout clamps
/// into these; at the 960 reference the column is ~220 wide). The
/// minimum keeps an equal OPTIONS half wide enough for its tracked
/// label (see TITLE_TRACK_SPLIT).
pub const TITLE_COL_W_MIN: f32 = 220.0;
pub const TITLE_COL_W_MAX: f32 = 320.0;
/// Title button height, normal and compact (short windows).
pub const TITLE_BTN_H: f32 = 44.0;
pub const TITLE_BTN_H_COMPACT: f32 = 36.0;
/// Gap between stacked title buttons, normal and compact.
pub const TITLE_BTN_GAP: f32 = 10.0;
pub const TITLE_BTN_GAP_COMPACT: f32 = 8.0;
/// Baked hero wordmark height in GUI px: exactly native (the strip is
/// 96 texels tall, S=2 texels/GUI px), so strokes sample 1:1 at GUI
/// scale 2 with no upscale blur.
pub const TITLE_WORDMARK_H: f32 = 48.0;
/// Drop-shadow alpha (black), rest and hover.
pub const TITLE_SHADOW_A: u32 = 70;
pub const TITLE_SHADOW_A_HOT: u32 = 95;
/// The accent rule under the wordmark: width, thickness, the gap below
/// the wordmark image (clear of every descender), and the clearance
/// kept between the rule and the buttons block.
pub const TITLE_RULE_W: f32 = 36.0;
pub const TITLE_RULE_H: f32 = 2.0;
pub const TITLE_RULE_GAP: f32 = 12.0;
pub const TITLE_RULE_CLEAR: f32 = 6.0;
/// Letter tracking for the split OPTIONS/QUIT row: tighter than the
/// full-width labels so OPTIONS fits an equal half at minimum column
/// width (92.5 px tracked in a 105 px button at the 220 minimum).
pub const TITLE_TRACK_SPLIT: f32 = 1.5;
/// Radial vignette baked into photo wallpapers (alpha strength byte,
/// bellied at the corners/edges, clear at the centre).
pub const TITLE_VIGNETTE: u32 = 97;
/// Letter tracking (extra GUI px between glyphs): wide for the welcome
/// and footer small-caps lines, tighter for button labels.
pub const TITLE_TRACK_WIDE: f32 = 5.0;
pub const TITLE_TRACK_LABEL: f32 = 3.0;
/// Vertical gradient baked into photo wallpapers at decode time (black
/// blend alpha per row: top → mid at 45% height → bottom), so text
/// stays legible at the top/bottom while the middle stays clear.
pub const TITLE_GRAD_TOP: u32 = 122;
pub const TITLE_GRAD_MID: u32 = 46;
pub const TITLE_GRAD_BOT: u32 = 128;
