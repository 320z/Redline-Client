// Redline settings: the persisted keys and the values they map to.
//
// Plain `//` and not `//!`: horizon-mixins rejects a module source that opens
// with a file attribute, and a `//!` doc comment is one.
//
// `SETTINGS_SCHEMA` is the single definition of the on-disk format: the key
// names (one file per key in the launcher store), their kinds and their
// numeric ranges, in the order `Settings::stored` writes them. Both `read`
// and `stored` generate from it, each with one match keyed by the same key
// names to reach its field, so the reader and the writer cannot drift apart.
// Defaults live only on `Settings`' `Default` impl: a key that is missing or
// unparseable falls back to it.
//
// The schema order is load-bearing in `read`: `fpsCorner` comes before the
// HUD position pairs, whose fallback is derived from the corner (see
// `corner_positions`).

/// How far a waypoint's beam and marker reach, in blocks.
pub const WP_RANGE_MIN: u8 = 20;
pub const WP_RANGE_MAX: u8 = 200;

pub const SMALLEST_POP: u8 = 25;

/// Held item sizes, in percent. Small enough to clear the screen, never zero.
pub const HELD_MIN: u8 = 10;
pub const HELD_MAX: u8 = 100;

/// Screen-effect strength, in percent. Zero hides the effect completely.
pub const FX_MIN: u8 = 0;
pub const FX_MAX: u8 = 100;

/// The hitbox stroke, in percent of the vanilla 2.5 px.
pub const HITBOX_MIN: u8 = 40;
pub const HITBOX_MAX: u8 = 200;

/// The cape's playback speed, in percent of the picture's own pace. A byte
/// caps this at 255; 255 is fast enough to read as a blur.
pub const CAPE_SPEED_MIN: u8 = 25;
pub const CAPE_SPEED_MAX: u8 = 255;

/// The free camera's flight speed, in percent of its base pace.
pub const FREECAM_SPEED_MIN: u8 = 25;
pub const FREECAM_SPEED_MAX: u8 = 255;

/// Where the sprint label sits until it is dragged: centered, just over the
/// hotbar.
pub const SPRINT_HUD_HOME: [u8; 2] = [50, 92];

/// Where the coordinates line sits until it is dragged: under the frame-time
/// readout, down the left edge with the other HUD positions.
pub const COORDS_HUD_HOME: [u8; 2] = [2, 23];

/// Where the media line sits until it is dragged: under the coordinates
/// line, down the left edge with the other HUD positions.
pub const MEDIA_HUD_HOME: [u8; 2] = [2, 30];

/// Where the armor durability slots sit until they are dragged: top-right,
/// the corner a hotbar-alike strip reads best in.
pub const ARMOR_DUR_HUD_HOME: [u8; 2] = [98, 2];

/// Where the off-hand durability slot sits until it is dragged: under the
/// media line, down the left edge with the other HUD positions.
pub const OFFHAND_DUR_HUD_HOME: [u8; 2] = [2, 37];

/// What one persisted key holds. `Pair` is one component (x or y) of a
/// position pair, clamped to a percent (0 to 100) on read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettingKind {
    Bool,
    Num(u8, u8),
    Pair,
}

/// The persisted keys, in the order `Settings::stored` has always written
/// them. Never reorder, rename or drop an entry: existing players' settings
/// files are named by these keys, and the save diff compares them by
/// position.
pub const SETTINGS_SCHEMA: &[(&str, SettingKind)] = &[
    ("fullbright", SettingKind::Bool),
    ("noShake", SettingKind::Bool),
    ("noBob", SettingKind::Bool),
    ("fps", SettingKind::Bool),
    ("fpsLow", SettingKind::Bool),
    ("fpsCorner", SettingKind::Num(0, 3)),
    ("hudFpsX", SettingKind::Pair),
    ("hudFpsY", SettingKind::Pair),
    ("hudLowX", SettingKind::Pair),
    ("hudLowY", SettingKind::Pair),
    ("hudMsX", SettingKind::Pair),
    ("hudMsY", SettingKind::Pair),
    ("hudSnap", SettingKind::Bool),
    ("totem", SettingKind::Bool),
    ("heldAll", SettingKind::Num(HELD_MIN, HELD_MAX)),
    ("totemHeld", SettingKind::Num(HELD_MIN, HELD_MAX)),
    ("heldSword", SettingKind::Num(HELD_MIN, HELD_MAX)),
    ("heldAxe", SettingKind::Num(HELD_MIN, HELD_MAX)),
    ("heldShield", SettingKind::Num(HELD_MIN, HELD_MAX)),
    ("heldUtil", SettingKind::Num(HELD_MIN, HELD_MAX)),
    ("totemPop", SettingKind::Num(SMALLEST_POP, 100)),
    ("fx", SettingKind::Bool),
    ("fxAll", SettingKind::Num(FX_MIN, FX_MAX)),
    ("fxFire", SettingKind::Num(FX_MIN, FX_MAX)),
    ("fxBlock", SettingKind::Num(FX_MIN, FX_MAX)),
    ("fxWater", SettingKind::Num(FX_MIN, FX_MAX)),
    ("fxPumpkin", SettingKind::Num(FX_MIN, FX_MAX)),
    ("fxPortal", SettingKind::Num(FX_MIN, FX_MAX)),
    ("fxVignette", SettingKind::Num(FX_MIN, FX_MAX)),
    ("fxPowder", SettingKind::Num(FX_MIN, FX_MAX)),
    ("sprint", SettingKind::Bool),
    ("sprintHud", SettingKind::Bool),
    ("sprintHudX", SettingKind::Pair),
    ("sprintHudY", SettingKind::Pair),
    ("hitbox", SettingKind::Bool),
    ("hitboxEye", SettingKind::Bool),
    ("hitboxArrow", SettingKind::Bool),
    ("hitboxWidth", SettingKind::Num(HITBOX_MIN, HITBOX_MAX)),
    ("hitboxColor", SettingKind::Num(0, 3)),
    ("weather", SettingKind::Num(0, 3)),
    ("zoom", SettingKind::Bool),
    ("zoomLevel", SettingKind::Num(2, 10)),
    ("zoomSmooth", SettingKind::Bool),
    ("cape", SettingKind::Bool),
    ("capeFile", SettingKind::Num(0, 255)),
    ("capeSpeed", SettingKind::Num(CAPE_SPEED_MIN, CAPE_SPEED_MAX)),
    ("capeFlow", SettingKind::Bool),
    ("perfTarget", SettingKind::Num(0, 5)),
    ("perfReadout", SettingKind::Bool),
    ("perfAuto", SettingKind::Bool),
    ("map", SettingKind::Bool),
    ("mapSmooth", SettingKind::Bool),
    ("mapGrid", SettingKind::Bool),
    ("mapWp", SettingKind::Bool),
    ("waypoints", SettingKind::Bool),
    ("wpShow", SettingKind::Bool),
    ("wpDeath", SettingKind::Bool),
    ("wpBeams", SettingKind::Bool),
    ("wpBlocks", SettingKind::Bool),
    ("wpRange", SettingKind::Num(WP_RANGE_MIN, WP_RANGE_MAX)),
    ("coords", SettingKind::Bool),
    ("coordsX", SettingKind::Bool),
    ("coordsY", SettingKind::Bool),
    ("coordsZ", SettingKind::Bool),
    ("coordsBiome", SettingKind::Bool),
    ("hudCoordsX", SettingKind::Pair),
    ("hudCoordsY", SettingKind::Pair),
    ("freecam", SettingKind::Bool),
    ("freecamSpeed", SettingKind::Num(FREECAM_SPEED_MIN, FREECAM_SPEED_MAX)),
    ("titleWall", SettingKind::Num(0, 6)),
    ("media", SettingKind::Bool),
    ("hudMediaX", SettingKind::Pair),
    ("hudMediaY", SettingKind::Pair),
    // Appended last (schema order is the save-diff order): keep existing
    // positions stable for players' saved keys.
    ("mapFollowLayer", SettingKind::Bool),
    ("zoomWheel", SettingKind::Bool),
    ("durability", SettingKind::Bool),
    ("durabilityArmor", SettingKind::Bool),
    ("durabilityItem", SettingKind::Bool),
    ("durabilityHover", SettingKind::Bool),
    ("durabilityOffhand", SettingKind::Bool),
    ("durabilityArmorVertical", SettingKind::Bool),
    ("hudArmorDurX", SettingKind::Pair),
    ("hudArmorDurY", SettingKind::Pair),
    ("hudOffhandDurX", SettingKind::Pair),
    ("hudOffhandDurY", SettingKind::Pair),
    ("showString", SettingKind::Bool),
    // Appended last again: interface language (0 = English, 1 = Russian).
    ("language", SettingKind::Num(0, 1)),
    // Motion Blur: velocity camera blur knobs. Samples is an index into
    // the page chips 4/8/12/16.
    ("motionBlur", SettingKind::Bool),
    ("motionBlurIntensity", SettingKind::Num(10, 200)),
    ("motionBlurMax", SettingKind::Num(1, 10)),
    ("motionBlurSamples", SettingKind::Num(0, 3)),
    ("motionBlurMinSpeed", SettingKind::Num(0, 20)),
    ("motionBlurNoGui", SettingKind::Bool),
];

/// Pick the string for the active interface language: `ru_s` when
/// `ru` (i.e. `settings.language == 1`), else `en`. Both branches are
/// `&'static str` literals at every call site (module titles/hints,
/// page rows, chip options), so localized UI needs no allocation and
/// no signature churn — callers pass the language they already have
/// (usually `s.language == 1` from a `Settings` they hold, or from
/// `current()` in draw code).
pub const fn tr<'a>(ru: bool, en: &'a str, ru_s: &'a str) -> &'a str {
    if ru {
        ru_s
    } else {
        en
    }
}

/// Russian plural form for a counted noun: `one` for 1, 21, 31… (but
/// not 11), `few` for 2–4, 22–24… (but not 12–14), else `many` —
/// e.g. `plural_ru(n, "модуль", "модуля", "модулей")` →
/// "1 модуль", "2 модуля", "5 модулей".
pub const fn plural_ru<'a>(n: usize, one: &'a str, few: &'a str, many: &'a str) -> &'a str {
    // Plain comparisons, not `RangeInclusive::contains`: still not a
    // stable `const fn` method on this toolchain.
    let last = n % 10;
    let last_two = n % 100;
    if last == 1 && last_two != 11 {
        one
    } else if last >= 2 && last <= 4 && !(last_two >= 12 && last_two <= 14) {
        few
    } else {
        many
    }
}

/// What Redline keeps for the player.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Settings {
    pub fullbright: bool,
    pub no_shake: bool,
    pub no_bob: bool,
    pub fps: bool,
    pub fps_low: bool,
    /// Kept only so an older Redline still reads its saved corner.
    pub fps_corner: u8,
    /// Where each HUD element sits, in percent of the screen: `[x, y]`.
    pub hud_fps: [u8; 2],
    pub hud_low: [u8; 2],
    pub hud_ms: [u8; 2],
    /// Round the drag to 5 percent steps.
    pub hud_snap: bool,
    /// Shrink the item in your hand.
    pub held: bool,
    /// Every held item, and the size for a kind that has none of its own.
    pub held_all: u8,
    /// The totem in hand, 10 to 100 percent.
    pub held_totem: u8,
    pub held_sword: u8,
    pub held_axe: u8,
    pub held_shield: u8,
    /// Spears, wind charges, pearls and the rest of the fight's tools.
    pub held_util: u8,
    /// The totem pop animation, 25 to 100 percent.
    pub totem_pop: u8,
    /// Turn down the screen effects that blind you.
    pub fx: bool,
    /// Every effect, and the strength for anything without one of its own.
    pub fx_all: u8,
    /// How much of the screen each effect may take, 0 to 100 percent.
    pub fx_fire: u8,
    pub fx_block: u8,
    pub fx_water: u8,
    pub fx_pumpkin: u8,
    pub fx_portal: u8,
    pub fx_vignette: u8,
    pub fx_powder: u8,
    /// One key starts and stops a sprint.
    pub sprint: bool,
    /// Show the sprint state on the HUD.
    pub sprint_hud: bool,
    /// Where the sprint label sits, in percent of the screen.
    pub sprint_hud_pos: [u8; 2],
    /// Clean entity hitboxes, and what they show.
    pub hitbox: bool,
    pub hitbox_eye: bool,
    pub hitbox_arrow: bool,
    /// Stroke width, in percent of the vanilla 2.5 px.
    pub hitbox_width: u8,
    /// 0 white, 1 red, 2 blue, 3 green.
    pub hitbox_color: u8,
    /// 0 the world's own, else 1 clear, 2 rain, 3 thunder.
    pub weather: u8,
    pub zoom: bool,
    pub zoom_level: u8,
    pub zoom_smooth: bool,
    /// The player's own cape, and which picture in `capes/` it wears.
    pub cape: bool,
    /// 0 the baked cape, else one plus the index in the sorted folder.
    pub cape_file: u8,
    /// Playback speed, in percent of the picture's own pace.
    pub cape_speed: u8,
    /// Bend and ripple the cape like cloth instead of a flat board.
    pub cape_flow: bool,
    /// 0 off, else a target: 1 60, 2 120, 3 144, 4 180, 5 240 fps.
    pub perf_target: u8,
    /// The frame time and bottleneck under the FPS counter.
    pub perf_readout: bool,
    /// Allow the target to reduce render scale. Off: never soften the picture.
    pub perf_auto: bool,
    /// The full-screen map: on, smooth zoom, a block grid, and waypoints on it.
    pub map: bool,
    pub map_smooth: bool,
    pub map_grid: bool,
    pub map_wp: bool,
    /// Waypoints: the module, markers shown, death points, beams, block boxes.
    pub waypoints: bool,
    pub wp_show: bool,
    pub wp_death: bool,
    pub wp_beams: bool,
    pub wp_blocks: bool,
    /// How far markers and beams reach, in tens of blocks (20 = 200).
    pub wp_range: u8,
    /// The coordinates line: the module, which axes it shows, and the biome.
    pub coords: bool,
    pub coords_x: bool,
    pub coords_y: bool,
    pub coords_z: bool,
    pub coords_biome: bool,
    /// Where the coordinates line sits, in percent of the screen.
    pub hud_coords: [u8; 2],
    /// The detached free camera: the module, and its flight speed in percent.
    pub freecam: bool,
    pub freecam_speed: u8,
    /// The custom title screen's wallpaper: 0 snow photo, 1 graphite,
    /// 2 wave, 3 horizon, 4 panorama under a veil, 5 the player's own
    /// photo from wallpapers/, 6 vanilla (only the cycle button is ours).
    pub title_wall: u8,
    /// The media line: playback over the system media player, and the
    /// now-playing text on the HUD.
    pub media: bool,
    /// Where the media line sits, in percent of the screen.
    pub hud_media: [u8; 2],
    /// The full-screen map's displayed layer follows the player's height
    /// (surface vs the underground head level); off leaves the layer the
    /// slider last chose. Full-screen map only, never the HUD widget.
    pub map_follow_layer: bool,
    /// While the zoom key is held, wheel steps adjust the zoom factor
    /// instead of switching hotbar slots.
    pub zoom_wheel: bool,
    /// Durability readouts: the module, which of them show, whether the
    /// armor strip stands vertical, and where the two slot strips sit.
    pub durability: bool,
    pub durability_armor: bool,
    pub durability_item: bool,
    pub durability_hover: bool,
    pub durability_offhand: bool,
    pub durability_armor_vertical: bool,
    /// Where the armor durability slots sit, in percent of the screen.
    pub hud_armor_dur: [u8; 2],
    /// Where the off-hand durability slot sits, in percent of the screen.
    pub hud_offhand_dur: [u8; 2],
    /// Tint the string texture strong red so it is easy to spot.
    pub show_string: bool,
    /// Interface language: 0 = English, 1 = Russian.
    pub language: u8,
    /// Velocity-based camera motion blur over the world.
    pub motion_blur: bool,
    /// Blur strength, in percent.
    pub motion_blur_intensity: u8,
    /// Longest smear, in percent of the frame.
    pub motion_blur_max: u8,
    /// Tap count index: 0 = 4, 1 = 8, 2 = 12, 3 = 16.
    pub motion_blur_samples: u8,
    /// Camera speed below which the pass is skipped entirely.
    pub motion_blur_min_speed: u8,
    /// Skip the pass while any screen is over the world.
    pub motion_blur_no_gui: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            fullbright: true,
            no_shake: true,
            no_bob: true,
            fps: true,
            fps_low: true,
            fps_corner: 0,
            hud_fps: [2, 2],
            hud_low: [2, 9],
            hud_ms: [2, 16],
            hud_snap: false,
            held: true,
            held_all: 100,
            held_totem: 55,
            held_sword: 100,
            held_axe: 100,
            held_shield: 100,
            held_util: 100,
            totem_pop: 50,
            fx: true,
            fx_all: 100,
            fx_fire: 50,
            fx_block: 100,
            fx_water: 100,
            fx_pumpkin: 100,
            fx_portal: 100,
            fx_vignette: 100,
            fx_powder: 100,
            sprint: true,
            sprint_hud: true,
            sprint_hud_pos: SPRINT_HUD_HOME,
            hitbox: false,
            hitbox_eye: false,
            hitbox_arrow: false,
            hitbox_width: 100,
            hitbox_color: 0,
            weather: 0,
            zoom: true,
            zoom_level: 4,
            zoom_smooth: true,
            cape: true,
            cape_file: 0,
            cape_speed: 100,
            cape_flow: true,
            perf_target: 0,
            perf_readout: true,
            perf_auto: false,
            map: true,
            map_smooth: true,
            map_grid: true,
            map_wp: true,
            waypoints: true,
            wp_show: true,
            wp_death: true,
            wp_beams: true,
            wp_blocks: true,
            wp_range: 100,
            coords: false,
            coords_x: true,
            coords_y: true,
            coords_z: true,
            coords_biome: false,
            hud_coords: COORDS_HUD_HOME,
            freecam: false,
            freecam_speed: 100,
            title_wall: 0,
            media: true,
            hud_media: MEDIA_HUD_HOME,
            map_follow_layer: true,
            zoom_wheel: false,
            durability: false,
            durability_armor: true,
            durability_item: true,
            durability_hover: true,
            durability_offhand: true,
            durability_armor_vertical: false,
            hud_armor_dur: ARMOR_DUR_HUD_HOME,
            hud_offhand_dur: OFFHAND_DUR_HUD_HOME,
            show_string: false,
            language: 0,
            motion_blur: false,
            motion_blur_intensity: 100,
            motion_blur_max: 4,
            motion_blur_samples: 1,
            motion_blur_min_speed: 2,
            motion_blur_no_gui: true,
        }
    }
}

/// The old corner setting, expressed as HUD positions: a saved corner is the
/// starting layout for anyone upgrading, before they drag anything.
pub fn corner_positions(corner: u8) -> ([u8; 2], [u8; 2], [u8; 2]) {
    let (x, top) = match corner {
        1 => (98, true),
        2 => (2, false),
        3 => (98, false),
        _ => (2, true),
    };
    if top {
        ([x, 2], [x, 9], [x, 16])
    } else {
        ([x, 98], [x, 91], [x, 84])
    }
}

impl Settings {
    pub fn read(get: impl Fn(&str) -> Option<String>) -> Self {
        let d = Self::default();
        // Start from the defaults and overwrite only what parses: a missing
        // or unparseable key keeps its `Default` value, as before.
        let mut s = d;
        let flag = |key: &str| get(key).map(|v| v.trim() != "false");
        let num = |key: &str, lo: u8, hi: u8| {
            get(key)
                .and_then(|v| v.trim().parse::<u8>().ok())
                .map(|v| v.clamp(lo, hi))
        };
        for &(key, kind) in SETTINGS_SCHEMA {
            match (key, kind) {
                ("fullbright", SettingKind::Bool) => {
                    if let Some(v) = flag(key) {
                        s.fullbright = v;
                    }
                }
                ("noShake", SettingKind::Bool) => {
                    if let Some(v) = flag(key) {
                        s.no_shake = v;
                    }
                }
                ("noBob", SettingKind::Bool) => {
                    if let Some(v) = flag(key) {
                        s.no_bob = v;
                    }
                }
                ("fps", SettingKind::Bool) => {
                    if let Some(v) = flag(key) {
                        s.fps = v;
                    }
                }
                ("fpsLow", SettingKind::Bool) => {
                    if let Some(v) = flag(key) {
                        s.fps_low = v;
                    }
                }
                ("fpsCorner", SettingKind::Num(lo, hi)) => {
                    if let Some(v) = num(key, lo, hi) {
                        s.fps_corner = v;
                    }
                    // The HUD pairs below fall back to the saved
                    // corner: seed all three from the corner just
                    // resolved (parsed, clamped, or the default).
                    let (c_fps, c_low, c_ms) = corner_positions(s.fps_corner);
                    s.hud_fps = c_fps;
                    s.hud_low = c_low;
                    s.hud_ms = c_ms;
                }
                ("hudFpsX", SettingKind::Pair) => {
                    if let Some(v) = num(key, 0, 100) {
                        s.hud_fps[0] = v;
                    }
                }
                ("hudFpsY", SettingKind::Pair) => {
                    if let Some(v) = num(key, 0, 100) {
                        s.hud_fps[1] = v;
                    }
                }
                ("hudLowX", SettingKind::Pair) => {
                    if let Some(v) = num(key, 0, 100) {
                        s.hud_low[0] = v;
                    }
                }
                ("hudLowY", SettingKind::Pair) => {
                    if let Some(v) = num(key, 0, 100) {
                        s.hud_low[1] = v;
                    }
                }
                ("hudMsX", SettingKind::Pair) => {
                    if let Some(v) = num(key, 0, 100) {
                        s.hud_ms[0] = v;
                    }
                }
                ("hudMsY", SettingKind::Pair) => {
                    if let Some(v) = num(key, 0, 100) {
                        s.hud_ms[1] = v;
                    }
                }
                ("hudSnap", SettingKind::Bool) => {
                    if let Some(v) = flag(key) {
                        s.hud_snap = v;
                    }
                }
                ("totem", SettingKind::Bool) => {
                    if let Some(v) = flag(key) {
                        s.held = v;
                    }
                }
                ("heldAll", SettingKind::Num(lo, hi)) => {
                    if let Some(v) = num(key, lo, hi) {
                        s.held_all = v;
                    }
                }
                ("totemHeld", SettingKind::Num(lo, hi)) => {
                    if let Some(v) = num(key, lo, hi) {
                        s.held_totem = v;
                    }
                }
                ("heldSword", SettingKind::Num(lo, hi)) => {
                    if let Some(v) = num(key, lo, hi) {
                        s.held_sword = v;
                    }
                }
                ("heldAxe", SettingKind::Num(lo, hi)) => {
                    if let Some(v) = num(key, lo, hi) {
                        s.held_axe = v;
                    }
                }
                ("heldShield", SettingKind::Num(lo, hi)) => {
                    if let Some(v) = num(key, lo, hi) {
                        s.held_shield = v;
                    }
                }
                ("heldUtil", SettingKind::Num(lo, hi)) => {
                    if let Some(v) = num(key, lo, hi) {
                        s.held_util = v;
                    }
                }
                ("totemPop", SettingKind::Num(lo, hi)) => {
                    if let Some(v) = num(key, lo, hi) {
                        s.totem_pop = v;
                    }
                }
                ("fx", SettingKind::Bool) => {
                    if let Some(v) = flag(key) {
                        s.fx = v;
                    }
                }
                ("fxAll", SettingKind::Num(lo, hi)) => {
                    if let Some(v) = num(key, lo, hi) {
                        s.fx_all = v;
                    }
                }
                ("fxFire", SettingKind::Num(lo, hi)) => {
                    if let Some(v) = num(key, lo, hi) {
                        s.fx_fire = v;
                    }
                }
                ("fxBlock", SettingKind::Num(lo, hi)) => {
                    if let Some(v) = num(key, lo, hi) {
                        s.fx_block = v;
                    }
                }
                ("fxWater", SettingKind::Num(lo, hi)) => {
                    if let Some(v) = num(key, lo, hi) {
                        s.fx_water = v;
                    }
                }
                ("fxPumpkin", SettingKind::Num(lo, hi)) => {
                    if let Some(v) = num(key, lo, hi) {
                        s.fx_pumpkin = v;
                    }
                }
                ("fxPortal", SettingKind::Num(lo, hi)) => {
                    if let Some(v) = num(key, lo, hi) {
                        s.fx_portal = v;
                    }
                }
                ("fxVignette", SettingKind::Num(lo, hi)) => {
                    if let Some(v) = num(key, lo, hi) {
                        s.fx_vignette = v;
                    }
                }
                ("fxPowder", SettingKind::Num(lo, hi)) => {
                    if let Some(v) = num(key, lo, hi) {
                        s.fx_powder = v;
                    }
                }
                ("sprint", SettingKind::Bool) => {
                    if let Some(v) = flag(key) {
                        s.sprint = v;
                    }
                }
                ("sprintHud", SettingKind::Bool) => {
                    if let Some(v) = flag(key) {
                        s.sprint_hud = v;
                    }
                }
                ("sprintHudX", SettingKind::Pair) => {
                    if let Some(v) = num(key, 0, 100) {
                        s.sprint_hud_pos[0] = v;
                    }
                }
                ("sprintHudY", SettingKind::Pair) => {
                    if let Some(v) = num(key, 0, 100) {
                        s.sprint_hud_pos[1] = v;
                    }
                }
                ("hitbox", SettingKind::Bool) => {
                    if let Some(v) = flag(key) {
                        s.hitbox = v;
                    }
                }
                ("hitboxEye", SettingKind::Bool) => {
                    if let Some(v) = flag(key) {
                        s.hitbox_eye = v;
                    }
                }
                ("hitboxArrow", SettingKind::Bool) => {
                    if let Some(v) = flag(key) {
                        s.hitbox_arrow = v;
                    }
                }
                ("hitboxWidth", SettingKind::Num(lo, hi)) => {
                    if let Some(v) = num(key, lo, hi) {
                        s.hitbox_width = v;
                    }
                }
                ("hitboxColor", SettingKind::Num(lo, hi)) => {
                    if let Some(v) = num(key, lo, hi) {
                        s.hitbox_color = v;
                    }
                }
                ("weather", SettingKind::Num(lo, hi)) => {
                    if let Some(v) = num(key, lo, hi) {
                        s.weather = v;
                    }
                }
                ("zoom", SettingKind::Bool) => {
                    if let Some(v) = flag(key) {
                        s.zoom = v;
                    }
                }
                ("zoomLevel", SettingKind::Num(lo, hi)) => {
                    if let Some(v) = num(key, lo, hi) {
                        s.zoom_level = v;
                    }
                }
                ("zoomSmooth", SettingKind::Bool) => {
                    if let Some(v) = flag(key) {
                        s.zoom_smooth = v;
                    }
                }
                ("cape", SettingKind::Bool) => {
                    if let Some(v) = flag(key) {
                        s.cape = v;
                    }
                }
                ("capeFile", SettingKind::Num(lo, hi)) => {
                    if let Some(v) = num(key, lo, hi) {
                        s.cape_file = v;
                    }
                }
                ("capeSpeed", SettingKind::Num(lo, hi)) => {
                    if let Some(v) = num(key, lo, hi) {
                        s.cape_speed = v;
                    }
                }
                ("capeFlow", SettingKind::Bool) => {
                    if let Some(v) = flag(key) {
                        s.cape_flow = v;
                    }
                }
                ("perfTarget", SettingKind::Num(lo, hi)) => {
                    if let Some(v) = num(key, lo, hi) {
                        s.perf_target = v;
                    }
                }
                ("perfReadout", SettingKind::Bool) => {
                    if let Some(v) = flag(key) {
                        s.perf_readout = v;
                    }
                }
                ("perfAuto", SettingKind::Bool) => {
                    if let Some(v) = flag(key) {
                        s.perf_auto = v;
                    }
                }
                ("map", SettingKind::Bool) => {
                    if let Some(v) = flag(key) {
                        s.map = v;
                    }
                }
                ("mapSmooth", SettingKind::Bool) => {
                    if let Some(v) = flag(key) {
                        s.map_smooth = v;
                    }
                }
                ("mapGrid", SettingKind::Bool) => {
                    if let Some(v) = flag(key) {
                        s.map_grid = v;
                    }
                }
                ("mapWp", SettingKind::Bool) => {
                    if let Some(v) = flag(key) {
                        s.map_wp = v;
                    }
                }
                ("waypoints", SettingKind::Bool) => {
                    if let Some(v) = flag(key) {
                        s.waypoints = v;
                    }
                }
                ("wpShow", SettingKind::Bool) => {
                    if let Some(v) = flag(key) {
                        s.wp_show = v;
                    }
                }
                ("wpDeath", SettingKind::Bool) => {
                    if let Some(v) = flag(key) {
                        s.wp_death = v;
                    }
                }
                ("wpBeams", SettingKind::Bool) => {
                    if let Some(v) = flag(key) {
                        s.wp_beams = v;
                    }
                }
                ("wpBlocks", SettingKind::Bool) => {
                    if let Some(v) = flag(key) {
                        s.wp_blocks = v;
                    }
                }
                ("wpRange", SettingKind::Num(lo, hi)) => {
                    if let Some(v) = num(key, lo, hi) {
                        s.wp_range = v;
                    }
                }
                ("coords", SettingKind::Bool) => {
                    if let Some(v) = flag(key) {
                        s.coords = v;
                    }
                }
                ("coordsX", SettingKind::Bool) => {
                    if let Some(v) = flag(key) {
                        s.coords_x = v;
                    }
                }
                ("coordsY", SettingKind::Bool) => {
                    if let Some(v) = flag(key) {
                        s.coords_y = v;
                    }
                }
                ("coordsZ", SettingKind::Bool) => {
                    if let Some(v) = flag(key) {
                        s.coords_z = v;
                    }
                }
                ("coordsBiome", SettingKind::Bool) => {
                    if let Some(v) = flag(key) {
                        s.coords_biome = v;
                    }
                }
                ("hudCoordsX", SettingKind::Pair) => {
                    if let Some(v) = num(key, 0, 100) {
                        s.hud_coords[0] = v;
                    }
                }
                ("hudCoordsY", SettingKind::Pair) => {
                    if let Some(v) = num(key, 0, 100) {
                        s.hud_coords[1] = v;
                    }
                }
                ("freecam", SettingKind::Bool) => {
                    if let Some(v) = flag(key) {
                        s.freecam = v;
                    }
                }
                ("freecamSpeed", SettingKind::Num(lo, hi)) => {
                    if let Some(v) = num(key, lo, hi) {
                        s.freecam_speed = v;
                    }
                }
                ("titleWall", SettingKind::Num(lo, hi)) => {
                    if let Some(v) = num(key, lo, hi) {
                        s.title_wall = v;
                    }
                }
                ("media", SettingKind::Bool) => {
                    if let Some(v) = flag(key) {
                        s.media = v;
                    }
                }
                ("hudMediaX", SettingKind::Pair) => {
                    if let Some(v) = num(key, 0, 100) {
                        s.hud_media[0] = v;
                    }
                }
                ("hudMediaY", SettingKind::Pair) => {
                    if let Some(v) = num(key, 0, 100) {
                        s.hud_media[1] = v;
                    }
                }
                ("mapFollowLayer", SettingKind::Bool) => {
                    if let Some(v) = flag(key) {
                        s.map_follow_layer = v;
                    }
                }
                ("zoomWheel", SettingKind::Bool) => {
                    if let Some(v) = flag(key) {
                        s.zoom_wheel = v;
                    }
                }
                ("durability", SettingKind::Bool) => {
                    if let Some(v) = flag(key) {
                        s.durability = v;
                    }
                }
                ("durabilityArmor", SettingKind::Bool) => {
                    if let Some(v) = flag(key) {
                        s.durability_armor = v;
                    }
                }
                ("durabilityItem", SettingKind::Bool) => {
                    if let Some(v) = flag(key) {
                        s.durability_item = v;
                    }
                }
                ("durabilityHover", SettingKind::Bool) => {
                    if let Some(v) = flag(key) {
                        s.durability_hover = v;
                    }
                }
                ("durabilityOffhand", SettingKind::Bool) => {
                    if let Some(v) = flag(key) {
                        s.durability_offhand = v;
                    }
                }
                ("durabilityArmorVertical", SettingKind::Bool) => {
                    if let Some(v) = flag(key) {
                        s.durability_armor_vertical = v;
                    }
                }
                ("hudArmorDurX", SettingKind::Pair) => {
                    if let Some(v) = num(key, 0, 100) {
                        s.hud_armor_dur[0] = v;
                    }
                }
                ("hudArmorDurY", SettingKind::Pair) => {
                    if let Some(v) = num(key, 0, 100) {
                        s.hud_armor_dur[1] = v;
                    }
                }
                ("hudOffhandDurX", SettingKind::Pair) => {
                    if let Some(v) = num(key, 0, 100) {
                        s.hud_offhand_dur[0] = v;
                    }
                }
                ("hudOffhandDurY", SettingKind::Pair) => {
                    if let Some(v) = num(key, 0, 100) {
                        s.hud_offhand_dur[1] = v;
                    }
                }
                ("showString", SettingKind::Bool) => {
                    if let Some(v) = flag(key) {
                        s.show_string = v;
                    }
                }
                ("language", SettingKind::Num(0, 1)) => {
                    if let Some(v) = num(key, 0, 1) {
                        s.language = v;
                    }
                }
                ("motionBlur", SettingKind::Bool) => {
                    if let Some(v) = flag(key) {
                        s.motion_blur = v;
                    }
                }
                ("motionBlurIntensity", SettingKind::Num(10, 200)) => {
                    if let Some(v) = num(key, 10, 200) {
                        s.motion_blur_intensity = v;
                    }
                }
                ("motionBlurMax", SettingKind::Num(1, 10)) => {
                    if let Some(v) = num(key, 1, 10) {
                        s.motion_blur_max = v;
                    }
                }
                ("motionBlurSamples", SettingKind::Num(0, 3)) => {
                    if let Some(v) = num(key, 0, 3) {
                        s.motion_blur_samples = v;
                    }
                }
                ("motionBlurMinSpeed", SettingKind::Num(0, 20)) => {
                    if let Some(v) = num(key, 0, 20) {
                        s.motion_blur_min_speed = v;
                    }
                }
                ("motionBlurNoGui", SettingKind::Bool) => {
                    if let Some(v) = flag(key) {
                        s.motion_blur_no_gui = v;
                    }
                }
                _ => unreachable!("SETTINGS_SCHEMA key {key:?} has no field arm"),
            }
        }
        s
    }

    pub fn stored(&self) -> Vec<(&'static str, String)> {
        let f = |b: bool| if b { "true" } else { "false" }.to_owned();
        SETTINGS_SCHEMA
            .iter()
            .map(|&(key, _kind)| {
                let value = match key {
                    "fullbright" => f(self.fullbright),
                    "noShake" => f(self.no_shake),
                    "noBob" => f(self.no_bob),
                    "fps" => f(self.fps),
                    "fpsLow" => f(self.fps_low),
                    "fpsCorner" => self.fps_corner.to_string(),
                    "hudFpsX" => self.hud_fps[0].to_string(),
                    "hudFpsY" => self.hud_fps[1].to_string(),
                    "hudLowX" => self.hud_low[0].to_string(),
                    "hudLowY" => self.hud_low[1].to_string(),
                    "hudMsX" => self.hud_ms[0].to_string(),
                    "hudMsY" => self.hud_ms[1].to_string(),
                    "hudSnap" => f(self.hud_snap),
                    "totem" => f(self.held),
                    "heldAll" => self.held_all.to_string(),
                    "totemHeld" => self.held_totem.to_string(),
                    "heldSword" => self.held_sword.to_string(),
                    "heldAxe" => self.held_axe.to_string(),
                    "heldShield" => self.held_shield.to_string(),
                    "heldUtil" => self.held_util.to_string(),
                    "totemPop" => self.totem_pop.to_string(),
                    "fx" => f(self.fx),
                    "fxAll" => self.fx_all.to_string(),
                    "fxFire" => self.fx_fire.to_string(),
                    "fxBlock" => self.fx_block.to_string(),
                    "fxWater" => self.fx_water.to_string(),
                    "fxPumpkin" => self.fx_pumpkin.to_string(),
                    "fxPortal" => self.fx_portal.to_string(),
                    "fxVignette" => self.fx_vignette.to_string(),
                    "fxPowder" => self.fx_powder.to_string(),
                    "sprint" => f(self.sprint),
                    "sprintHud" => f(self.sprint_hud),
                    "sprintHudX" => self.sprint_hud_pos[0].to_string(),
                    "sprintHudY" => self.sprint_hud_pos[1].to_string(),
                    "hitbox" => f(self.hitbox),
                    "hitboxEye" => f(self.hitbox_eye),
                    "hitboxArrow" => f(self.hitbox_arrow),
                    "hitboxWidth" => self.hitbox_width.to_string(),
                    "hitboxColor" => self.hitbox_color.to_string(),
                    "weather" => self.weather.to_string(),
                    "zoom" => f(self.zoom),
                    "zoomLevel" => self.zoom_level.to_string(),
                    "zoomSmooth" => f(self.zoom_smooth),
                    "cape" => f(self.cape),
                    "capeFile" => self.cape_file.to_string(),
                    "capeSpeed" => self.cape_speed.to_string(),
                    "capeFlow" => f(self.cape_flow),
                    "perfTarget" => self.perf_target.to_string(),
                    "perfReadout" => f(self.perf_readout),
                    "perfAuto" => f(self.perf_auto),
                    "map" => f(self.map),
                    "mapSmooth" => f(self.map_smooth),
                    "mapGrid" => f(self.map_grid),
                    "mapWp" => f(self.map_wp),
                    "waypoints" => f(self.waypoints),
                    "wpShow" => f(self.wp_show),
                    "wpDeath" => f(self.wp_death),
                    "wpBeams" => f(self.wp_beams),
                    "wpBlocks" => f(self.wp_blocks),
                    "wpRange" => self.wp_range.to_string(),
                    "coords" => f(self.coords),
                    "coordsX" => f(self.coords_x),
                    "coordsY" => f(self.coords_y),
                    "coordsZ" => f(self.coords_z),
                    "coordsBiome" => f(self.coords_biome),
                    "hudCoordsX" => self.hud_coords[0].to_string(),
                    "hudCoordsY" => self.hud_coords[1].to_string(),
                    "freecam" => f(self.freecam),
                    "freecamSpeed" => self.freecam_speed.to_string(),
                    "titleWall" => self.title_wall.to_string(),
                    "media" => f(self.media),
                    "hudMediaX" => self.hud_media[0].to_string(),
                    "hudMediaY" => self.hud_media[1].to_string(),
                    "mapFollowLayer" => f(self.map_follow_layer),
                    "zoomWheel" => f(self.zoom_wheel),
                    "durability" => f(self.durability),
                    "durabilityArmor" => f(self.durability_armor),
                    "durabilityItem" => f(self.durability_item),
                    "durabilityHover" => f(self.durability_hover),
                    "durabilityOffhand" => f(self.durability_offhand),
                    "durabilityArmorVertical" => f(self.durability_armor_vertical),
                    "hudArmorDurX" => self.hud_armor_dur[0].to_string(),
                    "hudArmorDurY" => self.hud_armor_dur[1].to_string(),
                    "hudOffhandDurX" => self.hud_offhand_dur[0].to_string(),
                    "hudOffhandDurY" => self.hud_offhand_dur[1].to_string(),
                    "showString" => f(self.show_string),
                    "language" => self.language.to_string(),
                    "motionBlur" => f(self.motion_blur),
                    "motionBlurIntensity" => self.motion_blur_intensity.to_string(),
                    "motionBlurMax" => self.motion_blur_max.to_string(),
                    "motionBlurSamples" => self.motion_blur_samples.to_string(),
                    "motionBlurMinSpeed" => self.motion_blur_min_speed.to_string(),
                    "motionBlurNoGui" => f(self.motion_blur_no_gui),
                    _ => unreachable!("SETTINGS_SCHEMA key {key:?} has no field arm"),
                };
                (key, value)
            })
            .collect()
    }
}
