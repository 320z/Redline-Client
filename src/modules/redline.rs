// Redline: a small client shell over Horizon.
//
// Monochrome graphite glass, one script wordmark, and a real font instead of
// the game's. Each module either does its own work here (the FPS counter, the
// zoom, the held totem's size) or sets the option Horizon already has:
// fullbright, the totem pop, the weather this player sees, and the damage tilt
// plus view bobbing behind the hurt camera. Nothing here sends a packet.
//
// Plain `//` and not `//!`: horizon-mixins rejects a module source that opens
// with a file attribute, and a `//!` doc comment is one.
use super::redline_theme::*;
use super::redline_ui::{
    BODY_AT, DIM_AT, FAINT_AT, ICON_AT, ICON_DIM_AT, LABEL_AT, SCRIPT_AT, S, TITLE_AT, fill_circle,
};

/// The persisted settings: the schema, defaults and read/write live in
/// `redline_settings`; re-exported here so the rest of this module keeps
/// naming `Settings` plainly.
pub use super::redline_settings::Settings;

/// The HUD readout and editor canvas moved to `redline_hudlogic`;
/// re-exported so the hook shims keep calling `redline::draw_hud` and friends.
/// The three-way drag/release routing stays here (it spans the map pan, the
/// sliders and the HUD labels), reaching the editor helpers by import.
pub(super) use super::redline_hudlogic::{draw_hud, draw_tab_badges, edit_click, editing};
pub(super) use super::redline_platform::redline_nametag_prefix;
use super::redline_hudlogic::{
    EDIT_ARMOR, EDIT_MEDIA, EDIT_OFFHAND, coords_line, durability_of, edit_ui, hud_ms_line,
};
/// The menu screen, its pages and windows moved to `redline_menu`;
/// re-exported for the shims, with `create_key` imported for `key` below and
/// `drag_slider` for the drag routing here.
pub(super) use super::redline_menu::{click, draw_menu};
use super::redline_menu::{create_key, drag_slider, menu_scroll, menu_scrollbar_drag, menu_scrollbar_release};
/// The custom title screen (wallpaper, welcome, wordmark, buttons, skin
/// figure) moved to `redline_titlelogic`; re-exported for the shims, which
/// also ask it whether the takeover is active (`title_takeover`).
pub(super) use super::redline_titlelogic::{
    click_title, draw_title, draw_wallpaper_bg, title_takeover,
};
/// The map and the waypoint world moved to `redline_maplogic` and
/// `redline_waypoints`; re-exported for the scroll/world shims, with the
/// frame/key helpers imported plainly for `frame` and `key` below.
pub(super) fn map_zoom_at(direction: f32, mouse: [f32; 2], rect: [f32; 4]) {
    // The wheel belongs to whichever view is up: the module list when it
    // overflows (menu_scroll consumes it there), else the map zoom,
    // which keeps its own no-map-no-op gating.
    if menu_scroll(direction, mouse, rect) {
        return;
    }
    super::redline_maplogic::map_zoom_at(direction, mouse, rect);
}
pub(super) use super::redline_waypoints::draw_world;
use super::redline_maplogic::{
    MAP_SPAN_TEXELS, MAP_ZOOM_START, map_explore, map_frame, map_layer_click, map_layer_drag,
    map_layer_release, map_layout, map_recenter, map_rect,
};
use super::redline_waypoints::{detect_death, save_waypoints, surface_y, sync_waypoints};
/// The shared State and its Horizon-facing services moved to
/// `redline_platform`; imported here for the frame/key/drag wiring below.
use super::redline_platform::{
    Auto, CAPE_SPRITE, CreateForm, Field, Freecam, Perf, STATE, State, TitleAction,
    Waypoint,
    apply_settings,
    cape_dir, cape_frame, cape_import_start, cape_preview_index, commit, current, ensure,
    media_action, media_frame,
    persist_title_wall_file, save, scan_capes, scan_title_wallpaper, set_sprint, sync_fx,
    sync_hitbox, wallpaper_dir, wearing_elytra,
};

pub const ID: &str = "redline";

/// Alias for the level-loading reason, so the loading-bg mixin can
/// bind it without naming `Reason` inside Horizon's
/// `draw_level_loading_background` (its local `use` of that name makes
/// the mixin patcher refuse injected code that mentions it).
pub(super) type LoadingReason = horizon_client::level_loading::Reason;
pub const VERSION: &str = "0.5.1";
/// Build-time feature switches: personal builds keep both `true`;
/// `scripts/build-public.sh` flips them to `false` in the public copy so
/// Media and FreeCam are absent from the compiled binary. Keep in sync
/// with `src/lib.rs`.
pub const MEDIA_ENABLED: bool = false;
pub const FREECAM_ENABLED: bool = false;
pub const TITLE: &str = "Redline";
pub const DESCRIPTION: &str =
    "A 16-module client shell: fullbright, clean hitboxes, toggle sprint, an FPS page, animated capes with Lunar shop import, a minimap and full-screen map with waypoints and layer slider, Edit-HUD, durability readouts, menu wallpaper backgrounds, media controls and freecam in personal builds.";

/// The keys Redline adds, as `NativeMod.keys` wants them: name, label, default.
pub const KEYS: [(&str, &str, &str); 13] = [
    ("menu", "Redline menu", "key.keyboard.right.shift"),
    ("zoom", "Redline zoom", "key.keyboard.c"),
    ("sprint", "Redline toggle sprint", "key.keyboard.r"),
    ("hitbox", "Redline hitboxes", "key.keyboard.b"),
    ("map", "Redline map", "key.keyboard.m"),
    ("wpAdd", "Redline add waypoint", "key.keyboard.n"),
    ("wpShow", "Redline show waypoints", "key.keyboard.v"),
    ("wpList", "Redline waypoints list", "key.keyboard.j"),
    ("freecam", "Redline free camera", "key.keyboard.f6"),
    ("mediaPrev", "Media previous track", "key.keyboard.f8"),
    ("mediaPlayPause", "Media play/pause", "key.keyboard.f9"),
    ("mediaNext", "Media next track", "key.keyboard.f10"),
    ("mediaStop", "Media stop", "key.keyboard.f12"),
];
const KEY_MENU: usize = 0;
const KEY_ZOOM: usize = 1;
pub(super) const KEY_SPRINT: usize = 2;
pub(super) const KEY_HITBOX: usize = 3;
pub(super) const KEY_MAP: usize = 4;
pub(super) const KEY_WP_ADD: usize = 5;
pub(super) const KEY_WP_SHOW: usize = 6;
pub(super) const KEY_WP_LIST: usize = 7;
pub(super) const KEY_FREECAM: usize = 8;
pub(super) const KEY_MEDIA_PREV: usize = 9;
pub(super) const KEY_MEDIA_PLAY_PAUSE: usize = 10;
pub(super) const KEY_MEDIA_NEXT: usize = 11;
pub(super) const KEY_MEDIA_STOP: usize = 12;

/// The bound key and modifiers for `KEYS[idx]`, or its declared default with
/// none when unbound.
fn mod_key_full(game: &crate::game::Game<'_>, idx: usize) -> (String, u32) {
    game.mod_key(ID, KEYS[idx].0)
        .map(|(key, modifiers)| (key, modifiers.bits))
        .unwrap_or_else(|| (KEYS[idx].2.to_owned(), 0))
}

/// A binding with modifiers matches only when every bound modifier is held;
/// a binding with none matches whatever modifiers are held.
fn mods_match(held: u32, bound: u32) -> bool {
    bound == 0 || held & bound == bound
}

/// What the one native mod screen is showing. A mod may open only one screen,
/// so the menu, the map and the waypoint windows are views of it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum View {
    #[default]
    Menu,
    Map,
    Create,
    Manage,
}

const WP_LIMIT: usize = 96;
pub(super) const WP_NAME_MAX: usize = 18;
pub(super) const WP_COLORS: [u32; 7] = [
    0xFFF2F4F8,
    0xFF5AA9FF,
    0xFF63E6A0,
    0xFFFFD166,
    0xFFFF6B6B,
    0xFFC792EA,
    0xFF9AA0A6,
];
const WP_COLOR_NAMES: [&str; 7] = ["White", "Blue", "Green", "Gold", "Red", "Violet", "Grey"];
pub(super) const WP_SYMBOLS: [&str; 5] = ["Dot", "Diamond", "Ring", "Cross", "Flag"];
/// The grey of a death waypoint and its index in `WP_COLORS`.
pub(super) const WP_DEATH_COLOR: u8 = 6;

const TOTEM: &str = "minecraft:totem_of_undying";
const SHIELD: &str = "minecraft:shield";

pub(super) const HITBOX_COLOR_NAMES: [&str; 4] = ["White", "Red", "Blue", "Green"];

pub(super) const CAPE_ACTIONS: [&str; 4] = ["Prev", "Next", "Default", "Reload"];
/// Import from Lunar's cloak cache: the newest one (just previewed in the
/// shop), or every cached cloak that is not converted yet.
pub(super) const CAPE_LUNAR_ACTIONS: [&str; 2] = ["Newest", "All"];
/// The item kinds the menu sizes on their own. Anything else follows
/// `held_all`, so one slider still reaches everything.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum HeldKind {
    Totem,
    Sword,
    Axe,
    Shield,
    Util,
    Other,
}

/// A fight's tools that are not a sword, an axe or a shield.
const PVP_UTILITIES: [&str; 15] = [
    "minecraft:spear",
    "minecraft:trident",
    "minecraft:mace",
    "minecraft:wind_charge",
    "minecraft:breeze_rod",
    "minecraft:ender_pearl",
    "minecraft:ender_eye",
    "minecraft:snowball",
    "minecraft:egg",
    "minecraft:bow",
    "minecraft:crossbow",
    "minecraft:fishing_rod",
    "minecraft:firework_rocket",
    "minecraft:golden_apple",
    "minecraft:enchanted_golden_apple",
];

impl HeldKind {
    fn of(item: &str) -> Self {
        if item == TOTEM {
            Self::Totem
        } else if item == SHIELD {
            Self::Shield
        } else if item.ends_with("_sword") {
            Self::Sword
        } else if item.ends_with("_axe") {
            Self::Axe
        } else if is_pvp_utility(item) {
            Self::Util
        } else {
            Self::Other
        }
    }
}

/// Potions, arrows and buckets carry a prefix, so a suffix test keeps the
/// list short without missing a variant.
fn is_pvp_utility(item: &str) -> bool {
    item.ends_with("_spear")
        || item.ends_with("potion")
        || item.ends_with("arrow")
        || item.ends_with("_bucket")
        || PVP_UTILITIES.contains(&item)
}

/// The size a held item is drawn at. `held_all` is the size for anything
/// without a kind of its own, and the value every slider starts from.
fn held_factor(s: &Settings, kind: HeldKind) -> f32 {
    let percent = match kind {
        HeldKind::Totem => s.held_totem,
        HeldKind::Sword => s.held_sword,
        HeldKind::Axe => s.held_axe,
        HeldKind::Shield => s.held_shield,
        HeldKind::Util => s.held_util,
        HeldKind::Other => s.held_all,
    };
    f32::from(percent) / 100.0
}

// Theme tokens (palette, panel layout, sheet size, radii) live in
// theme.rs, imported at the top as `super::redline_theme::*`.
//
// The sheet is cooked at S texels per GUI pixel: Horizon maps one texel to one
// *game* pixel, and the framebuffer then magnifies by the GUI scale, so a 1:1
// sheet is what keeps the letters sharp at GUI scale 2. `S` and the `*_AT`
// sheet positions are defined once in `redline_ui` and imported above.

pub(super) const SHADOW: [u32; 4] = fontdata::SHADOW;
pub(super) const PANEL: [u32; 4] = fontdata::PANEL;
pub(super) const GLASS: [u32; 4] = fontdata::GLASS;
pub(super) const CARD: [u32; 4] = fontdata::CARD;
pub(super) const CARD_HOT: [u32; 4] = fontdata::CARD_HOT;
pub(super) const CARD_ON: [u32; 4] = fontdata::CARD_ON;
pub(super) const FIELD: [u32; 4] = fontdata::FIELD;
pub(super) const CHIP: [u32; 4] = fontdata::CHIP;
pub(super) const CHIP_ON: [u32; 4] = fontdata::CHIP_ON;
const KNOB_OFF: [u32; 4] = fontdata::KNOB_OFF;
const KNOB_ON: [u32; 4] = fontdata::KNOB_ON;
pub(super) const THUMB: [u32; 4] = fontdata::THUMB;
pub(super) const BAR_OFF: [u32; 4] = fontdata::BAR_OFF;
pub(super) const BAR_ON: [u32; 4] = fontdata::BAR_ON;
pub(super) const BADGE: [u32; 4] = fontdata::BADGE;

// The icon indices in the baked strip (order is defined in gen_font.py).
pub(super) const I_GRID: usize = 0;
const I_ZOOM: usize = 1;
const I_MUSIC: usize = 2;
pub(super) const I_GEAR: usize = 3;
pub(super) const I_SEARCH: usize = 4;
pub(super) const I_CLOSE: usize = 5;
pub(super) const I_BACK: usize = 6;
pub(super) const I_CHEVRON_RIGHT: usize = 7;
const I_FPS: usize = 8;
const I_CHESTPLATE: usize = 9;
const I_SUN: usize = 10;
const I_SHIELD: usize = 11;
const I_GAUGE: usize = 12;
const I_HAND: usize = 13;
const I_SPARKLE_OFF: usize = 14;
const I_CHEVRONS: usize = 15;
const I_FRAME: usize = 16;
const I_CLOUD_SUN: usize = 17;
const I_FOLDED_MAP: usize = 18;
const I_PIN: usize = 19;
const I_CLOAK: usize = 20;
const I_COORDS: usize = 21;
const I_FREECAM: usize = 22;

/// The modules, in the order the menu lists them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Module {
    Fullbright,
    NoHurtCam,
    Perf,
    HeldItems,
    DecreasedFx,
    ToggleSprint,
    BetterHitbox,
    Weather,
    Zoom,
    /// The full-screen map and the waypoints it shares with the world.
    Map,
    Waypoints,
    /// The coordinates readout on the HUD.
    Coordinates,
    /// A camera that leaves the body behind while it flies.
    FreeCam,
    /// Media-player playback: what is playing, one line on the HUD.
    Media,
    /// The frame-rate readout: FPS, 1% low and frame time on the HUD.
    Fps,
    /// How much gear is left: armor and off-hand slots, the held item's
    /// number, and durability lines in item tooltips.
    Durability,
    /// A cosmetic page, reached from the rail rather than a card: capes are
    /// not a PvP module and should not sit in the grid.
    Cape,
}

pub const MODULES: [Module; 16] = [
    Module::Fullbright,
    Module::NoHurtCam,
    Module::Perf,
    Module::HeldItems,
    Module::DecreasedFx,
    Module::ToggleSprint,
    Module::BetterHitbox,
    Module::Weather,
    Module::Zoom,
    Module::Map,
    Module::Waypoints,
    Module::Coordinates,
    Module::FreeCam,
    Module::Media,
    Module::Fps,
    Module::Durability,
];

/// The modules this build actually offers: `MODULES` minus the features
/// switched off at build time. `MODULES` keeps every slot so `Module::index`
/// and `MODULE_SLOTS` stay stable (FPS/Cape must not shift); list, count and
/// animate loops iterate this instead.
pub(super) fn active_modules() -> impl Iterator<Item = Module> {
    MODULES.into_iter().filter(|m| match m {
        Module::FreeCam => FREECAM_ENABLED,
        Module::Media => MEDIA_ENABLED,
        _ => true,
    })
}

/// Animation slots indexed by `Module::index`: one per module plus the Cape
/// page, which is a page but not in `MODULES`.
pub(super) const MODULE_SLOTS: usize = MODULES.len() + 1;

/// The rail's filters.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Category {
    All,
    Visual,
    Utility,
}

pub(super) const CATEGORIES: [Category; 3] = [
    Category::All,
    Category::Visual,
    Category::Utility,
];

impl Category {
    pub(super) fn label(self) -> &'static str {
        match self {
            Self::All => "All",
            Self::Visual => "Visual",
            Self::Utility => "Utility",
        }
    }
}

impl Module {
    pub(super) fn title(self) -> &'static str {
        match self {
            Self::Fullbright => "Fullbright",
            Self::NoHurtCam => "No Hurt Cam",
            Self::Perf => "Performance",
            Self::HeldItems => "Held Items",
            Self::DecreasedFx => "Decreased FX",
            Self::ToggleSprint => "Toggle Sprint",
            Self::BetterHitbox => "Better Hitbox",
            Self::Weather => "My Weather",
            Self::Zoom => "Zoom",
            Self::Map => "Map",
            Self::Waypoints => "Waypoints",
            Self::Coordinates => "Coordinates",
            Self::FreeCam => "FreeCam",
            Self::Media => "Media",
            Self::Fps => "FPS",
            Self::Durability => "Durability",
            Self::Cape => "Cape",
        }
    }

    pub(super) fn hint(self) -> &'static str {
        match self {
            Self::Fullbright => "Every cave lit, as if it were noon.",
            Self::NoHurtCam => "No shake or bob from a hit, and none from a sprint.",
            Self::Perf => "Spend the frame on the picture, or on the frame rate.",
            Self::HeldItems => "Shrink what you hold. All items sets every kind.",
            Self::DecreasedFx => "Turn down fire, water and the blinding overlays.",
            Self::ToggleSprint => "One key starts and stops a sprint, so your hand stays on WASD.",
            Self::BetterHitbox => "A clean box: no eye line, no arrow, your colour.",
            Self::Weather => "Rain or clear sky, on your screen only.",
            Self::Zoom => "Hold the zoom key to look further.",
            Self::Map => "A full-screen map of the world you are standing in.",
            Self::Waypoints => "Mark places, see them from afar, and find them again.",
            Self::Coordinates => "Where you stand, on one clean line.",
            Self::FreeCam => "WASD flies, Space rises, Shift sinks. Your body stays put.",
            Self::Media => "What is playing, and the keys to run it.",
            Self::Fps => "Frame rate, 1% low and frame time, on the HUD.",
            Self::Durability => "How much gear you have left, green to red.",
            Self::Cape => "Your own animated cape. Only you can see it.",
        }
    }

    pub(super) fn category(self) -> Category {
        match self {
            Self::Fullbright
            | Self::NoHurtCam
            | Self::HeldItems
            | Self::DecreasedFx
            | Self::Weather
            | Self::Cape => Category::Visual,
            Self::Perf
            | Self::ToggleSprint
            | Self::BetterHitbox
            | Self::Zoom
            | Self::Map
            | Self::Coordinates
            | Self::FreeCam
            | Self::Media
            | Self::Fps
            | Self::Durability
            | Self::Waypoints => Category::Utility,
        }
    }

    pub(super) fn icon(self) -> usize {
        match self {
            Self::Fullbright => I_SUN,
            Self::NoHurtCam => I_SHIELD,
            Self::Perf => I_GAUGE,
            Self::HeldItems => I_HAND,
            Self::DecreasedFx => I_SPARKLE_OFF,
            Self::ToggleSprint => I_CHEVRONS,
            Self::BetterHitbox => I_FRAME,
            Self::Weather => I_CLOUD_SUN,
            Self::Zoom => I_ZOOM,
            Self::Map => I_FOLDED_MAP,
            Self::Waypoints => I_PIN,
            Self::Coordinates => I_COORDS,
            Self::FreeCam => I_FREECAM,
            Self::Media => I_MUSIC,
            Self::Fps => I_FPS,
            Self::Durability => I_CHESTPLATE,
            Self::Cape => I_CLOAK,
        }
    }

    pub(super) fn enabled(self, s: &Settings) -> bool {
        match self {
            Self::Fullbright => s.fullbright,
            Self::NoHurtCam => s.no_shake || s.no_bob,
            Self::Perf => s.perf_target != 0,
            Self::HeldItems => s.held,
            Self::DecreasedFx => s.fx,
            Self::ToggleSprint => s.sprint,
            Self::BetterHitbox => s.hitbox,
            Self::Weather => s.weather != 0,
            Self::Zoom => s.zoom,
            Self::Map => s.map,
            Self::Waypoints => s.waypoints,
            Self::Coordinates => s.coords,
            Self::FreeCam => FREECAM_ENABLED && s.freecam,
            Self::Media => MEDIA_ENABLED && s.media,
            Self::Fps => s.fps,
            Self::Durability => s.durability,
            Self::Cape => s.cape,
        }
    }

    /// The card's switch: a flag flips, the weather cycles.
    pub(super) fn toggle(self, s: &mut Settings) {
        match self {
            Self::Fullbright => s.fullbright = !s.fullbright,
            Self::NoHurtCam => {
                let on = !(s.no_shake || s.no_bob);
                s.no_shake = on;
                s.no_bob = on;
            }
            // 180 fps is the default target: this screen is for frames.
            Self::Perf => s.perf_target = if s.perf_target == 0 { 4 } else { 0 },
            Self::HeldItems => s.held = !s.held,
            Self::DecreasedFx => s.fx = !s.fx,
            Self::ToggleSprint => s.sprint = !s.sprint,
            Self::BetterHitbox => s.hitbox = !s.hitbox,
            Self::Weather => s.weather = (s.weather + 1) % 4,
            Self::Zoom => s.zoom = !s.zoom,
            Self::Map => s.map = !s.map,
            Self::Waypoints => s.waypoints = !s.waypoints,
            Self::Coordinates => s.coords = !s.coords,
            Self::FreeCam => {
                if FREECAM_ENABLED {
                    s.freecam = !s.freecam;
                }
            }
            Self::Media => {
                if MEDIA_ENABLED {
                    s.media = !s.media;
                }
            }
            Self::Fps => s.fps = !s.fps,
            Self::Durability => s.durability = !s.durability,
            Self::Cape => s.cape = !s.cape,
        }
    }

    pub(super) fn index(self) -> usize {
        match self {
            Self::Fullbright => 0,
            Self::NoHurtCam => 1,
            Self::Perf => 2,
            Self::HeldItems => 3,
            Self::DecreasedFx => 4,
            Self::ToggleSprint => 5,
            Self::BetterHitbox => 6,
            Self::Weather => 7,
            Self::Zoom => 8,
            Self::Map => 9,
            Self::Waypoints => 10,
            Self::Coordinates => 11,
            Self::FreeCam => 12,
            // Media keeps slot 13 and FPS slot 14 whatever their place in
            // `MODULES`: Durability takes slot 15, and Cape owns the last
            // slot (`MODULE_SLOTS - 1` = 16) as a page that is not in the
            // slice.
            Self::Media => 13,
            Self::Fps => 14,
            Self::Durability => 15,
            Self::Cape => MODULE_SLOTS - 1,
        }
    }
}

pub(super) const WEATHER_NAMES: [&str; 4] = ["World", "Clear", "Rain", "Thunder"];
pub(super) const TARGET_NAMES: [&str; 5] = ["60", "120", "144", "180", "240"];
pub(super) const UPSCALE_NAMES: [&str; 5] = ["Native", "1.5x", "1.7x", "2x", "3x"];
pub(super) const PRESET_NAMES: [&str; 3] = ["Max FPS", "Balanced", "Looks"];
pub(super) const ENTITY_NAMES: [&str; 4] = ["50%", "75%", "100%", "125%"];
pub(super) const ENTITY_VALUES: [f32; 4] = [0.5, 0.75, 1.0, 1.25];

/// The frame rate a target asks for, when one is on.
pub(super) fn target_fps(target: u8) -> Option<u32> {
    match target {
        0 => None,
        n => TARGET_NAMES.get(n as usize - 1).map(|t| t.parse().unwrap_or(0)),
    }
}



/// The worker thread's result, picked up by `frame`.
static LUNAR_RESULT: std::sync::Mutex<Option<Result<LunarDone, String>>> =
    std::sync::Mutex::new(None);

struct LunarDone {
    note: String,
    /// The picture to wear, for a `Newest` import.
    select: Option<String>,
}

/// The converter script lives next to the mod source, not in the installed
/// build. Look around the executable first (data/launcher/versions/<v>/),
/// then fall back to the known checkout.
fn lunar_script() -> Option<std::path::PathBuf> {
    if let Some(path) = std::env::var_os("REDLINE_LUNAR_PY") {
        let path = std::path::PathBuf::from(path);
        if path.is_file() {
            return Some(path);
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        let mut dir = exe.parent();
        for _ in 0..6 {
            let Some(base) = dir else { break };
            let path = base.join("redline/tools/lunar_cape.py");
            if path.is_file() {
                return Some(path);
            }
            dir = base.parent();
        }
    }
    let path = std::path::PathBuf::from(
        "/home/ibrahim/ntfs-ssd/games/horizon/redline/tools/lunar_cape.py",
    );
    path.is_file().then_some(path)
}

/// Start the conversion on a worker thread: importing a whole cache takes
/// seconds and must not stall the renderer. The result lands in
/// `LUNAR_RESULT` for `frame` to pick up.
fn start_lunar_import(game: &crate::game::Game<'_>, newest: bool) -> Result<(), String> {
    let script = lunar_script().ok_or("lunar_cape.py not found")?;
    let mut command = std::process::Command::new("python3");
    command
        .arg(&script)
        .arg(if newest { "--latest" } else { "--all" })
        .arg("--out")
        .arg(cape_dir(game));
    std::thread::spawn(move || {
        let result = run_lunar(&mut command, newest);
        if let Ok(mut slot) = LUNAR_RESULT.lock() {
            *slot = Some(result);
        }
    });
    Ok(())
}

fn run_lunar(command: &mut std::process::Command, newest: bool) -> Result<LunarDone, String> {
    let output = command.output().map_err(|error| format!("python3: {error}"))?;
    let stdout = String::from_utf8_lossy(&output.stdout);
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let why = stderr.lines().last().unwrap_or("converter failed").trim();
        return Err(if why.is_empty() {
            "converter failed".to_owned()
        } else {
            why.to_owned()
        });
    }
    // The converter prints `name -> path` for every picture it writes.
    let made: Vec<&str> = stdout
        .lines()
        .filter_map(|line| line.split_once(" -> ").map(|(_, path)| path))
        .collect();
    if made.is_empty() {
        if newest {
            return Err("nothing to import".to_owned());
        }
        // `--all` skips pictures that are already converted; that is success.
        return Ok(LunarDone {
            note: "all Lunar capes already imported".to_owned(),
            select: None,
        });
    }
    if newest {
        let path = std::path::Path::new(made.last().copied().unwrap_or_default());
        let name = path
            .file_name()
            .and_then(|name| name.to_str())
            .ok_or("converter did not name its output")?;
        Ok(LunarDone {
            note: format!("imported {name}"),
            select: Some(name.to_owned()),
        })
    } else {
        Ok(LunarDone {
            note: format!(
                "imported {} cape{}",
                made.len(),
                if made.len() == 1 { "" } else { "s" }
            ),
            select: None,
        })
    }
}

// --------------------------------------------------------------- the sheet

/// A straight copy of a baked region, at its GUI size.
pub(super) fn piece(
    game: &crate::game::Game<'_>,
    batch: &mut crate::hud::HudBatch,
    region: [u32; 4],
    at: [f32; 2],
) {
    let _ = game.native_sprite(
        batch,
        SHEET,
        [
            region[0] as f32,
            region[1] as f32,
            region[2] as f32,
            region[3] as f32,
        ],
        [
            at[0],
            at[1],
            region[2] as f32 / S,
            region[3] as f32 / S,
        ],
        None,
    );
}

pub(super) fn inside(rect: [f32; 4], at: [f32; 2]) -> bool {
    at[0] >= rect[0] && at[0] <= rect[0] + rect[2] && at[1] >= rect[1] && at[1] <= rect[1] + rect[3]
}

/// Move the grabbed label to the pointer, across the whole screen. The setting
/// changes live; the file is written on release.
pub(super) fn drag(
    game: &crate::game::Game<'_>,
    rect: [f32; 4],
    mouse: [f32; 2],
    delta: [f32; 2],
) {
    ensure(game);
    if STATE.with_borrow(|st| st.view == View::Map) {
        // A grabbed layer slider owns the drag; the map does not pan.
        if map_layer_drag(rect[2], rect[3], mouse) {
            return;
        }
        // Dragging the map moves the world under the cursor, not the waypoint
        // form. Follow mode stops until the centre button is used.
        let map_rect = map_rect(rect[2], rect[3]);
        if inside(map_rect, mouse) {
            STATE.with_borrow_mut(|st| {
                if let Some(map) = st.map.as_mut() {
                    let span = MAP_SPAN_TEXELS * map.zoom_now;
                    map.center_x -= f64::from(delta[0] * span / map_rect[2]);
                    map.center_z -= f64::from(delta[1] * span / map_rect[3]);
                    map.follow = false;
                }
            });
        }
        return;
    }
    if STATE.with_borrow(|st| st.view != View::Menu) {
        return;
    }
    // A held scrollbar thumb owns the drag while the pointer moves.
    if menu_scrollbar_drag(mouse, rect) {
        return;
    }
    if let Some((module, row)) = STATE.with_borrow(|st| st.fx.slider_grab) {
        drag_slider(game, rect, mouse, module, row);
        return;
    }
    let Some(index) = STATE.with_borrow(|st| st.fx.hud_drag) else {
        return;
    };
    if !STATE.with_borrow(|st| st.fx.edit) {
        return;
    }
    let Some(grab) = STATE.with_borrow(|st| st.fx.hud_drag_grab) else {
        return;
    };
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
    // The pointer places the label's corner directly: dragging is the label
    // moving with the cursor, not a sum of deltas that rounds itself away.
    let travel_x = (rect[2] - ui.labels[index][2]).max(1.0);
    let travel_y = (rect[3] - ui.labels[index][3]).max(1.0);
    let x = ((mouse[0] - grab[0]) / travel_x * 100.0).clamp(0.0, 100.0);
    let y = ((mouse[1] - grab[1]) / travel_y * 100.0).clamp(0.0, 100.0);

    let mut s = s;
    let pos = match index {
        0 => &mut s.hud_fps,
        1 => &mut s.hud_low,
        2 => &mut s.hud_ms,
        3 => &mut s.sprint_hud_pos,
        4 => &mut s.hud_coords,
        EDIT_MEDIA => &mut s.hud_media,
        EDIT_ARMOR => &mut s.hud_armor_dur,
        EDIT_OFFHAND => &mut s.hud_offhand_dur,
        _ => unreachable!("editor index {index} has no HUD position"),
    };
    let (mut sx, mut sy) = (x, y);
    if s.hud_snap {
        sx = (sx / 5.0).round() * 5.0;
        sy = (sy / 5.0).round() * 5.0;
    }
    // The smooth float percent drives the handle while dragging
    // (edit_ui reads it); the stored integer percent below is what
    // persists, so the resting spot still lands on whole percents.
    STATE.with_borrow_mut(|st| st.fx.hud_drag_pos = Some((sx, sy)));
    pos[0] = sx.round().clamp(0.0, 100.0) as u8;
    pos[1] = sy.round().clamp(0.0, 100.0) as u8;
    STATE.with_borrow_mut(|st| st.settings = Some(s));
}

/// How far the pointer may wander between press and release for the
/// release to count as a click on the element, in GUI pixels.
const ARMOR_FLIP_CLICK_MAX_PX: f32 = 4.0;

/// Let go of the label and persist where it landed. A click (press and
/// release in the same place) on the armor slots instead flips them
/// between horizontal and vertical: the editor's one orientation
/// toggle, kept beside the drag that shares the press.
pub(super) fn release(game: &crate::game::Game<'_>, mouse: [f32; 2]) {
    // A layer-slider grab ends in any view, not only the menu's.
    map_layer_release();
    // The list's scrollbar drag ends wherever the button came up.
    menu_scrollbar_release();
    let press = STATE.with_borrow_mut(|st| st.fx.hud_press.take());
    if STATE.with_borrow(|st| st.view != View::Menu) {
        return;
    }
    let dragged = STATE.with_borrow_mut(|st| {
        st.fx.hud_drag_grab = None;
        st.fx.hud_drag_pos = None;
        st.fx.hud_drag.take()
    });
    let slid = STATE.with_borrow_mut(|st| st.fx.slider_grab.take());
    let clicked_armor = dragged == Some(EDIT_ARMOR)
        && STATE.with_borrow(|st| st.fx.edit)
        && press.is_some_and(|start| {
            let dx = mouse[0] - start[0];
            let dy = mouse[1] - start[1];
            dx * dx + dy * dy <= ARMOR_FLIP_CLICK_MAX_PX * ARMOR_FLIP_CLICK_MAX_PX
        });
    if clicked_armor {
        let mut s = current();
        s.durability_armor_vertical = !s.durability_armor_vertical;
        commit(game, s);
        return;
    }
    if dragged.is_some() || slid.is_some() {
        save(game, &current());
    }
}







// ------------------------------------------------------------- waypoints

/// The world and dimension a waypoint list belongs to. Single player uses the
/// save's folder, a server its address, from the connected client server.
pub(super) fn world_key(game: &crate::game::Game<'_>) -> String {
    let world = game.native_client_server().map_or_else(
        || "unknown".to_owned(),
        |server| {
            if let Some(folder) = server.save_folder {
                format!("sp-{folder}")
            } else if let Some(address) = server.address {
                format!("server-{address}")
            } else {
                "unknown".to_owned()
            }
        },
    );
    let dimension = game
        .native_player()
        .map(|player| player.dimension)
        .unwrap_or("minecraft:overworld");
    let clean = |text: &str| {
        text.chars()
            .map(|ch| {
                if ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' || ch == '.' {
                    ch
                } else {
                    '_'
                }
            })
            .collect::<String>()
    };
    format!("{}__{}", clean(&world), clean(dimension))
}


fn new_waypoint(st: &mut State, name: String, x: i32, y: i32, z: i32) -> Waypoint {
    let wp = Waypoint {
        id: st.wps.next_id,
        name,
        x,
        y,
        z,
        color: st.create.color,
        symbol: st.create.symbol,
        beacon: st.create.beacon,
        death: false,
    };
    st.wps.next_id += 1;
    wp
}

pub(super) fn push_waypoint(st: &mut State, wp: Waypoint) {
    if st.wps.items.len() >= WP_LIMIT {
        st.wps.items.remove(0);
    }
    st.wps.items.push(wp);
    st.wps.dirty = true;
}


// --------------------------------------------------------------- the map

fn open_view(game: &mut crate::game::Game<'_>, view: View) {
    if game.mod_screen() != Some(ID) {
        open(game);
    }
    STATE.with_borrow_mut(|st| st.view = view);
}

fn open_create(
    game: &mut crate::game::Game<'_>,
    x: i32,
    z: i32,
    y: Option<i32>,
    y_text: String,
    name: String,
    editing: Option<u64>,
    back: View,
) {
    let (color, symbol, beacon) = STATE.with_borrow(|st| {
        (
            st.create.color,
            st.create.symbol,
            st.create.beacon,
        )
    });
    STATE.with_borrow_mut(|st| {
        st.create = CreateForm {
            name,
            x: x.to_string(),
            y: y_text,
            z: z.to_string(),
            at_y: y,
            color,
            symbol,
            beacon,
            anim: if beacon { 0.0 } else { 1.0 },
            anim_clock: 0.0,
            field: Field::Name,
            editing,
            back,
        };
    });
    open_view(game, View::Create);
}

pub(super) fn submit_create(game: &mut crate::game::Game<'_>) {
    sync_waypoints(game);
    let form = STATE.with_borrow(|st| st.create.clone());
    let player = game.native_player();
    let x = form
        .x
        .trim()
        .parse::<i32>()
        .ok()
        .or_else(|| player.as_ref().map(|p| p.x.floor() as i32))
        .unwrap_or(0);
    let z = form
        .z
        .trim()
        .parse::<i32>()
        .ok()
        .or_else(|| player.as_ref().map(|p| p.z.floor() as i32))
        .unwrap_or(0);
    // Y priority: a typed Y wins outright; else an at-my-position create
    // (wpAdd) keeps the player's own Y from the form, as long as the
    // submitted X/Z are still the player's tile (the spot captured when
    // the form opened — the player does not move with the form up);
    // everything else (map right-click, Manage > New with Y blank,
    // coords edited away) gets the surface height at the submitted X/Z.
    let y = form
        .y
        .trim()
        .parse::<i32>()
        .ok()
        .or_else(|| {
            form.at_y.filter(|_| {
                player.as_ref().is_some_and(|p| {
                    p.x.floor() as i32 == x && p.z.floor() as i32 == z
                })
            })
        })
        .unwrap_or_else(|| surface_y(game, x, z));
    let name = if form.name.trim().is_empty() {
        format!("Waypoint {}", STATE.with_borrow(|st| st.wps.items.len() + 1))
    } else {
        form.name.trim().chars().take(WP_NAME_MAX).collect()
    };
    STATE.with_borrow_mut(|st| {
        if let Some(id) = form.editing {
            if let Some(wp) = st.wps.items.iter_mut().find(|wp| wp.id == id) {
                wp.name = name.clone();
                wp.x = x;
                wp.y = y;
                wp.z = z;
                wp.color = form.color;
                wp.symbol = form.symbol;
                wp.beacon = form.beacon;
                wp.death = false;
            }
        } else {
            let wp = Waypoint {
                id: st.wps.next_id,
                name: name.clone(),
                x,
                y,
                z,
                color: form.color,
                symbol: form.symbol,
                beacon: form.beacon,
                death: false,
            };
            st.wps.next_id += 1;
            push_waypoint(st, wp);
        }
        st.wps.dirty = true;
        st.view = form.back;
        st.toast = Some((format!("{name} at {x} {y} {z}"), 2.6));
    });
    save_waypoints(game);
}

fn delete_selected(game: &mut crate::game::Game<'_>) {
    let id = STATE.with_borrow(|st| st.manage_sel);
    let Some(id) = id else {
        return;
    };
    STATE.with_borrow_mut(|st| {
        st.wps.items.retain(|wp| wp.id != id);
        st.wps.dirty = true;
        st.manage_sel = None;
        st.toast = Some(("Waypoint deleted".to_owned(), 2.2));
    });
    save_waypoints(game);
}



pub(super) fn overlaps(a: [f32; 4], b: [f32; 4]) -> bool {
    a[0] < b[0] + b[2] && b[0] < a[0] + a[2] && a[1] < b[1] + b[3] && b[1] < a[1] + a[3]
}


















pub(super) fn click_map(width: f32, height: f32, mouse: [f32; 2], button: i32) -> bool {
    // Layer controls first: they live over the map, left of the `C` chip.
    if map_layer_click(width, height, mouse, button) {
        return true;
    }
    let l = map_layout(width, height);
    if inside(l.gear, mouse) {
        STATE.with_borrow_mut(|st| {
            st.view = View::Menu;
            st.page = Some(Module::Map);
            st.fx.page = 0.0;
        });
        return true;
    }
    if inside(l.close, mouse) {
        STATE.with_borrow_mut(|st| st.close = true);
        return true;
    }
    if inside(l.recenter, mouse) {
        map_recenter();
        return true;
    }
    if !inside(l.map, mouse) {
        return false;
    }
    // Left-drag is for panning (handled by `drag`): a press must never open
    // the waypoint form. A right-click still marks the spot under the cursor.
    if button == 1 || button == 2 {
        let (bpp, center) = STATE.with_borrow(|st| {
            st.map
                .as_ref()
                .map(|map| (map.zoom_now, (map.center_x, map.center_z)))
                .unwrap_or((MAP_ZOOM_START, (0.0, 0.0)))
        });
        let span = MAP_SPAN_TEXELS * bpp;
        let x = center.0
            + f64::from((mouse[0] - (l.map[0] + l.map[2] * 0.5)) / l.map[2]) * f64::from(span);
        let z = center.1
            + f64::from((mouse[1] - (l.map[1] + l.map[3] * 0.5)) / l.map[3]) * f64::from(span);
        STATE.with_borrow_mut(|st| {
            st.pending_create = Some((
                x.floor() as i32,
                z.floor() as i32,
                String::new(),
                String::new(),
                None,
                View::Map,
            ));
        });
    }
    true
}

/// The player's position, for a click that cannot borrow the game.
fn current_player_position() -> Option<[f64; 3]> {
    STATE.with_borrow(|st| {
        st.last_alive.map(|at| at)
    })
}









pub(super) fn draw_switch(
    game: &crate::game::Game<'_>,
    batch: &mut crate::hud::HudBatch,
    on: f32,
    rect: [f32; 4],
) {
    // The track is a runtime pill, not a baked piece: its colour blends
    // from the rest grey to the accent with the knob's own travel, so a
    // flip reads as one motion instead of a white track snapping to a
    // dark knob (the old semantics read backwards). The knob stays a
    // baked piece — crisp at 14px where a filled disc would halo.
    let t = on.clamp(0.0, 1.0);
    let blend = |rest: [u8; 3], lit: [u8; 3]| -> u32 {
        let ch = |i: usize| {
            f32::from(rest[i]) + (f32::from(lit[i]) - f32::from(rest[i])) * t
        };
        0xFF00_0000
            | ((ch(0) as u32) << 16)
            | ((ch(1) as u32) << 8)
            | (ch(2) as u32)
    };
    let track = blend(TRACK_OFF_RGB, ACCENT);
    let radius = rect[3] * 0.5;
    fill_circle(game, batch, [rect[0] + radius, rect[1] + radius], radius, track);
    fill_circle(
        game,
        batch,
        [rect[0] + rect[2] - radius, rect[1] + radius],
        radius,
        track,
    );
    game.native_fill(
        batch,
        [rect[0] + radius, rect[1], rect[2] - rect[3], rect[3]],
        track,
    );
    let knob = if on > 0.5 { KNOB_ON } else { KNOB_OFF };
    let travel = rect[2] - 4.0 - KNOB;
    piece(game, batch, knob, [rect[0] + 2.0 + travel * on, rect[1] + 2.0]);
}
















// --------------------------------------------------------- module settings



/// Adaptive resolution: how long a measurement runs, and how far it shrinks.
const AUTO_WINDOW: f32 = 0.4;
const AUTO_FLOOR: f32 = 0.85;













// ------------------------------------------------------------------ input

pub(super) fn key(
    game: &mut crate::game::Game<'_>,
    key: &str,
    pressed: bool,
    repeat: bool,
    modifiers: u32,
) {
    ensure(game);
    let settings = current();

    // Tab-held state for the tab-list badge pass (RETURN mixin on
    // draw_tab_list runs after Horizon's paint; this gates it).
    if key == "key.keyboard.tab" {
        STATE.with_borrow_mut(|st| st.fx.tab_held = pressed);
    }

    // A key row is listening: the next key becomes the binding.
    if pressed && let Some(index) = STATE.with_borrow_mut(|st| st.fx.binding.take()) {
        if key != "key.keyboard.escape" {
            game.settings.mods.set_binding(ID, KEYS[index].0, key, modifiers);
            game.apply_settings();
            game.settings.save(&crate::game::Game::options_path());
        }
        return;
    }

    let screen = game.mod_screen() == Some(ID);
    let view = STATE.with_borrow(|st| st.view);

    // Esc closes the cape delete confirmation modal first, ahead of
    // the URL-field and search handling below.
    if pressed
        && screen
        && view == View::Menu
        && key == "key.keyboard.escape"
        && STATE.with_borrow(|st| st.cape_delete_confirm)
    {
        STATE.with_borrow_mut(|st| st.cape_delete_confirm = false);
        return;
    }

    // The waypoint windows type into their own fields.
    if screen && view == View::Create && pressed && create_key(game, key, modifiers) {
        return;
    }
    if screen && view == View::Manage && pressed && key == "key.keyboard.delete" {
        delete_selected(game);
        return;
    }

    // Typing into the Cape page's URL field while it is focused (clicked).
    // Before the search field below, which would otherwise swallow the
    // letters — and the module keys, so `m` in a link cannot open the map.
    if pressed
        && screen
        && view == View::Menu
        && STATE.with_borrow(|st| {
            st.page == Some(Module::Cape) && st.create.field == Field::CapeImport
        })
    {
        let name = key.strip_prefix("key.keyboard.").unwrap_or(key);
        match name {
            "escape" => {
                STATE.with_borrow_mut(|st| st.create.field = Field::Name);
                return;
            }
            "enter" | "numpadenter" => {
                cape_import_start(game);
                return;
            }
            "backspace" => {
                STATE.with_borrow_mut(|st| {
                    st.cape_import_url.pop();
                });
                return;
            }
            _ => {}
        }
        if let Some(ch) = url_typed_char(name, modifiers).filter(|c| *c != ' ') {
            STATE.with_borrow_mut(|st| {
                if st.cape_import_url.chars().count() < 2048 {
                    st.cape_import_url.push(ch);
                }
            });
            return;
        }
        // Unmapped keys fall through to the module keys below.
    }

    // Typing into the search field while the menu is up. This runs
    // before the module keys below: otherwise a query containing the
    // map key's letter (`m`) opened the map instead of filtering.
    if pressed && screen && view == View::Menu {
        let name = key.strip_prefix("key.keyboard.").unwrap_or("");
        if name == "backspace" {
            STATE.with_borrow_mut(|st| {
                st.search.pop();
            });
            return;
        }
        if let Some(ch) = typed(name, modifiers) {
            STATE.with_borrow_mut(|st| {
                if st.search.chars().count() < 16 {
                    st.search.push(ch);
                }
            });
            return;
        }
    }

    let (map_key, map_mods) = mod_key_full(game, KEY_MAP);
    if key == map_key && mods_match(modifiers, map_mods) && pressed && !repeat {
        if !settings.map {
            return;
        }
        if screen {
            if view == View::Map {
                STATE.with_borrow_mut(|st| st.close = true);
            } else {
                STATE.with_borrow_mut(|st| st.view = View::Map);
            }
        } else if game.playing() {
            open_view(game, View::Map);
        }
        return;
    }

    let (menu, menu_mods) = mod_key_full(game, KEY_MENU);
    if key == menu && mods_match(modifiers, menu_mods) {
        if pressed && !repeat {
            if screen {
                game.mod_screen_close(ID);
            } else if game.playing() {
                open(game);
            }
        }
        return;
    }

    let (add_key, add_mods) = mod_key_full(game, KEY_WP_ADD);
    if key == add_key && mods_match(modifiers, add_mods) && pressed && !repeat {
        if !settings.waypoints || !game.playing() {
            return;
        }
        if screen && view != View::Map {
            return;
        }
        if let Some(player) = game.native_player() {
            let name = format!(
                "Waypoint {}",
                STATE.with_borrow(|st| st.wps.items.len() + 1)
            );
            open_create(
                game,
                player.x.floor() as i32,
                player.z.floor() as i32,
                Some(player.y.floor() as i32),
                (player.y.floor() as i32).to_string(),
                name,
                None,
                if screen { View::Map } else { View::Map },
            );
        }
        return;
    }

    let (show_key, show_mods) = mod_key_full(game, KEY_WP_SHOW);
    if key == show_key && mods_match(modifiers, show_mods) && pressed && !repeat && !screen {
        if !settings.waypoints || !game.playing() {
            return;
        }
        let mut s = current();
        s.wp_show = !s.wp_show;
        commit(game, s);
        return;
    }

    let (list_key, list_mods) = mod_key_full(game, KEY_WP_LIST);
    if key == list_key && mods_match(modifiers, list_mods) && pressed && !repeat && !screen {
        if !settings.waypoints || !game.playing() {
            return;
        }
        open_view(game, View::Manage);
        return;
    }

    if !settings.zoom && !pressed {
        STATE.with_borrow_mut(|st| {
            st.zoom_held = false;
            st.zoom_factor = None;
        });
    }
    let (sprint, sprint_mods) = mod_key_full(game, KEY_SPRINT);
    if key == sprint && mods_match(modifiers, sprint_mods) && pressed && !repeat {
        if !settings.sprint || !game.playing() || game.mod_screen().is_some() {
            return;
        }
        let on = STATE.with_borrow_mut(|st| {
            st.sprint_on = !st.sprint_on;
            st.sprint_on
        });
        set_sprint(game, on);
        return;
    }
    let (hitbox, hitbox_mods) = mod_key_full(game, KEY_HITBOX);
    if key == hitbox && mods_match(modifiers, hitbox_mods) && pressed && !repeat {
        if !game.playing() || game.mod_screen().is_some() {
            return;
        }
        // A plain toggle: B turns the boxes on and off. The eye slab and
        // view arrow are separate layers set on the module page, so a
        // press never changes them behind the user's back.
        let mut s = current();
        s.hitbox = !s.hitbox;
        commit(game, s);
        return;
    }
    if FREECAM_ENABLED {
        let (freecam, freecam_mods) = mod_key_full(game, KEY_FREECAM);
        if key == freecam && mods_match(modifiers, freecam_mods) && pressed && !repeat {
            if !settings.freecam || !game.playing() || game.mod_screen().is_some() {
                return;
            }
            freecam_toggle(game);
            return;
        }
    }
    if MEDIA_ENABLED {
        let (media_prev, media_prev_mods) = mod_key_full(game, KEY_MEDIA_PREV);
        if key == media_prev && mods_match(modifiers, media_prev_mods) && pressed && !repeat {
            if !settings.media {
                return;
            }
            media_action("previous");
            return;
        }
        let (media_play_pause, media_play_pause_mods) =
            mod_key_full(game, KEY_MEDIA_PLAY_PAUSE);
        if key == media_play_pause
            && mods_match(modifiers, media_play_pause_mods)
            && pressed
            && !repeat
        {
            if !settings.media {
                return;
            }
            media_action("play-pause");
            return;
        }
        let (media_next, media_next_mods) = mod_key_full(game, KEY_MEDIA_NEXT);
        if key == media_next && mods_match(modifiers, media_next_mods) && pressed && !repeat {
            if !settings.media {
                return;
            }
            media_action("next");
            return;
        }
        let (media_stop, media_stop_mods) = mod_key_full(game, KEY_MEDIA_STOP);
        if key == media_stop && mods_match(modifiers, media_stop_mods) && pressed && !repeat {
            if !settings.media {
                return;
            }
            media_action("stop");
            return;
        }
    }
    let (zoom, zoom_mods) = mod_key_full(game, KEY_ZOOM);
    if key != zoom || !mods_match(modifiers, zoom_mods) {
        return;
    }
    if pressed && (!settings.zoom || !game.playing()) {
        return;
    }
    STATE.with_borrow_mut(|st| {
        st.zoom_held = pressed;
        if !pressed {
            st.zoom_factor = None;
        }
    });
}

fn typed(name: &str, modifiers: u32) -> Option<char> {
    let mut chars = name.chars();
    let first = chars.next()?;
    if chars.next().is_some() {
        return if name == "space" { Some(' ') } else { None };
    }
    if first.is_ascii_alphabetic() {
        // Physical key names are always lower-case; case comes from
        // the GLFW modifier bits (Shift XOR CapsLock uppercases).
        let upper = ((modifiers & 1) != 0) ^ ((modifiers & 16) != 0);
        return Some(if upper {
            first.to_ascii_uppercase()
        } else {
            first
        });
    }
    first.is_ascii_alphanumeric().then_some(first)
}

/// Characters the Cape URL field accepts, by key name. Letters respect
/// Shift/CapsLock via `modifiers` (see `typed`); shifted punctuation is
/// still unavailable, and the semicolon key types ':' — the scheme
/// separator every URL needs; a literal ';' in a typed link is the
/// casualty, as with every other text field here.
fn url_typed_char(name: &str, modifiers: u32) -> Option<char> {
    match name {
        "period" => Some('.'),
        "comma" => Some(','),
        "minus" => Some('-'),
        "equal" => Some('='),
        "underscore" => Some('_'),
        "slash" => Some('/'),
        "backslash" => Some('\\'),
        "semicolon" => Some(':'),
        "apostrophe" => Some('\''),
        "left.bracket" => Some('['),
        "right.bracket" => Some(']'),
        _ => typed(name, modifiers),
    }
}


pub(super) fn open(game: &mut crate::game::Game<'_>) {
    STATE.with_borrow_mut(|st| {
        st.image = true;
        st.page = None;
        st.search.clear();
        st.last = None;
        st.fx.intro = 0.0;
        st.fx.page = 1.0;
        st.fx.edit = false;
        st.fx.binding = None;
        st.fx.hud_drag = None;
        st.view = View::Menu;
        st.pending_view = None;
        st.pending_create = None;
        st.pending_submit = false;
        st.pending_delete = false;
    });
    game.mod_screen_open(ID);
}

pub(super) fn zoom_view(game: &crate::game::Game<'_>) -> Option<(f32, bool, f32)> {
    ensure(game);
    let settings = current();
    if !settings.zoom {
        return None;
    }
    STATE.with_borrow(|st| {
        if !st.zoom_held {
            return None;
        }
        let factor = if settings.zoom_wheel {
            st.zoom_factor.unwrap_or_else(|| f32::from(settings.zoom_level))
        } else {
            f32::from(settings.zoom_level)
        };
        Some((factor, settings.zoom_smooth, 0.5))
    })
}

/// Whole wheel steps while the zoom key is held step the zoom factor
/// geometrically (x1.25 per notch, the map wheel's reciprocal step),
/// clamped to the slider's range; the game's own smoothing eases the
/// FOV toward it. The continuous `scroll` delta is deliberately unused.
pub(super) fn zoom_wheel(
    game: &crate::game::Game<'_>,
    _scroll: [f64; 2],
    accumulated: [i32; 2],
    canceled: &mut bool,
) {
    ensure(game);
    let settings = current();
    if !settings.zoom || !settings.zoom_wheel {
        return;
    }
    let delta = accumulated[1] as f32;
    if delta == 0.0 {
        return;
    }
    let adjusted = STATE.with_borrow_mut(|st| {
        if !st.zoom_held {
            return false;
        }
        let base = st.zoom_factor.unwrap_or_else(|| f32::from(settings.zoom_level));
        st.zoom_factor = Some((base * 1.25f32.powf(delta)).clamp(2.0, 10.0));
        true
    });
    if adjusted {
        *canceled = true;
    }
}

/// The durability line in a hovered stack's tooltip, when the module
/// and its on-hover readout are both on and the stack can take damage:
/// the remaining durability, coloured by the fraction left (green,
/// then yellow, then red). Vanilla may add its own durability line for
/// a damaged stack in the advanced tooltip; the hook cannot suppress
/// it, so the two can sit together.
pub(super) fn durability_tooltip(
    game: &crate::game::Game<'_>,
    stack: &crate::items::ItemStack,
    lines: &mut Vec<(crate::text::Text, u32)>,
) {
    ensure(game);
    let settings = current();
    if !settings.durability || !settings.durability_hover {
        return;
    }
    let Some((remaining, max)) = durability_of(game, stack) else {
        return;
    };
    let fraction = remaining as f32 / max as f32;
    let code = if fraction > 0.5 {
        'a'
    } else if fraction > 0.25 {
        'e'
    } else {
        'c'
    };
    lines.push((
        crate::text::Text::legacy(&format!("§{code}Durability: {remaining}")),
        u32::MAX,
    ));
}

/// Where `first_person::item_pose` puts an item in hand space. Scaling about
/// the eye (the origin) would leave a held item the same apparent size, since
/// every point moves closer by exactly the factor it shrinks; the scale has to
/// pivot on the item itself instead.
const HAND_ANCHOR: [f32; 3] = [0.56, -0.52, -0.72];

/// The held item's size, for the first-person pose hook. Every kind has its
/// own size, and anything without one follows `held_all`.
pub(super) fn held_scale(
    game: &crate::game::Game<'_>,
    hand: horizon_client::first_person::Hand,
    equip: f32,
    stack: Option<&::mod_api::ItemStack>,
    offset: [&mut f32; 3],
    scale: &mut f32,
) {
    let Some(settings) = STATE.with_borrow(|st| st.settings) else {
        return;
    };
    if !settings.held {
        return;
    }
    let Some(stack) = stack else { return };
    let Some(item) = ::mod_api::__private::item_key_id(stack.item()) else {
        return;
    };
    let factor = held_factor(&settings, HeldKind::of(item));
    if (factor - 1.0).abs() < f32::EPSILON {
        return;
    }
    let left = game.settings.main_hand_left
        != (hand == horizon_client::first_person::Hand::Off);
    let anchor = [
        if left { -HAND_ANCHOR[0] } else { HAND_ANCHOR[0] },
        HAND_ANCHOR[1] - equip * 0.6,
        HAND_ANCHOR[2],
    ];
    // Scale about the anchor: `t + k * x` stays put at `x == anchor`.
    for (slot, anchor) in offset.into_iter().zip(anchor) {
        *slot += anchor * (1.0 - factor);
    }
    *scale *= factor;
}

// ------------------------------------------------------- screen effects

/// Whether the module owns the hitbox entry, so F3+B is not needed.
pub(super) fn hitbox_on() -> bool {
    current().hitbox
}

// ----------------------------------------------------------------- freecam

/// Flight pace at 100 percent, in blocks per second: about a creative fly.
const FREECAM_BASE_SPEED: f64 = 12.0;
/// How far the frozen body may be from its anchor before the flight is
/// abandoned as externally moved (teleport/pearl/chorus/portal). Between
/// one frame's snap-back and the next frame's check the body can only do
/// sub-block physics, so 32 blocks never trips on jitter and always trips
/// on a real external move.
const FREECAM_TELEPORT_GUARD: f64 = 32.0;
/// Indices into `Freecam::held`, sampled from the game's held keys each frame.
const FC_FORWARD: usize = 0;
const FC_BACK: usize = 1;
const FC_LEFT: usize = 2;
const FC_RIGHT: usize = 3;
const FC_JUMP: usize = 4;
const FC_SNEAK: usize = 5;

/// Attach or detach the free camera. Detaching anchors it at the player's
/// eye pose; the body pose from that moment is what `freecam_frame` hands
/// back every frame while it flies.
fn freecam_toggle(game: &mut crate::game::Game<'_>) {
    if !FREECAM_ENABLED {
        return;
    }
    if STATE.with_borrow(|st| st.freecam.is_some()) {
        STATE.with_borrow_mut(|st| st.freecam = None);
        return;
    }
    let Some(player) = game.player.as_ref() else {
        return;
    };
    let feet = [player.position.x, player.position.y, player.position.z];
    let eye = feet[1] + f64::from(player.dimensions.eye_height);
    let (yaw, pitch) = (game.yaw, game.pitch);
    let dimension = game
        .native_player()
        .map(|player| player.dimension.to_owned())
        .unwrap_or_else(|| "minecraft:overworld".to_owned());
    // A knockback or fall already in flight must not act for the tick before
    // the first `freecam_frame` snap: the body is still from detach on.
    if let Some(player) = game.player.as_mut() {
        player.velocity.x = 0.0;
        player.velocity.y = 0.0;
        player.velocity.z = 0.0;
        player.fall_distance = 0.0;
        let _ = player.set_sprinting(false);
    }
    STATE.with_borrow_mut(|st| {
        st.freecam = Some(Freecam {
            pos: [feet[0], eye, feet[2]],
            yaw,
            pitch,
            anchor_pos: feet,
            anchor_yaw: yaw,
            anchor_pitch: pitch,
            dimension,
            last: std::time::Instant::now(),
        });
    });
}

/// The pose hook's half: while detached, the world is drawn from the free
/// camera. The player's own yaw, where they aim and the hand stay theirs.
pub(super) fn freecam_pose(
    partial: f32,
    position: &mut [f64; 3],
    yaw: &mut f32,
    pitch: &mut f32,
) {
    let _ = partial;
    if !FREECAM_ENABLED || !current().freecam {
        return;
    }
    if let Some((pos, fly_yaw, fly_pitch)) =
        STATE.with_borrow(|st| st.freecam.as_ref().map(|fc| (fc.pos, fc.yaw, fc.pitch)))
    {
        *position = pos;
        *yaw = fly_yaw;
        *pitch = fly_pitch;
    }
}

/// The movement-input hook's half: a detached camera takes the input the
/// body would have had, so the player neither walks nor jumps nor sneaks
/// away. The same keys are sampled in `freecam_frame` to fly the camera.
/// Known gap: sprint is not part of this hook's signature, so the sprint
/// bit still reaches the game/server while detached. It is inert — with
/// zeroed direction the sprint phase cannot start or hold, `freecam_frame`
/// calls `set_sprinting(false)` every frame, and the toggle-sprint latch
/// is gated off while detached.
pub(super) fn freecam_input(forward: &mut f32, strafe: &mut f32, jump: &mut bool, sneak: &mut bool) {
    if !FREECAM_ENABLED {
        return;
    }
    if STATE.with_borrow(|st| st.freecam.is_some()) {
        *forward = 0.0;
        *strafe = 0.0;
        *jump = false;
        *sneak = false;
    }
}

/// One detached frame: turn and fly the camera from the mouse and held keys,
/// then put the body's orientation, position and velocity back where they
/// were anchored. Turning the module off mid-flight clears the state here
/// (and in `apply_settings`), so the camera reattaches at once.
fn freecam_frame(game: &mut crate::game::Game<'_>, settings: &Settings) {
    use horizon_client::actions::Action;
    if !FREECAM_ENABLED {
        return;
    }
    if STATE.with_borrow(|st| st.freecam.is_none()) {
        return;
    }
    if !settings.freecam
        || game.player.as_ref().is_none_or(|p| p.health.dead_or_dying())
    {
        STATE.with_borrow_mut(|st| st.freecam = None);
        return;
    }
    // The anchor is only handed back in the dimension (and place) it was
    // taken in. The player object persists across dimension changes with
    // its dimension mutated in place, so without this guard the snap-back
    // would write overworld coordinates into the player in the new
    // dimension; a server teleport/pearl/chorus must likewise win over
    // the anchor. Either way the camera simply reattaches. The 32-block
    // threshold sits far above anything the frozen body can do between
    // one frame's snap and the next check (sub-block physics), and far
    // below any real teleport.
    let guard = STATE.with_borrow(|st| {
        st.freecam
            .as_ref()
            .map(|fc| (fc.dimension.clone(), fc.anchor_pos))
    });
    if let Some((dimension, anchor)) = guard {
        let now_dimension = game
            .native_player()
            .map(|player| player.dimension)
            .unwrap_or("minecraft:overworld");
        let teleported = game.player.as_ref().is_some_and(|p| {
            let d = [
                p.position.x - anchor[0],
                p.position.y - anchor[1],
                p.position.z - anchor[2],
            ];
            (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt() > FREECAM_TELEPORT_GUARD
        });
        if now_dimension != dimension || teleported {
            STATE.with_borrow_mut(|st| st.freecam = None);
            return;
        }
    }
    let held = [
        game.keys.held(Action::Forward),
        game.keys.held(Action::Back),
        game.keys.held(Action::Left),
        game.keys.held(Action::Right),
        game.keys.held(Action::Jump),
        game.keys.held(Action::Sneak),
    ];
    let flying = game.playing() && game.mod_screen().is_none();
    let (player_yaw, player_pitch) = (game.yaw, game.pitch);
    let now = std::time::Instant::now();
    let speed = FREECAM_BASE_SPEED * f64::from(settings.freecam_speed) / 100.0;
    STATE.with_borrow_mut(|st| {
        let Some(fc) = st.freecam.as_mut() else {
            return;
        };
        let dt = now.duration_since(fc.last).as_secs_f64().min(0.1);
        fc.last = now;
        if !flying {
            return;
        }
        // The mouse turn lands on the player's yaw after this frame hook, so
        // the delta is read one frame late; at frame rate it is the same turn.
        let dyaw = (player_yaw - fc.anchor_yaw + 180.0).rem_euclid(360.0) - 180.0;
        fc.yaw = (fc.yaw + dyaw + 180.0).rem_euclid(360.0) - 180.0;
        fc.pitch = (fc.pitch + (player_pitch - fc.anchor_pitch)).clamp(-89.99, 89.99);
        let (yr, pr) = (f64::from(fc.yaw).to_radians(), f64::from(fc.pitch).to_radians());
        let forward = [-yr.sin() * pr.cos(), -pr.sin(), yr.cos() * pr.cos()];
        let right = [-yr.cos(), 0.0, -yr.sin()];
        let axis = |pos: bool, neg: bool| f64::from(u8::from(pos)) - f64::from(u8::from(neg));
        let (f, r, u) = (
            axis(held[FC_FORWARD], held[FC_BACK]),
            axis(held[FC_RIGHT], held[FC_LEFT]),
            axis(held[FC_JUMP], held[FC_SNEAK]),
        );
        let mv = [
            forward[0] * f + right[0] * r,
            forward[1] * f + u,
            forward[2] * f + right[2] * r,
        ];
        let len = (mv[0] * mv[0] + mv[1] * mv[1] + mv[2] * mv[2]).sqrt();
        if len > 0.0 {
            let step = dt * speed / len;
            for i in 0..3 {
                fc.pos[i] += mv[i] * step;
            }
        }
    });
    let Some((feet, anchor_yaw, anchor_pitch)) = STATE.with_borrow(|st| {
        st.freecam
            .as_ref()
            .map(|fc| (fc.anchor_pos, fc.anchor_yaw, fc.anchor_pitch))
    }) else {
        return;
    };
    game.yaw = anchor_yaw;
    game.pitch = anchor_pitch;
    if let Some(player) = game.player.as_mut() {
        player.position.x = feet[0];
        player.position.y = feet[1];
        player.position.z = feet[2];
        player.velocity.x = 0.0;
        player.velocity.y = 0.0;
        player.velocity.z = 0.0;
        player.fall_distance = 0.0;
        let _ = player.set_sprinting(false);
    }
    if let Some(player) = game.player.as_ref() {
        game.previous_position = player.position;
    }
}

// ------------------------------------------------------------------ capes

/// Put the cape back after the HUD pass has refreshed the player's skin.
/// `draw_tab_list` runs `update_remote_skins` (which resets `mob.cape` to the
/// profile cape) after the frame hook but before the entity pass, so the
/// frame's assignment would be lost without this second, later one.
pub(super) fn cape_entities(game: &mut crate::game::Game<'_>) {
    let settings = current();
    if !settings.cape {
        return;
    }
    let idx = cape_preview_index(&settings);
    if let Some(m) = game.player_model.as_mut() {
        if wearing_elytra(m) {
            m.cape = None;
            return;
        }
        m.cape = Some(format!("{CAPE_SPRITE}{idx}"));
    }
}

/// Resolve a custom wallpaper key to a filesystem path: a bare filename
/// lives in `wallpapers/`; an absolute path is a picked file whose copy
/// into the folder failed (session-only).
pub(super) fn resolve_wallpaper_path(
    game: &crate::game::Game<'_>,
    key: &str,
) -> std::path::PathBuf {
    let path = std::path::PathBuf::from(key);
    if path.is_absolute() {
        path
    } else {
        wallpaper_dir(game).join(path)
    }
}

/// Keep the title wallpaper photo decoded and in the sheet: the wanted
/// key ("snow" baked, or the picked/folder custom photo) is decoded on
/// a worker thread — never in draw — cover-cropped to 16:9 and shrunk
/// to the sheet strip, then handed to `frame`'s image upload. A failed
/// decode marks the key loaded with no pixels, and the draw falls back
/// to graphite until the preset changes. Mirrors the skin thread above.
///
/// The snow decode is **pre-warmed**: it spawns on the first `frame()`
/// the game ever runs, title screen or not, so the photo is usually
/// already in the sheet when the title hands off. Everything else
/// (folder scan/rescan, custom decode) stays title-gated.
/// Point `redline/wallpaper` at the sheet strip's rect — the cape
/// sprites' pattern (UV subrect fractions of the sheet sprite, texel
/// dims stated explicitly), so the photo draw never depends on the
/// sheet sprite's own size fields. Runs every frame, like the cape
/// registration: the atlas is rebuilt on a resource reload.
fn register_title_wallpaper_sprite(game: &mut crate::game::Game<'_>) {
    // Wallpaper strip is above the uploaded band on Nov 22 (IMAGE_UPLOAD_H).
    if TITLE_WALL_Y >= IMAGE_UPLOAD_H {
        return;
    }
    let Some(base) = game
        .gui
        .atlas
        .sprites
        .get(crate::hud::MOD_IMAGE_SPRITE)
        .copied()
    else {
        return;
    };
    let (aw, ah) = (game.gui.atlas.width as f32, game.gui.atlas.height as f32);
    if aw <= 0.0 || ah <= 0.0 {
        return;
    }
    let (size_w, size_h) = (IMAGE_W as f32, IMAGE_H as f32);
    let left = base.u0;
    let top = base.v0 + (base.v1 - base.v0) * (TITLE_WALL_Y as f32 / size_h);
    let right = base.u0 + (base.u1 - base.u0) * (TITLE_WALL_W as f32 / size_w);
    let bottom = base.v0 + (base.v1 - base.v0) * ((TITLE_WALL_Y + TITLE_WALL_H) as f32 / size_h);
    game.gui.atlas.sprites.insert(
        super::redline_titlelogic::TITLE_WALL_SPRITE.to_owned(),
        crate::hud::Rect {
            u0: left,
            v0: top,
            u1: right,
            v1: bottom,
            w: TITLE_WALL_W,
            h: TITLE_WALL_H,
        },
    );
}

/// Identity of the GUI atlas the tiles were pushed into: its pixel
/// buffer's allocation plus dims. A resource reload / new renderer
/// replaces the atlas (`forget_atlas_slots` in render_settings.rs,
/// `packs/mod.rs` `apply_resources`: both also clear queued
/// `map_patches`), and the replacement buffer is allocated while the
/// old one is still live, so its address cannot match the tiled one.
/// No reload hook exists for this mod, so `title_wall_frame` compares
/// this every frame instead — the same every-frame re-registration the
/// cape sprites rely on. `None` while slot 64's sprite is not in the
/// atlas yet.
fn title_wall_atlas_id(
    game: &crate::game::Game<'_>,
) -> Option<(usize, usize, u32, u32)> {
    let slot = crate::hud::map_slot_sprite(64)?;
    if !game.gui.atlas.sprites.contains_key(slot) {
        return None;
    }
    Some((
        game.gui.atlas.pixels.as_ptr() as usize,
        game.gui.atlas.pixels.len(),
        game.gui.atlas.width,
        game.gui.atlas.height,
    ))
}

fn title_wall_frame(game: &mut crate::game::Game<'_>) {
    register_title_wallpaper_sprite(game);
    poll_title_pick(game);

    if let Some(rx) = STATE.with_borrow_mut(|st| st.title_wall_rx.take()) {
        match rx.try_recv() {
            Ok(px) => STATE.with_borrow_mut(|st| {
                // A failed decode drops any stale pixels from the
                // previous photo: the loaded key must never claim them.
                match px {
                    Some(px) => {
                        st.title_wall_px = Some(px);
                        // New decode: re-tile into the map slots below.
                        st.title_wall_tiled = false;
                        st.title_wall_tiled_atlas = None;
                    }
                    None => {
                        st.title_wall_px = None;
                        st.title_wall_tiled_atlas = None;
                    }
                }
                st.image = true;
                st.title_wall_loaded = st.title_wall_want.take();
            }),
            Err(std::sync::mpsc::TryRecvError::Empty) => {
                STATE.with_borrow_mut(|st| st.title_wall_rx = Some(rx));
            }
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                STATE.with_borrow_mut(|st| {
                    st.title_wall_px = None;
                    st.title_wall_tiled_atlas = None;
                    st.image = true;
                    st.title_wall_loaded = st.title_wall_want.take();
                });
            }
        }
    }

    // Tile the decoded photo into `horizon/map` slots 64..208 and push
    // each tile as an atlas patch — the map_logic landing mechanism.
    // The minimap's full-screen map uses slots 0..64 from the same
    // pool, so these never overwrite it (vanilla map items claiming
    // slots 64+ still can; that only self-heals on the next decode,
    // guarded by `title_wall_tiled`). The sheet strip above
    // IMAGE_UPLOAD_H is never uploaded, so this is the only route the
    // photo has into the atlas; the `st.image` sheet upload above
    // stays, harmless.
    //
    // Reload invalidation: a resource reload / new renderer replaces
    // the atlas and clears queued patches (see `title_wall_atlas_id`),
    // which would strand `title_wall_tiled` on tiles that are no
    // longer in the atlas. There is no mod reload hook to reset the
    // flag in, so compare the atlas identity here, every frame, and
    // re-push into the new atlas when it changes.
    // World-session invalidation: server maps/resources reuse the
    // shared atlas slots while in-world (Hypixel's Sheep/Wool Wars
    // textures overwrote the snow tiles' top half). Entering a world
    // arms the flag; returning to the title screen disarms it by
    // resetting `tiled`, so the push below re-blits our photo into
    // the slots this same frame — before the title draws.
    if game.title.is_some() {
        STATE.with_borrow_mut(|st| {
            if st.title_wall_tiled && st.title_wall_world_seen {
                st.title_wall_tiled = false;
                st.title_wall_tiled_atlas = None;
                st.title_wall_world_seen = false;
            }
        });
    } else if game.native_player().is_some() {
        STATE.with_borrow_mut(|st| st.title_wall_world_seen = true);
    }

    let atlas_id = title_wall_atlas_id(game);
    if STATE.with_borrow(|st| st.title_wall_tiled)
        && atlas_id != STATE.with_borrow(|st| st.title_wall_tiled_atlas)
    {
        STATE.with_borrow_mut(|st| {
            st.title_wall_tiled = false;
            st.title_wall_tiled_atlas = None;
        });
    }
    let untiled = atlas_id.is_some()
        && STATE.with_borrow(|st| {
            st.title_wall_px.is_some() && st.title_wall_loaded.is_some() && !st.title_wall_tiled
        });
    if untiled {
        // Cloned only on the tiling frame, never per frame after.
        let px = STATE.with_borrow(|st| st.title_wall_px.clone());
        if let Some(px) = px {
            const TILE: usize = 128;
            let photo_w = TITLE_WALL_W as usize;
            let photo_h = TITLE_WALL_H as usize;
            if px.len() >= photo_w * photo_h * 4 {
                let (atlas_w, atlas_h) =
                    (game.gui.atlas.width as f32, game.gui.atlas.height as f32);
                // The photo into 144 tiles of 128×128 (16 across, 9
                // down — 2048×1152 divides exactly, so no tile is
                // partial; the row guard below is belt-and-braces).
                let cols = photo_w / TILE;
                let rows = photo_h / TILE;
                let mut pushed = 0usize;
                for ty in 0..rows {
                    for tx in 0..cols {
                        let slot = 64 + ty * cols + tx;
                        let Some(name) = crate::hud::map_slot_sprite(slot) else {
                            continue;
                        };
                        let Some(rect) = game.gui.atlas.sprites.get(name).copied() else {
                            continue;
                        };
                        let mut tile = vec![0u8; TILE * TILE * 4];
                        for row in 0..TILE {
                            let src_y = ty * TILE + row;
                            if src_y >= photo_h {
                                break;
                            }
                            let s = (src_y * photo_w + tx * TILE) * 4;
                            let d = row * TILE * 4;
                            tile[d..d + TILE * 4].copy_from_slice(&px[s..s + TILE * 4]);
                        }
                        game.map_patches.push(crate::font::Patch {
                            x: (rect.u0 * atlas_w).round() as u32,
                            y: (rect.v0 * atlas_h).round() as u32,
                            width: TILE as u32,
                            height: TILE as u32,
                            rgba: tile,
                        });
                        pushed += 1;
                    }
                }
                // Only a complete push earns the flag (recorded against
                // this atlas's identity): a slot missing mid-atlas must
                // retry next frame instead of stranding a partial photo.
                if pushed == cols * rows {
                    STATE.with_borrow_mut(|st| {
                        st.title_wall_tiled = true;
                        st.title_wall_tiled_atlas = atlas_id;
                    });
                }
            }
        }
    }

    let settings = current();
    let wanted: Option<String> = match settings.title_wall {
        0 => Some("snow".to_owned()),
        5 => STATE.with_borrow(|st| st.title_wall_custom.clone()),
        _ => None,
    };
    let Some(wanted) = wanted else {
        return;
    };
    let is_snow = wanted == "snow";
    if game.title.is_none() && !is_snow {
        return;
    }
    let (loaded, has_rx) = STATE.with_borrow(|st| {
        (
            st.title_wall_loaded.as_deref() == Some(wanted.as_str()),
            st.title_wall_rx.is_some(),
        )
    });
    if loaded || has_rx {
        return;
    }
    let path = if is_snow {
        None
    } else {
        Some(resolve_wallpaper_path(game, &wanted))
    };
    let (send, recv) = std::sync::mpsc::channel();
    let spawned = std::thread::Builder::new()
        .name("redline-titlewall".into())
        .spawn(move || {
            let bytes = match &path {
                None => decode(super::redline_snow::SNOW_JPG_B64),
                Some(path) => std::fs::read(path).unwrap_or_default(),
            };
            let _ = send.send(decode_wallpaper_photo(&bytes));
        });
    STATE.with_borrow_mut(|st| match spawned {
        Ok(_) => {
            st.title_wall_rx = Some(recv);
            st.title_wall_want = Some(wanted);
        }
        Err(_) => {
            st.title_wall_px = None;
            st.image = true;
            st.title_wall_loaded = Some(wanted);
        }
    });
}

/// The wallpaper folder scan and its ~2 s rescan, title-gated: refreshes
/// the cached custom key, but never overrides a picked file that still
/// exists. Called from `frame` while the title screen is up.
fn title_wall_scan_frame(game: &crate::game::Game<'_>) {
    let (scanned, due) = STATE.with_borrow(|st| {
        (
            st.title_wall_scanned,
            st.title_rescan_at
                .map_or(true, |t| t.elapsed() >= std::time::Duration::from_secs(2)),
        )
    });
    if scanned && !due {
        return;
    }
    let found = scan_title_wallpaper(game);
    STATE.with_borrow_mut(|st| {
        st.title_wall_scanned = true;
        st.title_rescan_at = Some(std::time::Instant::now());
        let keep = st.title_wall_custom.as_ref().is_some_and(|cur| {
            resolve_wallpaper_path(game, cur).is_file()
        });
        if !keep {
            st.title_wall_custom = found;
        }
    });
}

/// The wallpaper picker (left-click on the title's grid button): spawn
/// zenity's file dialog on a thread, poll its reply once, and on a pick
/// copy the file into `wallpapers/` (session-only absolute path when the
/// copy fails), switch to the Custom preset, and toast its name. No
/// zenity (spawn/output failure) falls back to opening the folder.
fn poll_title_pick(game: &mut crate::game::Game<'_>) {
    // Consume the request unconditionally: a click while a dialog is
    // already open is discarded, never queued into a second dialog.
    let (want, had_rx) = STATE.with_borrow_mut(|st| {
        let want = st.title_pick_want;
        st.title_pick_want = false;
        (want, st.title_pick_rx.is_some())
    });
    let want = want && !had_rx;
    if want {
        let (send, recv) = std::sync::mpsc::channel();
        let spawned = std::thread::Builder::new()
            .name("redline-titlepick".into())
            .spawn(move || {
                let msg = match std::process::Command::new("zenity")
                    .args(["--file-selection", "--title=Redline wallpaper"])
                    .output()
                {
                    Ok(out) if out.status.success() => {
                        let picked = String::from_utf8_lossy(&out.stdout).trim().to_owned();
                        if picked.is_empty() {
                            None
                        } else {
                            Some(Ok(std::path::PathBuf::from(picked)))
                        }
                    }
                    Ok(_) => None,
                    Err(_) => Some(Err(())),
                };
                let _ = send.send(msg);
            });
        match spawned {
            Ok(_) => STATE.with_borrow_mut(|st| st.title_pick_rx = Some(recv)),
            Err(_) => title_pick_fallback(game),
        }
    }

    if let Some(rx) = STATE.with_borrow_mut(|st| st.title_pick_rx.take()) {
        match rx.try_recv() {
            Ok(Some(Ok(path))) => handle_picked_wallpaper(game, &path),
            Ok(Some(Err(()))) => title_pick_fallback(game),
            Ok(None) => {}
            Err(std::sync::mpsc::TryRecvError::Empty) => {
                STATE.with_borrow_mut(|st| st.title_pick_rx = Some(rx));
            }
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {}
        }
    }
}

fn title_pick_fallback(game: &crate::game::Game<'_>) {
    let dir = wallpaper_dir(game);
    let _ = std::fs::create_dir_all(&dir);
    crate::game::packs::open_folder(&dir);
    STATE.with_borrow_mut(|st| {
        st.toast = Some(("Wallpapers folder opened".to_owned(), 2.2));
    });
}

fn handle_picked_wallpaper(game: &mut crate::game::Game<'_>, path: &std::path::Path) {
    let Some(file_name) = path.file_name().map(|n| n.to_string_lossy().into_owned()) else {
        return;
    };
    let dir = wallpaper_dir(game);
    let _ = std::fs::create_dir_all(&dir);
    let dest = dir.join(&file_name);
    // Copied in: the stable filename key. Copy failed: decode the picked
    // path directly for this session (absolute key).
    let key = match std::fs::copy(path, &dest) {
        Ok(_) => file_name.clone(),
        Err(_) => path.to_string_lossy().into_owned(),
    };
    // Persist the pick (the `titleWallFile` per-key file): `commit` below
    // only saves the preset number, so without this a relaunch's folder
    // scan handed Custom back to whichever file sorts first.
    persist_title_wall_file(game, &key);
    STATE.with_borrow_mut(|st| {
        st.title_wall_custom = Some(key);
        st.title_wall_scanned = true;
        st.title_rescan_at = Some(std::time::Instant::now());
    });
    let mut s = current();
    s.title_wall = 5;
    commit(game, s);
    let chars: Vec<char> = file_name.chars().collect();
    let shown: String = if chars.len() > 22 {
        let head: String = chars[..8].iter().collect();
        let tail: String = chars[chars.len() - 8..].iter().collect();
        format!("{head}...{tail}")
    } else {
        file_name
    };
    STATE.with_borrow_mut(|st| {
        st.toast = Some((format!("Wallpaper: {shown}"), 2.2));
    });
}

/// Decode a photo (JPEG/PNG/WebP, engine decoder) to the sheet strip's
/// centred 16:9 cover crop at `TITLE_WALL_W`×`TITLE_WALL_H` RGBA.
fn decode_wallpaper_photo(bytes: &[u8]) -> Option<Vec<u8>> {
    let (w, h, rgba) = crate::hud::decode_image_bytes(bytes).ok()?;
    Some(cover_crop16x9(w, h, &rgba))
}

/// Centre-crop to 16:9 and box-average down to the strip size: every
/// destination texel averages the source block it covers (at least one
/// texel). Runs on the decode thread; a 4096² source is ~16M
/// accumulations, nothing next to the decode itself.
fn cover_crop16x9(w: u32, h: u32, src: &[u8]) -> Vec<u8> {
    let (dw, dh) = (TITLE_WALL_W, TITLE_WALL_H);
    let (cw, ch) = if w * 9 > h * 16 {
        (h * 16 / 9, h)
    } else {
        (w, w * 9 / 16)
    };
    let (cw, ch) = (cw.max(1), ch.max(1));
    let ox = (w - cw) / 2;
    let oy = (h - ch) / 2;
    let mut out = vec![0u8; (dw * dh * 4) as usize];
    for dy in 0..dh {
        let y0 = oy + dy * ch / dh;
        let y1 = (oy + (dy + 1) * ch / dh).max(y0 + 1).min(oy + ch);
        for dx in 0..dw {
            let x0 = ox + dx * cw / dw;
            let x1 = (ox + (dx + 1) * cw / dw).max(x0 + 1).min(ox + cw);
            let (mut r, mut g, mut b, mut a, mut n) = (0u64, 0u64, 0u64, 0u64, 0u64);
            for y in y0..y1 {
                let row = (y * w) as usize * 4;
                for x in x0..x1 {
                    let s = row + (x as usize) * 4;
                    if s + 3 >= src.len() {
                        continue;
                    }
                    r += u64::from(src[s]);
                    g += u64::from(src[s + 1]);
                    b += u64::from(src[s + 2]);
                    a += u64::from(src[s + 3]);
                    n += 1;
                }
            }
            if n == 0 {
                continue;
            }
            let d = ((dy * dw + dx) * 4) as usize;
            out[d] = (r / n) as u8;
            out[d + 1] = (g / n) as u8;
            out[d + 2] = (b / n) as u8;
            out[d + 3] = (a / n) as u8;
        }
    }
    bake_wallpaper_gradient(&mut out, dw, dh);
    out
}

/// Darken the photo toward the top/bottom (vertical gradient) and the
/// corners/edges (radial vignette) so the centred text keeps its
/// contrast on bright photos without a flat overlay: per-row black
/// blend alpha ramps `TITLE_GRAD_TOP` → `TITLE_GRAD_MID` (45% height)
/// → `TITLE_GRAD_BOT`, times `(1 − TITLE_VIGNETTE/255 · smoothstep)`
/// over normalised distance from centre (clear to 0.55, full by 1.3).
/// Baked here, once, so the draw needs no overlay and a cached photo
/// never needs re-decoding.
fn bake_wallpaper_gradient(px: &mut [u8], dw: u32, dh: u32) {
    let (top, mid, bot) = (
        TITLE_GRAD_TOP as f32,
        TITLE_GRAD_MID as f32,
        TITLE_GRAD_BOT as f32,
    );
    let vig = TITLE_VIGNETTE as f32 / 255.0;
    let (cx, cy) = ((dw as f32 - 1.0) * 0.5, (dh as f32 - 1.0) * 0.5);
    for y in 0..dh {
        let t = if dh > 1 {
            y as f32 / (dh - 1) as f32
        } else {
            0.0
        };
        let a = if t < 0.45 {
            top + (mid - top) * (t / 0.45)
        } else {
            mid + (bot - mid) * ((t - 0.45) / 0.55)
        };
        let keep_row = 1.0 - a / 255.0;
        let ny = (y as f32 - cy) / cy.max(1.0);
        let row = (y * dw * 4) as usize;
        for x in 0..dw {
            let i = row + (x * 4) as usize;
            if i + 2 >= px.len() {
                break;
            }
            let nx = (x as f32 - cx) / cx.max(1.0);
            let d = (nx * nx + ny * ny).sqrt();
            let s = ((d - 0.55) / 0.75).clamp(0.0, 1.0);
            let smooth = s * s * (3.0 - 2.0 * s);
            let keep = keep_row * (1.0 - vig * smooth);
            px[i] = (px[i] as f32 * keep + 0.5) as u8;
            px[i + 1] = (px[i + 1] as f32 * keep + 0.5) as u8;
            px[i + 2] = (px[i + 2] as f32 * keep + 0.5) as u8;
        }
    }
}

// ------------------------------------------------------------------ frame

pub(super) fn frame(game: &mut crate::game::Game<'_>) {
    ensure(game);
    let settings = current();
    mod_redline_next::cape_flow_state::set_enabled(settings.cape && settings.cape_flow);

    // The title screen's welcome line reads the player name once and keeps
    // it: the fallback behind `player_name()` touches disk on every call.
    // The entrance clock is dropped as soon as the title screen is gone.
    if game.title.is_some() && STATE.with_borrow(|st| st.title_name.is_none()) {
        let name = game.options.player_name();
        STATE.with_borrow_mut(|st| st.title_name = Some(name));
    }
    if game.title.is_none() && STATE.with_borrow(|st| st.title_since.is_some()) {
        STATE.with_borrow_mut(|st| st.title_since = None);
    }

    // Esc closes the screen without going through our button: leave the edit
    // mode cleanly and keep whatever was dragged so far.
    if STATE.with_borrow(|st| st.fx.edit) && game.mod_screen() != Some(ID) {
        STATE.with_borrow_mut(|st| {
            st.fx.edit = false;
            st.fx.hud_drag = None;
        });
        save(game, &current());
    }

    // A custom-title button press, spent before the reset below (which
    // would clear it every frame the vanilla title is up): clicks only
    // hold `&Game`, and these are the title screen's own actions, done the
    // way its click handler does them.
    if let Some(action) = STATE.with_borrow_mut(|st| st.pending_title.take()) {
        game.audio.play_button_click();
        match action {
            TitleAction::Singleplayer => {
                if let Some(t) = game.title.as_mut() {
                    t.enter_singleplayer();
                }
            }
            TitleAction::Multiplayer => {
                if let Some(t) = game.title.as_mut() {
                    t.mode = if t.skip_multiplayer_warning {
                        crate::title::Mode::Multiplayer(crate::multiplayer::Screen::list(
                            &t.saves,
                        ))
                    } else {
                        crate::title::Mode::MultiplayerWarning { check: false }
                    };
                }
            }
            TitleAction::Options => game.open_options(true),
            TitleAction::Quit => {
                if !game.options.split_guest {
                    game.save_title_options();
                    let _ = game.begin_closing_save(true);
                }
            }
        }
    }

    // A rebind that outlived its menu would swallow the next key pressed, and
    // a slider grab without its menu would eat the pointer.
    if game.mod_screen() != Some(ID) {
        STATE.with_borrow_mut(|st| {
            st.fx.binding = None;
            st.fx.slider_grab = None;
            st.cape_note = None;
            st.view = View::Menu;
            st.pending_view = None;
            st.pending_create = None;
            st.pending_submit = false;
            st.pending_delete = false;
        });
    }

    if STATE.with_borrow_mut(|st| std::mem::take(&mut st.close)) {
        game.mod_screen_close(ID);
    }

    // A module page cannot open a screen itself: a click only holds `&Game`.
    // These are its requests, carried out here where the game is mutable.
    let pending_view = STATE.with_borrow_mut(|st| st.pending_view.take());
    if let Some(view) = pending_view
        && game.playing()
    {
        open(game);
        STATE.with_borrow_mut(|st| st.view = view);
    }
    let pending_create = STATE.with_borrow_mut(|st| st.pending_create.take());
    if let Some((x, z, y_text, name, editing, back)) = pending_create {
        open_create(game, x, z, None, y_text, name, editing, back);
    }
    if STATE.with_borrow_mut(|st| std::mem::take(&mut st.pending_submit)) {
        submit_create(game);
    }
    if STATE.with_borrow_mut(|st| std::mem::take(&mut st.pending_delete)) {
        delete_selected(game);
    }
    sync_waypoints(game);
    detect_death(game);
    if settings.map && STATE.with_borrow(|st| st.view != View::Map) {
        map_explore(game);
    } else {
        map_frame(game);
    }
    save_waypoints(game);

    if STATE.with_borrow(|st| st.dirty) {
        apply_settings(game, settings);
        save(game, &settings);
        STATE.with_borrow_mut(|st| st.dirty = false);
    }

    if let Some(perf) = STATE.with_borrow_mut(|st| st.perf.take()) {
        perf_apply(game, perf);
    }

    // A Lunar import runs on a worker thread; pick its result up here, then
    // start the one the menu just asked for.
    if STATE.with_borrow(|st| st.lunar_running) {
        let done = LUNAR_RESULT.lock().ok().and_then(|mut slot| slot.take());
        if let Some(result) = done {
            STATE.with_borrow_mut(|st| st.lunar_running = false);
            match result {
                Ok(done) => {
                    let names = scan_capes(game);
                    let select = done
                        .select
                        .as_ref()
                        .and_then(|name| names.iter().position(|n| n == name))
                        .map(|index| (index + 1) as u8);
                    STATE.with_borrow_mut(|st| {
                        st.cape_names = names;
                        st.cape_key = None;
                        st.cape_note = Some(done.note);
                        if let Some(file) = select {
                            if let Some(settings) = st.settings.as_mut() {
                                settings.cape_file = file;
                            }
                        }
                        st.dirty = true;
                    });
                }
                Err(error) => STATE.with_borrow_mut(|st| st.cape_note = Some(error)),
            }
        }
    }
    let request = STATE.with_borrow_mut(|st| {
        if st.lunar_running {
            None
        } else {
            st.lunar.take()
        }
    });
    if let Some(newest) = request {
        match start_lunar_import(game, newest) {
            Ok(()) => STATE.with_borrow_mut(|st| {
                st.lunar_running = true;
                st.cape_note = Some("importing Lunar capes...".to_owned());
            }),
            Err(error) => STATE.with_borrow_mut(|st| st.cape_note = Some(error)),
        }
    }
    let settings = current();
    sync_fx(&settings);
    sync_hitbox(&settings);
    perf_auto(game, &settings);
    title_wall_frame(game);
    if game.title.is_some() {
        title_wall_scan_frame(game);
    }
    cape_frame(game, &settings);
    if MEDIA_ENABLED {
        media_frame(&settings);
    }
    if FREECAM_ENABLED {
        freecam_frame(game, &settings);
    }

    // A latched sprint is dropped when a screen opens or a modifier changes;
    // put it back while the module is on and the player is in the world. Sneak
    // wins: the latch is kept, but the sprint is let go until the sneak ends.
    if settings.sprint
        && STATE.with_borrow(|st| st.sprint_on)
        && (!FREECAM_ENABLED || STATE.with_borrow(|st| st.freecam.is_none()))
        && game.playing()
        && game.mod_screen().is_none()
    {
        use horizon_client::keymapping::SPRINT;
        let want = !game.keys.held(horizon_client::actions::Action::Sneak);
        if game.toggles.is_down(SPRINT) != want {
            set_sprint(game, want);
        }
    }

    if STATE.with_borrow(|st| st.image) {
        let frames = STATE.with_borrow(|st| st.cape.clone());
        let sheet = image_with(frames.as_ref());
        // Nov 22's mod-image slot is only IMAGE_UPLOAD_H rows tall: upload
        // the top UI band (shapes/glyphs/icons/wordmark). The cape and
        // wallpaper bands above it are not uploaded (see IMAGE_UPLOAD_H).
        let rows = (IMAGE_W * IMAGE_UPLOAD_H * 4) as usize;
        if sheet.len() >= rows && game.mod_image(IMAGE_W, IMAGE_UPLOAD_H, &sheet[..rows]) {
            STATE.with_borrow_mut(|st| st.image = false);
        }
    }
}

// ------------------------------------------------------------ performance

/// Writes one Performance page control into Horizon's own settings. These are
/// the engine's settings, not Redline's: the page shows them straight from
/// `Game`, so there is no second copy to drift.
fn perf_apply(game: &mut crate::game::Game<'_>, perf: Perf) {
    use crate::graphics::{FrameGeneration, Upscaling};
    // Only the controls that move the whole pipeline take the full
    // `apply_ui_settings` pass (present mode, mipmaps, skins); the ones that
    // are read live, or that the renderer takes one call for, do not.
    let mut pipeline = false;
    let mut frame_gen = None;
    {
        let s = &mut game.settings;
        match perf {
            // Max fps: a quarter of the pixels, and nothing in the distance.
            Perf::Preset(0) => {
                s.horizon.upscaling = Upscaling::Performance;
                s.horizon.taa = true;
                s.horizon.frame_generation = FrameGeneration::Off;
                s.entity_distance = ENTITY_VALUES[0];
                s.clouds = "false".into();
                s.entity_shadows = false;
                s.particles = 2;
                pipeline = true;
            }
            // Balanced: most of the sharpness, most of the frames.
            Perf::Preset(1) => {
                s.horizon.upscaling = Upscaling::Balanced;
                s.horizon.taa = true;
                s.horizon.frame_generation = FrameGeneration::Off;
                s.entity_distance = ENTITY_VALUES[1];
                s.clouds = "true".into();
                s.entity_shadows = true;
                s.particles = 1;
                pipeline = true;
            }
            // Looks: every pixel the engine can draw, as sharp as it gets.
            Perf::Preset(_) => {
                s.horizon.upscaling = Upscaling::Native;
                s.horizon.taa = false;
                s.horizon.frame_generation = FrameGeneration::Off;
                s.entity_distance = ENTITY_VALUES[3];
                s.clouds = "true".into();
                s.entity_shadows = true;
                s.particles = 0;
                pipeline = true;
            }
            Perf::Target => {
                // A new target starts from full size, not from the last one.
                STATE.with_borrow_mut(|st| st.auto = Auto::default());
                return;
            }
            Perf::Upscale(k) => {
                s.horizon.upscaling = match k {
                    0 => Upscaling::Native,
                    1 => Upscaling::Quality,
                    2 => Upscaling::Balanced,
                    3 => Upscaling::Performance,
                    _ => Upscaling::UltraPerformance,
                };
                // Upscaling is TAA's, so the two move together.
                s.horizon.taa = k != 0;
                pipeline = true;
            }
            Perf::FrameGen(on) => {
                s.horizon.frame_generation = if on {
                    FrameGeneration::Fsr31
                } else {
                    FrameGeneration::Off
                };
                frame_gen = Some(on);
            }
            Perf::Entities(k) => {
                // Read straight off the settings every frame.
                s.entity_distance = ENTITY_VALUES.get(k).copied().unwrap_or(1.0);
                return;
            }
        }
    }
    if let Some(on) = frame_gen
        && let Some(r) = game.renderer.as_mut()
    {
        r.set_frame_generation(on);
    }
    if pipeline {
        game.apply_ui_settings();
    }
}

/// The world's scale as the renderer is given it: the resolution from the
/// graphics settings times the adaptive factor, in the same pipeline.
fn push_world_post(game: &mut crate::game::Game<'_>, scale: f32) {
    let h = &game.settings.horizon;
    let (antialias, taa, upscale) = (h.fxaa, h.taa, h.upscaling.ratio());
    if let Some(r) = game.renderer.as_mut() {
        r.set_world_post(scale, antialias, taa, upscale, h.upscaling_sharpness as f32 / 100.0);
    }
}

/// Holds the target frame rate by drawing the world smaller while the frames
/// fall short, and at full size again once there is room. Only the renderer's
/// scale moves: what the player saved is never rewritten.
fn perf_auto(game: &mut crate::game::Game<'_>, settings: &Settings) {
    let base = game.settings.horizon.resolution_scale as f32 / 100.0;
    // Softening the picture is opt-in. A target on its own changes nothing.
    let target = target_fps(settings.perf_target)
        .filter(|_| settings.perf_auto)
        // A frame cap under the target would only make the picture soft.
        .filter(|t| game.settings.max_fps >= *t);
    let Some(target) = target else {
        STATE.with_borrow_mut(|st| st.auto = Auto::default());
        push_world_post(game, base);
        return;
    };
    // A paused or loading game is not a slow game.
    if !game.playing() {
        STATE.with_borrow_mut(|st| {
            st.auto.frames = 0;
            st.auto.since = None;
        });
        return;
    }

    let now = std::time::Instant::now();
    let (elapsed, frames) = STATE.with_borrow_mut(|st| {
        let since = *st.auto.since.get_or_insert(now);
        st.auto.frames += 1;
        let elapsed = now.saturating_duration_since(since).as_secs_f32();
        if elapsed < AUTO_WINDOW {
            return (0.0, 0);
        }
        let frames = std::mem::take(&mut st.auto.frames);
        st.auto.since = Some(now);
        (elapsed, frames)
    });
    if frames > 0 {
        let fps = frames as f32 / elapsed;
        let gpu = game.gpu_utilization;
        let factor = STATE.with_borrow(|st| st.auto.factor);
        let goal = target as f32;
        let want = if gpu > 0.0 && gpu < 80.0 {
            // The CPU is the wall: fewer pixels would only make it softer.
            factor + 0.03
        } else if fps < goal * 0.90 {
            factor - 0.04
        } else if fps > goal * 1.10 {
            factor + 0.03
        } else {
            factor
        };
        let want = want.clamp(AUTO_FLOOR, 1.0);
        if (want - factor).abs() >= 0.02 {
            STATE.with_borrow_mut(|st| st.auto.factor = want);
        }
    }

    let factor = STATE.with_borrow(|st| st.auto.factor);
    push_world_post(game, base * factor);
}

// ------------------------------------------------------------- the picture

/// The menu's sheet without any cape frames: built once, then copied when a
/// picture has to be uploaded.
fn base_image() -> &'static [u8] {
    static SHEET_BYTES: std::sync::OnceLock<Vec<u8>> = std::sync::OnceLock::new();
    SHEET_BYTES.get_or_init(build_image)
}

/// The sheet with `frames` painted into its cape strip. The title photo
/// is NOT painted in here any more: its strip starts at `TITLE_WALL_Y`,
/// above the uploaded band (`IMAGE_UPLOAD_H`), and `register_title_
/// wallpaper_sprite` refuses to register it there, so the copy was dead
/// — and at `TITLE_WALL_W` = 2048 texels/row into a 1024-wide sheet it
/// overran every row into the next. The photo reaches the atlas only as
/// `horizon/map` tiles (see `title_wall_frame`).
fn image_with(frames: Option<&crate::game::redline_cape::Frames>) -> Vec<u8> {
    let mut px = base_image().to_vec();
    if let Some(frames) = frames {
        paint_cape(&mut px, frames);
    }
    px
}

fn paint_cape(px: &mut [u8], frames: &crate::game::redline_cape::Frames) {
    // Source frames are frame_w-strided with the sampled corner at their
    // top-left; only that corner is laid down, at the absolute sheet
    // position recorded for this cape at load (`frames.origins`): a
    // tiered animated cape's shelf-packed slots at its own scale, a
    // single-frame cape's static-strip 264x204 at (0,256) (x264 < 448
    // keeps clear of GLASS, y460 < 468 of the icons), or the legacy
    // `frame_at` slots at 4x — which is what a 4x cape's recorded
    // origins are, so its painting is unchanged. The `frame_at`
    // fallback only covers a frames value built without origins.
    let frame_w = frames.frame_w;
    let vis_w = frames.vis_w;
    let vis_h = frames.vis_h;
    let sheet = IMAGE_W as usize;
    for (i, frame) in frames
        .pixels
        .iter()
        .enumerate()
        .take(crate::game::redline_cape::MAX_FRAMES)
    {
        let (fx, fy) = frames
            .origins
            .get(i)
            .copied()
            .unwrap_or_else(|| crate::game::redline_cape::frame_at(i));
        let ox = fx as usize;
        let oy = fy as usize;
        for y in 0..vis_h {
            for x in 0..vis_w {
                let s = (y * frame_w + x) * 4;
                let a = frame[s + 3];
                if a == 0 {
                    continue;
                }
                let d = ((oy + y) * sheet + ox + x) * 4;
                if d + 4 > px.len() || s + 4 > frame.len() {
                    continue;
                }
                // The strip is transparent, so a straight copy keeps the
                // picture's own alpha at its edges.
                px[d..d + 4].copy_from_slice(&frame[s..s + 4]);
            }
        }
    }
}

fn build_image() -> Vec<u8> {
    let mut px = vec![0u8; (IMAGE_W * IMAGE_H * 4) as usize];
    let rim = S; // one GUI pixel of edge light, in texels
    let fade = 14.0 * S;

    rounded(&mut px, SHADOW, fontdata::SHADOW_R, |_, _, d| {
        let a = if d <= 0.0 {
            0.30
        } else {
            (0.30 * (1.0 - d / fade).max(0.0)).powf(1.7)
        };
        [0.0, 0.0, 0.0, a * 255.0]
    });

    rounded(&mut px, PANEL, fontdata::PANEL_R, |_, v, d| {
        let c = mix(PANEL_GRADIENT_TOP, PANEL_GRADIENT_BOTTOM, v);
        let edge = (d + rim).clamp(0.0, 1.0);
        let c = lighten(c, edge * 0.13);
        [c[0], c[1], c[2], 244.0]
    });

    // The menu's glass panel: same footprint/radius/edge-light as
    // PANEL, now with PANEL's vertical gradient treatment in deep
    // obsidian (GLASS_GRAD_TOP -> GLASS_GRAD_BOTTOM) at GLASS_ALPHA.
    // Effective interior texel alpha is GLASS_ALPHA (the SDF cover is
    // 1.0 inside; edge texels scale by cover).
    rounded(&mut px, GLASS, fontdata::GLASS_R, |_, v, d| {
        let edge = (d + rim).clamp(0.0, 1.0);
        let c = mix(GLASS_GRAD_TOP, GLASS_GRAD_BOTTOM, v);
        let c = lighten(c, edge * 0.13);
        [c[0], c[1], c[2], GLASS_ALPHA]
    });

    // Card fills are vertical elevation gradients (white alpha
    // top->bottom) with a specular rim band: strongest (+14) along
    // the top edge, fading to +7 at the sides/bottom, so the tiles
    // read as sculpted dark glass. CARD_HOT is the same treatment
    // lifted for hover (its alpha is tint-scaled by the eased lift).
    rounded(&mut px, CARD, fontdata::CARD_R, |_, v, d| {
        let edge = (d + rim).clamp(0.0, 1.0);
        let a = CARD_GRAD_TOP + (CARD_GRAD_BOTTOM - CARD_GRAD_TOP) * v
            + edge * (14.0 - 7.0 * v);
        [255.0, 255.0, 255.0, a]
    });
    rounded(&mut px, CARD_HOT, fontdata::CARD_HOT_R, |_, v, d| {
        let edge = (d + rim).clamp(0.0, 1.0);
        let a = CARD_HOT_GRAD_TOP + (CARD_HOT_GRAD_BOTTOM - CARD_HOT_GRAD_TOP) * v
            + edge * (12.0 - 6.0 * v);
        [255.0, 255.0, 255.0, a]
    });
    // Enabled-card ambient: a warm coral veil at the card top fading
    // smoothly to nothing by CARD_ON_FADE_V of the height. The menu
    // draws it tint-scaled by the knob, so it never floods the card.
    rounded(&mut px, CARD_ON, fontdata::CARD_ON_R, |_, v, _| {
        let a = CARD_ON_TOP_ALPHA * (1.0 - v / CARD_ON_FADE_V).max(0.0);
        [216.0, 81.0, 76.0, a]
    });

    rounded(&mut px, FIELD, fontdata::FIELD_R, |_, _, d| {
        let edge = (d + rim).clamp(0.0, 1.0);
        [255.0, 255.0, 255.0, FIELD_ALPHA + edge * 9.0]
    });

    rounded(&mut px, CHIP, fontdata::CHIP_R, |_, _, d| {
        let edge = (d + rim).clamp(0.0, 1.0);
        [255.0, 255.0, 255.0, CHIP_ALPHA + edge * 7.0]
    });
    rounded(&mut px, CHIP_ON, fontdata::CHIP_ON_R, |_, _, d| {
        let edge = (d + rim).clamp(0.0, 1.0);
        [255.0, 255.0, 255.0, CHIP_ON_ALPHA + edge * 12.0]
    });

    // No baked switch tracks: `draw_switch` fills the pill at runtime so
    // its colour can blend with knob travel. Only the knobs are baked.
    rounded(
        &mut px,
        KNOB_OFF,
        fontdata::KNOB_OFF_R,
        |_, _, _| {
            [
                f32::from(KNOB_OFF_RGB[0]),
                f32::from(KNOB_OFF_RGB[1]),
                f32::from(KNOB_OFF_RGB[2]),
                255.0,
            ]
        },
    );
    rounded(
        &mut px,
        KNOB_ON,
        fontdata::KNOB_ON_R,
        |_, _, _| {
            [
                f32::from(KNOB_ON_RGB[0]),
                f32::from(KNOB_ON_RGB[1]),
                f32::from(KNOB_ON_RGB[2]),
                255.0,
            ]
        },
    );
    rounded(&mut px, THUMB, fontdata::THUMB_R, |_, _, _| {
        [255.0, 255.0, 255.0, 252.0]
    });

    // Module-card bottom state bars (drawn stretched nine-slice in
    // the menu; the knob crossfades BAR_OFF -> BAR_ON by tint alpha).
    // OFF: recessed dark slate, slightly darker than the card glass,
    // with a faint edge-light rim. ON: refined deep dark-coral at
    // alpha 215 (not an opaque bright fill) with a crisp coral rim
    // lightened toward the rich accent at the baked edge.
    rounded(&mut px, BAR_OFF, fontdata::BAR_OFF_R, |_, _, d| {
        let edge = (d + rim).clamp(0.0, 1.0);
        let c = lighten([9.0, 10.0, 14.0], edge * 0.22);
        [c[0], c[1], c[2], 235.0]
    });
    rounded(&mut px, BAR_ON, fontdata::BAR_ON_R, |_, _, d| {
        let edge = (d + rim).clamp(0.0, 1.0);
        let c = lighten([88.0, 32.0, 36.0], edge * 0.35);
        [c[0], c[1], c[2], 215.0]
    });

    // Card icon badge: one opaque-white rounded region; the menu
    // crossfades it between recessed-slate and dark-coral tints by
    // the knob's travel (see draw_grid), white icon on top.
    rounded(&mut px, BADGE, fontdata::BADGE_R, |_, _, _| {
        [255.0, 255.0, 255.0, 255.0]
    });

    let data = decode(fontdata::ALPHA_B64);
    let s0 = &data[fontdata::S0_OFF as usize..(fontdata::S0_OFF + fontdata::S0_LEN) as usize];
    let s1 = &data[fontdata::S1_OFF as usize..(fontdata::S1_OFF + fontdata::S1_LEN) as usize];
    let s2 = &data[fontdata::S2_OFF as usize..(fontdata::S2_OFF + fontdata::S2_LEN) as usize];
    let s3 = &data[fontdata::S3_OFF as usize..(fontdata::S3_OFF + fontdata::S3_LEN) as usize];
    let ic = &data[fontdata::ICO_OFF as usize..];

    paint(&mut px, s0, fontdata::S0_W, fontdata::S0_H, BODY_AT, INK);
    paint(&mut px, s0, fontdata::S0_W, fontdata::S0_H, DIM_AT, INK_DIM);
    paint(&mut px, s0, fontdata::S0_W, fontdata::S0_H, FAINT_AT, INK_FAINT);
    paint(&mut px, s1, fontdata::S1_W, fontdata::S1_H, LABEL_AT, INK_DIM);
    paint(&mut px, s2, fontdata::S2_W, fontdata::S2_H, TITLE_AT, INK);
    paint(&mut px, s3, fontdata::S3_W, fontdata::S3_H, SCRIPT_AT, [255, 255, 255]);
    let wm = &data
        [fontdata::WORDMARK_OFF as usize..(fontdata::WORDMARK_OFF + fontdata::WORDMARK_LEN) as usize];
    paint(
        &mut px,
        wm,
        fontdata::WORDMARK_W,
        fontdata::WORDMARK_H,
        fontdata::WORDMARK_AT,
        [255, 255, 255],
    );
    paint(&mut px, ic, fontdata::ICO_W, fontdata::ICO_H, ICON_AT, INK);
    paint(&mut px, ic, fontdata::ICO_W, fontdata::ICO_H, ICON_DIM_AT, INK_DIM);

    px
}

fn paint(
    px: &mut [u8],
    data: &[u8],
    width: u16,
    height: u16,
    base: (u16, u16),
    rgb: [u8; 3],
) {
    for y in 0..height {
        for x in 0..width {
            let a = data[usize::from(y) * usize::from(width) + usize::from(x)];
            if a == 0 {
                continue;
            }
            let i = ((usize::from(base.1 + y) * IMAGE_W as usize + usize::from(base.0 + x)) * 4)
                as usize;
            if i + 3 >= px.len() {
                continue;
            }
            px[i] = rgb[0];
            px[i + 1] = rgb[1];
            px[i + 2] = rgb[2];
            px[i + 3] = a;
        }
    }
}

fn decode(text: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity(text.len() * 3 / 4);
    let mut acc = 0u32;
    let mut bits = 0u32;
    for byte in text.bytes() {
        let v = match byte {
            b'A'..=b'Z' => byte - b'A',
            b'a'..=b'z' => byte - b'a' + 26,
            b'0'..=b'9' => byte - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => continue,
        };
        acc = (acc << 6) | u32::from(v);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
        }
    }
    out
}

fn rounded(
    px: &mut [u8],
    region: [u32; 4],
    radius: f32,
    shade: impl Fn(f32, f32, f32) -> [f32; 4],
) {
    let [ox, oy, w, h] = region;
    if w == 0 || h == 0 {
        return;
    }
    let r = radius.min(w as f32 * 0.5).min(h as f32 * 0.5);
    for y in 0..h {
        for x in 0..w {
            let cx = x as f32 + 0.5;
            let cy = y as f32 + 0.5;
            let qx = (cx - w as f32 * 0.5).abs() - (w as f32 * 0.5 - r);
            let qy = (cy - h as f32 * 0.5).abs() - (h as f32 * 0.5 - r);
            let outside = (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt();
            let d = outside + qx.max(qy).min(0.0) - r;
            let cover = (0.5 - d).clamp(0.0, 1.0);
            if cover <= 0.0 {
                continue;
            }
            let [cr, cg, cb, ca] = shade(cx / w as f32, cy / h as f32, d);
            let i = (((oy + y) * IMAGE_W + ox + x) * 4) as usize;
            px[i] = to_byte(cr);
            px[i + 1] = to_byte(cg);
            px[i + 2] = to_byte(cb);
            px[i + 3] = to_byte(ca * cover);
        }
    }
}

fn to_byte(v: f32) -> u8 {
    v.round().clamp(0.0, 255.0) as u8
}

fn mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    let t = t.clamp(0.0, 1.0);
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

fn lighten(c: [f32; 3], amount: f32) -> [f32; 3] {
    let a = amount.clamp(0.0, 1.0);
    [
        c[0] + (255.0 - c[0]) * a,
        c[1] + (255.0 - c[1]) * a,
        c[2] + (255.0 - c[2]) * a,
    ]
}

// Generated by gen_font.py. Montserrat and Great Vibes are SIL OFL; these are
// rasterised bitmaps of them. Alpha masks only: the runtime paints each colour.
// Generated by gen_font.py. Inter and Great Vibes are SIL OFL; these are
// rasterised bitmaps of them. Alpha masks only: the runtime paints each colour.
pub(super) mod fontdata {
    #![allow(dead_code)]
    /// Atlas texels per GUI pixel.
    pub const ATLAS_SCALE: f32 = 2.0;

    // Rounded shapes and their corner radius, in atlas pixels.
    pub const SHADOW: [u32; 4] = [0, 0, 192, 192];
    pub const SHADOW_R: f32 = 44.0;
    pub const PANEL: [u32; 4] = [192, 0, 256, 256];
    pub const PANEL_R: f32 = 32.0;
    pub const GLASS: [u32; 4] = [448, 204, 256, 256];
    pub const GLASS_R: f32 = 32.0;
    pub const CARD: [u32; 4] = [448, 0, 128, 128];
    pub const CARD_R: f32 = 24.0;
    pub const CARD_HOT: [u32; 4] = [576, 0, 128, 128];
    pub const CARD_HOT_R: f32 = 24.0;
    pub const CARD_ON: [u32; 4] = [704, 0, 128, 128];
    pub const CARD_ON_R: f32 = 24.0;
    pub const FIELD: [u32; 4] = [832, 0, 96, 96];
    pub const FIELD_R: f32 = 18.0;
    pub const CHIP: [u32; 4] = [832, 96, 96, 96];
    pub const CHIP_R: f32 = 14.0;
    pub const CHIP_ON: [u32; 4] = [832, 192, 96, 96];
    pub const CHIP_ON_R: f32 = 14.0;
    pub const BAR_OFF: [u32; 4] = [448, 128, 68, 36];
    pub const BAR_OFF_R: f32 = 12.0;
    pub const BAR_ON: [u32; 4] = [448, 168, 68, 36];
    pub const BAR_ON_R: f32 = 12.0;
    pub const BADGE: [u32; 4] = [664, 128, 40, 68];
    pub const BADGE_R: f32 = 16.0;
    pub const KNOB_OFF: [u32; 4] = [520, 128, 28, 28];
    pub const KNOB_OFF_R: f32 = 14.0;
    pub const KNOB_ON: [u32; 4] = [520, 160, 28, 28];
    pub const KNOB_ON_R: f32 = 14.0;
    pub const THUMB: [u32; 4] = [552, 128, 24, 24];
    pub const THUMB_R: f32 = 12.0;

    pub const ICO_W: u16 = 1024;
    pub const ICO_H: u16 = 43;
    pub const ICO_OFF: u32 = 0;
    pub const ICO_AT: (u16, u16) = (0, 468);
    pub const ICO_DIM_AT: (u16, u16) = (0, 513);
    pub static ICO_RECTS: [(u16, u16, u8, u8); 23] = [
        (1, 1, 40, 40),
        (42, 1, 40, 40),
        (83, 1, 40, 40),
        (124, 1, 40, 40),
        (165, 1, 40, 40),
        (206, 1, 40, 40),
        (247, 1, 40, 40),
        (288, 1, 40, 40),
        (329, 1, 40, 40),
        (370, 1, 40, 40),
        (411, 1, 40, 40),
        (452, 1, 40, 40),
        (493, 1, 40, 40),
        (534, 1, 40, 40),
        (575, 1, 40, 40),
        (616, 1, 40, 40),
        (657, 1, 40, 40),
        (698, 1, 40, 40),
        (739, 1, 40, 40),
        (780, 1, 40, 40),
        (821, 1, 40, 40),
        (862, 1, 40, 40),
        (903, 1, 40, 40),
    ];

    pub const S0_W: u16 = 1024;
    pub const S0_H: u16 = 56;
    pub const S0_OFF: u32 = 44032;
    pub const S0_LEN: u32 = 57344;
    pub const S0_AT: (u16, u16) = (0, 564);
    pub const S0_DIM_AT: (u16, u16) = (0, 622);
    pub const S0_FAINT_AT: (u16, u16) = (0, 680);
    pub static S0_GLYPHS: [(u8, u16, u16, u8, u8, u16, i16, i16); 95] = [
        (32, 0, 0, 0, 0, 26, 0, 0),
        (33, 1, 1, 5, 17, 29, 1, -17),
        (34, 7, 1, 8, 7, 47, 2, -17),
        (35, 16, 1, 15, 17, 61, 0, -17),
        (36, 32, 1, 14, 22, 62, 1, -20),
        (37, 47, 1, 20, 17, 95, 2, -17),
        (38, 68, 1, 15, 17, 63, 1, -17),
        (39, 84, 1, 4, 7, 30, 2, -17),
        (40, 89, 1, 6, 21, 35, 2, -18),
        (41, 96, 1, 6, 21, 35, 1, -18),
        (42, 103, 1, 10, 10, 50, 1, -17),
        (43, 114, 1, 12, 11, 64, 2, -13),
        (44, 127, 1, 5, 7, 29, 1, -2),
        (45, 133, 1, 9, 3, 44, 1, -9),
        (46, 143, 1, 5, 3, 29, 1, -3),
        (47, 149, 1, 9, 21, 36, 0, -18),
        (48, 159, 1, 14, 17, 62, 1, -17),
        (49, 174, 1, 8, 17, 40, 1, -17),
        (50, 183, 1, 13, 17, 59, 1, -17),
        (51, 197, 1, 13, 17, 60, 1, -17),
        (52, 211, 1, 14, 17, 63, 1, -17),
        (53, 226, 1, 13, 17, 59, 1, -17),
        (54, 240, 1, 13, 17, 60, 1, -17),
        (55, 254, 1, 12, 17, 55, 1, -17),
        (56, 267, 1, 13, 17, 60, 1, -17),
        (57, 281, 1, 13, 17, 60, 1, -17),
        (58, 295, 1, 5, 12, 29, 1, -12),
        (59, 301, 1, 5, 17, 30, 1, -12),
        (60, 307, 1, 12, 14, 64, 2, -14),
        (61, 320, 1, 12, 8, 64, 2, -11),
        (62, 333, 1, 12, 14, 64, 2, -14),
        (63, 346, 1, 12, 17, 51, 0, -17),
        (64, 359, 1, 22, 22, 94, 1, -17),
        (65, 382, 1, 17, 17, 68, 0, -17),
        (66, 400, 1, 14, 17, 63, 1, -17),
        (67, 415, 1, 16, 17, 70, 1, -17),
        (68, 432, 1, 15, 17, 69, 1, -17),
        (69, 448, 1, 12, 17, 58, 1, -17),
        (70, 461, 1, 12, 17, 57, 1, -17),
        (71, 474, 1, 16, 17, 72, 1, -17),
        (72, 491, 1, 15, 17, 72, 1, -17),
        (73, 507, 1, 4, 17, 26, 1, -17),
        (74, 512, 1, 11, 17, 55, 1, -17),
        (75, 524, 1, 15, 17, 66, 1, -17),
        (76, 540, 1, 12, 17, 54, 1, -17),
        (77, 553, 1, 19, 17, 88, 1, -17),
        (78, 573, 1, 16, 17, 73, 1, -17),
        (79, 590, 1, 17, 17, 74, 1, -17),
        (80, 608, 1, 14, 17, 62, 1, -17),
        (81, 623, 1, 17, 19, 74, 1, -17),
        (82, 641, 1, 14, 17, 62, 1, -17),
        (83, 656, 1, 14, 17, 62, 1, -17),
        (84, 671, 1, 14, 17, 63, 1, -17),
        (85, 686, 1, 15, 17, 71, 1, -17),
        (86, 702, 1, 17, 17, 68, 0, -17),
        (87, 720, 1, 24, 17, 96, 0, -17),
        (88, 745, 1, 17, 17, 67, 0, -17),
        (89, 763, 1, 17, 17, 67, 0, -17),
        (90, 781, 1, 13, 17, 62, 1, -17),
        (91, 795, 1, 6, 22, 35, 2, -19),
        (92, 802, 1, 9, 21, 36, 0, -18),
        (93, 812, 1, 6, 22, 35, 1, -19),
        (94, 819, 1, 11, 8, 46, 0, -17),
        (95, 831, 1, 12, 3, 44, 0, -1),
        (96, 844, 1, 6, 3, 32, 1, -18),
        (97, 851, 1, 12, 13, 54, 0, -13),
        (98, 864, 1, 13, 17, 59, 1, -17),
        (99, 878, 1, 12, 13, 55, 1, -13),
        (100, 891, 1, 13, 17, 59, 1, -17),
        (101, 905, 1, 13, 13, 56, 1, -13),
        (102, 919, 1, 9, 18, 36, 0, -18),
        (103, 929, 1, 13, 18, 60, 1, -13),
        (104, 943, 1, 12, 17, 58, 1, -17),
        (105, 956, 1, 4, 18, 24, 1, -18),
        (106, 961, 1, 6, 23, 24, -1, -18),
        (107, 968, 1, 13, 17, 54, 1, -17),
        (108, 982, 1, 4, 17, 24, 1, -17),
        (109, 987, 1, 19, 13, 85, 1, -13),
        (110, 1007, 1, 12, 13, 58, 1, -13),
        (111, 1, 25, 13, 13, 58, 1, -13),
        (112, 15, 25, 13, 18, 59, 1, -13),
        (113, 29, 25, 13, 18, 59, 1, -13),
        (114, 43, 25, 8, 13, 37, 1, -13),
        (115, 52, 25, 11, 13, 52, 1, -13),
        (116, 64, 25, 8, 16, 33, 0, -16),
        (117, 73, 25, 12, 13, 58, 1, -13),
        (118, 86, 25, 14, 13, 55, 0, -13),
        (119, 101, 25, 20, 13, 80, 0, -13),
        (120, 122, 25, 13, 13, 54, 0, -13),
        (121, 136, 25, 14, 18, 55, 0, -13),
        (122, 151, 25, 11, 13, 54, 1, -13),
        (123, 163, 25, 9, 22, 42, 1, -18),
        (124, 173, 25, 4, 28, 33, 2, -23),
        (125, 178, 25, 8, 22, 42, 1, -18),
        (126, 187, 25, 14, 5, 64, 1, -10),
    ];

    pub const S1_W: u16 = 1024;
    pub const S1_H: u16 = 47;
    pub const S1_OFF: u32 = 101376;
    pub const S1_LEN: u32 = 48128;
    pub const S1_AT: (u16, u16) = (0, 738);
    pub static S1_GLYPHS: [(u8, u16, u16, u8, u8, u16, i16, i16); 95] = [
        (32, 0, 0, 0, 0, 20, 0, 0),
        (33, 1, 1, 4, 14, 26, 1, -14),
        (34, 6, 1, 7, 6, 42, 2, -14),
        (35, 14, 1, 13, 14, 52, 0, -14),
        (36, 28, 1, 13, 18, 52, 0, -16),
        (37, 42, 1, 18, 14, 80, 1, -14),
        (38, 61, 1, 14, 14, 53, 0, -14),
        (39, 76, 1, 3, 6, 26, 2, -14),
        (40, 80, 1, 6, 18, 30, 1, -15),
        (41, 87, 1, 6, 18, 30, 0, -15),
        (42, 94, 1, 9, 8, 43, 1, -14),
        (43, 104, 1, 11, 10, 54, 1, -11),
        (44, 116, 1, 4, 6, 26, 1, -3),
        (45, 121, 1, 7, 3, 37, 1, -8),
        (46, 129, 1, 4, 3, 26, 1, -3),
        (47, 134, 1, 8, 18, 30, 0, -16),
        (48, 143, 1, 12, 14, 53, 1, -14),
        (49, 156, 1, 7, 14, 34, 0, -14),
        (50, 164, 1, 11, 14, 50, 1, -14),
        (51, 176, 1, 11, 14, 51, 1, -14),
        (52, 188, 1, 12, 14, 53, 1, -14),
        (53, 201, 1, 11, 14, 50, 1, -14),
        (54, 213, 1, 11, 14, 51, 1, -14),
        (55, 225, 1, 11, 14, 46, 0, -14),
        (56, 237, 1, 11, 14, 51, 1, -14),
        (57, 249, 1, 11, 14, 51, 1, -14),
        (58, 261, 1, 4, 10, 26, 1, -10),
        (59, 266, 1, 4, 13, 26, 1, -10),
        (60, 271, 1, 11, 12, 54, 1, -12),
        (61, 283, 1, 10, 7, 54, 2, -9),
        (62, 294, 1, 10, 12, 54, 2, -12),
        (63, 305, 1, 10, 14, 44, 0, -14),
        (64, 316, 1, 18, 18, 80, 1, -14),
        (65, 335, 1, 15, 14, 58, 0, -14),
        (66, 351, 1, 12, 14, 53, 1, -14),
        (67, 364, 1, 13, 14, 59, 1, -14),
        (68, 378, 1, 13, 14, 58, 1, -14),
        (69, 392, 1, 10, 14, 48, 1, -14),
        (70, 403, 1, 10, 14, 47, 1, -14),
        (71, 414, 1, 13, 14, 60, 1, -14),
        (72, 428, 1, 13, 14, 60, 1, -14),
        (73, 442, 1, 4, 14, 22, 1, -14),
        (74, 447, 1, 11, 14, 46, 0, -14),
        (75, 459, 1, 13, 14, 56, 1, -14),
        (76, 473, 1, 10, 14, 45, 1, -14),
        (77, 484, 1, 16, 14, 74, 1, -14),
        (78, 501, 1, 13, 14, 61, 1, -14),
        (79, 515, 1, 14, 14, 62, 1, -14),
        (80, 530, 1, 12, 14, 52, 1, -14),
        (81, 543, 1, 14, 15, 62, 1, -14),
        (82, 558, 1, 12, 14, 52, 1, -14),
        (83, 571, 1, 13, 14, 52, 0, -14),
        (84, 585, 1, 13, 14, 53, 0, -14),
        (85, 599, 1, 13, 14, 59, 1, -14),
        (86, 613, 1, 15, 14, 58, 0, -14),
        (87, 629, 1, 20, 14, 82, 0, -14),
        (88, 650, 1, 14, 14, 58, 0, -14),
        (89, 665, 1, 14, 14, 57, 0, -14),
        (90, 680, 1, 11, 14, 52, 1, -14),
        (91, 692, 1, 6, 19, 30, 1, -16),
        (92, 699, 1, 8, 18, 30, 0, -16),
        (93, 708, 1, 5, 19, 30, 1, -16),
        (94, 714, 1, 9, 6, 38, 0, -14),
        (95, 724, 1, 10, 3, 38, 0, -1),
        (96, 735, 1, 5, 3, 28, 1, -15),
        (97, 741, 1, 11, 11, 46, 0, -11),
        (98, 753, 1, 11, 14, 50, 1, -14),
        (99, 765, 1, 11, 11, 47, 0, -11),
        (100, 777, 1, 12, 14, 50, 0, -14),
        (101, 790, 1, 11, 11, 47, 0, -11),
        (102, 802, 1, 8, 14, 31, 0, -14),
        (103, 811, 1, 12, 15, 50, 0, -11),
        (104, 824, 1, 10, 14, 49, 1, -14),
        (105, 835, 1, 4, 15, 21, 1, -15),
        (106, 840, 1, 6, 19, 21, -1, -15),
        (107, 847, 1, 11, 14, 46, 1, -14),
        (108, 859, 1, 3, 14, 21, 1, -14),
        (109, 863, 1, 16, 11, 72, 1, -11),
        (110, 880, 1, 10, 11, 49, 1, -11),
        (111, 891, 1, 12, 11, 49, 0, -11),
        (112, 904, 1, 11, 15, 50, 1, -11),
        (113, 916, 1, 12, 15, 50, 0, -11),
        (114, 929, 1, 7, 12, 32, 1, -12),
        (115, 937, 1, 11, 11, 44, 0, -11),
        (116, 949, 1, 7, 14, 28, 0, -14),
        (117, 957, 1, 10, 11, 49, 1, -11),
        (118, 968, 1, 12, 11, 47, 0, -11),
        (119, 981, 1, 17, 11, 67, 0, -11),
        (120, 999, 1, 11, 11, 46, 0, -11),
        (121, 1011, 1, 12, 15, 47, 0, -11),
        (122, 1, 21, 10, 11, 45, 1, -11),
        (123, 12, 21, 8, 19, 36, 1, -14),
        (124, 21, 21, 3, 24, 29, 2, -19),
        (125, 25, 21, 7, 19, 36, 1, -14),
        (126, 33, 21, 11, 5, 54, 1, -9),
    ];

    pub const S2_W: u16 = 1024;
    pub const S2_H: u16 = 73;
    pub const S2_OFF: u32 = 149504;
    pub const S2_LEN: u32 = 74752;
    pub const S2_AT: (u16, u16) = (0, 787);
    pub static S2_GLYPHS: [(u8, u16, u16, u8, u8, u16, i16, i16); 95] = [
        (32, 0, 0, 0, 0, 31, 0, 0),
        (33, 1, 1, 6, 22, 40, 2, -22),
        (34, 8, 1, 11, 9, 65, 3, -22),
        (35, 20, 1, 20, 22, 80, 0, -22),
        (36, 41, 1, 18, 29, 81, 1, -26),
        (37, 60, 1, 26, 22, 125, 3, -22),
        (38, 87, 1, 20, 22, 82, 1, -22),
        (39, 108, 1, 4, 9, 40, 3, -22),
        (40, 113, 1, 9, 28, 46, 2, -24),
        (41, 123, 1, 8, 28, 46, 1, -24),
        (42, 132, 1, 13, 13, 67, 2, -22),
        (43, 146, 1, 17, 15, 83, 2, -17),
        (44, 164, 1, 7, 9, 40, 1, -3),
        (45, 172, 1, 11, 4, 58, 2, -12),
        (46, 184, 1, 6, 5, 40, 2, -5),
        (47, 191, 1, 12, 27, 47, 0, -24),
        (48, 204, 1, 18, 22, 82, 1, -22),
        (49, 223, 1, 10, 22, 52, 1, -22),
        (50, 234, 1, 17, 22, 77, 1, -22),
        (51, 252, 1, 18, 22, 79, 1, -22),
        (52, 271, 1, 19, 22, 83, 1, -22),
        (53, 291, 1, 16, 22, 78, 2, -22),
        (54, 308, 1, 18, 22, 79, 1, -22),
        (55, 327, 1, 16, 22, 71, 1, -22),
        (56, 344, 1, 18, 22, 79, 1, -22),
        (57, 363, 1, 18, 22, 79, 1, -22),
        (58, 382, 1, 6, 17, 40, 2, -17),
        (59, 389, 1, 7, 23, 41, 1, -17),
        (60, 397, 1, 16, 18, 83, 2, -18),
        (61, 414, 1, 15, 11, 83, 3, -15),
        (62, 430, 1, 16, 18, 83, 3, -18),
        (63, 447, 1, 15, 22, 67, 1, -22),
        (64, 463, 1, 29, 28, 124, 1, -22),
        (65, 493, 1, 22, 22, 90, 0, -22),
        (66, 516, 1, 18, 22, 82, 2, -22),
        (67, 535, 1, 21, 22, 91, 1, -22),
        (68, 557, 1, 19, 22, 90, 2, -22),
        (69, 577, 1, 15, 22, 75, 2, -22),
        (70, 593, 1, 15, 22, 73, 2, -22),
        (71, 609, 1, 21, 22, 93, 1, -22),
        (72, 631, 1, 19, 22, 92, 2, -22),
        (73, 651, 1, 5, 22, 34, 2, -22),
        (74, 657, 1, 15, 22, 72, 1, -22),
        (75, 673, 1, 19, 22, 87, 2, -22),
        (76, 693, 1, 15, 22, 70, 2, -22),
        (77, 709, 1, 25, 22, 114, 2, -22),
        (78, 735, 1, 20, 22, 94, 2, -22),
        (79, 756, 1, 22, 22, 95, 1, -22),
        (80, 779, 1, 17, 22, 80, 2, -22),
        (81, 797, 1, 22, 24, 96, 1, -22),
        (82, 820, 1, 18, 22, 81, 2, -22),
        (83, 839, 1, 18, 22, 81, 1, -22),
        (84, 858, 1, 19, 22, 82, 1, -22),
        (85, 878, 1, 19, 22, 91, 2, -22),
        (86, 898, 1, 22, 22, 90, 0, -22),
        (87, 921, 1, 31, 22, 126, 0, -22),
        (88, 953, 1, 22, 22, 89, 0, -22),
        (89, 976, 1, 22, 22, 88, 0, -22),
        (90, 999, 1, 18, 22, 81, 1, -22),
        (91, 1, 31, 8, 28, 46, 2, -24),
        (92, 10, 31, 12, 27, 47, 0, -24),
        (93, 23, 31, 8, 28, 46, 1, -24),
        (94, 32, 31, 13, 10, 60, 1, -22),
        (95, 46, 31, 15, 4, 58, 0, -1),
        (96, 62, 31, 7, 5, 44, 2, -24),
        (97, 70, 31, 15, 17, 71, 1, -17),
        (98, 86, 31, 16, 22, 77, 2, -22),
        (99, 103, 31, 16, 17, 72, 1, -17),
        (100, 120, 31, 17, 22, 77, 1, -22),
        (101, 138, 31, 17, 17, 73, 1, -17),
        (102, 156, 31, 12, 23, 48, 0, -23),
        (103, 169, 31, 17, 23, 78, 1, -17),
        (104, 187, 31, 15, 22, 76, 2, -22),
        (105, 203, 31, 6, 23, 32, 1, -23),
        (106, 210, 31, 8, 29, 32, -1, -23),
        (107, 219, 31, 16, 22, 71, 2, -22),
        (108, 236, 31, 5, 22, 32, 2, -22),
        (109, 242, 31, 24, 17, 112, 2, -17),
        (110, 267, 31, 15, 17, 76, 2, -17),
        (111, 283, 31, 17, 17, 76, 1, -17),
        (112, 301, 31, 16, 23, 77, 2, -17),
        (113, 318, 31, 17, 23, 77, 1, -17),
        (114, 336, 31, 10, 18, 49, 2, -18),
        (115, 347, 31, 15, 17, 68, 1, -17),
        (116, 363, 31, 11, 21, 44, 0, -21),
        (117, 375, 31, 15, 17, 76, 2, -17),
        (118, 391, 31, 18, 17, 73, 0, -17),
        (119, 410, 31, 26, 17, 104, 0, -17),
        (120, 437, 31, 17, 17, 71, 0, -17),
        (121, 455, 31, 18, 23, 73, 0, -17),
        (122, 474, 31, 15, 17, 70, 1, -17),
        (123, 490, 31, 11, 28, 56, 2, -24),
        (124, 502, 31, 5, 37, 44, 3, -30),
        (125, 508, 31, 11, 28, 56, 1, -24),
        (126, 520, 31, 17, 7, 83, 2, -13),
    ];

    pub const S3_W: u16 = 1024;
    pub const S3_H: u16 = 64;
    pub const S3_OFF: u32 = 224256;
    pub const S3_LEN: u32 = 65536;
    pub const S3_AT: (u16, u16) = (0, 862);
    pub static S3_GLYPHS: [(u8, u16, u16, u8, u8, u16, i16, i16); 7] = [
        (32, 0, 0, 0, 0, 49, 0, 0),
        (82, 1, 1, 80, 61, 296, 1, -58),
        (100, 82, 1, 39, 46, 107, 2, -46),
        (101, 122, 1, 22, 26, 74, 2, -26),
        (105, 145, 1, 17, 36, 51, 1, -36),
        (108, 163, 1, 23, 46, 61, 2, -46),
        (110, 187, 1, 33, 26, 97, -3, -25),
    ];

    pub const WORDMARK_W: u16 = 1024;
    pub const WORDMARK_H: u16 = 98;
    pub const WORDMARK_OFF: u32 = 289792;
    pub const WORDMARK_LEN: u32 = 100352;
    pub const WORDMARK_AT: (u16, u16) = (0, 926);
    pub const WORDMARK_IMG_W: u32 = 310;
    pub const WORDMARK_IMG_H: u32 = 96;

    pub const ALPHA_B64: &str = "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAUCAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAwQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAJKufGAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAB8/+swAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAEjz+2AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAL///58AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAwQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA9///lwAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAC3///XAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAADhojJ+fjGg4AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAADf//+vAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAJITz+4woAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAYn6skAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAP///4QAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAIJOIq6OIkyAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAo///3wAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAz7/////////ywAAAAAAAAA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AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAFOf/////////5xQAAAAAAAAI0//////////zKAAAAAAAAAAAAAAAAAAAAAAAACCf+//////////ncAQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAfP//////////8xAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAARo1/////////OUHAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAEdJMgAAAAAAAAAAAAAAAAAAAAAAAAIJN0BAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAADzz//9gAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAYP//8zwAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAJv/////////////kAQIn/////////////+bAAAAAAAAAAAAAAAAAAAAm//fHAAAAAAAAADf//+jAAAAAAAAABzf/5sAAAAAAAAAAAAAAAAAADSzy/f///////////u3u/v///////////fLszQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAHKP/////////////tygAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAQ9////2AAAAAAAAAAGNf///8YAAAAAAAAAAAAAAAAAAAADPP//5AAAAAAAGD///M8AAAAAAAAAAAAAAAAAAAAAAAAAAAAAK//////////////+xAAAAAAEPv/////////////3wAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACFDPpzwAAAAAAAAAAAAAAAAAAAAAAAAAAAAAMITb///jiCgAAAAAAAAAAAAwhNv//6MAAAAAAAAAAAAAAAAAAAAAADDj///////n39/n///////jMAAAAAAAAAAAAAAAAAAAAAAAAAAAAATb////////89vLz9vz////////5wgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAt///3wAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAIT///////////+EAAAAAAAAZP///////////6MAAAAAAAAAAAAAAAAAAAAAAGDz///////////////PJAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAALf///////////9wAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACzP//////////////NoAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAdP//2xgAAAAAAAAAAAAAAAAAAAAAGNv//3QAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAADTz////bAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAGz////zPAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABj////////////////Lz////////////////xgAAAAAAAAAAAAAAAAAGP///9cYAAAAAAAA1///twAAAAAAABjX////GAAAAAAAAAAAAAAAAADf///////////7x3gUAAAcfMf7///////////fAAAAAAAAAAAAAAAAAAAAAAAAAAAAACRwp8vf38uncCQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAIfPf/////41xI1//////7kBAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAaP////+/AAAAAAAAGNf////fBAAAAAAAAAAAAAAAAAAAABD7////kAAAAABs////8zwAAAAAAAAAAAAAAAAAAAAAAAAAAACf///3v7+/v7/D12AAAAAAAABg19/f39/f3/P//98AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAVHQYAAAASOP/////xyQAAAAofDQAAAAAAAAAAAAAADCE2///////////x2gQAAAAMITb///////fAAAAAAAAAAAAAAAAAAAAADj7////+58wAAAAADCf+/////s4AAAAAAAAAAAAAAAAAAAAAAAAAABg//////////////////////////9kAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAFK///8cUAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACf///739/f+///nwAAAAAAAID////f39/3//+/AAAAAAAAAAAAAAAAAAAAAHD///////PLv9f//////+coAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABCxYo6skAAAAAAAAAAAAAAAAAAAABK/Tr4xsSHj3////////////2wgAFGSzrwQAAAAAAAAAAAAAAAAAAAAAADzz/////////////////5AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAJP////XGAAAAAAAAAAAAAAAAAAAGNf///+TAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACjn////swgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAIs/////M4AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAHHhEAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAU/////9ebYCBk9/////////tsIGCb1/////8UAAAAAAAAAAAAAAAAAATf////1xgAAAAAAGD780gAAAAAABjX////3wQAAAAAAAAAAAAAAAAA////////77NYDAAAAAAAAAAADFiz7////////wAAAAAAAAAAAAAAAAAAAAAAAAAAUMf/////////////x1AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABY3//////3hAgAAARw7//////raAQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAMv//////yQAAAAAGNf////XHAAAAAAAAAAAAAAAAAAAAAAAYPv///+QAAAACLP////zPAAAAAAAAAAAAAAAAAAAAAAAAAAAn///3wAAAAAAAAAAAAAAAAAAAAAAAAAAAACf///fAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAZP///980RPv////////nGGDz///7KAAAAAAAAARgjNv/////////////////96eM2///////////3wAAAAAAAAAAAAAAAAAAAAzX////zzQAAAAAAAAAADTP////1wwAAAAAAAAAAAAAAAAAAAAAAAAAy///+/f////////////////3+///ywAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAhwz////////89wCAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAn///3wAAAN///58AAAAAAACA////AAAAv///vwAAAAAAAAAAAAAAAAAAAGD/////w0wEAAAAFHTr////5xgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAURHCfz/f/////vwAAAAAAAAAAAAAAAAAAAIj////////////////////////Xw/v///+IAAAAAAAAAAAAAAAAAAAAACzz////74g0CAAgZM//////gAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAg2////9cYAAAAAAAAAAAAAAAAGNf////bIAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACjn////qwQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAASr////5ygAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABN///0QAAAAAAAAAAAAAAAAABBgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAP///4QAAAAAADDb/////+M4AAAAAACE////AAAAAAAAAAAAAAAAAAAAHNf////bIAAAAAAAEAwAAAAAACDb////1xwAAAAAAAAAAAAAAAAAAP///8BcKAAAAAAAAAAAAAAAAAAAAAAoXMD///8AAAAAAAAAAAAAAAAAAAAAAAAgv///////////////////vyAAAAAAAAAAAAAAAAAAAAAAAAAAADDD//////+nIAAAAAAAABSY+//////TQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAADT///////+EAAAAGNf////XGAAAAAAAAAAAAAAAAAAAAAAAAABU+////5AAAAAEq/////M8AAAAAAAAAAAAAAAAAAAAAAAAAJ///98AAAAAAAAAAAAAAAAAAAAAAAAAAAAAn///3wAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAJf/////u9v//////////6Pz/////1gAAAAAAACE//////////Pn///7////////////////8+f//98AAAAAAAAAAAAAAAAAAACT////wwwAAAAAAAAAAAAADMP///+TAAAAAAAAAAAAAAAAAAAAAAAAFPv//58AKFhwk5+rr5+TcFwwBJ////sUAAAAAAAAAAAAAAAAAAAAAAAAAAAAAFDn/////////////+dQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAJ///98AAADf//+fAAAAAAAAgP///wAAAL///78AAAAAAAAAAAAAAAAAACDz////fAAAAGSXMAAAGMP///+zAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAGCxYjLPn/////////////88AAAAAAAAAAAAAAAAAAED//////////////////////////////////0AAAAAAAAAAAAAAAAAAAATP////txQAAAAAAAAAcPv///s4AAAAAAAAAAAAAAAAAAAAAAAAAAAAABjX////1xgAAAAAAAAAAAAAGNf////XGAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACjn////wwQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABKv////nKAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABj///+AAAAAAAAAAAAAAAAAHN//nwQAAAAAAAAAAAAAAAAAAAAAAAAAAADr//+bAAAAAAAADLP//8MYAAAAAAAAm///6wAAAAAAAAAAAAAAAAAAAAAY1////5MAAAAAAAAAAAAAAACT////1xgAAAAAAAAAAAAAAAAAAAD///+AAAAAAAAAAAAAAAAAAAAAAAAAAACA////AAAAAAAAAAAAAAAAAAAAAABI7///////67ufn7vr///////vSAAAAAAAAAAAAAAAAAAAAAAAJJv7/////888AAAAAAAAAAAAACy///////+rMAAAAAAAAAAAAAAAAAAAAAAAAAAAAACX////4///4wAAGNf////XGAAAAAAAAAAAAAAAAAAAAAAAAAAAAFT7////dAAAAASr////6ygAAAAAAAAAAAAAAAAAAAAAAACf///fAAAAAAAAAAAAAAAAAAAAAAAAAAAAAJ///98AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAw6/////////+kDCDP/////////88MAAAAAAAAv//////zo1AIn///3xx82/////////OjUAif///fAAAAAAAAAAAAAAAAAAAQ9///6xQAAAAACDQ4DAAAAAAU6///9xAAAAAAAAAAAAAAAAAAAAAAAGD///8wAAAAAAAAAAAAAAAAAAAw////YAAAAAAAAAAAAAAAAAAAAAAAAAAAAIj//////////////////4gAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACf///fAAAA3///nwAAAAAAAID///8AAAC///+/AAAAAAAAAAAAAAAAAACf////fAAAAFT//+sIAAAMz////0AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAm/////////////////////+/AAAAAAAAAAAAAAAAAADL///////////////////////////////////LAAAAAAAAAAAAAAAAAABo////twQAAAAAAAAAAABc////xwAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAGNf////XGAAAAAAAAAAAGNf////XGAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACDn////wwwAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAEv////+coAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA////gAAAAAAAAAAAAAAAAJD///+7EAAAAAAAAAAAAAAAAAAAAAAAAAAA3///pwAAAAAAAAAEYGwIAAAAAAAAAKf//98AAAAAAAAAAAAAAAAAAAAAABjb//90AAAAAAAAAAAAAAAAdP//2xgAAAAAAAAAAAAAAAAAAAAA////mwAAAAAAAAAAAAAAAAAAAAAAAAAAm////wAAAAAAAAAAAAAAAAAAAABU+/////eXNAAAAAAAADSX9/////tUAAAAAAAAAAAAAAAAAAAAXPv/////52QEAAAAAAAAAAAAAAAAAFTb//////94AAAAAAAAAAAAAAAAAAAAAAAAAAAM8///v3T///9IGNf////XGAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAVPv///9wAAAABKv////nKAAAAAAAAAAAAAAAAAAAAAAAn///3wAAAAAAAAAAAAAAAAAAAAAAAAAAAACf///fAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAgomP///9+/IAAAUL/v///zdCgAAAAAAAAAAL///99QCAAAAJ///98AAAA8z///71AIAAAAn///3wAAAAAAAAAAAAAAAAAAeP///2AAAAAAcO////eEBAAAAGD///94AAAAAAAAAAAAAAAAAAAAAAC3///7AAAAAAAAAAAAAAAAAAAAAPv//7cAAAAAAAAAAAAAAAAAAAAAAAAAAIj/////54hIICBIiOf/////iAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAANHyI08fj68fTiHw0AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAn///+9/f3/v//58AAAAAAACA////39/f9///vwAAAAAAAAAAAAAAAAAU+///wwAAAAB0////IAAAACj7//+vAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAGP/////////////js4hUz///vwAAAAAAAAAAAAAAAABM/////////////////////////////////////0wAAAAAAAAAAAAAAAAA1///7xQAAAAAAAAAAAAAAKP///84AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAY1////9cYAAAAAAAAGNf////XGAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABjX////wwwAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAzD////5ygAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAP///4AAABifqyQAAAAAABj3/////9coAAAAAAAAAAAAAAAAAAAAAAAAAL///78AAAAAAAAAAAAAAAAAAAAAAAC///+/AAAAAAAAAAAAAAAAAAAAAAAAIJN0BAAAFIDP+//TjCAAAAR0kyAAAAAAAAAAAAAAAAAAAAAAAP///4AAAAAAAAAAAAAAAAAAAAAAAAAAAID///8AAAAAAAAAAAAAAAAAAAA09////8MkAAAAAAAAAAAAACTn////9zQAAAAAAAAAAAAAAAAAALv/////0xAAAAAAAAAAAAAAAAAAAAAACLv/////2wAAAAAAAAAAAAAAAAAAAAAAAAAAYP///1gY+///t9f////XGAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABc/////3AAAAAEt////+coAAAAAAAAAAAAAAAAAAAAAJ///98AAAAAAAAAAAAAAAAAAAAAAAAAAAAAn///3wAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAATf//9cBAAAAAAAhP//owAAAAAAAAAAAAC///+/AAAAAACf///fAAAAAJ///98AAAAAAJ///98AAAAAAAAAAAAAAAAAAMf///MIAAAAgP///////58AAAAI8///xwAAAAAAAAAAAAAAAAAAAAAE8///uwAEGAAAAEzL02AAAAAYBAC7///zBAAAAAAAAAAAAAAAAAAAAAAAAFD/////jAgAAAAAAAAIjP////9QAAAAAAAAAAAAAAAAAAAAAAAAAAAAACCj6////////////////+ujIAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAID///////////+AAAAAAAAAYP///////////58AAAAAAAAAAAAAAAAAYP///0wAAAAAYP///yAAAAAAq///9wgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACD/////98ubcEAQAAAAAL///78AAAAAAAAAAAAAAAAAr/////////////////////////////////////+vAAAAAAAAAAAAAAAAKP///4gAAAAAAAAAAAAAAAAo////iAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABjX////1xgAAAAAGNf////XGAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABjX////wwwAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAADMP////nKAAAAAAAAAAAAAAAAAAAAAAAAAAAAAD///+AABjL///LBAAAAACQ////////80gAAAAAAAAAAAAAAAAAAAAAAACz///TAAAAAAAAAAAAAAAAAAAAAAAA0///swAAAAAAAAAAAAAAAAAAAAAAAAAAAAAATO/////////3ZAAAAAAAAAAAAAAAAAAAAAAAAAAAAADj//+XAAAAAAAAAAAAAAAAAAAAAAAAAACX///jAAAAAAAAAAAAAAAAAAAM3////5gEAAAAAAAAAAAAAAB0///////fDAAAAAAAAAAAAAAAAAC////////HOAAAAAAAAAAAAAAAAAAAKLf//////98AAAAAAAAAAAAAAAAAAAAAAAAAONf//+8IAK/////////XGAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAHD/////cAAAAAzD////5ygAAAAAAAAAAAAAAAAAAACj///fAAAAAAAAAAAAAAAAAAAAAAAAAAAAAKP//98AAAAAAAAAAAAAAAAAAAAAAAAAAAAMcL/z5/vD3////+O3TAAAAARgbAgAAAAAAAAAAAAAv///vwAAAAAAn///3wAAAACf///fAAAAAACf///fAAAAAAAAAAAAAAAAAAz7//+nAAAAIPv/////////PAAAAKf///sMAAAAAAAAAAAAAAAAAAAANP///3gc3////////////////98ceP///zQAAAAAAAAAAAAAAAAAAAAAAAjn////VAAAAAAAAAAAAABU////5wgAAAAAAAAAAAAAAAAAAAAAAAAAVN/////////////////////////fVAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAU5//////////fFAAAAAAAAAjT/////////+8kAAAAAAAAAAAAAAAAAJf///MEAFR0YJz///90YHw0AFj///84AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAg////dAAAAAAAAAAAAAC///+/AAAAAAAAAAAAAAAACPf/////////////////////////////////////+wgAAAAAAAAAAAAAAFj///80AAAAAAAAAAAAAAAAANP//7cAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAGNf////XGAAAGNf////XGAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABjX////1xAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAMw////+ckAAAAAAAAAAAAAAAAAAAAAAAAAAAA////gCjX/////3AAAAAY9///19f////7dAAAAAAAAAAAAAAAAAAAAAAAn///3wAAAAAAAAAAAAAAAAAAAAAAAN///58AAAAAAAAAAAAAAAAAAAAAAAAAAAAATPv///////////9oAAAAAAAAAAAAAAAAAAAAAAAAAAAA3///rwAAAAAAAAAAAAAAAAAAAAAAAAAAr///3wAAAAAAAAAAAAAAAAAAjP///6sAAAAAAAAAAAAAAABw/////////4wAAAAAAAAAAAAAAAAAv/////////+jHAAAAAAAAAAAAAAQlPv////////fAAAAAAAAAAAAAAAAAAAAABBs0/////+YAABU///////7QAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAcP////94AAAADMP////vKAAAAAAAAAAAAAAAAAAAt///1wAAAAAAACRgYGBgYGBgYCQAAAAAAAC3///XAAAAAAAAAAAAAAAAAAAAAAAAAABY8//////////////////TIAAAAAAAAAAAAAAAAAAAAL///78AAAAAAJ///98AAAAAn///3wAAAAAAn///3wAAAAAAAAAAAAAAAAAg////eAAAAGz///+AaP///4wAAAB4////IAAAAAAAAAAAAAAAAAAAAFj///9MeP//////////////////eEz///9YAAAAAAAAAAAAAAAAAAAAAABw////jAAAAAAAAAAAAAAAAIz///9wAAAAAAAAAAAAAAAAAAAAAABM2//////////////////////////////bTAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABSEn5+fn5+AFAAAAAAAAAAADHifn5+fn4ggAAAAAAAAAAAAAAAAAAC7///LAGT/////////////+ygs////XAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAIP///2AAAAAAAAAAAAAAv///vwAAAAAAAAAAAAAAAABU+////////////////////////////////////4gAAAAAAAAAAAAAAACA////CAAAAAAAAAAAAAAAAACn///fAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAY1////9cYGNf////XGAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABDX////1xgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAzD////1xgAAAAAAAAAAAAAAAAAAAAAAAAAAP///6zn///////zHAAAkP///1AQt/////+fBAAAAAAAAAAAAAAAAAAAAIz///sAAAAAAAAAAAAAAAAAAAAAAAD7//+MAAAAAAAAAAAAAAAAAAAAAAAAAAAAFO/////bjIjP////+ygAAAAAAAAAAAAAAAAAAAAAAAAAAM///8sAAAAAAAAAAAAAAAAAAAAAAAAAAMv//88AAAAAAAAAAAAAAAAAGPf//98MAAAAAAAAAAAAAABw/////4Tf///3GAAAAAAAAAAAAAAAAL///+Pj//////N8CAAAAAAAAARo6//////v1///3wAAAAAAAAAAAAAAAAAAQKf3////////RAAALP/////////HYAwAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACf////2wAAAAAQ7////3wAAAAAAAAAAAAAAAAAAEjz+2AAAAAAAABg//////////9gAAAAAAAASPP7YAAAAAAAAAAAAAAAAAAAAAAAAAB8/////////////////////9ckAAAAAAAAAAAAAAAAAAC///+/AAAAAACf///fAAAAAJ///98AAAAAAJ///98AAAAAAAAAAAAAAAAAIP///2AAAACA////EATr//+fAAAAYP///yAAAAAAAAAAAAAAAAAAAACI////DET//////////////////0QM////iAAAAAAAAAAAAAAAAAAAAAAAz///5wgAAAAAAAAAAAAAAAAI5///zwAAAAAAAAAAAAAAAAAAACic////////w2BY8/////////twYMP///////+cKAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAv///vwCX//////////////9YIP///2AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACD///9gAAAAAAAAAAAAAL///78AAAAAAAAAAAAAAAAAAETz///////////////T0////////////////8MEAAAAAAAAAAAAAAAAgP///wAAAAAAAAAAAAAAAAAAn///3wAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABjX////19f////XGAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAzD////1xgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAADMP////XGAAAAAAAAAAAAAAAAAAAAAAAAAD/////////7////68AGPf//88AAASQ/////8skAAAAAAAAAAAAAAAAAACA////CAAAAAAAAAAAAAAAAAAAAAAI////gAAAAAAAAAAAAAAAAAAAAAAAAAAAAID///+YBAAAAHz///+fAAAAAAAAAAAAAAAAAAAAAAAAAACj///3BAAAAAAAAAAAAAAAAAAAAAAAAAT3//+jAAAAAAAAAAAAAAAAAHj///9UAAAAAAAAAAAAAABo/////3AAVP///3gAAAAAAAAAAAAAAAC///+/DIT3/////99YAAAAAETT//////uYFJ///98AAAAAAAAAAAAAACCT1/////////enRAAAGNf////////////zp1AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABU+////5AAAAAEq/////s0AAAAAAAAAAAAAAAAAAAADBAAAAAAAAAAYP//////////YAAAAAAAAAAMEAAAAAAAAAAAAAAAAAAAAAAAAAB4/////++rn5/Lz4hggLv/////xwAAAAAAAAAAAAAAAAAAv///vwAAAAAAn///3wAAAACf///fAAAAAACf///fAAAAAAAAAAAAAAAAACD///98AAAAVP///8/D////dAAAAHz///8gAAAAAAAAAAAAAAAAAAAAr///4wAARICAgICz///DgICAgEQAAOP//68AAAAAAAAAAAAAAAAAAAAAFP///4gAAAAAAAAsLAAAAAAAAIj///8UAAAAAAAAAAAAAAAAAETz//////ufKAAE2///////////7xAAKJ/7//////NEAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAK///9cAMOv////////////PDDj///9QAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAg////YAAAAAAAAAAAAAC///+/AAAAAAAAAAAAAAAAAAAAPPf///////////9cAABc/////////////+scAAAAAAAAAAAAAAAAAGz///8gAAAAAAAAAAAAAAAAAL///8sAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAGNf////////XGAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABjD////1xgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAM1////9ckAAAAAAAAAAAAAAAAAAAAAAAA////////wwzD////UJD///9QAAAAAGD7////vwAAAAAAAAAAAAAAAAAAYP///yAAAAAAAAAAAAAAAAAAAAAAIP///2AAAAAAAAAAAAAAGJ+/v7+/t0gAAADP///bBAAAAAAAv///7wAAAEi3o5+fq6skAAAAAAAAAAAAcP///zQAAAAAAAAAAAAAAAAAAAAAAAA0////cAAAAAAAAAAAAAAAAADL///fBAAAAAAAAAAAAABU+////3AAAATf///LAAAAAAAAAAAAAAAAv///vwAAIKf//////78wJKv//////7ssAACf///fAAAAAAAAAAAAAADT////////13QUAAAAGNf////XXLf/////////NAAAAAAAAAAAAAAAAAAAAAAAAAAAAABU+////5AAAAAEq/////M8AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAGD//////////2AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAU7////5gIAAAAAAAAAAAAMNf///9kAAAAAAAAAAAAAAAAAL///78AAAAAAJ///98AAAAAn///3wAAAAAAn///3wAAAAAAAAAAAAAAAAAI9///swAAAAjj////////8xgAAACz///3CAAAAAAAAAAAAAAAAAAAAMf//8sAAAAAAAAAACw0AAAAAAAAAADL///HAAAAAAAAAAAAAEi3o5+ft6////9IAAAAAACb//+bAAAAAABI////r7efn6O3SAAAAAAABIz7////+58kAAAARP////////////9kAAAAJJ/7////+4wEAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACI////FAAIICB0////PCAgAAB0////KAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAIP///2AAAAAAAAAAAAAAv///vwAAAAAAAAAAAAAAAAAAAADf///////////TAAAAANP///////////9IAAAAAAAAAAAAAAAAAAA8////ZAAAAAAAAAAAAAAAAAz3//+bAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAY1//////XGAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACf////5yAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABjX////vwAAAAAAAAAAAAAAAAAAAAAAAP//////qwgAKPv//+P3///PAAAAAAAAPOf//8sAAAAAAAAAAAAAAAAAAFT///80AAAAAAAAAAAAAAAAAAAAADT///9UAAAAAAAAAAAAAJ/////////zDAAA+///jAAAAAAAAGz///8cAAzz////////vwAAAAAAAAAAAED///9kAAAAAAAAAAAAAAAAAAAAAAAAZP///0AAAAAAAAAAAAAAAAAQ////jAAAAAAAAAAAADRo+////3AAAAAAjP///xAAAAAAAAAAAAAAAL///78AAAAAQM//////+/f/////21QAAAAAn///3wAAAAAAAAAAAAAA8///////84goAAAAGNf////XGBRs2////////1QAAAAAAAAAAAAAAAAAAAAAAAAAAABE+////5AAAAAAn/////M8AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABg//////////9gAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAjP///3wAAAAAAAAAAAAAAAAs+///zwAAAAAAAAAAAAAAAAC///+/AAAAAACf///fAAAAAJ///98AAAAAAJ///98AAAAAAAAAAAAAAAAAAL////cQAAAAOO//////91AAAAAQ9///vwAAAAAAAAAAAAAAAAAAAADf//+fAAAAAAAAAAAAAAAAAAAAAAAAn///3wAAAAAAAAAAAAzz////////////IAAAAAAs/////ywAAAAAIP////////////MMAAAAAGD/////zzgAAAAAAHj/////////////lwAAAAAAOM//////YAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAARP///3QAAAAAYP///yAAAAAA0///4wAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACD///9gAAAAAAAAAAAAAL///78AAAAAAAAAAAAAAAAAAAA8+///////////0wAAAADT///////////fAAAAAAAAAAAAAAAAAAAACPP//88AAAAAAAAAAAAAAABw////XAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAGNf/////1xgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAq////9cUAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAMw////8sAAAAAAAAAAAAAAAAAAAAAABT/////mAQAAACE////////UAAAAAAAAAAov8s0AAAAAAAAAAAAAAAAAABA////QAAAAAAAAAAAAAAAAAAAAABA////QAAAAAAAAAAAAACr////////+xAAAP///4gAAAAAAABo////IAAQ+////////8sAAAAAAAAAAAAE5///owAAAAAAAAAAAAAAAAAAAAAAAKP//+cEAAAAAAAAAAAAAAAEYP///1AAAAAAAAAADL///////4wAAAAAAFD///94DAAAAAAAAAAAAAC///+/AAAAAAAEZOv////////zeAgAAAAAAJ///98AAAAAAAAAAAAAAGDz/////////8dkLNf////faKv3/////////68EAAAAAAAAAAAAAAAAAAAAAAAAAAA88////5AAAAAAkP////M8AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAYP//////////YAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAZOf//98AAAAAAAAAAAAAAAAAAJT///8sAAAAAAAAAAAAAAAAv///vwAAAAAAn///3wAAAACf///fAAAAAACf///fAAAAAAAAAAAAAAAAAABs////jAAAAAAgl9PXoywAAAAAjP///2wAAAAAAAAAAAAAAAAAAAAA9///lwAAAAAAAAAAAAAAAAAAAAAAAJf///cAAAAAAAAAAAAQ+////////////yAAAAAALP////8sAAAAACD////////////7EAAAAABs/////884AAAAAAB8/////////////5sAAAAAADjP/////2wAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAATn///rGAAAAHz///8gAAAAZP///4wAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAg////YAAAAAAAAAAAAAC///+/AAAAAAAAAAAAAAAAAAAU4/////////////9cAABc////////////9zwAAAAAAAAAAAAAAAAAAACU////cAAAAAAAAAAAAAAg7///6wgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAGNf////////XGAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACTX////wwwAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAEw////+c0AAAAAAAAAAAAAAAAAAAAAAAI////qAAAAAAACNv/////zwAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAALP///5gAAAAAAAAAAAAAAAAAAAAAmP///ywAAAAAAAAAAAAAJL/Pv7/D12AAAADT///PAAAAAAAAr///8wAAAGDX39/f38s0AAAAAAAAAAAAAJv///MUAAAAAAAAAAAAAAAAAAAAABTz//+bAAAAAAAAAAAAAAAAt/////8sAAAAAAAAAIz//////5AAAAAAAAAs/////88AAAAAAAAAAAAAv///vwAAAAAAAAAQjPv///+fGAAAAAAAAACf///fAAAAAAAAAAAAAAAAADSX7//////////////f5/////////u3WAgAAAAAAAAAAAAAAAAAAAAAAAAAAAA88////5AAAAAAkP////M8AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAGD//////////2AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAEkP////+EAAAAAAAAAAAAAAAAAABE////XAAAAAAAAAAAAAAAAL///78AAAAAAJ///98AAAAAn///3wAAAAAAn///3wAAAAAAAAAAAAAAAAAACOf///tAAAAAAAAAAAAAAAAAQPv//+cIAAAAAAAAAAAAAAAAAAAAAP///5AAAAAAAAAAAAAAAAAAAAAAAACQ////CAAAAAAAAAAAAGDX39/f38f///9IAAAAAACb//+bAAAAAABI////x9/f39/XYAAAAAAACKf/////+58kAAAATP////////////9sAAAAJJ/7/////6cIAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAcP///8MMAAA0+//PAAAAPPP///cYAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAIP///2AAAAAAAAAAAAAAv///vwAAAAAAAAAAAAAAAAAEu////////////////9PT///////////////zRAAAAAAAAAAAAAAAAAAAHPP///tcAAAAAAAAAAAg1////3AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAGNf////X1////9cYAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAGNf////DDAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAEq////+coAAAAAAAAAAAAAAAAAAAAAAAAAP///4AAAAAAAABE/////1AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABD7////kAAAAAAAAAAAAAAAAAAAhP////sQAAAAAAAAAAAAAAAAAAAAAAAAAAAAjP///3wAAAAAXP///6sAAAAAAAAAAAAAAAAAAAAAAAAAAABQ////gAAAAAAAAAAAAAAAAAAAAACA////UAAAAAAAAAAAAAAAHP///8CAEAAAAAAAAAC//////8sAAAAAAAAAEIC8////HAAAAAAAAAAAAL///78AAAAAAAAAAACf///fAAAAAAAAAAAAn///3wAAAAAAAAAAAAAAAAAAAAhYu//////////XXP//////13gcAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA88////6sEAAAAkP////tUAAAAAAAAAAAAAAAAAAAAAAAAAAAMEAAAAAAAAABg//////////9gAAAAAAAAAAwQAAAAAAAAAAAAAAAAAAAAdP/////7NAAAAAAAAAAAAAAAAAAAIP///4AAAAAAAAAAAAAAAAC///+/AAAAAACf///fAAAAAJ///98AAAAAAJ///98AAAAAAAAAAAAAAAAAAABo////7ywAAAAAAAAAAAAALO////9oAAAAAAAAAAAAAAAAAAAAAAj///94AAAAAAAAAAAAAAAAAAAAAAAAYP///yAAAAAAAAAAAAAAAAAAAAAU////iAAAAAAAACwsAAAAAAAAiP///xQAAAAAAAAAAAAAAAAAWPP/////+58oAAjn///////////3GAAon/v/////81gAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAIZICAgICAYAgAAAAAAAAAAARYgICAgIBoEAAAAAAAAAAAAAAAAAAAAATP////zygAAChYDAAAZPP///+AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACD///9gAAAAAAAABFh4hN///78AAAAAAAAAAAAAAAAAgP////////////////////////////////////tUAAAAAAAAAAAAAAAAAABo/////6MoAAAAAAxw7/////coAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAGNf////XGBjX////1xgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAc5////8MMAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAEq////+coAAAAAAAAAAAAAAAAAAAAAAAAAAD///+AAAAAAAAAALP//9MAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAYPv///+AAAAAAAAAAAAAAAAAcP////tgAAAAAAAAAAAAAAAAAAAAAAAAAAAAACD3////v2xor/////84AAAAAAAAAAAAAAAAAAAAAAAAAAAADOP//+8QAAAAAAAAAAAAAAAAAAAQ7///4wwAAAAAAAAAAAAAAADP//s0AAAAAAAAAAAAjP////+MAAAAAAAAAAAAKO//twAAAAAAAAAAAAC///+/AAAAAAAAAAAAn///3wAAAAAAAAAAAJ///98AAAAAAAAAAAAAAAAAAAAAAAAcmP/////XGJT///+XOAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABI8////6sEAAAEmP////tUAAAAAAAAAAAAAAAAAAAAAAAAAABI8/tgAAAAAAAAYP//////////YAAAAAAAAEjz+2AAAAAAAAAAAAAAAAAAHPf///+kKAAAAAAAAAAAAAAAAAAAAAT///+IAAAAAAAAAAAAAAAAv///vwAAAAAAn///3wAAAACf///fAAAAAACf///fAAAAAAAAAAAAAAAAAAAAAJ/////zSAAAAAAAAAAASPP///+fAAAAAAAAAAAAAAAAAAAAAAAg////ZAAAAAAAAAAAAAAAAAAAAAAAAFj///80AAAAAAAAAAAAAAAAAAAAAM///+cIAAAAAAAAAAAAAAAACOf//88AAAAAAAAAAAAAAAAAAAAonP///////8NgbPv/////////iGDD////////nCgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAM0//////////TDAAAAAAAAAS7/////////+McAAAAAAAAAAAAAAAAAAAAJOf////7q1gsIDh00///////3xgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAg////YAAAAAAARNv///////+/AAAAAAAAAAAAAAAACPf/////////////////////////////////////9wgAAAAAAAAAAAAAAAAAAJD//////9Onn7/3////////1xgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAGNf////XGAAAGNf////XGAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACjn////wwgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAEq/////M0AAAAAAAAAAAAAAAAAAAAAAAAAAAA////gAAAAAAAAAAkv8s0AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABU+////3AAAAAAAAAAAAAAcP////tUAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAZP////////////+EAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABg////jAAAAAAAAAAAAAAAAAAAjP///2AAAAAAAAAAAAAAAAAADFgoAAAAAAAAAAAAAAy///+/DAAAAAAAAAAAAAAUOAQAAAAAAAAAAAAAv///vwAAAAAAAAAAAJ///98AAAAAAAAAAACf///fAAAAAAAAAAAAAAAAAAAAAAAAGNf/////TAjr//+/AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAM8////6sEAAAAYP////tUAAAAAAAAAAAAAAAAAAAAAAAAAAAAt///1wAAAAAAACRgYGBgYGBgYCQAAAAAAAC3///XAAAAAAAAAAAAAAAAAID///+AAAAAAAAAAAAAAAAAAAAAAAAA3///nwAAAAAAAAAAAAAAAL///78AAAAAAJ///98AAAAAn///3wAAAAAAn///3wAAAAAAAAAAAAAAAAAAAAAMz////+cQAAAAAAAADOf////PDAAAAAAAAAAAAAAAAAAAAAAAIP///3gAAAAAAAAAAAAAAAAAAAAAAABY////QAAAAAAAAAAAAAAAAAAAAABw////jAAAAAAAAAAAAAAAAIz///9wAAAAAAAAAAAAAAAAAAAAAABM2//////////////////////////////bTAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAeP///////////3gAAAAAAABY////////////lwAAAAAAAAAAAAAAAAAAAAAo5//////////////////////XGAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAPGyEiP///2AAAAAAVPv/////////xwAAAAAAAAAAAAAAAACv/////////////////////////////////////68AAAAAAAAAAAAAAAAAAAAAgPv///////////////f////XGAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAGNf////XGAAAAAAY1////9cYAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAKOf///+rBAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAEq/////M8AAAAAAAAAAAAAAAAAAAAAAAAAAAAAP///4AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAFT/////cAAAAAAAAAAAcP////9wAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABo+/////////+EAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABNv///swAAAAAAAAAAAAAAAAMPv//9sEAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAADQ0AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAL///9cQAAAAAAAAAACf///fAAAAAAAAAAAIv///3wAAAAAAAAAAAAAAAAAAAAAAGNf//////59U////YAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAEPv//6sEAAAAAGz///tUAAAAAAAAAAAAAAAAAAAAAAAAAAAAAL///8MAAAAAAAAAAAAAAAAAAAAAAAAAAAAAo///3wAAAAAAAAAAAAAAAAC////nBAAAAAAAAAAAAAAAAAAAAAAAAN///58AAAAAAAAAAAAAAAC///+/AAAAAACf///fAAAAAJ///98AAAAAAJ///98AAAAAAAAAAAAAAAAAAAAAAAyv////lAAAAAAAAJT///+vDAAAAAAAAAAAAAAAAAAAAAAAACD///9gAAAAAAAAAAAAAAAAAAAAAAAAQP///0AAAAAAAAAAAAAAAAAAAAAACOf///9UAAAAAAAAAAAAAFT////nCAAAAAAAAAAAAAAAAAAAAAAAAABU3////////////////////////99UAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAJ////////////+fAAAAAAAAgP///////////78AAAAAAAAAAAAAAAAAAAAAABiz//////////////eA3////9cYAAAAAAAAAAAAAAAAAAAAAAAAAAAYs/////////9gAAAAAOv//////////9MAAAAAAAAAAAAAAAAATP////////////////////////////////////9MAAAAAAAAAAAAAAAAAAAAAAA4x///////////63Ao1////9cYAAAAAAAAAAAAAAAAAAAAAAAAAAAAGNf////XGAAAAAAAABjX////1xgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAo5////6sEAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAEq/////M8AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAD///+AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAcP////9wAAAAAAAAVP////9wAAAAAAAAAAAAAAAAAAAAAAAAAAAAACCTdAQAACif7///86s4AAAEdJMgAAAAAAAAAAAAAAAAAAAAAAAAAABk////1wwAAAAAAAAAAAAADNf///9kAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAC/////72wEAAAAAAAAn///3wAAAAAAAABc4////98AAAAAAAAAAAAAAAAAAAAAGNf////////3v///8wwAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABg16MIAAAAAAAIo9dgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAC///+/AAAAAAAAAAAAAAAAAAAAAAAAAAAAAJ///98AAAAAAAAAAAAAAAAA2///twAAAAAAAAAAAAAAAAAAAAAAAADL//+7AAAAAAAAAAAAAAAAv///vwAAAAAAn///3wAAAACf///fAAAAAACf///fAAAAAAAAAAAAAAAAAAAAAAAAEOf///9AAAAAADj7///rEAAAAAAAAAAAAAAAAAAAAAAAAAAg////YAAAAAAAAAAAAAAAAAAAAAAAAED///9AAAAAAAAAAAAAAAAAAAAAAABQ/////4wIAAAAAAAACIz/////UAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAgo+v////////////////royAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACf///fAAAA3///nwAAAAAAAID///8AAAC///+/AAAAAAAAAAAAAAAAAAAAAAAAAECv9///////44wYABjX////1xgAAAAAAAAAAAAAAAAAAAAAAAAc5///////////aAAAABj//////////+tIAAAAAAAAAAAAAAAAAADL///////////////////////////////////LAAAAAAAAAAAAAAAAAAAAAAAAAAA4iLff38ubXAgAABjX////1xgAAAAAAAAAAAAAAAAAAAAAAAAAGNf////XGAAAAAAAAAAAGNf////XGAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAADDz////qwQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAp/////M8AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA////gAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABw/////3AAAAAAVPv///9wAAAAAAAAAAAAAAAAAAAAAAAAAAAAABjb//90AAAAAAAcIAAAAAAAdP//2xgAAAAAAAAAAAAAAAAAAAAAAAAAAL////+7BAAAAAAAAAAABLv///+/AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAcP//////00QAAAAAAJ///98AAAAAADTD//////+QAAAAAAAAAAAAAAAAAAAAGNf////XbP///////58AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAv///vwAAAAAAAAAAAAAAAAAAAAAAAAAAAACf///fAAAAAAAAAAAAAAAAAN///6sAAAAAAAAAAAAAAAAAAAAAAAAAv///vwAAAAAAAAAAAAAAAL///78AAAAAAJ///98AAAAAn///3wAAAAAAn///3wAAAAAAAAAAAAAAAAAAAAAAAABU////2wgAAATT////WAAAAAAAAAAAAAAAAAAAAAAAAAAAIP///2AAAAAAAAAAAAAAAAAAAAAAAABE////OAAAAAAAAAAAAAAAAAAAAAAAAIj/////54hIICBIiOf/////iAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAANHyI08fj68fTiHw0AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAn///3wAAAN///58AAAAAAACA////AAAAv///vwAAAAAAAAAAAAAAAAAAAAAAAAAAAAg4XGBQKAAAAAAAGNf////XGAAAAAAAAAAAAAAAAAAAAAAAm////////////3QAAAAAz////////7sEAAAAAAAAAAAAAAAAAAAAQP//////////////////////////////////QAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAGNf////XGAAAAAAAAAAAAAAAAAAAAAAAGNf////XGAAAAAAAAAAAAAAY1////9cYAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAPPP///+rAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAkP////M8AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAP///4AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAHD/////aAAAVPv///+AAAAAAAAAAAAAAAAAAAAAAAAAAAAAABjX////kwAAAAAAAAAAAAAAAJP////XGAAAAAAAAAAAAAAAAAAAAAAAAAAg5////6AEAAAAAAAABKD////nIAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABAu///////syQAAACf///fAAAAGJ///////8tQAAAAAAAAAAAAAAAAAAAAGNf////XGATn//////9AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAL///78AAAAAAAAAAAAAAAAAAAAAAAAAAAAAn///3wAAAAAAAAAAAAAAAADf//+/AAAAAAAAAAAAAAAAAAAAAAAAALP//9MAAAAAAAAAAAAAAAC///+/AAAABETP///vSAQAAJ///98AAAAERM///98AAAAAAAAAAAAAAAAAAAAAAAAAAKv///+MAAB4////swAAAAAAAAAAAAAAAAAAAAAAAAAAACD///9gAAAAAAAAAAAAAAAAAAAAAAAAYP///yAAAAAAAAAAAAAAAAAAAAAAAAAAiP//////////////////iAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAJ///98AAADf//+fAAAAAAAAgP///wAAAL///78AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAY1////9cYAAAAAAAAAAAAAAAAAAAAALv//////////8MQAAAAACjD////43AEAAAAAAAAAAAAAAAAAAAAAACI////+8PX////////////////////////iAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAY1////9cYAAAAAAAAAAAAAAAAAAAAINv////XGAAAAAAAAAAAAAAAABjX////2yAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA88////5AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAkP////M8AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAD///+AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAcP////tUSPv///+QAAAAAAAAAAAAAAAAAAAAAAAAAAAAABzX////2yAAAAAAAAwQAAAAAAAg2////9ccAAAAAAAAAAAAAAAAAAAAAAAAADD7////qwwAAAAADKv////7MAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABM2//////3iBAAn///3wAIeO//////52AAAAAAAAAAAAAAAAAAAAAAGNf////XGAAAjP/////fAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAC///+/AAAAAAAAAAAAAAAAAAAAAAAAAAAAAJ///98AAAAAAAAAAAAAAAAAw///2wAAAAAAAAAAAAAAAAAAAAAAAACf///fAAAAAAAAAAAAAAAAv///vwREm+v////////jiCif///fBESb6//////fAAAAAAAAAAAAAAAAAAAAAAAAAAAY7///+zQk9///8yAAAAAAAAAAAAAAAAAAAAAAAAAAAAAg////YAAAAAAAAAAAAAAAAAAAAAAAAGD///8gAAAAAAAAAAAAAAAAAAAAAAAAAABQ5//////////////nUAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACf///3v7+/9///nwAAAAAAAID///+/v7/v//+/AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABjX////1xgAAAAAAAAAAAAAAAAAAACE////////5yQAAAAAAAAAABQ0KAAAAAAAAAAAAAAAAAAAAAAAAAAABK+zZBQACNv////////////3eEhsjK/TrwQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABjX////1xgAAAAAAAAAAAAAAAAAAJP////XGAAAAAAAAAAAAAAAAAAAGNf///+TAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAADzz////mAQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAEmP////tMAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA////sGBgYGBgYGBgYGBgYGBgYGBgYGBgYGR4HAAAAAAAAAAAAAAAAAAAAAAAAAAAAABw////+/P///+QAAAAAAAAAAAAAAAAAAAAAAAAAAAAAATf////1xgAAAAAAEjz+2AAAAAAABjX////3wQAAAAAAAAAAAAAAAAAAAAAAAAASPv////XIAAAINf////7SAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAh47//////nZJ///99Q2//////3iBAAAAAAAAAAAAAAAAAAAAAAHNf////XGAAAACj/////gAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAEYHBgYGBgYGBgYGBgYGBgYGBgYGBgYGBgbGwIAAAAAAAAAAAAAAAAv///vwAAAAAAAAAAAAAAAAAAAAAAAAAAAACf///fAAAAAAAAAAAAAAAAAJf///+/v7+/v7+/v7+/v7+/v7+/v7+/5///5wAAAAAAAAAAAAAAAL///+/r////////////////9///9+v/////////owAAAAAAAAAAAAAAAAAAAAAAAAAAAGD////Pv////3AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAIP///9+faDAAAAAAAAAAAAAAAAAwaJ/f////IAAAAAAAAAAAAAAAAAAAAAAAAAAAAAhwz////////89wCAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAiP///////////4gAAAAAAABo////////////pwAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAGNf////XGAAAAAAAAAAAAAAAAAAADJ/z///3mxgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABw////////////twAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAGNf////XGAAAAAAAAAAAAAAAAAB0///bGAAAAAAAAAAAAAAAAAAAAAAY2///dAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAASPv///9gAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAYP////tUAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABP///////////////////////////////////98EAAAAAAAAAAAAAAAAAAAAAAAAAAAAAIz///////+QAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAY////1xgAAAAAAAC3///XAAAAAAAAGNf///8YAAAAAAAAAAAAAAAAAAAAAAAAAABg8////+9gWO/////zYAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABib///////7//////////+vJAAAAAAAAAAAAAAAAAAAAAAABN/////XGAAAAAAAw////yAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAhP//////////////////////////////////owAAAAAAAAAAAAAAAL///++/v7+/v7+3SAAAAAAAAEi3v7+/v7+/5///3wAAAAAAAAAAAAAAAABg//////////////////////////////////8AAAAAAAAAAAAAAAC////////////jlJvz/////////////////+OUbAgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAu////////8sEAAAAAAAAAAAAAAAAAAAAAAAAAAAAABj//////////+ffw7+/v7/D3+f//////////xgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAUr///xxQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACDz/////////+8gAAAAAAAAEOP/////////+zQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAY1////9ckAAAAAAAAAAAAAAAAAAAACCw4CAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAEPP//////////3wAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAY1////9ccAAAAAAAAAAAAAAAABHSTIAAAAAAAAAAAAAAAAAAAAAAAACCTdAQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABU+///bAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAGz///tUAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABj/////////////////////////////////////GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAkP////+rBAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAJv/3xwAAAAAAAAAo///3wAAAAAAAAAc3/+bAAAAAAAAAAAAAAAAAAAAAAAAAAAAADjv///////////vOAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAADTD/////////////9NEAAAAAAAAAAAAAAAAAAAAAAAAABj////XGAAAAAAAAFD//68AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAALf//////////////////////////////////9cAAAAAAAAAAAAAAAC///////////////MMAAAAAAzz/////////////98AAAAAAAAAAAAAAAAAGPv////////////////////////////////rAAAAAAAAAAAAAAAAv///////45A8AAAACFy7///////////jkDwAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACDz//////swAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAm////////////////////////////////5sAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAALf//98AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAKKO/v7+/v58kAAAAAAAAAAAcl7+/v7+/pzQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABjX////vwAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACX//////////9EAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABjX////3wQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAGDXowgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAIo9dgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAm///////////////////////////////////mwAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACY//+zBAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAGAQAAAAAAAAAAJ///98AAAAAAAAAAAQYAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAHMP////////DHAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAFjj////////72gEAAAAAAAAAAAAAAAAAAAAAAAAAAAAm//fHAAAAAAAAAAANFQEAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABI8/////////////////////////////////tgAAAAAAAAAAAAAAAAq//////////////7EAAAAAAQ+//////////////LAAAAAAAAAAAAAAAAAABg18O/v7+/v7+/v7+/v7+/v7+/v7+/v8fTSAAAAAAAAAAAAAAAAIT//+OQPAAAAAAAAAAAABx82///45A8AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAbP////+MAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAYYNPv/////////////////////+/TYBgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACf///fAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAGNf//8sAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAALP/////////7DAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAGNf///8YAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAYICAgICAgICAgICAgICAgICAgICAgICAgGAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABGBsCAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACf///fAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAMhO////uIDAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACID3///7lBAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAYBAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAwgICAgICAgICAgICAgICAgICAgICAgICAQAAAAAAAAAAAAAAAAACS/z7+/v7+/v8PXYAAAAAAAAGDXw7+/v7+/v8vLNAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAEYGwIAAAAAAAAAAAAAAAAAARgbAgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAATH///fCAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAADR8YIS3o5/Dy5+jt4RgfDQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAn///3wAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAkv8s0AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA4aIyfn4xoOAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAc3/+bAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAq///3wAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAov8s4AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAKL/LOAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAJL/LNAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAKP//98AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAQYAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAKv//8sAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAC3///XAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAkv8s0AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAASPP7YAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAMEAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAMf//xEAj///DjP//2oAAAAAABn/9AIAAALz/xoAAAAAAAAAAOiAAAAAAAAAAAAmsvD0w0AAAAAAAAAAj/+RAAAAAAAAAF7H8vPJYQAAAAAAAACP//8OAAAABdz/ogDC/70AAAAAAAAAAKv/KQAAAAAAAAAAJP//LAAAAAAAAJP//yAADSgoKCgoKCgRAACO9MEPAAAAAAAAAHuAKwAAAAAgld347L9eAQAAAAAAABGt////CAAAAAFbuun44J8yAAAAAAAAAFOw5fnpu1wBAAAAAAAAAAAAAHX///8sAAAAAAr///////////+oAAAAAAAPgdT38c56DAAAAPD/////////////pAAAAABTsuf56bhcAgAAAAAAAVi35fnlqTwAAAAAAI70wQ8AAFDp4DkAAAAAAAAAAAAAAAcXABIoKCgoKCgoKCgoEwAWCAAAAAAAAAAAAAAAAAABXr7t992VIQAAAAAAAAAAADOGwef39uHCeykAAAAAAAAAAAAAAAAAX////0cAAAAAAAAAEP////////vnt1oAAAAAAAAAACeP0/X34KpUAQAAAAAQ////////9tqjSgEAAAAAEP/////////////sABD/////////////zAAAAAAAKZHU9fbfqVQBAAAAABD//5wAAAAAAAAAAMD/8AAQ//+cAAAAAAAAAAAAyP/gABD//5wAAAAAAAAn6v/9VAAQ//+cAAAAAAAAAAAAEP////oWAAAAAAAAAAAt/////AAQ////VgAAAAAAAAB8//84AAAAAAAljdH0+uSuUwIAAAAAABD////////33qdCAAAAAAAAAAAljdH0+uSvVQIAAAAAABD////////44a5SAAAAAAAAAEGh3vby15MsAAAAAPD///////////////+cABD//5wAAAAAAAAAANj/1AA5//+pAAAAAAAAAAAApf//PABF//+IAAAAAAAAj///oQAAAAAAAH3//1MAAJD//4oAAAAAAAAAmv//bQAAIvb/7hUAAAAAAAAASP//yQIAnP//////////////6AAVKCgoKBMAO4BsAAAAAAAAABkoKCgoDwAAAAAAU4B/CwAAAAAoKCgoKCgoKCgoKAQABsj/uQAAAAAAADai4Pnrx3IIAABE//9QAAAAAAAAAAAAAAAABGLB6fnfmycAAAAAAAAAAAAAAAB4//8cAAAABmXF6/XVhxcAAAAAAAAAABNceWo0AAAAEoTY9+iaFGD//yQARP//TAAAAAAAAAAAAC3d5DsAAAAw3uI5AET//1AAAAAAAAAAAAAARP//UABE//8yL7Pw6poOABaQ4PfZeQQAAET//zQipOj41XQDAAAAAAAAAADD//8NAIT//wMo//9fAAAAAABM/8UAAAAo/+kAAAAAAAAAAADogAAAAAAAAAAS5//////4KgAAAAAARP7UCAAAAAAAAIz///////+NAAAAAAAAhP//AwAAAGv//zgATf//RgAAAAASAACf/x4ACwcAAAAAACT//ywAAAAAAAC5/9oAAFT/////////cAAK////UgAAAAAAAC///yEAAABL9f///////7UHAAAAADvh/////wgAAAe3/////////G8AAAAADLv/////////uQcAAAAAAAAAACH1////LAAAAAAn////////////qAAAAAAg3////////+ElAADw/////////////6QAAAi0/////////8IOAAAAD7v/////////hgAAAAr///9SAAC+//+eAAAAAAAAAAAAC3HlXAB4/////////////3wAWOdzCwAAAAAAAAAAAAAFs/////////VFAAAAAAAAK7/////////////+pBsAAAAAAAAAAAAAAL3///+mAAAAAAAAABD/////////////rgIAAAAAAHf8/////////8whAAAAEP////////////+7FgAAABD/////////////7AAQ/////////////8wAAAAAeP3/////////zCQAAAAQ//+cAAAAAAAAAADA//AAEP//nAAAAAAAAAAAAMj/4AAQ//+cAAAAAAAc4f//ZgAAEP//nAAAAAAAAAAAABD/////dQAAAAAAAAAAkP////wAEP///+kTAAAAAAAAfP//OAAAAAB1/P/////////BGAAAAAAQ/////////////5IAAAAAAAB1/P/////////EGgAAAAAQ/////////////7EFAAAABaP//////////HwAAADw////////////////nAAQ//+cAAAAAAAAAADY/9QAANn/9g4AAAAAAAAACvT/3gEAB/X/ywAAAAAAANP//+QAAAAAAAC///wQAAAI1f/9OgAAAAAATP//uQEAAAB4//+eAAAAAAAABtn//DAAAJz//////////////98AiP////98AEL//BEAAAAAAACk/////2AAAAAAD/H//3EAAAAA//////////////8cAAAe7P9FAAAAAHT9////////ygkARP//UAAAAAAAAAAAAAAAEsD////////3SQAAAAAAAAAAAAAAeP//HAAAE8P////////sPgAAAAAAAFDy////lQAAItz//////9Rq//8kAET//0wAAAAAAAAAAACH//+eAAAAi///mgBE//9QAAAAAAAAAAAAAET//1AARP//ZfL/////txrg//////+qAABE//9X6///////qAAAAAAAAAAAv///CQB5//gAHf//VAAAAAAAfv+UAAAAWv+4AAAAAAAAAAAB6YAAAAAAAAAAZP/YQDa+/4gAAAAAEuX5LwAAAAAAACT+/8pDOrv//SAAAAAAAHn/+AAAAAHa/84AAALl/7QAAAAO6JcNk/8SRN91AAAAAAAk//8sAAAAAAAA3/+UAABU/////////3AAAJH1wxAAAAAAAAB1/9sAAAAo9//wbjJFtv//mwAAAHj8/+3W//8IAACV//+ySTNj3//+RAAAAKj//7JPMEy7//+OAAAAAAAAAAC4/////ywAAAAARP//UygoKCgoKBoAAAAM4P/zeTU8ivz/2QYAJSgoKCgoKCh4//97AACP///CUDBLt///owAAALL//7pNMFnS//9nAAAAkfXDEAAAUurhOwAAAAAAAAAPeuv//1wAeP////////////98AFj//+x8DwAAAAAAAAAAef//wEk1evf/7QwAAAAAVvj//8h3RzAtP2u3/v/mNAAAAAAAAAAAABz9/7j/9g4AAAAAAAAQ//+rKCgoMl3Y//9pAAAAAJb//+R5QDRZvP//5BsAABD//6soKCk6aMT//+MWAAAQ//+rKCgoKCgoKCQAEP//qygoKCgoKCgfAAAAlv//43c/NFe5///oIgAAEP//nAAAAAAAAAAAwP/wABD//5wAAAAAAAAAAADI/+AAEP//nAAAAAAU1///eQAAABD//5wAAAAAAAAAAAAQ///8/9gAAAAAAAAABuv//P/8ABD/////owAAAAAAAHz//zgAAACV///keUAzWLr//+QXAAAAEP//qygoKDNn4P//ZwAAAACV///8sntukun//+YYAAAAEP//qygoKDFd0P//hwAAAJP//8daMztx4v//XgAAJSgoKCiU//9QKCgoKBgAEP//nAAAAAAAAAAA2P/UAAB6//9hAAAAAAAAAFj//4EAAAC2//0QAAAAABf/////JwAAAAAI+P/EAAAAADH6/9oKAAAAFej/7RoAAAAABNL//jgAAAAAAHn//4wAAAAYKCgoKCgoKCiW//9WAIj/////fAAG9f9UAAAAAAAApP////9gAAAAAHr/2P/kBgAAAP//////////////HAAAAEj+zwIAAEH//91hMkCs//98AET//1AAAAAAAAAAAAAAALD//6pEM2rp//giAAAAAAAAAAAAAHj//xwAALP/+oxCNWnm/+sZAAAAABDy//y7tEAAAsb//6pCMG7v6///JABE//9MAAAAAAAAAAAALd7kOwAAADDf4zkARP//UAAAAAAAAAAAAABE//9QAET//+mmQD2r///M6GIyXOL//zkARP//4cdQNGjs//9EAAAAAAAAALv//wUAbv/tABL//0kAAAAAAK//ZAAAAIv/iAAAAAAAAFW78v/85a1EAAAAAHv/iwAAY/+fAAAAAKz/cwAAAAAAAABc//8mAAAb//9OAAAAAABu/+0AAABA//9lAAAAiv/9GQAANeL/4r//ov/9lgAAAAAAJP//LAAAAAAABv3/TQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAu/+VAAAAtP/7OAAAAAG2//4xAADk/7oboP//CAAT+P+2AAAAAB3v/7gAABv//6QAAAAABM7/8gEAAAAAAABb//+z//8sAAAAAGH//xgAAAAAAAAAAAAAgv/6OAAAAABx//9eAAAAAAAAAAAC1f/tDgAA7v/VBgAAAALD//0IADv//6UBAAAACc3/6woAAAAAAAAAAAAAAAAAAAAAABOD8P///rQkAAAAAAAAAAAAAAAAAAAisv7///CEEwAAAAAAAN3/3QgAAABw//9XAAAASv3/50QAAAAAAAAAADXe/+4hAAAAAAAAAAB4//Yo//9lAAAAAAAAEP//nAAAAAAAGfX/vwAAAFT//8IRAAAAAABu//+rAAAQ//+cAAAAAAAAbv//tgAAEP//nAAAAAAAAAAAABD//5wAAAAAAAAAAAAAUv//vxAAAAAAAHH//70AABD//5wAAAAAAAAAAMD/8AAQ//+cAAAAAAAAAAAAyP/gABD//5wAAAAMyv//jQAAAAAQ//+cAAAAAAAAAAAAEP//w///PQAAAAAAAFT//8P//AAQ///e//9JAAAAAAB8//84AABU///AEQAAAAAAa///twEAABD//5wAAAAAACD1/90BAABU///dLQAAAAAHnP//uQEAABD//5wAAAAAABDk//AHABP7/8IEAAAAABrr/9QAAAAAAAAAgP//MAAAAAAAABD//5wAAAAAAAAAANj/1AAAHf3/vAAAAAAAAACy//8kAAAAb///UAAAAABb//Po/2oAAAAAQ///fQAAAAAAev//kQAAAK3//1QAAAAAAAA5/v/OAgAAABz0/+ELAAAAAAAAAAAAAAA//P+jAACI//QAAAAAALb/mgAAAAAAAAAAGP//YAAAAAnp/zrH/2QAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA1jL8YAAAAA93/yABE//9QAAAAAAAAAAAAAEH//54AAAAALvz/hAAAAAAAAAAAAAB4//8cAEP//1cAAAAAJ/b/gQAAAAA///9zAAAAAEv//6EAAAAAQ////yQARP//TAAAAAAAAAAAAAAAAAAAAAAAAAAAAET//1AAAAAAAAAAAAAARP//UABE//+2AAAAA9T//0QAAABA//97AET//9MFAAAASP//kAAAAAAAAAC3//8BAGP/4gAH//8+AABd////////////////4AAACbX//////////5IAAABl/9c+Nr7/iQAAAGH/vAEAAAAAAAAAUv//EgAAJP//MAAAAAAAY//iAAAAk//9FAAAADr//2oAAAAHbOb///6sKwAAxP/////////////IACr/+gwAAAAAAAAAAAAAAAAAAAAAAAAAAAAACff/TgAAGv3/pAAAAAAAKf//lQAA228BAKD//wgAQP//VgAAAAAAsP/nAAAZaGgkAAAAAACS//8NAAAAAAAS6f+uYP//LAAAAAB+//oBAAAAAAAAAAAABPD/mAAAAAAACG9wQAAAAAAAAAAAW///dwAAA/v/nQAAAAAAhv//FgCI//8fAAAAAABJ//9XAAAAAAAAAAAAAAAAAAAAGIz0///4nSkAAAAAAAAAAAAAAAAAAAAAAAAnmff///SNGQAAAAGeoGUAAAAAM///cwAAE+z/0xkAAAAAAAAAAAAAEtD/ygEAAAAAAAAA1f+xAND/xAAAAAAAABD//5wAAAAAAADR/9AAAATi/+wWAAAAAAAAALH//hkAEP//nAAAAAAAAACX//86ABD//5wAAAAAAAAAAAAQ//+cAAAAAAAAAAAAA+D/6xQAAAAAAAAAtP//KgAQ//+cAAAAAAAAAADA//AAEP//nAAAAAAAAAAAAMj/4AAQ//+cAAAHvP//oAEAAAAAEP//nAAAAAAAAAAAABD//4D0/6EAAAAAAAC3/9mh//wAEP//htn/4Q0AAAAAfP//OAAE4v/rFQAAAAAAAACc//9KAAAQ//+cAAAAAAAAov//HgAE4v/2JQAAAAAAAAC2//9MAAAQ//+cAAAAAAAAlP//KAA8//9yAAAAAAAAW4iEAAAAAAAAAID//zAAAAAAAAAQ//+cAAAAAAAAAADY/9QAAAC7//0aAAAAAAAR+f/FAAAAACf//5IAAAAAn//Etv+tAAAAAIX//zUAAAAAAAPF//45AFT//6EAAAAAAAAAAJf//2oAAACp//9NAAAAAAAAAAAAAAAS5P/hDwAAiP/0AAAAAABv/+AAAAAAAAAAABj//2AAAABs/8gAVf/bAwAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAADF/+AARP//UCGq7fXTeAsAAACa//4ZAAAAAABBHgAAAAAWidr355cSeP//HACa/94AAAAAAACv/9EAAAAASP//TAAAAACd//8cAAAAAADH//8kAET//0wjpen41nUDAAAAAAAAAAAAAAAAAABE//9QAAAABrn//loAAET//1AARP//ZAAAAACg//kDAAAAB///kQBE//9yAAAAAAH2/60AAAAAAAAAs//9AABY/9cAAPz/MwAAhf///////////////7kAAJ7//8RY7Jtp4P//aAAAFOv/////+CsAACLy7hsAAAAAAAAAABD1/20ADb7/vQAAAAAAAFj/1wAAAN3/xgAAAAAC7P+1AAAAAVLV///5khgAAMT/////////////yABQ/8EAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAEj/+g0AAFz//08AAAAAAADT/9oAAB4AAACg//8IAAogIAcAAAAAALX/4QAAAAAAAAAAAAACyf/gAAAAAAAAnv/yG2D//ywAAAAAmv/eAAEcGAEAAAAAADv//z0AAA0fBgAAAAAAAAAAAAAAA9r/6QsAAADI/9gIAAAAA8f/3QAAo//3AAAAAAAAIf//lgAAAAAAAAAAAAAAAAAelff//+2FFwAAAAAAEigoKCgoKCgoKCgTAAAAAAAVgev///eVHgAAAAAAAAAAAGP//1kAAIv/+S0AAAAACCAJAAAAAAAq9v9PAAAAAAAAM///YQB9//8kAAAAAAAQ//+cAAAAAAAZ9/+jAABD//+CAAAAAAAAAAAygIAoABD//5wAAAAAAAAAHf3/lQAQ//+cAAAAAAAAAAAAEP//nAAAAAAAAAAAAEL//4AAAAAAAAAAABc8PBYAEP//nAAAAAAAAAAAwP/wABD//5wAAAAAAAAAAADI/+AAEP//mwABq///sQQAAAAAABD//5wAAAAAAAAAAAAQ//99q//1DwAAAAAb/f+Ep//8ABD//4xM//+VAAAAAHz//zgAQ///gAAAAAAAAAAAHf//qAAAEP//nAAAAAAAAIL//zQAQ///jAAAAAAAAAAAKP//qgAAEP//nAAAAAAAAIn//y4AMv//rwEAAAAAAAAAAAAAAAAAAACA//8wAAAAAAAAEP//nAAAAAAAAAAA2P/UAAAAXP//dAAAAAAAZf//ZwAAAAAA4P/VAAAAAOL/jYH/7gIAAADH/+sCAAAAAAAAI/P/zArj/98OAAAAAAAAAAAP5//uFABA//+uAAAAAAAAAAAAAAAAqv/9QAAAAIj/9AAAAAAAKf//JwAAAAAAAAAY//9gAAAE4P9VAAPf/1cAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABDtmiqnX///kAET//2fn///////OFQAAxf/YAAAAAAAAAAAAAAAp4v//////zH7//xwAxf/////////////uAADE/////////zwAxf/dAAAAAAAAjf//JABE//9t7P//////rAAARP//UAAAAEj//1AARP//UAAAA67//2sAAABE//9QAET//1AAAAAAnP/wAAAAAAD//5QARP//UgAAAAAA4P+0AAAAAAAAAK//+QAATf/NAADx/ykAABgoUv/mKCgoNP/+LigZABf8/8ECAOiAABfo/9gAAAAqtfH1wz4AAAPH/1UAAAAAAAAAAAAAcv/0UdP/zBQAAAAAAABN/80AABn//4oAAAAAALP/7wEALc3/7cj/tv/1gQAeKCgoRv//TSgoKB8Adf97AAAAAAAAAAAAAAAAAAAAAAAAAAAAAACO/8IAAACJ//8dAAAAAAAAov/+CQAAAAAAoP//CAAAAAAAAAAAABr2/6AAAAAAAAAAAAkzrv/+VwAAAAAAQP//bgBg//8sAAAAALf/xn3p///vkA8AAAB3//4KRcj///yyLwAAAAAAAAAAAGH//3AAAAAAO/X/xlIwTbv/+ksAAJD//xsAAAAAAEz//7cAAAAAAAAAAAAAAAAA+v//3W0LAAAAAAAAAHj/////////////fAAAAAAAAAAJaNn///oAAAAAAAAAADzt/+8NAAXu/4wAAAAqtf7/+Jpm3IkAAJv/tQAAAAAAAJH/+xMAJ///gwAAAAAAEP//nAAAAA5H1P/rIgAAff//MgAAAAAAAAAAAAAAAAAQ//+cAAAAAAAAAADS/9EAEP//nAAAAAAAAAAAABD//5wAAAAAAAAAAAB9//8xAAAAAAAAAAAAAAAAABD//5wAAAAAAAAAAMD/8AAQ//+cAAAAAAAAAAAAyP/gABD//5kAjP//wAgAAAAAAAAQ//+cAAAAAAAAAAAAEP//g1X//2kAAAAAe///Lqr//AAQ//+XALb//jwAAAB8//84AH3//zEAAAAAAAAAAADO/+QAABD//5wAAAAAAACk//8eAH3//zcAAAAAAAAAAADT/+UAABD//5wAAAAAAATQ//sNAALZ///GRgQAAAAAAAAAAAAAAAAAgP//MAAAAAAAABD//5wAAAAAAAAAANj/1AAAAAry/88AAAAAAL7/+BAAAAAAAJn//xgAACf//09E//80AAAN+/+mAAAAAAAAAABl///D//09AAAAAAAAAAAAAFb//5QBzv/yHAAAAAAAAAAAAAAAXf//iwAAAACI//QAAAAAAADi/20AAAAAAAAAGP//YAAAXv/fAwAAcP/QAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAFg+r/////4uX/5ABE///u3l0vSr7//60AANn/xQAAAAAAAAAAAAAF0P//pEEwbe7u//8cANn//////////////wMAxP////////88ANn/yQAAAAAAAHT//yQARP//78dQNGjs//9IAET//1AAAABI//9QAET//1AAAaH//30AAAAARP//UABE//9QAAAAAJz/8AAAAAAA//+UAET//1AAAAAAAOD/tAAAAAAAAACr//UAAAAAAAAAAAAAAAAAAFr/uQAAADf/3QAAAAA+//9wAADogAAAVoSBAAAAAAAAAAAAAAB//6AAAAAAAAAAAAAAAAHB///+lAkAAAAAAAAAAAAAAABN//9VAAAAAAB9//8lABbwrhiS/xFa7IQAAAAAACT//ywAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA1P98AAAAnv//AwAAAAAAAIf//xwAAAAAAKD//wgAAAAAAAAAAAO6//kpAAAAAAAAQP/////HSgAAAAAAB9n/ywIAYP//LAAAAADU///////////cGQAAjv/xX/7///////dMAAAAAAAAAAXe/+QIAAAAAAAus///////wDgAAABS//+dAAAAAAzQ///IAAAAAAAAAAAAAAAAAP///6IqAAAAAAAAAAB4/////////////3wAAAAAAAAAACif////AAAAAAAAAGz4//lKAABA//8wAAAw8P//////8/+gAAA///UHAAAAAATp/7YAAADN/+ABAAAAABD///////////uOGQAAAJ7//w8AAAAAAAAAAAAAAAAAEP//nAAAAAAAAAAArP/qABD/////////////WAAQ//+rKCgoKCgoKAAAnv//DgAAAAAAAAAAAAAAAAAQ//////////////////AAEP//nAAAAAAAAAAAAMj/4AAQ//+XX////iEAAAAAAAAAEP//nAAAAAAAAAAAABD//4YI8P/NAAAAAdz/1QCs//wAEP//oAAi9v/YCAAAfP//OACe//8PAAAAAAAAAAAArP//BgAQ//+cAAAAAAAh9//dAQCe//8QAAAAAAAAAAAArf//BgAQ//+cAAAACDGp//+mAAAALuD////vsm0dAAAAAAAAAAAAAID//zAAAAAAAAAQ//+cAAAAAAAAAADY/9QAAAAAnf//KwAAABr9/6sAAAAAAABR//9aAABr//wRCff/dwAAS///XwAAAAAAAAAAALP///+HAAAAAAAAAAAAAAAAtv/5a///bwAAAAAAAAAAAAAAHvD/0gcAAAAAiP/0AAAAAAAAnf+zAAAAAAAAABj//2AAAdX/cQAAAA3w/0sAAAAAAAAAAAAAAAAAAAAAAAAAAAAAjf//tl8yDwCs/+QARP//9h0AAAAEwP//LADG/9cAAAAAAAAAAAAAVf//mQAAAAA/////HADH/9QoKCgoKCgoKCgAAB4oZP//aCgoCQDM/+EAAAAAAACJ//8kAET//9MFAAAASP//lABE//9QAAAASP//UABE//9QAJT//5AAAAAAAET//1AARP//UAAAAACc//AAAAAAAP//lABE//9QAAAAAADg/7QAAAAAAAAAp//xAAAAAAAAAAAAAAAAAACE/40AAABj/7EAAAAAMP//qwEA6IAAAAAAAAAAAAAAAAAAAAA4+94NAAADHREAAAAAAAKA/v//+kIAAAAAAAAAAAAAAAAAcv//MAAAAAAAVf//TQAAIgAAnv8dABYMAAAAAAAk//8sAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAGv//NQAAAKj/+gAAAAAAAAB///8oAAAAAACg//8IAAAAAAAAAACb//9xAAAAAAAAAED/////z3cEAAAAAIT//DEAAGD//ywAAAAAotLaYhkHMa3//7sAAKH/+vfPQwoaevr/8BgAAAAAAABn//9pAAAAAAANnvr///////ypEgAABNL//7FHMF3X++7/xAAAAAAAAAAAAAAAAABW0P///rVBAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAQLP+///QVgAAAAAAAJn//9UyAAAAdf/hAAAA0P/QOgsijf//oAAAD///JgAAAABM//9aAAAAbf//QQAAAAAQ////////////8IgFAACp//0AAAAAAAAAAAAAAAAAABD//5wAAAAAAAAAAKD//AAQ/////////////1gAEP////////////8EAKf//QAAAAAAVP///////5AAEP/////////////////wABD//5wAAAAAAAAAAADI/+AAEP//wPX///+wAAAAAAAAABD//5wAAAAAAAAAAAAQ//+IAJf//zEAAED//3IArP/8ABD//6MAAHX//4cAAHz//zgAqf/9AAAAAAAAAAAAAJr//xAAEP//qygoKDJn4f//ZgAAqf/9AAAAAAAAAAAAAJn//w4AEP/////////////WFQAAAAAMg+H//////60nAAAAAAAAAACA//8wAAAAAAAAEP//nAAAAAAAAAAA2P/UAAAAAD7//4cAAABy//9NAAAAAAAADvv/nAAAr//GAAC6/7oAAI3//xgAAAAAAAAAAABJ////MQAAAAAAAAAAAAAAACD1//3/zQMAAAAAAAAAAAAAAsD/+C4AAAAAAIj/9AAAAAAAAFb/8wUAAAAAAAAY//9gAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAPD/sAAAAAAAu//kAET//5gAAAAAAEH//30AnP/+GAAAAAAAOxwAAKX//hcAAAAAAML//xwAoP/1BgAAAAAAAAAAAAAAAEj//0wAAAAArf/9GgAAAAAAu///JABE//9yAAAAAAH2/7EARP//UAAAAEj//1AARP//UIf//6EBAAAAAABE//9QAET//1AAAAAAnP/wAAAAAAD//5QARP//UAAAAAAA4P+0AAAAAAAAAKP/7QAAAAAAAAAAAAAAAAAAr/9hAAAAjv+FAAAAAAHW//+4O+iAAAAAAAAAAAAAAAAAAAAM3Pw6AABg6f//uxsAAAGl//+t1//wKwAH//9SAAAAAAAAAI3//xMAAAAAADX//2sAAAAAAKr/KQAAAAAAAAAAJP//LAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAGH/7QIAAACf//8CAAAAAAAAh///HQAAAAAAoP//CAAAAAAAAACP//+aAAAAAAAAAAAKKDFStP//vQIAACv6/40AAABg//8sAAAAAAAAAAAAAAAAtP//MQCk///ZDAAAAABm//99AAAAAAAH4v/gBgAAAAABv//+kyoKJor7/88GAAAj3f///////GXP/7AAAI70wQ8AAAAAAAAAAAFNyP///81aBAAAAAAAAAAAAAAAAAAAAAAAAARYzP///8lOAQAAAAAAACj//78JAAAAAJf/wQAANv/0GgAAAAC2/6AAAADz/zwAAAAAqv/zCgAAABP5/6AAAAAAEP//qygoKC1Sw///pgAAn///DgAAAAAAAAAAAAAAAAAQ//+cAAAAAAAAAACt/+kAEP//qygoKCgoKCgNABD/////////////BACT//8OAAAAAFT///////+PABD//6soKCgoKCgoKMr/8AAQ//+cAAAAAAAAAAAAyP/gABD/////t7T//2oAAAAAAAAQ//+cAAAAAAAAAAAAEP//iAAw//+UAACh//kUAKz//AAQ//+kAAADyf/7MQB8//84AJ///w4AAAAAAAAAAACr//8GABD/////////////kQAAAJ///w8AAAAAAAAAAACo//oBABD///////////+FDAAAAAAAAAABNnq//P//9UEAAAAAAAAAgP//MAAAAAAAABD//5wAAAAAAAAAANj/1AAAAAAB3v/gAAAAyv/qBQAAAAAAAADD/98AA+//fwAAc//2BwDO/9AAAAAAAAAAAAAN3P///9EHAAAAAAAAAAAAAAAAdv///DMAAAAAAAAAAAAAAHX//3MAAAAAAACI//QAAAAAAAAS/f9AAAAAAAAAGP//YAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAL7/5kAAAAALPr/5ABE//9iAAAAAAAF/f+gAEP//5wAAAAAJPj/igDJ/9kAAAAAAACM//8cAEn//4QAAAAABrulUgAAAABI//9MAAAAAGD//5UAAAAANv///yQARP//UgAAAAAA4P+4AET//1AAAABI//9QAET//8b//8UDAAAAAAAARP//UABE//9QAAAAAJz/8AAAAAAA//+UAET//1AAAAAAAOD/tAAAAAAAAACf/+kAAAAAAAAAAAAAAGH////////////////fAAAAKtv/////zWUWAAAAAAAAAAAAAAAAnv+CAABA/v/////IAABk//+LAB/n/+IaKf//PQAAAAAAAACa//8GAAAAAAAn//95AAAAAAAAAAAAAAAAAAAAACT//ywAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACn/6kAAAAAiv//HAAAAAAAAKH//gsAAAAAAKD//wgAAAAAAACP//+nAwAAAAAAAAAAAAAAAACP//9fAAHF/+ELAAAAYP//LAAAAAAAAAAAAAAAAD///2sAlP//ZgAAAAAAA+3/tQAAAAAAbf//YgAAAAAAU///gwAAAAAAcv//bAAAAA+A1fbrrzkA6P+ZAAr///9SAACT//8gAAAAAABEwP///+JzDQAAAAAAAAAAAAAAAAAADHHg////wUUAAAAAAAAAAABk//8oAAAAAACm/6gAAGb/tAAAAAAAev+gAAAA8P83AAAAD/f////////////0DAAAABD//5wAAAAAAAG5//81AH7//zAAAAAAAAAAAAAAAAAAEP//nAAAAAAAAAAA1P/PABD//5wAAAAAAAAAAAAQ//+cAAAAAAAAAAAAeP//MQAAAAANKCgoO///fwAQ//+cAAAAAAAAAADA//AAEP//nAAHCAUAAAAAAMj/4AAQ////vQgV5//3LAAAAAAAEP//nAAAAAAAAAAAABD//4gAAMr/6wMH8v+oAACs//wAEP//pAAAACv5/80Cev//OAB+//8wAAAAAAAAAAAAzf/lAAAQ////////99+nQgAAAAB+//81AAAAAAAAAAAA0v/fAAAQ//+rKCgoiv//dQAAAAAAAAAAAAAAABWG/v/hAwAAAAAAAID//zAAAAAAAAAQ//+cAAAAAAAAAADY/9MAAAAAAID//zYAHf//kgAAAAAAAAAAfP//GjP//zgAACz//zwO/f+IAAAAAAAAAAAAo//9kP//jgAAAAAAAAAAAAAAAAT6/7oAAAAAAAAAAAAAAC74/78BAAAAAAAAiP/0AAAAAAAAAMr/hgAAAAAAABj//2AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAy//7ezU0cu33/+QARP//SwAAAAAAAPH/sQAAs///p0IyZuT/+ikA2v/IAAAAAAAAdP//HAABuv//qEwwUsf//14AAAAASP//TAAAAAAL3P//mTwvaOrz//8kAET//1AAAAAAAOD/uABE//9QAAAASP//UABE///////3MAAAAAAAAET//1AARP//UAAAAACc//AAAAAAAP//lABE//9QAAAAAADg/7QAAAAAAAAAmv/lAAAAAAAAAAAAAACJ////////////////tgAAAAAJfN3//////aMfAAAAAAAAAAAAUv/JBAAApf+iDTLz/ywAw//hAgAAMfP/z4r/+QoAAAAAAAAAl///CQAAAAAAJ///dQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAB6/9jAAAAAF7//00AAAAAAADS/9wAAAAAAACg//8IAAAAAACP//+sBAAAAAAAAAAAAAAAAAAAG///ngBn//+BODg4OIP//1o4GgAAAAAAAAAAAAAi//9/AHP//0QAAAAAAADU/8YAAAAACeb/2wQAAAAAAJj//x4AAAAAAA79/7YAAAAAAAAAAAAAHP//XAAAkfXDEAAAuf/aAAAAAAAAAAA8t////1wAAAAAAAAAAAAAAAAAAFj///+5PAAAAAAAAAAAAAAAd//8AAAAAAAAo/+kAAB1/54AAAAAAHX/oAAAAfz/JgAAAGX//////////////18AAAAQ//+cAAAAAAAAQf//dgBE//9/AAAAAAAAAAA0hIQpABD//5wAAAAAAAAAH/3/kQAQ//+cAAAAAAAAAAAAEP//nAAAAAAAAAAAADz//4AAAAAAAAAAAD3//2EAEP//nAAAAAAAAAAAwP/wABD//5wA8/+8AAAAAADI/98AEP//zgsAAEX+/9QJAAAAABD//5wAAAAAAAAAAAAQ//+IAABk//88SP//QwAArP/8ABD//6QAAAAAff//aHP//zgARP//fwAAAAAAAAAAHP7/qQAAEP//nAAAAAAAAAAAAAAARP//igAAAD2cmxsAJP//mQAAEP//nAAAAA7s/+0PAAAAAAAAAAAAAAAAAJH//zAAAAAAAACA//8wAAAAAAAAA/v/qgAAAAAAAAAA6P/CAAAAAAAh/v+HAG3//zQAAAAAAAAAADT//1Jx/+4DAAAA5P94Rv//QQAAAAAAAAAAXv//lgHG//5FAAAAAAAAAAAAAAAA+P+0AAAAAAAAAAAAAAfS//AeAAAAAAAAAIj/9AAAAAAAAACE/8wAAAAAAAAY//9gAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAEH5///////EnP/kAET//2QAAAAAAAb+/58AABLB////////+VAAAMj/2wAAAAAAAI7//xwAABXD/////////40BAAAAAEj//0wAAAAAADLp///////Tdf//JABE//9QAAAAAADg/7gARP//UAAAAEj//1AARP//+YP8/90QAAAAAABE//9QAET//1AAAAAAnP/wAAAAAAD//5QARP//UAAAAAAA4P+0AAAAAAAAAAAAAAAAAAAAAAAAAAAAGShN/+coKCgw//4vKBgAAAAAAAAAM/Dm+v//8TcAAAAAAAAAGuz0JAAAAMX/PQAAuf9MANb/xgAAAABH+////6cAAAAAAAAAAIP//xsAAAAAADf//2IAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAM///HQAAAAAd/v+iAAAAAAAn//+aAAAAAAAAoP//CAAAAACP//+uBAAAAAAAAF2goBgAAAAAABX//6gAqP///////////////3gAIJiYQQAAAAAASv//YwA2//9xAAAAAAAM9f+pAAAAAHP//1sAAAAAAACf//8dAAAAAAAM/f++AEKYmCQAAAAAAHf//RcAAAAAAAAAAN//lAAAAAAAAAAAAAAzrv5cAAAAAAAAAAAAAAAAAABY/rA0AAAAAAAAAAAAAAAAAAEEAwAAAAAAAJH/tgAAYP/BAAAAAACU/6AAABv//xAAAADD/+wsLCwsLCwu8f++AAAAEP//nAAAAAAAACz//4IABOP/6RQAAAAAAAAAs//+GQAQ//+cAAAAAAAAAJv//zUAEP//nAAAAAAAAAAAABD//5wAAAAAAAAAAAAB4P/rFQAAAAAAAACd//weABD//5wAAAAAAAAAAMD/8AAQ//+cAOn/0QAAAAAA3v/TABD//5wAAAAAjP//mAAAAAAQ//+cAAAAAAAAAAAAEP//iAAAC/H/h5H/3QEAAKz//AAQ//+kAAAAAATP/+pz//84AATj/+kUAAAAAAAAAJr//0wAABD//5wAAAAAAAAAAAAAAATj//UkAAADu//LCa3//z8AABD//5wAAAAAd///gwAAAJLU0Q0AAAAAAABu//81AAAAAAAAgP//MAAAAAAAAADY/+kIAAAAAAAALv//mwAAAAAAAMH/1gC7/9YAAAAAAAAAAAAB6/+Iqv+qAAAAAJ3/sn3/8wYAAAAAAAAAJPL/3g0AKPb/5hMAAAAAAAAAAAAAAPj/tAAAAAAAAAAAAACN//9ZAAAAAAAAAACI//QAAAAAAAAAPf/+FAAAAAAAGP//YAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAMKvp+d6HCpj/5ABE//+dAAAAAABF//97AAAABGLC6vrhnioAAACk//4aAAAAAADH//8cAAAABGG+5/jerEAAAAAAAABI//9MAAAAAAAAG5Dd+eqeFmz//yQARP//UAAAAAAA4P+4AET//1AAAABI//9QAET//2oAeP//sQEAAAAARP//UABE//9QAAAAAJz/8AAAAAAA//+UAET//1AAAAAAAOD/tAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAUv++AAAAMP/iAAAAAAAAAAAAAADogBOF/v/ZAQAAAAAAAbr/ZAAAAADC/0IAAL7/SgCw//YgAAAAAHP///wmAAAAAAAAAABr//84AAAAAABa//9KAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAHr/1gAAAAAAALj/+zUAAAABs///OAAAAAAAAKD//wgAAACP//+xBQAAAAAAAABq//+EAAAAAACC//90AKj///////////////94ABD7/8EEAAAABMn/+xsAAdT/5hgAAAAAjf//WAAAAAvq/9UCAAAAAAAAb///hwAAAAAAdP//jQA2//+kAAAAACLu/6EAAAAAAAAAAAb9/00AAAAAAAAAAAAAAAArLQAAAAAAAAAAAAAAAAAAKy0AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAB5/90AACj//CkAAAAJ6P+nAABY/90AAAAh/v+fAAAAAAAAAKP//h8AABD//5wAAAAAAACA//9eAABX//++DwAAAAAAb///pgAAEP//nAAAAAAAAHL//7AAABD//5wAAAAAAAAAAAAQ//+cAAAAAAAAAAAAAF3//8ERAAAAAABa/v+sAAAQ//+cAAAAAAAAAADA//AAEP//nAC+//okAAAALf3/qAAQ//+cAAAAAAbN//9RAAAAEP//nAAAAAAAAAAAABD//4gAAACX/83b/3kAAACs//wAEP//pAAAAAAAMfv/0f//OAAAVv//vg8AAAAAAGn+/7kBAAAQ//+cAAAAAAAAAAAAAAAAVv//3CwAABLd/9z//7AAAAAQ//+cAAAAAAro//MWAAB8//98AAAAAAAM0P/3DgAAAAAAAID//zAAAAAAAAAAd///lAEAAAAAC8b//zgAAAAAAABi//8x+f94AAAAAAAAAAAAAKb/ud//YwAAAABW/+mv/7IAAAAAAAAABcv//DoAAABs//+vAAAAAAAAAAAAAAD4/7QAAAAAAAAAAABB/v+YAAAAAAAAAAAAiP/0AAAAAAAAAATy/1kAAAAAABj//2AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAARP//+CEAAAAEw///LAAAAAAAAAAAAAAAAAAAVP//nQAAAABG////HAAAAAAAAAAAAAAAAAAAAAAASP//TAAAAAAAAAAAAAAAAAB9//8VAET//1AAAAAAAOD/uABE//9QAAAASP//UABE//9QAAGy//94AAAAAET//1AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAj/TDEgAAAAAAAAAAAAAAAHn/lgAAAFn/ugAAAAAAAAAAAAAA6IAAAJH//ywAAAAAAHD/rwAAAAAAmv+6NVr6/yIARP//32IyO4Dt////bwAAAAAAAAAAN///bwAAAAAAjf//FQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAADA/5AAAAAAAAAs+f/vbTFEtf//pAAAAAAAAACg//8IAACP///PLigoKCgoKAgADOb//6VKMEun///lDgAAAAAAAAAAAGj//ywAAAAAlv//wVAyVs3//44AAABJ/v/hYzFEqv//ygUAAAB5//9UAAAAAAAAAA3m//+oSzBInv3/8RsAALX//6dCMWnp/+8dAAAAAAAAAAAq//oMAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAdvLQIAAAAAAAQP//HAAAxf/gWTFRy/P/8ElC3P+HAAAAfv//TQAAAAAAAABO//99AAAQ//+rKCgoKkCN/P/uDQAAAJr//+J3PzNYu///3RgAABD//6soKCo7a8n//98TAAAQ//+rKCgoKCgoKCgAEP//nAAAAAAAAAAAAAAAoP//5HpBLk2m/v/jFgAAEP//nAAAAAAAAAAAwP/wABD//5wAW///2lgyXOD//0cAEP//nAAAAAAAJ/T/7h0AABD//7ZEREREREREIwAQ//+IAAAAMP////sZAAAArP/8ABD//6QAAAAAAACF/////zgAAACX///idz8yV7f//+YYAAAAEP//nAAAAAAAAAAAAAAAAACX///8sXpus////9gXAAAAEP//nAAAAAAAb///kQAAFuz//61SMT1w3v//iwAAAAAAAACA//8wAAAAAAAAAAvP//+/Vy8zaNn//5oAAAAAAAAADfX/wP/9HAAAAAAAAAAAAABe//L//x0AAAAAEfz/8/9qAAAAAAAAAIz//4AAAAAAALX//2UAAAAAAAAAAAAA+P+0AAAAAAAAAAAP4v/eLygoKCgoKCgnAIj/9AAAAAAAAAAAsf+fAAAAAAAY//9gAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAET//+vhXy9Jvv//rgAAAAAAAAAAAAAAAAAAAAXR//+mQTFv8Ov//xwAAAAAAAAAAAAAAAAAAAAAAEj//0wAAAAAACiIHAAAAAAFyv/uAABE//9QAAAAAADg/7gARP//UAAAAEj//1AARP//UAAAEN7//EEAAABE//9QAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACv///1kAAAAAAAAAAAAAAACh/28AAACC/5MAAAAAAJLU0QoAAOiAAAB0//87AAAAAC345hQAAAAAAC76/////7AAAAB0/f///////+i8//s9AAAAAAAAAAb4/6kAAAAAAM7/2QAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAL+f9KAAAAAAAAAFD3////////vQoAAAAAAAAAoP//CABI//////////////84AAAr4P/////////eKgAAAAAAAAAAAABo//8sAAAAAAez/////////6IEAAAAAGr7////////zBsAAAAO7f/PAQAAAAAAAAAAKt7/////////5jgAAAARyf///////+80AAAAAAAAAAAAUP/BAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAO7//3UAAAAAAAj1/4IAACrr//////xO7P/////lEQAAANv/8wcAAAAAAAAAB/H/3AAAEP/////////////yRAAAAAABfP3/////////xB0AAAAQ/////////////7UTAAAAEP//////////////ABD//5wAAAAAAAAAAAAAAAF//f/////////KJAAAABD//5wAAAAAAAAAAMD/8AAQ//+cAACb/////////4gAABD//5wAAAAAAABk///BAwAQ/////////////4QAEP//iAAAAADK//+vAAAAAKz//AAQ//+kAAAAAAAAB9X///84AAAAAXn8/////////8UaAAAAABD//5wAAAAAAAAAAAAAAAAAAXn8//////////9cAAAAABD//5wAAAAAAAfj//kfAAA15f//////////oAMAAAAAAAAAgP//MAAAAAAAAAAAGr///////////pYEAAAAAAAAAACj////vAAAAAAAAAAAAAAAGP7//9UAAAAAAADH////IwAAAAAAAEb+/8YDAAAAAAAX6f/0JgAAAAAAAAAAAPj/tAAAAAAAAAAAff///////////////ACI//QAAAAAAAAAAGv/5AAAAAAAGP//YAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABE//9Y5v//////zxYAAAAAAAAAAAAAAAAAAAAAKeP//////8xv//8cAAAAAAAAAAAAAAAAAAAAAABI//9MAAAAABv2/+VtNTFWwv//hAAARP//UAAAAAAA4P+4AET//1AAAABI//9QAET//1AAAAAy+P/oGgAARP//UAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACR9cUTAAAAAAAAAAAAAAAAyP9HAAAAq/9rAAAAAACA//92AADogAAL1P/9FgAAAAfS/kcAAAAAAAAAQsj26ZULAAAAADSf3/jxx3gRDdr/6BoAAAAAAAAAsv/zCQAAAB///44AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAATP/4CgAAAAAAAAAAJJje+O7CZAIAAAAAAAAAAKD//wgAUP//////////////OAAAAAlvv+r66cBuCAAAAAAAAAAAAAAAaP//LAAAAAAAAFW16PnksEsAAAAAAAAALZ3f+evDZwUAAAAAf///TQAAAAAAAAAAAAAIbb7o+urEdQ0AAAAAAANoxO763JEbAAAAAAAAAAAAAHX/ewAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAB48tIhAAAAAAAAkv/vHgAAI6Hl9s5NADC37e+wIwAAADn//6kAAAAAAAAAAACj//88ABD////////+7tGKHAAAAAAAAAAqktT29+CqUwEAAAAAEP////////XXn0UAAAAAABD//////////////wAQ//+cAAAAAAAAAAAAAAAAACqR0/X43rFWBAAAAAAQ//+cAAAAAAAAAADA//AAEP//nAAAAFK47Pvqs0gAAAAQ//+cAAAAAAAAAKz//38AEP////////////+EABD//4gAAAAAY///SgAAAACs//wAEP//pAAAAAAAAAA3/f//OAAAAAAAKJDT9fvlsFYCAAAAAAAQ//+cAAAAAAAAAAAAAAAAAAAAKJDT9fjhqLL/6hkAAAAQ//+cAAAAAAAAZv//oAAAAA1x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AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACx8fCUAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACI//QAAAAAAAAAAACY/7gAAAAAGP//YAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABI//9PAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACGS1/b//u/CawUAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAGr//ywATP//RAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAe//8xAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABl+f//z4VOOCw8WZLWJAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAiP/1KCgTAAAAAAAAUv/2BwAZKDz//2AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAXP//RAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA6IAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAF2/+eAMH/vAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAZf/pAQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAADbA/////////////3gAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAIj/////fAAAAAAAAA/7/0QApP////9gAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAARQdL//RcAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAOiAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAADWAvuDy+unMl1cLAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACI/////3wAAAAAAAAAAAAAAKT/////YAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAaP///5kAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAGj513gEAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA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////VgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAJr//hoAAAAAAJj//hwARP//mAAAAAAAQf//fQCl//4XAAAAAADC//8cAET//2sAAAAAAFL//3EAAAAAAAAAAMT///////9Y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AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAEr/////////3WgAAAET//2jm///////PFgAAACnj///////Mf///HABE//9QAAAAAAAIv/////////+9CgAAANz/uAAAAAAAQfn//////3zD/7gAAAAAABn8///cAQAAAAAAAAAAANn//6MAAAAAwP//vAAAAAAAAFD//4UAAAAt+v+sAAAAAAAAH/7//9oAAAAAAAB+////////////+ABU//+3QwAAAAAABP//UAAAAAAJeuD/5AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAEYcHq9tqWJwAAAABE//9QIKru9tR6DAAAAAAAGIzb+OiYEXj//xwARP//UAAAAAAAAARbveX66rlfAgAAAADY/70AAAAAAAA0tPD1zF4Awf+4AAAAAAAAtf//fAAAAAAAAAAAAACL//9ZAAAAAHX//24AAAAAABTp/9cHAAAAAIP//1wAAAAAAAC9//95AAAAAAAAjP////////////gADTqh//02AAAAAAT//1AAAAAAoP/zbjAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAARP//UAAAAAAAAAAAAAAAAAAAAAAAAAB4//8cAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAtf/0SS0SAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAl//8GgAAAAAAAAAAAAAAAAAAAAAAAAAABev/jwAAAAAE//9QAAAAAfb/hgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAET//1AAAAAAAAAAAAAAAAAAAAAAAAAAeP//HAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAEv/////bAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAB+j/tAAAAAAAAAAAAAAAAAAAAAAAAAAAAADH/6MAAAAABP//UAAAAAv//1gAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABE//9QAAAAAAAAAAAAAAAAAAAAAAAAAHj//xwAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAUcjx9YQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA2L6D//z0AAAAAAAAAAAAAAAAAAAAAAAAAAAAAwP+kAAAAAAT//1AAAAAM//9QAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAARP//UAAAAAAAAAAAAAAAAAAAAAAAAAB4//8cAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAT/P///5cAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAMD/pAAAAAAE//9QAAAADP//UAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAET//1AAAAAAAAAAAAAAAAAAAAAAAAAAeP//HAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAARO731nACAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAC7/64AAAAABP//UAAAABb//0sAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAp//cAQAAAAT//1AAAABI//83AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAGz//58/CQAE//9QACBW3P/0CQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAN2////zgABP//UACk////ewAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABOL1vY3AAT//1AAoe29WAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAE//9QAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABP//UAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAT//1AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAE//9QAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABP//UAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAT//1AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAq//+VAPr/fQf//3EAAAAACvzyAgAA5/8SAAAAAAAAAAT/KAAAAAAAAAAWp/HzrxsAAAAAAE//mAAAAAAAAABNxfTxuDQAAAAAAAD6/30AAAAJ5P+BABT5/2UAAAAAAABx/zgAAAAAAAAAAGD/1AAAAAAABfz/hwAKEBAQEBAOABLL7U4AAAAAAAZ/gBcAAAAfmuH56aw0AAAAAAAABYv+//8AAABdwe7214UQAAAAAANgvOz656w+AAAAAAAAAAAl9f//eAAAAACr/////////9AAAAAAEYHV9u69WwIAADD///////////+4AAADYL3t+ueuRQAAAAAAV7zr+dmLFgAAABLL7U4AAabzfAAAAAAAAAAAAAADEgD8//////////90ABUAAAAAAAAAAAAAAAA7sOv54JogAAAAAAAAD2y04fb45L54GAAAAAAAAAAAAACf///6FAAAAAAAAIj///////XYihEAAAAAAAA+pNz37MRyCQAAAIj//////OTBag4AAAAAiP//////////7ACI///////////IAAAAAD6k3PftxXYOAAAAiP//FAAAAAAAKP//dACI//8UAAAAAAAAAAB0//8kAIj//xQAAAAARfr/4hwAiP//FAAAAAAAAACI////lAAAAAAAACX////8AIj//70AAAAAAADs/7gAAAAAPKLc9+jBZQkAAAAAiP//////8M53CAAAAAAAADyi3PfowmcKAAAAAIj///////XSgQ0AAAAAAABDquX57cBmAwAAADD//////////////2QAiP//FAAAAAAAWP//RABV//+EAAAAAAAABe7/4gIAYf//awAAAABS//+1AAAAAAz7/8MAALf//0oAAAAAA8j/+C0AN/3/zwIAAAAAAIn//3gA3P///////////+AAARAQEBAGAE2AUAAAAAAAAA8QEBAIAAAAAJD//jAAAAAQEBAQEBAQEBAGACry+DYAAAAAG47b9+axRgAAAKj/5AAAAAAAAAAAAAAAAFzD7vDLaAUAAAAAAAAAAAAAZP//JAAAAABfxvDxxWAAAAAAAAuO4PrpWQAAAAqG3/jTRVT//ygAqP/YAAAAAAAAAABNy3wAAAAAT8t5AACo/+QAAAAAAAAAAACo/+QAqP/AFajw53YAD5Xn8LgrAACo/8ENmen3wzwAAAAAAFzD7vLOcgUAAACo/9QQn+/yvUAAAAAAAAyL4fjSTFj//yQAAAAAAAABBwAAADGp5/niqCsAAAAAIICAJAAAAKj/5AAAAACo/+gAcf//QgAAAAB///8vAGv//zsAAAHr/78AAAB4//81ABLp/8gBAABR//9mAHD//0IAAAAAef//MgAAJv//kADv/3IA+/9mAAAAADv/vwAAHP/dAAAAAAAAAAAE/ygAAAAAAAAAuf/////FAAAAABrs1woAAAAAAABT///////1KAAAAAAA7/9yAAAAcP/9HwAAqf/kBAAABYMQYf8qInUAAAAAAABg/9QAAAAAACf//z4AoP//////7ABU//+zAAAAAABB//QGAAA48f///////FoAAAAAH8f/////AAGk////////4RwAAAW5/////////2oAAAAAAAADxv///3gAAAAAyf/////////QAAAAHtr///////+sAgAw////////////uAACtf////////+AAAACp////////+UnAABU//+zABz//+sAAAAAAAAAAAlq3lwA/P//////////dADfoiwAAAAAAAAAAABa/v//////7ywAAAAAWfH///////////aCAgAAAAAAAAAJ8f/+/24AAAAAAACI///////////cEgAAAAaX/////////94lAACI///////////eNQAAAIj//////////+wAiP//////////yAAABZX/////////6jwAAIj//xQAAAAAACj//3QAiP//FAAAAAAAAAAAdP//JACI//8UAAAAMvL/7SoAAIj//xQAAAAAAAAAiP///+4HAAAAAACF/////ACI////ZAAAAAAA7P+4AAAFlP/////////TJwAAAIj//////////88MAAAABZT/////////1SkAAACI///////////UEAAAAACP/////////8AKAAAw//////////////9kAIj//xQAAAAAAFj//0QAB+7/3gAAAAAAAEz//4cAABn//6wAAAAAlf//8wUAAABJ//98AAAZ7P/lEAAAAHv//3MAAACW//9mAAAAACH4/9YFANz////////////OABT/////ZABo/9QAAAAAAADw////iAAAABf29P+uAAAA////////////ZAAAf/+rAAAAKef///////9pAACo/+QAAAAAAAAAAAAAAJ////////+yBQAAAAAAAAAAAGT//yQAAACh////////pwAAAACY/////zQAAAXG//////2W//8oAKj/2AAAAAAAAAAAzv//DgAAANL//wsAqP/kAAAAAAAAAAAAqP/kAKj/y8v/////Vcr/////7BUAqP/Eu//////4MAAAAJ/////////DCAAAqP/Xt//////8VAAAAAjO//////yU//8kAKj/0C/D+YwAAD/4///////yMQAAAED//0gAAACo/+QAAAAAqP/oABb7/5cAAAAA0//QAAAf//97AAAv///3BwAAt//nAQAAW///XgAJ4P/DAQAV+v+ZAAAAANL/0QAAACH//4sA5P9nAPD/WwAAAABu/4oAAFH/qQAAAAAAAFC68v/21HsJAAAABf7rKSTn/w8AAAG7+TEAAAAAAAAAyP/NKTDg/4gAAAAAAOT/ZwAAANn/uAAAAEX//1IAAFr/5pv/i/X+KAAAAAAAYP/UAAAAAABM//EEAKD//////+wAEs3uUAAAAAAAhf+2AAAM4v/vWBhA2v/3JAAADe7/5Mj//wBV//+kKR9y/f+sAABr//+RLBdC1v/2DAAAAAAAeP/6//94AAAAAOb/gxAQEBAQDQAAAMT/4E4XKpr//2EAAxAQEBAQEEr//4QAUf//sDEXQND//R4Abv//ty8ZXe3/0wIAEs3uUAABqfR+AAAAAAAAEn3q//9cAA8QEBAQEBAQEAcA5P/+tT4AAAAAAAAG6v/eQRtt/f+vAAAAjv//3nk7HxcvWLL+/7IDAAAAAAAAWP/4pv/NAAAAAAAAiP//IhAQKqX//4AAAACU//+7QRcthfr/4AoAiP//IhAULnrx/+0dAACI//8iEBAQEBAOAIj//yIQEBAQEAwAAI///71FGSdz8//yIQCI//8UAAAAAAAo//90AIj//xQAAAAAAAAAAHT//yQAiP//FAAAI+j/9TkAAACI//8UAAAAAAAAAIj/+f3/VwAAAAAC4//1//wAiP///+8ZAAAAAOz/uAAAkv//ukEXKYL6/98QAACI//8iEBQ1rv//jAAAAJL//+WCW2zA///hEQAAiP//IhAUM6j//5IAAABL///BPRgum///gwAAAxAQEBC4/+kQEBAQBgCI//8UAAAAAABY//9EAACX//86AAAAAACk//8qAAAA0f/sAQAAANn///88AAAAif//NAAAAFT//6EAAC/6/74BAAAAD+f/6xAAAACs//8/AAANEBAQEBAQl//7NwAU/////2QAI///GQAAAAAA8P///4gAAACN/2vL/i8AAP///////////2QAAAXP/SMAALP/7FQYONr/7AMAqP/kAAAAAAAAAAAAAF///7AxII///2gAAAAAAAAAAABk//8kAABf//x2IiB2/v9dAAAAyv/VHxgBAAB2//+zMSia////KACo/9gAAAAAAAAAAG3zpwAAAABx9KMAAKj/5AAAAAAAAAAAAKj/5ACo//2vJTDP//LbOx2S//92AKj/+Mc2H4T//6YAAF///6wpII7//4sAAKj//+RKHlzz/+wMAAB+//+vLyiX////JACo/9vk//+MAAC5//JRGEDg/7QAAABA//9IAAAAqP/kAAAAAKj/6AAAtP/pAwAAKP//cQAAANP/uwAAcf///z0AA/L/nQAAAAC5/+MIe//5KQAAAK7/6wQAACv//28AAAAd//+GANn/WwDl/08AAKX/////////////hwAAAJb/////////zw8AAAb+5xcT3v8RAAB0/3MAAAAAAAAAANn/bgAAnP+FAAAAAADZ/1sAACn//2EAAAAB6P+gAAAARsL///2pLQAAAAAAAGD/1AAAAAAAcf+tAAAAAAAAAAAAAAAAAAAAAAAAAMr/cQAAa///WwAAACr9/5cAABT/pRGU//8AqP/jBAAAAKD/9gEARHBpAAAAAGr//yEAAAAALfn/dfz/eAAAAAX9/1gAAAAAAAAAAEz//zEAAAABQkQpAAAAAAAAAAC//+8QAGj//yUAAABa//8zANT/zwUAAABQ//9MAAAAAAAAAAAAAAAAAAAej/T///abHAAAAAAAAAAAAAAAAGHU////x1ABAAAAItzcUgAAAMH/3gAAWv//iAQAAAAAAAAARev/iwAAAAAAALX/uE3//ywAAAAAAIj//xQAAAAE8/+xAAA3//+rAgAAAABe//9zAIj//xQAAAAAL/b/rAAAiP//FAAAAAAAAACI//8UAAAAAAAAADT//64DAAAAAD///5YAiP//FAAAAAAAKP//dACI//8UAAAAAAAAAAB0//8kAIj//xQAFtz/+0sAAAAAiP//FAAAAAAAAACI//LG/7kAAAAARv//tv/8AIj/+OH/rwAAAADs/7gAN///qwIAAAAAUv//kwAAiP//FAAAAAXd/+QAADf//8gQAAAAAID//5UAAIj//xQAAAAD2//nAAAAmP/+EgAAAAC15LgAAAAAAAAAtP/oAAAAAAAAiP//FAAAAAAAWP//RAAAOP//lAAAAAAI8v/MAAAAAIn//y4AABz//93/fwAAAMn/6wEAAAAAo///PwLK//AdAAAAAABY//+QAAA9//+hAAAAAAAAAAAAWP//egAAFP//XAAAAADe/10AAAAAAAAA6P+IAAAV9esJVP+tAAAAAAAAAAAAAAAAAAAAAAAAAAAINS4AAAB2//8cAKj/5BCf7/K9QAAAAADM/+MFAAAAsLhiAAAADIvh+NJMZP//JAAAy/+UAAAAAKP/wQDM////////GAAA1P/oBwAAAM3//ygAqP/YEJ3r98M9AAAAAAAAAAAAAAAAAACo/+QAAABr//+LAACo/+QAqP/8DQAAT///XgAAA/b/nQCo//8eAAAA0//YAADM/90EAAAAtv/xCACo//9FAAAAbv//WQAA2//kBQAAAMn//yQAqP//zj0YGQAAx//LAAAAJjMHAADM//////9kAKj/5AAAAACo/+gAAFX//0IAAH3/+xYAAACI//UFALP/yf98ADX//1EAAAAAIvb/fO//ggAAAABO//9HAACF//kTAAAAGf//gQDN/1AA2f9EAADN/////////////14AAE///707/06W//+LAAAAxP/////NAAAx+bsBAAAAAAAAAACX/6YAJev1JQAAAAAAzf9QAABu//8hAAAAAKD/4wAAAEC////9pikAACz///////////+kAJX/ZAAAAAAAAAAAAAAAAAAAAAAAABH9/y0AALj/7wMAAAAAwP/mAAANUwAAlP//AEFYQQAAAACH//sDAAAAAAAACT7Y/8wBAAAABc//xAL8/3gAAAAi//9is/PutjgAAACd/8QTl+b2zV8AAAAAAAAAAABE//96AAAc8v+lIAcwyf/RBAD3/5QAAAAAEf//kQAAAAAAAAAAAAAAAC2i+///4XcSAAAADxAQEBAQEBAQBwAAAEOx/f//2GMGAAAAAAAAAAbf/8UAEPH/jwAAVMz24XWs/zBD/fsiAAAAABb7/2sJ9P+LAAAAAACI//8UAAAACvj/lwAAm//7GQAAAAAAAp6odQCI//8UAAAAAACR//kSAIj//xQAAAAAAAAAiP//FAAAAAAAAACY//0bAAAAAAAAGRwVAIj//xQAAAAAACj//3QAiP//FAAAAAAAAAAAdP//JACI//8SCcr//2AAAAAAAIj//xQAAAAAAAAAiP/6dv/9HQAAAKf/3JL//ACI//5e//9VAAAA7P+4AJv/+hkAAAAAAAC4/+4IAIj//xQAAAAAr//+AgCb//0mAAAAAAAAyf/wCQCI//8UAAAAAK7//gIAAJ7//zIAAAAAAAAAAAAAAAAAALT/6AAAAAAAAIj//xQAAAAAAFj//0QAAADZ/+oEAAAAVP//bwAAAABB//9vAABg//GQ/8MAAA38/6UAAAAAAA/i/9Bh//9aAAAAAAAAALn/+ykBy//uFgAAAAAAAAAAJPP/vwIAABT//1wAAAAAmv+hAAAAAAAAAOj/iAAAiv99AALZ/i0AAAAAAAAAAAAAAAAAAAAAAAAAAAANPmSG3///JACo/+a3//////xUAAAG/v+TAAAAAAAAAAAACM7//////J///yQABv7//////////+oAzP///////xgAB///mQAAAAB5//8oAKj/2sb/////+TMAqP/kAAAAAKj/5AAAqP/kAABN/P+qAQAAqP/kAKj/5QAAADz//0AAAADk/6gAqP/qAAAAAKv/4wAG/v+PAAAAAGH//zQAqP/1AAAAABv//4gACf//lwAAAAB2//8kAKj//yAAAAAAAHL//8N3QwwAAAAAzP//////ZACo/+QAAAAAqP/oAAAH7/+XAADR/7IAAAAAPP//OgLw/Vb/ugBz//kMAAAAAAB4//7/2AcAAAAABOj/nQAA3f+rAAAAABT//30Awv9FAM7/OQAADhDx/hsQENf/MRAEAACa//4RBP8oALHgtgAAAB65/f6/IgAK1+wZAAAAAAAAAAAAEuL/h+zqQQAAAAAAAML/RQAAs//iAAAAAABm//8mAFj/5Zv/i/X9JwAs////////////pAC6/xwAAAAAAAAAAAAAAAAAAAAAAABT/+cAAADm/78AAAAAAIz//xQAAAAAAJT//wAAAAAAAAAH2/+7AAAAAAAw////7JMSAAAAAIT/9SQA/P94AAAAP///+//////6UQAA1/+r2v//////iwAAAAAAAAAAx//pCwAAAC6y/v////aZFAAA4//KAQAAAE///7QAAAAAAAAAAAAAAEv////CVAMAAAAAAPz//////////3QAAAAAACGN7///wgAAAAAAABe///9TAG7/6QkAZv//////8/8wAK//hAAAAABv//4cAKj/5wMAAAAAiP//IhARMrf/8SYAANf/xwAAAAAAAAAAAAAAiP//FAAAAAAASf//RACI//8iEBAQEBAGAIj//xQAAAAAAAAA1//JAAAAAAAAAAAAAACI//8iEBAQEBA1//90AIj//xQAAAAAAAAAAHT//yQAiP//Dqr//3cAAAAAAACI//8UAAAAAAAAAIj//yj//3wAAA/3/4qX//wAiP//EMr/6BIAAOz/uADX/8cAAAAAAAAAbP//MgCI//8UAAAAA9v/6AAA1//MAAAAAAAAAHH//zMAiP//FAAAAALX/+kAAABN///3kUIIAAAAAAAAAAAAAAC0/+gAAAAAAACI//8UAAAAAABY//9EAAAAev//SgAAAKz/+xYAAAAABfL/sAAAo/+5V//6DABK//9dAAAAAAAAQf7/9v+oAAAAAAAAAAAj9/+tU///ZwAAAAAAAAAABcr/7RwAAAAU//9cAAAAAFX/5QAAAAAAAADo/4gAFPT0EgAAZP+sAAAAAAAAAAAAAAAAAAAAAAAAACrA/f//+eH//yQAqP//5EoeXPP/7AwAGf//egAAAAAAAAAAAH7//68vKJf///8kABn////////////+AAwQz//AEBABABr//38AAAAAYP//KACo///HNh+E//+qAKj/5AAAAACo/+QAAKj/5AA09f/ECAAAAKj/5ACo/+QAAAA8//9AAAAA5P+oAKj/5AAAAACo/+QAGf//eAAAAABJ//9JAKj/3wAAAAAE//+ZABr//38AAAAAX///JACo/+gAAAAAAAABbuH////4qhsAAAlJ//9QDAQAqP/kAAAAAKj/6AAAAJj/6QMl//9TAAAAAAPt/3Uy/84M+vMDsP+5AAAAAAAAE/v//20AAAAAAACM/+4FN///SQAAAAAQ//94AAAAAAAAAAAAAAAb/94AAAT5+AMAAAAAnv//LQT/KAAAAAAAAAAAAAQFAAAAmf9PAAADBQAAAAAAAAy6///vGQAAAAAAAAAAAAAAAOr/qQAAAAAANf//XgAFgA9h/yohdAAAAhAQEGr/1hAQEAoAAAAAAAAAAAAAAAAAAAAAAAAAAAAAmP+kAAAA+f+pAAAAAAB2//8nAAAAAACU//8AAAAAAAABo//7NgAAAAAAMP////azKQAAADb8/2sAAPz/eAAAADjB650vHWbz/+4NAO7//epUGUPZ//84AAAAAAAATf//bgAAAABP3f//////xy4AAJH//6MrGV3t/f/CAAAAAAAAAAAAAABY///YSQEAAAAAAAD8//////////90AAAAAAAAGY7//9AAAAAAAEDq//JfAAC3/48AEPP/hCErqP//MABX/8kAAAAAzP/GAABO//9JAAAAAIj/////////tSEAAADy/6gAAAAAAAAAAAAAAIj//xQAAAAAACz//18AiP//////////aACI//////////8gAPL/qwAAAAD4/////+wAiP//////////////dACI//8UAAAAAAAAAAB0//8kAIj//3j///klAAAAAAAAiP//FAAAAAAAAACI//8Fzv/cAQBo//8zmv/8AIj//xs1/f+gAADs/7gA8v+oAAAAAAAAAE3//00AiP//FAADJKL//5UAAPL/qAAAAAAAAABO//9PAIj//yIQEzCi//+bAAAAAG71////+LJaBAAAAAAAAAAAtP/oAAAAAAAAiP//FAAAAAAAWP//RAAAAB3+/6QAAAz2/7QAAAAAAACx/+4CAOb/ehf+/0oAiv/+FwAAAAAAAACO///oEQAAAAAAAAAAAHv//dv/yAIAAAAAAAAAAIj//1EAAAAAFP//XAAAAAAS/f8rAAAAAAAA6P+IAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAjj/9JYJgRg//8kAKj//0UAAABu//9ZAAf//5AAAAAAAAAAAADb/+QFAAAAyf//JAAH//+FEBAQEBAQEAAAAMz/vAAAAAAM//+UAAAAAHT//ygAqP//HgAAANP/3ACo/+QAAAAAqP/kAACo/+Qg6P/ZEwAAAACo/+QAqP/kAAAAPP//QAAAAOT/qACo/+QAAAAAqP/kAAf//44AAAAAYP//NACo//YBAAAAHP//hwAJ//+XAAAAAHf//yQAqP/kAAAAAAAAAAAAKV6e+f/SAQAAQP//SAAAAKf/5wAAAACv/+gAAAA6//88df/tBgAAAAAApf+vbv+LAMP/M+n/bQAAAAAAAJj/+P/iDQAAAAAAK///Qoz/5AMAAAAAC///cwAAAAAAAAAAAAAARv+yAAAq/9EAAAAAAEz///CN/ykAAAAAAAAAAAAAAAAAT/+YAAyk+v24GQAAABnW/+74/50ACf//MgAAAAAAAA///4UAAAAAABH//4MAAAAAcP84AAAAAAAAAABg/9QAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAANz/XwAAAPn/qAAAAAAAdf//KAAAAAAAlP//AAAAAAABmP//aAAAAAAAAAMQH1zn//IcAAjX/7wBAAD8/3gAAAAAAAAAAAAAY///XwD7//9EAAAAJfz/lwAAAAAAAdD/4QcAAABF/f/COxtP3v/vHgAQ1v//////ucX/tAASy+1OAAX8/4cAG6D6///ZbAwAAAAAAAAAAAAAAAAAAAAAAAA4pvr//9ZYAAAAAALm/9UgAAAA5P9VAFr/uAAAAAnw/zAAMv/oAAAAKP//ZwAABOj/qQAAAACI///////////HIQAA8v+nAAAAAAAAAAAAAACI//8UAAAAAAAt//9eAIj//////////2gAiP//////////IADz/6cAAAAA+P/////rAIj//////////////3QAiP//FAAAAAAAAAAAdP//JACI///6/fn/zAYAAAAAAIj//xQAAAAAAAAAiP//B23//zoAwv/VAJz//ACI//8fAI3//0YA6/+4APL/pwAAAAAAAABM//9OAIj//////////9kRAADy/6cAAAAAAAAATf//TgCI///////////eGAAAAAAAGHC+9////88YAAAAAAAAALT/6AAAAAAAAIj//xQAAAAAAFj//0QAAAAAvf/0CABZ//9WAAAAAAAAaf//Lyj//zMA0P+MAMj/zQAAAAAAAAAAqv//+jUAAAAAAAAAAAAG1v///DEAAAAAAAAAAEL9/5gAAAAAABT//1wAAAAAAMz/bwAAAAAAAOj/iAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAz//9DAAAAjf//JACo//UAAAAAG///iAAAzf/eBQAAAJ+uYAAJ//+XAAAAAHb//yQAAND/xgEAAAA6NggAAADM/7wAAAAAAOT/3wMAAADD//8oAKj/6gAAAACr/+cAqP/kAAAAAKj/5AAAqP/x2P/wIwAAAAAAqP/kAKj/5AAAADz//0AAAADk/6gAqP/kAAAAAKj/5AAAzf/bBAAAALT/8QkAqP//SgAAAHD//1kAANv/5gYAAADL//8kAKj/5AAAAAAAAzhmLwAAAIf//x4AAED//0gAAACd//4XAAAG4f/oAAAAANr/hbz/lQAAAAAAAFn/5aX/QgB7/4n//yEAAAAAAD7+/1Tq/5gAAAAAAADL/4nY/4YAAAAAAAf//24AAAAAAAAAAAB+/////////////7MAAAAAbvX////ypEsBAAAAAAAAAAAAGuzXCgCX/////7sAAAC3/+glVv7/gTb//xkAAAAAAAAk//9vAAAAAAAA+/+XAAAAAAAAAAAAAAAAAAAAYP/UAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACD//xsAAADn/74AAAAAAIv//xUAAAAAAJT//wAAAAAEpP//dQAAAAAAAAAAAAAAQv//iACP//EeAAAA/P94AAAAAAAAAAAAAA///4cA7f/oAAAAAADL/7wAAAAAAFb//2MAAAAAxv/rDgAAAC///5EAAA2K3vjdgQbc/54AVP//swAn//8+AAAAHI7z///xkCQAAAAAAAAAAAAAAAAABlzK////xU8BAAAAAAAk//9EAAAAAPn/PQB9/3gAAAAAy/8wACL/7wAAAIX///////////gQAAAAiP//FAAAEV/2/9MBANf/xQAAAAAAAAAAAAAAiP//FAAAAAAASv//RACI//8UAAAAAAAAAIj//yIQEBAQEAIA2P/HAAAAAA8QELb/1wCI//8UAAAAAAAo//90AIj//xQABBQUBwAAAHT//yQAiP///mNx//+NAAAAAACI//8UAAAAAAAAAIj//wgR9/+GEfz/cgCc//wAiP//IAAJ2v/bB+f/uADX/8YAAAAAAAAAa///MwCI///////93ogNAAAA1//KAAAAAAAAAHD//zQAiP////////+4EAAAAAAAAAAAAAdFq///tgAAAAAAAAC0/+gAAAAAAACI//8UAAAAAABY//9EAAAAAF7//0wAqf/xCAAAAAAAACD//2Vk/+sBAIr/yAj5/4YAAAAAAAAAaf//7v/cDAAAAAAAAAAAAEb//5kAAAAAAAAAABPl/9YJAAAAAAAU//9cAAAAAACI/7QAAAAAAADo/4gAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAKf//piMgcPr//yQAqP/fAAAAAAT//5kAAGH//6spH4X//3IAGv//fwAAAABf//8kAABl//+iLhlg9P+XAAAAzP+8AAAAAACM//+qLiaQ////KACo/+QAAAAAqP/oAKj/5AAAAACo/+QAAKj//////UIAAAAAAKj/5ACo/+QAAAA8//9AAAAA5P+oAKj/5AAAAACo/+QAAGH//6knH4v//40AAKj//+dMHl71/+0NAAB///+xLyiZ////JACo/+QAAAAAAAPj/9c+FjrV//YKAABA//9IAAAAa///wDw5rfj/6AAAAAB9/872/zUAAAAAAAAR/P/t8gUAMf/s/9UAAAAAAAna/8EAav/+QQAAAAAAav/d//8lAAAAAAAC//9qAAAAAAAAAAAAqP////////////+KAAAAAAAbdsb/////whEAAAAAAAAAAbv5MQAA7fcrG+3+DgAP/v92AABz///S/9sAAAAAAAAALP//aAAAAAAAAPX/nwAAAAAAAAAAAAAAAAAAAGD/1AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABl/9YAAAAAuf/uAwAAAAC+/+kAAAAAAACU//8AAAAIsv/+bQAAAAAAMDQkAAAAAAb+/60A8/////////////9YABssKAAAAAAM//+BAMn/6AAAAAAAzP+1AAAAAAPX/9kDAAAAAPb/vAAAAAAA8P/CAAAAAAAAAAAY/v9kABLN7lAATP/xBAAAAAAAEXvp///+TQAAAAAAAAAAAAAAANP///6zPAAAAAAAAAAAHpycFQAAAAD6/zwAfP9/AAAAANP/MAAw/9oAAAHg////////////ZwAAAIj//xQAAAAAgP//MwCb//kWAAAAAAACoqx6AIj//xQAAAAAAJT/+REAiP//FAAAAAAAAACI//8UAAAAAAAAAJ3/+hkAAAAAAALh/7QAiP//FAAAAAAAKP//dACI//8UADv//2EAAAB1//8jAIj//24AAbn//kgAAAAAiP//FAAAAAAAAACI//8IAKb/zFT/+hUAnP/8AIj//yAAADz9/3fc/7gAm//6GAAAAAAAALb/8AgAiP//IhAPAwAAAAAAAJv//SUAAqLQcgDF/+wDAIj//xQACuP/5gwAAAADNDQbAAAAAACu//wFAAAAAAAAtP/oAAAAAAAAd///LwAAAAAAdP//MgAAAAAL8/+bBPD/nAAAAAAAAAAA2f+YnP+mAABD//lA//8+AAAAAAAALvf/slD//6EAAAAAAAAAAAAk//94AAAAAAAAAACw//gvAAAAAAAAFP//XAAAAAAAQ//zBQAAAAAA6P+IAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAADF//////+r//8kAKj/9gEAAAAc//+HAAAAoP///////7wIAAn//5cAAAAAd///JAAAAaX////////WGAAAAMz/vAAAAAAADtj//////Zn//ygAqP/kAAAAAKj/6ACo/+QAAAAAqP/kAACo//+07//lEwAAAACo/+QAqP/kAAAAPP//QAAAAOT/qACo/+QAAAAAqP/kAAAAoP///////8MJAACo/+e6//////xWAAAACc7//////KP//yQAqP/kAAAAAAAAVfz///////9sAAAAQP//SAAAAA7h/////+iZ/+gAAAAAH/7//9YAAAAAAAAAAML//64AAADl//+JAAAAAACL//stAAPO/90KAAAAABH4///CAAAAAAAAAAAAAAAAAAAAAAAAAAsQxv9BEBCs/18QBwAAAAAAAAAE/26z//+sAAAAAAAAAHT/cwAAAP/ZAAC+/x8AEP//gAAAAJD///9yAAAAAAAAABz//3wAAAAAAAn//48AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAqv+RAAAAAG7//1gAAAAo/f+cAAAAAAAAlP//AAANv//+ZgAAAAAAANb/3gQAAAA4//+TAPT/////////////WACH//0ZAAAAWf//UQCE//9GAAAAJ/3/gwAAAABg//9XAAAAAADi/+QIAAAAI///rQCx8NYEAAAAh//6GgAAAAAAAHH/rQAAAAAAAAAACGnc/1wAAAAAAAAAAAAAAADk+qAqAAAAAAAAAAAAAAAAAAAAAAAA6f9SAFz/wgAAABT3/zIAWP+9AAA///9wFBQUFBTk/8YAAACI//8UAAAAAHD//0AAN///pQEAAAAAX///cgCI//8UAAAAADL3/6sAAIj//xQAAAAAAAAAiP//FAAAAAAAAAA8//+rAgAAAABo//9cAIj//xQAAAAAACj//3QAiP//FAAp//+BAAAAl///EACI//8UAAAZ6//pFwAAAIj//xQAAAAAAAAAiP//CABC//2n/60AAJz//ACI//8gAAAAkP/u2v+4ADf//6gBAAAAAE///5UAAIj//xQAAAAAAAAAAAA3///IDwAg6v2j//+JAACI//8UAABb//+HAAAAAvb/ugAAAAAAsP/7BAAAAAAAALT/6AAAAAAAAEb//5AAAAAABc//9AwAAAAAAKD/5z///z4AAAAAAAAAAJH/yM//XwAAB/X/nf/xBAAAAAAAC9j/7xsAq///WQAAAAAAAAAAJP//eAAAAAAAAABp//9lAAAAAAAAABT//1wAAAAAAAf2/z0AAAAAAOj/iAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAEpfm+NVeTP//JACo//9KAAAAcP//WQAAAABcw+/xzm8IAAAA2//mBgAAAMv//yQAAAAAX8Pu9dWBEQAAAADM/7wAAAAAAAARk+P51kpY//8nAKj/5AAAAACo/+gAqP/kAAAAAKj/5AAAqP/sBlb//7EAAAAAqP/kAKj/5AAAADz//0AAAADk/6gAqP/kAAAAAKj/5AAAAABcw+/zz3IFAAAAqP/kDJvw8sBDAAAAAAANjeL50kNk//8kAKj/5AAAAAAAAAA6reP66bFCAAAAAED//0gAAAAAIK3x8rUnhf/oAAAAAAC///93AAAAAAAAAAB2//9kAAAAnf//PQAAAAA0/P+LAAAANf3/kAAAAAAAqf//YAAAAAAAABTN8FwAAAAAAAAAAAAAAOn/DwAAzf8tAAAAAAMwMBkABP8oALL/+wQAAAAAADH5uwEAAADr+Dkr6/0MAADQ//JZGjKV////LgAAAAAAAAAI/f+UAAAAAAAh//96AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAuz/TQAAAAAO5v/uVhc+2P/5KgAAAAAAAJT//wATyv//cRAQEBAQBAB7//+wMxpO3v/+MQAiJCQkJCQq//+LJAwAMv//yjwcXe7/3gUAGfT/8FIYRtz/9R8AAAAF3v/QAQAAAAAAh///tjUZR9X//1AAYP//qikdeP3/jwAAAAAAAACV/2QAAAAAAAAAAAAAA1Y8AAAAAAAAAAAAAAAAeBwAAAAAAAAAAAAAAAA55d8uAAAAAMD/iwAW+P+EITC6//98KM//eQAAnP/+GgAAAAAAlP//JgAAiP//IhAQHlbq//YSAACU//+3QBcsg/r/2ggAiP//IhAUL33y/+0dAACI//8iEBAQEBAPAIj//xQAAAAAAAAAAJr//7pCFyV7+f/LBgCI//8UAAAAAAAo//90AIj//xQAAuT/7UwaV/b/zgAAiP//FAAAAE///7kBAACI//9DNDQ0NDQaAIj//wgAAdz//f9KAACc//wAiP//IAAAAArb////uAAAkv//uD8WKID5/+ERAACI//8UAAAAAAAAAAAAAJL//+WBWqT////YDQAAiP//FAAAAcf/+CMAAACj//+hNRcvk///tQAAAAAAAAC0/+gAAAAAAAABz//+lTIaQb///4gAAAAAAABB//+2/98BAAAAAAAAAABJ//X6/xkAAAC1//L/rwAAAAAAAKH//1UAABLl//EhAAAAAAAAACT//3gAAAAAAAAq9v+hEBAQEBAQDgAU//9cAAAAAAAAuv+BAAAAAADo/4gAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAqP//50weXvX/7Q0AAAAAAAAAAAAAAAAAAH///7EvKJn///8kAAAAAAAAAAAAAAAAAAAAzP+8AAAAAAAAAAMAAAAAdf//EACo/+QAAAAAqP/oAKj/5AAAAACo/+QAAKj/5AAAnv//bAAAAKj/5AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAKj/5AAAAAAAAAAAAAAAAAAAAAAAZP//JACo/+QAAAAAAAAAAAAAAAAAAAAAAAAs//+DEwsAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAKT/8wsAAAAAAABU///DAAAAAAAAAAAAABD/5wAAAPP9BwAAAAAD+P+4AAT/KACr//8JAAAAAArX7BkAAAAAk/////+vAAAAN/T////////u/9gOAAAAAAAAANT/vQAAAAAAS///SAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAADP/+w0AAAAAAD30///////+YwAAAAAAAACU//8Apv///////////0QABrT////////8awAAAAAAAAAACP//eAAAAAB5////////6zIAAABQ+P//////+VYAAAAAaf//TAAAAAAAAAi6/////////4wAAAKl////////ugoAAAAAAAAAuv8cAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAlP//gwAAAAB8/+QHAHz//////pH/////6BMACPD/zAAAAAAAAEP//4QAAIj///////////9vAAAABpr/////////1h8AAIj//////////940AAAAiP//////////9ACI//8UAAAAAAAAAAAHnf/////////PHQAAiP//FAAAAAAAKP//dACI//8UAABR/P//////+D0AAIj//xQAAAAAmf//dQAAiP//////////gACI//8IAAB6///kAwAAnP/8AIj//yAAAAAAPf7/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AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAKT//958PiAUJ0BxRgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAFP//XAAAAAAAAACo/5QAAAAA6P+IAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAq//fAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAE/ygAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAcv/5FgAAmv/iBwAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAEX/8gQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAafX//////////8EAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABT//2YQBgAAAAAAY//YAAAPEOn/iAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAGLOX/vAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABP8oAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAjj/30AEvb/YwAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACK/7IAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAUcLXh9/ztyI87AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAU/////2QAAAAAAB7//x0A8P///4gAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAaP///1oAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAFP////9kAAAAAAAAAAAAAPD///+IAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAGjzzV4AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAKD/////////8AAAAAAAG5nd9wcAmP/EAOjgoSMAAAAAAAAAGQYAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACg/////////+YAAAAABdj///8IAJj/xADw///lDgAAAABE5f/wcwEAKdCvAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAChAQEBCP//9WAAAAAEn//4khAACY/8QAHXX//10AAAAP7P////+xNZ3/vgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABH/f+YAAAAAABs//cDAAAAmP/EAAAA4v+AAAAATP/hGkHl/////10AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAc6//SCAAAAAAAeP/kAAAAAJj/xAAAAMz/jAAAAECobgAAFqLz4ncBAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAFxv/1KQAAAAAAAHj/5AAAAACY/8QAAADM/4wAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAj///YAAAAAAAAACK/94AAAAAmP/EAAAAxv+gAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAU///owAAAAAAAAIs4f+tAAAAAJj/xAAAAJT/8D4HAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAJPH/4RwQEBAQAgCg//irGAAAAACY/8QAAAAOm/P/uAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAALz//////////yAAoP/wkA0AAAAAmP/EAAAACIvt/7gAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAADQ//////////8gAAw96P+hAAAAAJj/xAAAAIz/9VITAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAI3/2wAAAACY/8QAAADE/6QAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAB4/+QAAAAAmP/EAAAAzP+MAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAeP/kAAAAAJj/xAAAAMz/jAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAG7/9QEAAACY/8QAAADg/4IAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABN//97EAAAmP/EAA1l//9hAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAB+L///8IAJj/xADw///sEQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAkre//CACY/8QA8PK1LgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACAAAmP/EAAgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAJj/xAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACY/8QAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAmP/EAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAJj/xAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACY/8QAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACr/////GQDf///5AADD////FQAAAAAAAADF//9LAAAAANX//zcAAAAAAAAAAAAAALz/FAAAAAAAAAAAABCJ2fftwVcAAAAAAAAAAAAAl///XQAAAAAAAAAAABF9ze723ZsvAAAAAAAAAAAA3///+QAAAAAAjf///y8Anv//+iMAAAAAAAAAAADy/6gAAAAAAAAAAAAAAABI////JAAAAAAAAAAAAOP///8aACUsLCwsLCwsLCwMAAB06uNeAAAAAAAAAAAAW////xkAAAAAAAAzkNPu9+C0YgcAAAAAAAAAAABX8v///9wAAAAAAB14xeX558uCJgAAAAAAAAAAAA9ns9718tqnUwMAAAAAAAAAAAAAAAAAACb3/////zwAAAAAAF7////////////////AAAAAAAAAABuByO/55cN2GAAAAAAAwP//////////////////nAAAAAAADme03/by26dXBAAAAAAAAAAAABdvv9/47s6MKAAAAAAAAAB06uNeAAAAADnT8JwGAAAAAAAAAAAAAAAAAAAACzUAJSwsLCwsLCwsLCwsLCwgADoFAAAAAAAAAAAAAAAAAAAAAAAALYzR7fjkvnMSAAAAAAAAAAAAAAAAAz2Gtd3v+/DbxpFKCgAAAAAAAAAAAAAAAAAAAAAAjv/////sBQAAAAAAAAAAvP//////////892yZQoAAAAAAAAAAAAAACF7vuj68dmyZhYAAAAAAAC8//////////nqxpA/AAAAAAAAALz/////////////////7AC8/////////////////7gAAAAAAAAAH3m95/nx2bNnFwAAAAAAALz///9QAAAAAAAAAAAANP///9gAvP///1AAAAAAAAAAAAAAAEz///+4ALz///9QAAAAAAAAAACg/////2UAvP///1AAAAAAAAAAAAAAALz//////4sAAAAAAAAAAAAACO///////1QAvP////ouAAAAAAAAAAAA1P///0QAAAAAAAAAHnm85/n34rRsEgAAAAAAAAC8//////////7r059GAgAAAAAAAAAAAAAeebzn+fbhs2kRAAAAAAAAALz///////////HbplYDAAAAAAAAAAAABlSh1u355cmEMAAAAAAAwP//////////////////////NAC8////UAAAAAAAAAAAAHz///+QABb7////XAAAAAAAAAAAAAAAyP///6EAHf////83AAAAAAAAAHb////+FgAAAAAAAACg////uAAAOPz///91AAAAAAAAAAAU6f///5MAAA3k////wwAAAAAAAAAAAACc////8xsAQP////////////////////9oAAAAAAAAAAAl/////xQA0///7QAAt////wkAAAAAAAAB8///GgAAAAn8//wJAAAAAAAAAAAAAAC8/xQAAAAAAAAAABfe////////iQAAAAAAAAAAS///qQAAAAAAAAAAADbn////////+24AAAAAAAAAANP//+0AAAAAHvj//8AAADD///+pAAAAAAAAAAAA5P+bAAAAAAAAAAAAAAAASP///yQAAAAAAAAAAAr+///OAADc////////////SAA9////+yUAAAAAAAAAAJ///9QAAAAAAAib/v/////////ZOQAAAAAAAAeX///////cAAAAAHD1//////////uHBQAAAAAAAGTr///////////NLQAAAAAAAAAAAAAAAAHB//////88AAAAAAB4////////////////wAAAAAAAAG71//////////NxAAAAAMD//////////////////5wAAAAAW+n//////////9g9AAAAAAAAAWv1//////////2XBgAAAAA9////+yUAAAPm////dQAAAAAAAAAAAAAAAAAUgOycANz/////////////////vAC843EMAAAAAAAAAAAAAAAAAAADk/3/////////7VYAAAAAAAAAAAAIcuL///////////////KEEQAAAAAAAAAAAAAAAAAAA+b//////1AAAAAAAAAAALz////////////////hQQAAAAAAAAAAEZz8///////////0fQkAAAAAvP///////////////888AAAAAAC8/////////////////+wAvP////////////////+4AAAAAAAPl/v///////////aFDAAAAAC8////UAAAAAAAAAAAADT////YALz///9QAAAAAAAAAAAAAABM////uAC8////UAAAAAAAAACE/////4AAALz///9QAAAAAAAAAAAAAAC8///////nBAAAAAAAAAAAAFf///////9UALz/////ygIAAAAAAAAAANT///9EAAAAAAAPl/v///////////R/BgAAAAAAvP///////////////8EfAAAAAAAAAA+X+///////////8nsEAAAAAAC8////////////////1SoAAAAAAAAASdv///////////6kFAAAAMD//////////////////////zQAvP///1AAAAAAAAAAAAB8////kAAAtP///7UAAAAAAAAAAAAAH/7///9FAADW////dwAAAAAAAAC4/////1cAAAAAAAAA4P///3EAAACG////9ygAAAAAAAAAq////9kKAAAAVf////9WAAAAAAAAAAAt/f///3IAAED/////////////////////aAAAAAAAAAAAIP////8PAMf//+EAAKv///0AAAAAAAAAJv//6QAAAAA2///VAAAAAAAAAAAAAAAAvP8UAAAAAAAAAACd//+nNk3l//8tAAAAAAAAFuj/4xEAAAAAAAAAABLq///////////+QAAAAAAAAADH///hAAAAAJD///9TAAAAxv///iQAAAAAmkoAANb/jgADdmoAAAAAAAAAAEj///8kAAAAAAAAAAAv////gwAA3P///////////0gAcP////9UAAAAAAAAAADj//+PAAAAAAe5//////////////M8AAAAACTP////////3AAAAID//////////////6MBAAAAAH7//////////////+soAAAAAAAAAAAAAABn////////PAAAAAAAk////////////////8AAAAAAAIr//////////////4kAAADA//////////////////+cAAAAav//////////////90QAAAAAAJH//////////////74EAAAAcP////9UAAAc/////6gAAAAAAAAAAAAAACCT9f//nADc/////////////////7wAvP//7oMVAAAAAAAAAAAAAAAAnv/////////////8TQAAAAAAAAA82v////////////////////BRAAAAAAAAAAAAAAAAAEX///////+tAAAAAAAAAAC8//////////////////QwAAAAAAAAKOD////////////////DDgAAALz//////////////////nUAAAAAvP/////////////////sALz/////////////////uAAAAAAk3P///////////////9AYAAAAvP///1AAAAAAAAAAAAA0////2AC8////UAAAAAAAAAAAAAAATP///7gAvP///1AAAAAAAABm/////5sAAAC8////UAAAAAAAAAAAAAAAvP///////0wAAAAAAAAAAAC2////////VAC8//////9xAAAAAAAAAADU////RAAAAAAl3f///////////////8YTAAAAALz/////////////////5RcAAAAAACXd////////////////wRAAAAAAvP/////////////////tJAAAAAAAXf3//////////////9IUAADA//////////////////////80ALz///9QAAAAAAAAAAAAfP///5AAAFb////7FAAAAAAAAAAAAHX////mAwAAj////7cAAAAAAAAG9f////+ZAAAAAAAAH/////8qAAAABtH////IAwAAAAAAWf////w4AAAAAAC4////3wcAAAAAAAAAuv///9MEAABA/////////////////////0UAAAAAAAAAABv/////CgC8///VAACg///xAAAAAAAAAFf//7gAAAAAZ///pAAAAAAAAAAAAAAAAcD/FAAAAAAAAAAA5f/8DAAAdP//dAAAAAAAALP//kIAAAAAAAAAAAB3////zU45iP///7AAAAAAAAAAvP//1QAAAAnv///vBwAAAGr///+LAAAAQv//nA7I/4Emxv/tEAAAAAAAAABI////JAAAAAAAAAAAVf///zgAANz///////////9IAD3////7JAAAAAAAAAAp////SgAAAACI/////ptENmng////5w8AAEny////7v///9wAADv/////tVU2VLX/////WwAAAEP/////w2A5QXns////vwAAAAAAAAAAAAAa8P///////zwAAAAAAK7///0uLCwsLCwsLCwhAAAAAFf////8lkc0UrP/////RAAAISwsLCwsLCwsLCzZ////gAAAHff////WZjpAdef////gBwAAAF//////wFk0RJD5////jAAAAD3////7JAAAA+X///90AAAAAAAAAAAAL6X8/////5wA3P////////////////+8ALz/////9pUiAAAAAAAAAAAANf////+tSjht5v///9sDAAAAAABb+f/////Xl15HNDNCZpzo/////n4AAAAAAAAAAAAAAACh///5wP//+RIAAAAAAAAAvP///24sLCwwTZj6////tQAAAAAAG+X////+rVo3Nl+4/////8MCAAC8////biwsLDpUkOz/////bAAAALz///9uLCwsLCwsLCwsKAC8////biwsLCwsLCwsLB8AAAAX4f////62Xjo/YLz/////1wkAALz///9QAAAAAAAAAAAANP///9gAvP///1AAAAAAAAAAAAAAAEz///+4ALz///9QAAAAAABM/P///7MDAAAAvP///1AAAAAAAAAAAAAAALz///////+sAAAAAAAAAAAY/P///////1QAvP//////9CAAAAAAAAAA1P///0QAAAAY4v////6rWTY7ZL7/////yAgAAAC8////biwsLDNSo/7///+2AAAAABji/////qtZNjtkvv/////BBgAAALz///9uLCwsMk+c/f///8MAAAAAMPz////XbEI1UqL6////pAAAISwsLCwsLNH///9kLCwsLCwsCAC8////UAAAAAAAAAAAAHz///+QAAAI8P///2gAAAAAAAAAAADL////jQAAAEj////zBAAAAAAAPv//////3AAAAAAAAF/////jAAAAAAAv+f///3cAAAAAGe3///+EAAAAAAAAI/f///95AAAAAAAASv////89AAAACywsLCwsLCwsLCwstv///50AAAAAAAAAAAAX/////wUAsP//yQAAlP//5QAAAAAAAACI//+IAAAAAJj//3QAAAAAAAAAABRyx/T///Tap0wBAAAAAPf/7AAAAFj//4cAAAAAAGj//4wAAAAAAAAAAAAAq///9xYAAACt///ZAAAAAAAAALD//8kAAABc////mwAAAAAU+///6gMAAH/9///g3v/I9v//8EMAAAAAAAAASP///yQAAAAAAAAAAHr//+sCAAAAAAAAAAAAAAAAAAAAderjXgAAAAAAAAAAbv//+gsAAAAk+v///2EAAAAAFNz///+QAACU////mjT////cAACt////hAAAAAAAef///80AAACw////hwAAAAAAKPP///8lAAAAAAAAAAAArv///+X///88AAAAAADJ///kAAAAAAAAAAAAAAAAAAnn///6RAAAAAAAiP///74AAAAAAAAAAAAAAABK////8hMAAHT////QCgAAAAAe6v///0cAAAPk////iwEAAAAANPP///ocAAAAderjXgAAAAA50/GdBgAAAAAAAABBt////////+JWAAAAAAAAAAAAAAAAAAAAAABt6////////KgxAAAAAAAAAJH///+ZAAAAACX1////MAAAAABN/f///8FCAAAAAAAAAAAABmPr////awAAAAAAAAAAAAAJ8v//v2r///9pAAAAAAAAALz///9QAAAAAAAAYP////4HAAAAALn////tPwAAAAAAAFL2////ZgAAvP///1AAAAAAAAANoP////opAAC8////UAAAAAAAAAAAAAAAvP///1AAAAAAAAAAAAAAAAAAtP///+9BAAAAAAAAT/n///+LAAC8////UAAAAAAAAAAAADT////YALz///9QAAAAAAAAAAAAAABM////uAC8////UAAAAAA29f///8gKAAAAALz///9QAAAAAAAAAAAAAAC8////2f//+RMAAAAAAAAAdP///9L///9UALz///////+4AAAAAAAAANT///9EAAAAtf///+o6AAAAAAAAWvn///+KAAAAvP///1AAAAAAAABh/////ygAAAC1////6joAAAAAAABa+f///4EAAAC8////UAAAAAAAAFL/////NwAAAKL///+yBAAAAAAAR/r///4fAAAAAAAAAADI////RAAAAAAAAAAAvP///1AAAAAAAAAAAAB8////kAAAAJv////CAAAAAAAAAAAi/////zEAAAAJ9////zcAAAAAAID///////8eAAAAAACf////nAAAAAAAAHr////4JQAAAK/////OBQAAAAAAAAB+////8hcAAAAAA9X///+hAAAAAAAAAAAAAAAAAAAAZP///9wMAAAAAAAAAAAAEv////8BAKX//70AAIn//9kAAAAA3f////////////////////93AAAAAGHw////////////wSAAAADq//kEAABp//95AAAAACb1/9AHAAAAAAAAAAAAAKz//9UAAAAAif//wwAAAAAAAACl//+9AAAArf///0wAAAAAAMD///89AAAAKaj9///////yhREAAAcsLCwsLGf///9JLCwsLCwCAACg//+iAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAALP//8AAAAAAiP///7IAAAAAAABC////8AkAlP/mSgAo////3AAA7v//8gcAAAAAAALq///8BAAAu9jY1w0AAAAAAACw////TAAAAAAAAAAAU////7OU////PAAAAAAA5P//xgAAAAAAAAAAAAAAAABm////hQAAAAAAAAmRlJSOAQAAAAAAAAAAAAAAy////4EAAACX////bQAAAAAAAJr///9rAAA6////2QIAAAAAAAB1////hgAAAAAAAAAAAAAAAAAAAAAAAAAAAlPK////////w1UDAAAAAAAAAAAAAAAAAAAAAAAAAAhiz////////7pDAAAAAACw+Pj4MAAAAAAAvv///04AAAAc8v///oABAAAAAAAAAAAAAAAAF8n///s7AAAAAAAAAAAAWP///3gf////xgAAAAAAAAC8////UAAAAAAAAALz////IwAAAEn////7NgAAAAAAAAAAZv///+IAALz///9QAAAAAAAAAACq////rwAAvP///1AAAAAAAAAAAAAAALz///9QAAAAAAAAAAAAAAAARf////05AAAAAAAAAABm////9AgAvP///1AAAAAAAAAAAAA0////2AC8////UAAAAAAAAAAAAAAATP///7gAvP///1AAAAAk6v///9kUAAAAAAC8////UAAAAAAAAAAAAAAAvP///5H///9tAAAAAAAAANP//+6e////VAC8////yf///10AAAAAAADU////RAAARf////kxAAAAAAAAAABb////+x4AALz///9QAAAAAAAAAMj///92AABF////+TEAAAAAAAAAAFv////4GAAAvP///1AAAAAAAAAAwP///3wAAADd////OAAAAAAAAACx////UQAAAAAAAAAAyP///0QAAAAAAAAAALz///9QAAAAAAAAAAAAfP///5AAAAA9/////h0AAAAAAAAAef///9UAAAAAALr///93AAAAAADD///N////YAAAAAAA3v///1UAAAAAAAADx////7oAAE/////4LAAAAAAAAAAAB9r///+cAAAAAGj////vFgAAAAAAAAAAAAAAAAAAM/j///w4AAAAAAAAAAAAAA3////8AACZ//+xAAB9///NAAAACf3/////////////////////TwAAAHX////////////////gGQAArf//gw0l1f//PAAAAAXL//crAAAAAAAAAAAAAAB6///zCQAABtf//3IAAAAAAAAAmf//sQAAB/T///kLAAAAAAB4////iwAAAAAAT/r////jIgAAAAAs////////////////////DAAAxv//VwAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAXy//97AAAAAOD///9EAAAAAAAAANT///9TAJSqEgAAKP///9wACNPU1KkAAAAAAAAAzP///xgAAAAAAAAAAAAAAAAArv///0IAAAAAAAAAEOb///IdlP///zwAAAAAAvv//6kAAAAAAAAAAAAAAAAAv////BUAAAAAAAAAAAAAAAAAAAAAAAAAAAAATv///+4PAAAAhP///3EAAAAAAACU////VgAAZP///5EAAAAAAAAAKf///8sAAAAAAAAAAAAAAAAAAAAAAAAHZdr///////efMAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA+rPz//////8xVAgAAAAAAAAAAAAAAAM7///84AAAArP///3QAAAALetH38cdgAJKkoQAP1///yQAAAAAAAAAAALT///8wANT///8kAAAAAAAAvP///1AAAAAAAAAA7f///xQAAAC1////jQAAAAAAAAAAAAPn////LAC8////UAAAAAAAAAAAFfj///0bALz///9QAAAAAAAAAAAAAAC8////UAAAAAAAAAAAAAAAALL///+UAAAAAAAAAAAABK28vLwwALz///9QAAAAAAAAAAAANP///9gAvP///1AAAAAAAAAAAAAAAEz///+4ALz///9PAAAU2////+chAAAAAAAAvP///1AAAAAAAAAAAAAAALz///9J////zQAAAAAAADP///+noP///1QAvP///1H7///sFQAAAAAA1P///0QAALP///+JAAAAAAAAAAAAALv///+GAAC8////UAAAAAAAAACJ////lQAAs////4kAAAAAAAAAAAAAu////38AALz///9QAAAAAAAAAIj///+aAAAA6f///zsAAAAAAAAAChQUFAgAAAAAAAAAAMj///9EAAAAAAAAAAC8////UAAAAAAAAAAAAHz///+QAAAAAd7///90AAAAAAAAAM////95AAAAAABz////twAAAAAL+v//gu3//6MAAAAAHf////0RAAAAAAAAACb2////SATb////dAAAAAAAAAAAAABE/////TAAAA7p////awAAAAAAAAAAAAAAAAAADd3///+AAAAAAAAAAAAAAAAI////9wAAjv//pQAAcv//wQAAADD//////////////////////yYAADH+////33zR/2yo/v///64AACjx////////qQAAAACF//9vAAAAAAAAAAAAAAAAGfX//3YAC7r//8sJAAAAAAAAAI7//6UAAD3///+/AAAAAAAAMv///8wAAAAgnfv//////+15DAAALP///////////////////wwAAOz/+xAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA9////NgAAABb////1BgAAAAAAAACM////iQAeAAAAACj////cAAAAAAAAAAAAAAAAAe3///kEAAAAAAAAAAAAAAAAM/j//+wKAAAAAAAAAJz///9sAJT///88AAAAABn///+LHZDZ9+rIcxEAAAAACPn//8gABV6+5/bZnjQAAAAAAAAAAAAAAAAAAc////96AAAAADP////XDgAAAAAd7P//8RAAAGX///+PAAAAAAAAACr////8CwAAAAAAAAAAAAAAAAAAAABD5///////43sUAAAAAAAAACUsLCwsLCwsLCwsLCwsIAAAAAAAAAAdh+z//////9srAAAAAAAAAAAAAFH////uDAAAKP7//68AAAAc1v///////5vm//wAADb9//9MAAAAAAAAABT6///lAQCH////ggAAAAAAALz///9QAAAAAAAAVP///8wAAAAK+P///yIAAAAAAAAAAAAAMURERBcAvP///1AAAAAAAAAAAACo////ZQC8////UAAAAAAAAAAAAAAAvP///1AAAAAAAAAAAAAAAAn3////LgAAAAAAAAAAAAAAAAAAAAC8////UAAAAAAAAAAAADT////YALz///9QAAAAAAAAAAAAAABM////uAC8////TAAFwf////IxAAAAAAAAALz///9QAAAAAAAAAAAAAAC8////Ktb///8tAAAAAACS////WKf///9UALz///86lf///6UAAAAAANT///9EAAr3////IAAAAAAAAAAAAABT////1QAAvP///1AAAAAAAAAAhf///5sACvf///8gAAAAAAAAAAAAAFP////PAAC8////UAAAAAAAAACE////oQAAAMv////BDgAAAAAAAAAAAAAAAAAAAAAAAADI////RAAAAAAAAAAAvP///1AAAAAAAAAAAAB8////kAAAAACC////zgAAAAAAACX////+HwAAAAAALP////MEAAAASf///1W8///lAAAAAF7////HAAAAAAAAAAAAbv///81p////wgIAAAAAAAAAAAAAAKj///+8AACC////zQIAAAAAAAAAAAAAAAAAAJ/////IBAAAAAAAAAAAAAAAA/////IAAIL//5kAAGb//7UAAAAMLCxU///kLCwsLGX//9AsLCwCAACj////xAoAvP8UAEv8///+IQAAKLT7///mewQAAAA8/P+5AQAAAAAAAAAAAAAAAABt///3Ytn//8MVAAAAAAAAAACC//+ZAAB3////iAAAAAAAAAT2///7CgB4+v//5eD/zPj//+pAACz///////////////////8MABH//8EAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAgv//7gMAAABF////zgAAAAAAAAAAX////7gAAAAAAAAo////3AAAAAAAAAAAAAAAAFf///+2AAAAAAAAAAAYLDBMlPb///pUAAAAAAAAAED+///HAgCU////PAAAAAA0////s/P////////pPwAAADP///+cGsb/////////iwMAAAAAAAAAAAAAAFP////qDAAAAAAAi////9xpOkB67P///FgAAABH////1AAAAAAAAAB5/////yMAAAAAAAAAAAAAAAAAAAAAcP/////EVwQAAAAAAAAAAADc/////////////////7wAAAAAAAAAAAAIY9D/////TAAAAAAAAAAAAWn5////dAAAAI7///0oAAAI2f/////////////8AAAAsf//qwAAAAAAAABr////mgAAOP///94BAAAAAAC8////UAAAAAYohvj///E2AAAAOP///98AAAAAAAAAAAAAAAAAAAAAALz///9QAAAAAAAAAAAAa////5kAvP///1AAAAAAAAAAAAAAALz///9QAAAAAAAAAAAAAAA3////4AAAAAAAAAAAAAAAAAAAAAAAvP///1AAAAAAAAAAAAA0////2AC8////UAAAAAAAAAAAAAAATP///7gAvP///0kAnP////pFAAAAAAAAAAC8////UAAAAAAAAAAAAAAAvP///zCH////jQAAAAAF6///+g+t////VAC8////SBXw////SQAAAADU////RAA3////3wAAAAAAAAAAAAAAE/////4LALz///9QAAAAAAAAALv///98ADf////fAAAAAAAAAAAAAAAT/////QgAvP///1AAAAAAAAAAuP///4YAAAB2/////+iDMgAAAAAAAAAAAAAAAAAAAAAAyP///0QAAAAAAAAAALz///9QAAAAAAAAAAAAfP///5AAAAAAJP////8nAAAAAAB8////wQAAAAAAAADk////NwAAAIv///8dg////ygAAACd////gAAAAAAAAAAAAAG9////9///8yEAAAAAAAAAAAAAAAAZ8f///0QU8////jcAAAAAAAAAAAAAAAAAAFP////zJAAAAAAAAAAAAAAAAAD+///tAAAAAAAAAAAAAAAAAAAAAAAAV///twAAAABr//+hAAAAAAAA1f///0MAALz/FAAArv///1MAAAAACB8WAQAAAAAO3//sGQAAAAAAAAAAAAAAAAAAALP/////+oEEAAAAAAAAAAAAAAAAAAAArf///1IAAAAAAAAAxv///z0AR///oxHH/4Ery//vEgAAAAAAAABI////JAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAMf//60AAAAAWv///7EAAAAAAAAAAEH////MAAAAAAAAKP///9wAAAAAAAAAAAAAABrl////QQAAAAAAAAAAjP///////8c4AAAAAAAAAAja///6KwAAlP///zwAAAAAT/////////////////s5AABT////j83///////////+VAAAAAAAAAAAAAAHT////cgAAAAAAAABt5///////////0kYAAAAAEPX///9/AAAAAAA59f////80AAAAAAAAAAAAAAAAAAAAAHD/////pTUAAAAAAAAAAAAA3P////////////////+8AAAAAAAAAAAAAEG0/////0wAAAAAAAAAIMH/////kwAAAADb//+0AAAAgf///5xCMljI/////AAAAFT///AEAAAAAAAAx////0oAAAHk////PQAAAAAAvP///////////////LUiAAAAAFv///+0AAAAAAAAAAAAAAAAAAAAAAC8////UAAAAAAAAAAAAET///+7ALz/////////////////JAC8////biwsLCwsLCwsHgAAWv///70AAAAAAAAAAAAAAAAAAAAAALz//////////////////////9gAvP///1AAAAAAAAAAAAAAAEz///+4ALz///9FZf////9uAAAAAAAAAAAAvP///1AAAAAAAAAAAAAAALz///82NP///+gEAAAAUP///7cAsf///1QAvP///1UAc////+EMAAAA1P///0QAW////7QAAAAAAAAAAAAAAADo////LgC8////UAAAAAAAAEL+////PABb////tAAAAAAAAAAAAAAAAOj///8rALz///9QAAAAAAAARP7///9IAAAACMn////////qrGkeAAAAAAAAAAAAAAAAAMj///9EAAAAAAAAAAC8////UAAAAAAAAAAAAHz///+QAAAAAADH////gQAAAAAA0////2UAAAAAAAAAnv///3cAAADO///iAEj///9qAAAA3f///zkAAAAAAAAAAAAAH/H//////2UAAAAAAAAAAAAAAAAAAG7///+8fv///5oAAAAAAAAAAAAAAAAAABrt////YwAAAAAAAAAAAAAAAAAA+v//6QAAAAAAAAAAAAAAAAAAAAAAAIH//40AAAAAlf//eQAAAAAAAOj///87AAC8/xQAAAwYGBgJAAAAAAAAAAAAAAAAov//UgAAAAAAAAAAAAAAAAAAAGX3/////7sCAAAAAAAAAAAAAAAAAAAAANX///8oAAAAAAAAAJz///9kAACfTwAA1f+OAAR8bgAAAAAAAAAASP///yQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA/8//9oAAAAAGn///+lAAAAAAAAAAA2////2wAAAAAAACj////cAAAAAAAAAAAAAA3M////oAAAAAAAAAAAAIz//////7xWCAAAAAAAAACI////ggAAAJT///88AAAAAGr/////sVgzQIr2////4AgAZf////T/+I5DN2ja/////0gAAAAAAAAAAABY////5gkAAAAAAAAAFnfx////////4WoLAAAAAACX/////7ZUM0WT+v/2////QAAAAAAAAAAAAAAAAAAAAABP9v//////x1gFAAAAAAAAANz/////////////////vAAAAAAAAAAJZdP//////+4zAAAAAAAAIur////nUQAAAAAW////bQAAAun//4AAAAAABML///wAAAAT////MAAAAAAAI/////AHAAAAj////5oAAAAAALz//////////////7FUBAAAAABq////owAAAAAAAAAAAAAAAAAAAAAAvP///1AAAAAAAAAAAAAz////yQC8/////////////////yQAvP///////////////7QAAGn///+nAAAAAAAAkP//////////kAC8///////////////////////YALz///9QAAAAAAAAAAAAAABM////uAC8////avX/////wQIAAAAAAAAAALz///9QAAAAAAAAAAAAAAC8////OgDZ////TgAAAK////9fALP///9UALz///9fAATQ////kQAAANT///9EAGr///+jAAAAAAAAAAAAAAAA2P///zwAvP///1AAAAAGJHj1////0gAAav///6MAAAAAAAAAAAAAAADY////OwC8////biwsLDFMlfr////ZAwAAAAAOo////////////rtDAAAAAAAAAAAAAADI////RAAAAAAAAAAAvP///1AAAAAAAAAAAAB8////kAAAAAAAaf///9oAAAAAKf////gQAAAAAAAAAFj///+3AAAS/f//ogAM+v//rAAAHP///+8DAAAAAAAAAAAAAABj/////70AAAAAAAAAAAAAAAAAAAADzv////H//+wTAAAAAAAAAAAAAAAAAAG7////rwAAAAAAAAAAAAAAAAAAAPX//+QAAAAAAAAAAAAAAAAAAAAAAACq//9jAAAAAL7//1AAAAAAAADI////sAMAvP8UAAAAAAAAAAAAAAAAAAAAAAAAVv//nQAAACej5ffbhw0AAAAAAI7/////////jQAAAIP//+sAAAAAAAAAAAH3///+CAAAAAAAAAB6////iAAAAAAAAOP/mwAAAAAAAAAAAAAAAEj///8kAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABQ////IwAAAABp////pAAAAAAAAAAANf///9wAAAAAAAAo////3AAAAAAAAAAAAArC////zwsAAAAAAAAAAACM/////////+VFAAAAAAAw+///2AcAAACU////PAAAAAAILlZ9UAAAAAAANfT///9cAG3/////9TgAAAAADMP///+4AAAAAAAAAAAC1////2sAAAAAAAAAWPH/////////////5DcAAAAADdb///////////+usf///zgAAAAAAAAAAAAAAAAAAAAAABWC7f//////5XsVAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAB6I7f//////43IMAAAAAAAAAKj///+4EQAAAAAAQf///zAAADv//+oKAAAAAABM///8AAAAAOz//0kAAAAAAH7///+eAAAAADP////wCAAAAAC8/////////////////9grAAAAav///6MAAAAAAAAAAAAAAAAAAAAAALz///9QAAAAAAAAAAAANf///8gAvP////////////////8kALz///////////////+0AABq////owAAAAAAAJD//////////5AAvP//////////////////////2AC8////UAAAAAAAAAAAAAAATP///7gAvP////L///////97AAAAAAAAAAC8////UAAAAAAAAAAAAAAAvP///zsAef///6sAABH6///zDAC0////VAC8////YwAANfz///03AADT////RABq////owAAAAAAAAAAAAAAANf///89ALz/////////////////9C0AAGr///+jAAAAAAAAAAAAAAAA2P///zsAvP/////////////////xMAAAAAAAAAA0n+7//////////6EFAAAAAAAAAAAAyP///0QAAAAAAAAAALz///9QAAAAAAAAAAAAfP///5AAAAAAABL5////MgAAAH////+tAAAAAAAAAAAT/f//8wQAU////1wAAMH//+0BAFz///+sAAAAAAAAAAAAAAAAhf/////sGgAAAAAAAAAAAAAAAAAAADb9//////9kAAAAAAAAAAAAAAAAAABx////5hQAAAAAAAAAAAAAAAAAAADw///fAAAAAAAAAAAAAAAAAAAAAAAA0///OQAAAADn//8oAAAAAAAAcP/////TXcT/FAAAAAAAAAAAAAAAAAAAAAAAHO7/3AwAADXx///////QCwAAAH7////yZeT///9pAACh///aAAAAAAAAAAAU////6gAAAAAAAAAAXP///6QAAAAAAADx/6kAAAAAAAAAAAAAAABI////JAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAlf//3gAAAAAAW////7AAAAAAAAAAAED////NAAAAAAAAKP///9wAAAAAAAAAAA3C////3hgAAAAAAAAAAAAAAAAEIlbQ////+jYAAAADzP///j0AAAAAlP///zwAAAAAAAAAAAAAAAAAAAB2////swBh/////3QAAAAAAAAi/f///Q0AAAAAAAAAXf///+AGAAAAAAAAS/7///6nOBAWRsL////0JgAAAAAav/////////+rDL7///8mAAB06uNeAAAAAAAAAAAAAAAAAAtw4v//////+J8wAAAAAAAAAAAAAAAAAAAAAAAAAAAAPqz8///////VYAUAAAAAAAAAAAHw///iCAAAAAAAAFz///8UAABj//+qAAAAAAAAF////AAAAADc//9fAAAAAADZ////RAAAAAAA1v///1YAAAAAvP///24sLCwsOXDi////5hcAAFz///+zAAAAAAAAAAAAAAAAAAAAAAC8////UAAAAAAAAAAAAEX///+6ALz///9uLCwsLCwsLCwsBgC8////////////////tAAAW////7QAAAAAAACQ//////////+PALz///9uLCwsLCwsLCwsV////9gAvP///1AAAAAAAAAAAAAAAEz///+4ALz///////Se////+zcAAAAAAAAAvP///1AAAAAAAAAAAAAAALz///88ABr8///0BwBa////ngAAtP///1QAvP///2QAAACL////0gQA0f///0QAXP///7MAAAAAAAAAAAAAAADo////LgC8////////////////4T0AAABc////swAAAAAAAAAAAAAAAOr///8kALz////////////////TOAAAAAAAAAAAAAAEOHe29///////pwAAAAAAAAAAAMj///9EAAAAAAAAAAC8////UAAAAAAAAAAAAHz///+QAAAAAAAArv///4QAAADQ////UQAAAAAAAAAAAMr///8vAI////4XAAB7////KgCV////ZQAAAAAAAAAAAAAAQv3//////7sBAAAAAAAAAAAAAAAAAAAAmP/////IAQAAAAAAAAAAAAAAAAAt+P///kcAAAAAAAAAAAAAAAAAAAAA6///2gAAAAAAAAAAAAAAAAAALf//////////////////////KgAAAAbD/////////5NJCAAAAAAAAAAAAAAAAAAAAb3//DgAAAHW//50OKT//4UAACX7///0MwAw8////EoA1P//uwAAAAAAAAAAIf///90AAAAAAAAAAE7///+wAAAAAAAAAAAAAAAAAAAAAAAAAAAASP///yQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAANr//5kAAAAAAEf////NAAAAAAAAAABe////uQAAAAAAACj////cAAAAAAAAABHK////4CEAAAAAAAAAAAAAAAAAAAAAA7P////CAAAAdP///5gAAAAAAJT///88AAAAAAAAAAAAAAAAAAAAIP///9UAUP////8XAAAAAAAAAMj///8sAAAAAAAABNv///9jAAAAAAAAA+L///9sAAAAAAAAn////7gAAAAAAAJSsuH447JMAADg///+CAA9////+yUAAAAAAAAAAAAAAAAAAAVe0////////8JAAAAAAAAAAAAAAAAAAAAAAABSz////////8VOAQAAAAAAAAAAAAAS////lQAAAAAAAABp///+AwAAev//igAAAAAAAAT///wAAAAA3f//YAAAAAA1//////////////////+zAAAAALz///9QAAAAAAAAEtf///+QAAA5////3QAAAAAAAAAAAAAAAAAAAAAAvP///1AAAAAAAAAAAABu////lwC8////UAAAAAAAAAAAAAAAvP///1AAAAAAAAAAAAAAADn////fAAAAAAAAGCwsLCx9////hAC8////UAAAAAAAAAAAADT////YALz///9QAAAAAAAAAAAAAABM////uAC8//////ZBAr7////cDQAAAAAAALz///9QAAAAAAAAAAAAAAC8////PAAAs////0MAov///z0AALT///9UALz///9kAAAACNn///9wAMz///9EADj////eAAAAAAAAAAAAAAAS/////gwAvP////////////zKcw8AAAAAOP///94AAAAAAAAAAAAAABX/////DQC8///////////////OAwAAAAAAAAAAAAAAAAAAAApZz/////8/AAAAAAAAAADI////RAAAAAAAAAAAvP///1AAAAAAAAAAAAB8////kAAAAAAAAFD////TAAAd////7gYAAAAAAAAAAACD////ZADI///PAAAANf///2QAyv///x4AAAAAAAAAAAAAFeb///7p////dAAAAAAAAAAAAAAAAAAAABH2////OwAAAAAAAAAAAAAAAAAH0v///5IAAAAAAAAAAAAAAAAAAAAAAOb//9YAAAAAAAAAAAAAAAAAAFf/////////////////////+wUAAAAAC5/+//////////SbKAAAAAAAAAAAAAAAAHT//4AAAAA2//+1AAAL9v/kAAB8////gAAAAEr8///zYf///4EAAAAAAAAAACz////SAAAAAAAAAABD////uwAAAAAAAAAAAAAAAAAAAAAAAAAAAEj///8kAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAB////9UAAAAAAAY////9AUAAAAAAAAAiv///4sAAAAAAAAo////3AAAAAAAABbR////3h8AAAAAAAAAAAAAAAAAAAAAAAAq/////g8AIfX///M7LCwsLCym////XSwsBgAAAAAAAAAAAAAAAAX////qADX////7AAAAAAAAAACv////PgAAAAAAAGL////bBAAAAAAAAEH////fAAAAAAAAABT9///+GAAAAAAAAAAAAAAAAAAU/v//1AAAcP////9UAAAA4////xoAAAAAAAAAAAFLwv//////nAAAAAAAAAAAAAAAAAAAAAAAvP/////+sjsAAAAAAAAAAAAAAAAAGNTU1GkAAAAAAAAAav///QIAAHj//5UAAAAAAAAJ///8AAAAAOf//1QAAAAAkf//////////////////+xYAAAC8////UAAAAAAAAABL////5AAAC/n///8dAAAAAAAAAAAAADpQUFAcALz///9QAAAAAAAAAAAArP///2QAvP///1AAAAAAAAAAAAAAALz///9QAAAAAAAAAAAAAAAL+P///yIAAAAAAAAAAAAAgv///2gAvP///1AAAAAAAAAAAAA0////2AC8////UAC/7OzsMwAAAAAATP///7gAvP////lIAAAd7////6EAAAAAAAC8////UAAAAAAAAAAAAAAAvP///zwAAFH///+HAOb//9sAAAC0////VAC8////ZAAAAAA8/v//7xLD////RAAK+P///x8AAAAAAAAAAAAAUf///9YAALz///9uLCwsKhgCAAAAAAAAAAr4////HwAAABFQUFAhAABW////1QAAvP///1AAAAA2/v///z8AAAAAAAAAAAAAAAAAAAAAAAO3////jgAAAAAAAAAAyP///0QAAAAAAAAAALb///9ZAAAAAAAAAAAAhv///4kAAAAAAAAG7P///x8AaP///5kAAAAAAAAAAAAAPP///5kH+f//iAAAAALs//+eBvn//9cAAAAAAAAAAAAAAbX///+hVf////kxAAAAAAAAAAAAAAAAAAAA7P///yAAAAAAAAAAAAAAAAAAjv///9UIAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACA/////////////////////9cAAAAAAAAAMZ3s//////////p+AAAAAAAAAAAAAC74/8gEAAAAXf//gQAAANH//wwAn////0YAAAAAav////////8yAAAAAAAAAAAg////2QAAAAAAAAAASv///68AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABk///9EgAAAAAAAOT///9BAAAAAAAAANH///9WAAAAAAAAKP///9wAAAAAABzY////3B0AAAAAAAAADigoKBsAAAAAAAAAB/////8mAGD//////////////////////yQAO0RERAMAAAAAAAAb////2QAE9P///xcAAAAAAAAAy////yoAAAAAAAXe////XAAAAAAAAABm////ugAAAAAAAAAA6////z0ADDw8PDAAAAAAAAAAYf///5MAAD3////7JAAACv7//84AAAAAAAAAAAAAAAA5sP7//5wAAAAAAAAAAAAAAAAAAAAAALz///qgKgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAF7///8SAABj//+1AAAAAAAAJ////AAAAAP7//82AAAAA+j///////////////////9vAAAAvP///1AAAAAAAAAAFP////4GAAC3////hQAAAAAAAAAAAATp////LAC8////UAAAAAAAAAAAGfr///0bALz///9QAAAAAAAAAAAAAAC8////UAAAAAAAAAAAAAAAALb///+MAAAAAAAAAAAAAMv///8zALz///9QAAAAAAAAAAAANP///9gAvP///1AAy////z8AAAAAAFT///+yALz///9sAAAAAFf/////WAAAAAAAvP///1AAAAAAAAAAAAAAALz///88AAAF6f//yin///96AAAAtP///1QAvP///2QAAAAAAJP///+JtP///0QAALX///+IAAAAAAAAAAAAALn///+IAAC8////UAAAAAAAAAAAAAAAAAAAtf///4gAAAABtf//3RAAwP///4cAALz///9QAAAAAKj////NAQAAAABJjIyMQQAAAAAAAAAAWf///68AAAAAAAAAAMj///9EAAAAAAAAAACd////hgAAAAAAAAAAALP///9vAAAAAAAAAJX///9qALH///89AAAAAAAAAAAAAATw///LNf///0IAAAAAqf//0jH///+QAAAAAAAAAAAAAHL////wGQC9////1wkAAAAAAAAAAAAAAAAAAOz///8gAAAAAAAAAAAAAAAARP7///gwAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAGiwskP//pSwsLCyk//+XLCwgAAAAAAAAAAAAAjXV//b//////4oAAAAAAAAAAAjT//MkAAAAAGj//3gAAADI//8YAJD///9jAAAAAACN///////IAAAAAAAAAAAADv///+YAAAAAAAAAAFf///+cAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAqf//ygAAAAAAAACO////rgAAAAAAAD7////zCwAAAAAAACj////cAAAAACLf////2xwAAAAAAAAAAEL////VAAAAAAAAADD/////FABg//////////////////////8kAMP///8xAAAAAAAAa////6YAALb///9xAAAAAAAAJv7///IEAAAAAABn////1QIAAAAAAAAAYP///98BAAAAAAAAFP3///83AA/8///4EQAAAAAAA9P///85AAAAderjXgAAAC////+DAAAAAAAAAAAAAAAAAAAonfmcAAAAAAAAAAAAAAAAAAAAAAC8844cAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABI////KwAAO///9xEAAAAAAGn///wAAAAq///9EAAAAEj////qLCwsLCwsLCyD////zAAAALz///9QAAAAAAAAADP////5AgAAS/////guAAAAAAAAAABr////3QAAvP///1AAAAAAAAAAAbL///+vAAC8////UAAAAAAAAAAAAAAAvP///1AAAAAAAAAAAAAAAABK////+jUAAAAAAAAAAE/////dAAC8////UAAAAAAAAAAAADT////YALz///9QALf///9kAAAAAAB4////nQC8////UAAAAAAApP////AfAAAAALz///9QAAAAAAAAAAAAAAC8////PAAAAIv///x3///9HAAAALT///9UALz///9kAAAAAAAL3///87b///9EAABH////+TAAAAAAAAAAAFf////7HwAAvP///1AAAAAAAAAAAAAAAAAAAEf////5MAAAABHf//+0XP////0rAAC8////UAAAAAAg+P///2AAAAAAav///64AAAAAAAAAAHX///+kAAAAAAAAAADI////RAAAAAAAAAAAYf///+YMAAAAAAAAACb7////MwAAAAAAAAA3////tQXy///gAQAAAAAAAAAAAAAArv//9mj///QGAAAAAGL///tn////SQAAAAAAAAAAADP5////YAAAJPX///+XAAAAAAAAAAAAAAAAAADs////IAAAAAAAAAAAAAAAEuT///9lAAAAAAAAAAAAAAAAAAAAAAAAAHnp6HAAAAAAAAAAAAAAAAAAAAAAAKD//2wAAAAAuP//WwAAAAAAAAAAAAAAAAAAvP8cUs7////+LQAAAAAAAACR//9jAAAAAABd//+AAAAA0P//DABi////1AoAAAAABtr/////OwAAAAAAAAAAAAD6///9BgAAAAAAAAB2////iQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAev//4UAAAAAAAAAKfz///9bAAAAABLZ////lwAAAAAAAAAo////3AAAACjk////2hsAAAAAAAAAAAAR+f///2cAAAAAAAnB////0QAAYP//////////////////////JACK////vAcAAAAAKO3///9MAABG////8zMAAAAAD8n///+bAAAAAAAG4v///1QAAAAAAAAAACf/////dAAAAAAAAqL////zCQAAvv///58AAAAAAI7////EAAAAAAAAAAAAAABV////OAAAAAAAAAAAAAAAAAAAAAAaRgAAAAAAAAAAAAAAAAAAAAAATxEAAAAAAAAAAAAAAAAAAAAAAAAADqjy1D0AAAAAAAAAIP///2UAAATw//+EAAAAABDe////EQAAff//0AAAAACk////mwAAAAAAAAAAHf7///8qAAC8////UAAAAAAAAACw////0gAAAAC8////6TkAAAAAAABU9////1gAALz///9QAAAAAAAAEKn////5KQAAvP///1AAAAAAAAAAAAAAALz///9QAAAAAAAAAAAAAAAAAL3////tPwAAAAAAAD3v////YgAAvP///1AAAAAAAAAAAAA0////2AC8////UACB////0AQAAAAK3////2cAvP///1AAAAAAAA/g////wwMAAAC8////UAAAAAAAAAAAAAAAvP///zwAAAAo////6P//uAAAAAC0////VAC8////ZAAAAAAAAET////6////RAAAALj////qOgAAAAAAAFf4////jAAAALz///9QAAAAAAAAAAAAAAAAAAAAuP///+o6AAAAMvf///3///+ZAAAAvP///1AAAAAAAIz////lCwAAACb////+WQAAAAAAACjq////agAAAAAAAAAAyP///0QAAAAAAAAAAA7t////tQsAAAAAABzV////zAAAAAAAAAAAANn///ZF////hQAAAAAAAAAAAAAAAGf///+8//+1AAAAAAAc////w///+AoAAAAAAAAAAA3b////rQAAAABr/////04AAAAAAAAAAAAAAAAA7P///yAAAAAAAAAAAAAAAKr///+eAAAAAAAAAAAAAAAAAAAAAAAAAED/////NwAAAAAAAAAAAAAAAAAAAADK//9CAAAAAOL//zAAAAAAAAAAAAAAAAAAALz/FAAFvv///4gAAAAAAABF/v+vAAAAAAAAN///sQAAC/X/5QAACu3////ZZDg7ctf//////38AAAAAAAAAAAAA1v///ycAAAAAAAAAmv///2YAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAADP///9BAAAAAAAAAACQ/////ZdDNWfe////7BQAAAAAAAAAKP///9wAAC/q////7kYsLCwsLCwsLBMAAJH/////uFo3QnLj/////1QAAAAAAAAAAAAAAAAApP///zwAAAAAGvf////caTo7fvD///+8AQAAALv////2iUE3a97////tHgAAAAAAbP///88BAAAAAAAAAAAAsv////++XDk/Z9T/////hAAAADr/////u1I0Urn////6MAAAAAAAAAAAAAAAev//6wIAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAIv////qBQAAAAAAAAHq//+pAAAAj////pc/M2DX/////6A2aPb//3UAAAAL9P///0kAAAAAAAAAAADI////iAAAvP///24sLCwsNl6//////24AAAAAHef////+qlg1Nl+5/////7EAAAC8////biwsLDpWlPD/////agAAALz///9uLCwsLCwsLCwsKwC8////UAAAAAAAAAAAAAAAAAAd6P////+vWzc1V6j9////qQAAALz///9QAAAAAAAAAAAANP///9gAvP///1AAJvz////JVjZa0v////MVALz///9QAAAAAAAAPv3///9+AAAAvP///24sLCwsLCwsLCwLALz///88AAAAAMb//////1cAAAAAtP///1QAvP///2QAAAAAAAAAnP///////0QAAAAa4/////6qWDY5Yrz/////yQkAAAC8////UAAAAAAAAAAAAAAAAAAAABrj/////qpYNkC1///////eFAAAALz///9QAAAAAAAQ7f///4EAAAAAsP////+/Yz82VJ74////6g8AAAAAAAAAAMj///9EAAAAAAAAAAAAW//////heD4wRYjv////9jQAAAAAAAAAAAB8////yP///ykAAAAAAAAAAAAAAAAg/////f//bgAAAAAAANb//////7sAAAAAAAAAAACk////4xIAAAAAALb////rGQAAAAAAAAAAAAAAAOz///8gAAAAAAAAAAAAAGD////fMywsLCwsLCwsLCwVAAAAAAAAAABx/////2gAAAAAAAAAAAAAAAAAAAAA8v//GAAAAAz+//0IAAAAAAAAS5CQkEcAAAC8/xQAAGL///+rAAAAAAAT5f/mFAAAAAAAAAHa//xvN6T//4kAAABN/P/////////////////+TQAAAAAAAAAAAJ////9cAAAAAAAAAND///8uAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAB3///1BwAAAAAAAAAACsH/////////////90QAAAAAAAAAACj////cAADp//////////////////90AAANxP///////////////34AAAAAAAAAAAAAAAAAAKT///88AAAAAABW/f/////////////eFAAAAAAU3v/////////////6RwAAAAAACOX///9NAAAAAAAAAAAAABPO////////////////rQUAAAAAev/////////////+YAAAAAAAAAAAAAAAAKD//6IAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAC9/////yAAAAAAAAAAof//+h4AABLq//////////SR/////////+YQAAAAW/////EGAAAAAAAAAAAAc////+MCALz//////////////////8QHAAAAAAAs4////////////////7kHAAAAvP/////////////////9cgAAAAC8//////////////////wAvP///1AAAAAAAAAAAAAAAAAAACzk////////////////wQsAAAC8////UAAAAAAAAAAAADT////YALz///9QAACE//////////////9qAAC8////UAAAAAAAAACH/////DkAALz/////////////////RAC8////PAAAAABj/////+4HAAAAALT///9UALz///9kAAAAAAAAAA/k//////9EAAAAACff////////////////yBQAAAAAvP///1AAAAAAAAAAAAAAAAAAAAAAJ9/////////////////mIgAAAAC8////UAAAAAAAAHD////1HAAAABfY////////////////9DwAAAAAAAAAAADI////RAAAAAAAAAAAAAB7////////////////+lAAAAAAAAAAAAAAH/7//////80AAAAAAAAAAAAAAAAAANn//////ygAAAAAAACQ//////90AAAAAAAAAABg/////UAAAAAAAAAX6v///7oBAAAAAAAAAAAAAADs////IAAAAAAAAAAAABby////////////////////fAAAAAAAAAAAQf////83AAAAAAAAAAAAAAAAAAAAHv//7gAAAAA2///bAAAAAAAAAG3///+2AAAAvP8UAAB9////pgAAAAAArf/+RwAAAAAAAAAAOvP//////9EMAAAAAE3n///////////WaPn///EnAAAAAAAAAABo////mAAAAAAAAA38///yAgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAvP//twAAAAAAAAAAAAALov//////////3j8AAAAAAAAAAAAo////3AAA+P//////////////////dAAAAAyX/P//////////510AAAAAAAAAAAAAAAAAAACk////PAAAAAAAAEvj//////////+wEwAAAAAAABS3///////////fNwAAAAAAAHH////IAAAAAAAAAAAAAAAAEJn8///////////1fwQAAAAAAABp8//////////rUQAAAAAAAAAAAAAAAADG//9XAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAi////+oFAAAAAAAAAEL///+gAAAALur///////5iFeX///////I/AAAAALf///+mAAAAAAAAAAAAAB//////QwC8/////////////////6wSAAAAAAAAABSi/f//////////83ADAAAAALz////////////////MOgAAAAAAvP/////////////////8ALz///9QAAAAAAAAAAAAAAAAAAAAE6H8///////////5egIAAAAAvP///1AAAAAAAAAAAAA0////2AC8////UAAAAYH8//////////luAAAAvP///1AAAAAAAAAABc3////eDgC8/////////////////0QAvP///zwAAAAADPP///+VAAAAAAC0////VAC8////ZAAAAAAAAAAATP//////RAAAAAAAEZz8///////////1hAcAAAAAALz///9QAAAAAAAAAAAAAAAAAAAAAAARnPz/////////////7ikAAAAAvP///1AAAAAAAAAF2////6IAAAAAFKb/////////////yjUAAAAAAAAAAAAAyP///0QAAAAAAAAAAAAAAEni////////////yy0AAAAAAAAAAAAAAADB//////9xAAAAAAAAAAAAAAAAAACS/////+EAAAAAAAAASv//////LQAAAAAAAAAm9P///4cAAAAAAAAAAE//////cQAAAAAAAAAAAAAA7P///yAAAAAAAAAAAAAw/////////////////////3wAAAAAAAAAAAB66ehwAAAAAAAAAAAAAAAAAAAAAEf//8QAAAAAX///sQAAAAAAAAAt/////18AALz/FAAo7v///3cAAAAAYv//kgAAAAAAAAAAAAAqp+f43IcNAAAAAAAAEGm84fjz1qBNAwBm////1w4AAAAAAAAAKf///+IAAAAAAABV////twAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACfj//3IAAAAAAAAAAAAAAAA3k9Tv+OK2ZQgAAAAAAAAAAAAAKP///9wAAPj//////////////////3QAAAAAACZ8wuP48dqtXw0AAAAAAAAAAAAAAAAAAAAApP///zwAAAAAAAAADGK03vbu0pk5AAAAAAAAAAAAAD+c1/P227NZCAAAAAAAAAro////RQAAAAAAAAAAAAAAAAAAJnrB4fb03bdtGAAAAAAAAAAAABp4xuj77cF1EQAAAAAAAAAAAAAAAAAA7P/7EAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA6p8tQ9AAAAAAAAAAAAyv///2UAAAAZkNz66rpCAAAbmuT646EoAAAAABb7////VAAAAAAAAAAAAAAAyv///6EAvP//////////++jQkDsAAAAAAAAAAAAAACWAwOn68NeyYRAAAAAAAAC8//////////npxIw8AAAAAAAAALz//////////////////AC8////UAAAAAAAAAAAAAAAAAAAAAAAI32+5/n55rt1GAAAAAAAALz///9QAAAAAAAAAAAANP///9gAvP///1AAAAAAJo3N7/zvyocfAAAAALz///9QAAAAAAAAAAAo9v///6QAvP////////////////9EALz///88AAAAAACd////NAAAAAAAtP///1QAvP///2QAAAAAAAAAAACk/////0QAAAAAAAAAIXy+6Pr447ZvFAAAAAAAAAC8////UAAAAAAAAAAAAAAAAAAAAAAAAAAhfL7o+vXiuXrW///gGQAAALz///9QAAAAAAAAAFP////+NQAAAAAAKYO95vb55c6RRgEAAAAAAAAAAAAAAMj///9EAAAAAAAAAAAAAAAAB06j0er55cyTPQEAAAAAAAAAAAAAAAAAY//////8GAAAAAAAAAAAAAAAAAAAS/////+bAAAAAAAAAAr4////5gAAAAAAAAAHz////8oFAAAAAAAAAAAAmv////gvAAAAAAAAAAAAAOz///8gAAAAAAAAAAAAMP////////////////////98AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAL//////s1zK/1qP9/////YcAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAADP////MwAAAAAApP///10AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAEb///8tAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAEf//wQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAADP8///7dAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAHuX//88NAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAl6v////////////////9rAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAcv///4wAAAAAC/L///MLAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACL///nAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAcP////+9QwAAAAAAAAAAAAAAAQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAsfHx8QAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACnO//////////////VmAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABf6///pBAAAAF////+fAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA0P//owAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAB9///////am2NJOC84TnGi3WUAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA1Gm2/P///npvnoYAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAmP///1IAAADC///8KQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAFv7//14AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAFPp///////////////////JAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAvP8UAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABr3///AAAAv////oAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAFr///8aAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAD4Lo////////////////1Q8AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAALz/FAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAi////zAAnf//+iAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABUKGttvv+vnr0aZxLAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAC8/xQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAj////////sAFr///8aAAAAAAAAAABY////////lAAAAAAAM4CAgCkAAAAAACwsLCwsLCwsLCwsLCwsGABS////aQAAAAAAAAtpuOf69defRAAAAADo////CAAAAAAAAAAAAAAAAAAAAAAhh8zx++3DehUAAAAAAAAAAAAAAAAAAAAArP///0QAAAAAACOLz/P326xNAwAAAAAAAAAAAAAAKmR5a08UAAAAAAJZuu7545wgAJD///9MAOj///gAAAAAAAAAAAAAAAAAY+XseQAAAAAAZufrdQAA6P///wgAAAAAAAAAAAAAAADo////CADo///MAAp00fXglxcAAAA5qN/4458mAAAA6P//0QAEX8Xr9taJFQAAAAAAAAAhh8zx++7EehQAAAAAAOj///AABG/N8+/NexQAAAAAAAAABFa65PjglhsAmP///0QAAAAAAAAAAAAFEAAAAAAegsfo+vLRkCcAAAAAAABM////pAAAAAAA6P///wgAAAAAABD////kADn////vBgAAAAAAAAC7////bwAv////7QIAAAAABfT///sMAAAAAAPx////NQAAmP///7UAAAAAAAvi////TgA4////8AYAAAAAAAAAsf///3YAAOD///////////////9oAAAAAAAAA16q3PBuAEj///9kAFby369oBgAAAAAAAAAAAAEeIAMAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAI////////7AAW/v//XgAAAAAAAAAAWP///////5QAAAAAAMT///+wAAAAAAD//////////////////4wAALX//9QAAAAAAEnp//////////+1EAAA6P///wgAAAAAAAAAAAAAAAAAAABt+v/////////wXQAAAAAAAAAAAAAAAAAAAKz///9EAAAAAHD7/////////84jAAAAAAAAAAAhv///////igAAAAy2////////8TiQ////TADo///4AAAAAAAAAAAAAAAAHv3///87AAAAIf7///83AOj///8IAAAAAAAAAAAAAAAA6P///wgA6P//1RHH///////YEQB7////////9UsAAOj//9QHr////////+cuAAAAAABt+v/////////xUAAAAADo///wBr7////////sPwAAAAAAFMP////////sLZj///9EAOj//+gAK6fm/rQAAAB1+P/////////6cAAAAAAATP///6QAAAAAAOj///8IAAAAAAAQ////5AAA2f///0sAAAAAAAAT+///+xUAAOL///8wAAAAADr/////SAAAAAA0////5wEAAA/n////SgAAAACI////rAAAANX///9NAAAAAAAAEfn///sYAADg////////////////aAAAAAAAEM//////cABI////ZABY/////9saAAAAAAAAAGrm///qfQgAAAAAgaioRgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACP///////+wAAND//6MAAAAAAAAAAFj///////+UAAAAAEH//////i0AAAAA//////////////////+MAAAh9v//QQAAAEX7/////////////7wBAOj///8IAAAAAAAAAAAAAAAAAACN//////////////9lAAAAAAAAAAAAAAAAAACs////RAAAAI7/////////////5x4AAAAAAAAL4f///////0MAAALD///////////lov///0wA6P//+AAAAAAAAAAAAAAAAB7+////OwAAACL+////NwDo////CAAAAAAAAAAAAAAAAOj///8IAOj//9+b/////////5FX///////////zGADo///YiP//////////3gkAAACN//////////////5oAAAA6P//8Yr///////////o1AAAABtL//////////9Wj////RADo///oN/L///+0AABr//////////////9eAAAAAEz///+kAAAAAADo////CAAAAAAAEP///+QAAHv///+hAAAAAAAAZP///7EAAACX////cAAAAAB8/////4gAAAAAc////50AAAAAVv///9kGAAAn+f//8BkAAAB0////pAAAAAAAAGT///+wAAAA4P///////////////1cAAAAAALT//////3AASP///2QAWP//////xwAAAAAAAIL////////PIwAABej//2AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAj////OLCwoAACL///nAAAAAAAAAAAPLCxX////lAAAAAC9//+5//+oAAAAAP//////////////////jAAAAHv//60AAAXh////z183Qo78////SQDo////CAAAAAAAAAAAAAAAAABK/////65MNFXB////9xsAAAAAAAAAAAAAAAAArP///0QAAEr////7kUIxVcb///+/AAAAAAAAZ//////LscIHAABv/////7BMM1bI//////9MAOj///gAAAAAAAAAAAAAAAAAZufsfAAAAAAAaejreQAA6P///wgAAAAAAAAAAAAAAADo////CADo///3/LNMPIP5///y4PuJQEOb/v///30A6P//7/jQWTNTvv////9mAABK/////7dQNVfH////9ywAAOj/////7XQ3On30////0wUAAIH/////q0oyVsj//////0QA6P//7s3/////tAAD7P///8paNEem////6wkAAABM////pAAAAAAA6P///wgAAAAAABD////kAAAe/v//8AYAAAAAALj///9SAAAAS////7AAAAAAvf/////IAAAAALP///9RAAAAAAC1////bgAAs////2gAAAAAF/v///IIAAAAAAC+////TQAAACYsLCwsLCwsx////7cBAAAAACT////8iUAUAEj///9kABA9fff///84AAAAABv8/////////+9pN53///81AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAI////xAAAAAAARv///y0AAAAAAAAAAAAANP///5QAAAA4///bCun//SYAAAAAAAAAAAAAAAAAAAAAAAAAAAAG2P/8HQAlt+j/vgcAAAAAif///5QA6P///wgAAAAAAAAAAAAAAAAA1P///5AAAAAAAq7///9/AAAAAAAAAAAAAAAAAKz///9EAADV////VwAAAAAExP///0IAAAAAAJD///+EAAAAAAAB5v///5YAAAAABcH/////TADo///4AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAOj///8IAAAAAAAAAAAAAAAA6P///wgA6P///6wAAAAAa/////9tAAAAAJX///+4AOj////JCAAAAAG8////rQAA1P///5cAAAAABLP///+xAADo////8igAAAAAOvv///9LAAXu////jgAAAAAFvv////9EAOj/////3WY0PUUAI////+MIAAAAAJT/7b4pALT//////////+wAAOj///8IAAAAAAAQ////5AAAAL3///9MAAAAABL6///sBgAAAAn2///uAgAAB/b//f3/+wwAAALv///4DAAAAAAAH/T//+oMO////8QBAAAAAACx////UgAAAAAZ/f//5gMAAAAAAAAAAAAAb////+YVAAAAAABe////kQAAAABI////ZAAAAAB6////cgAAAABk///9VApQ6f/////////aAQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACP///8QAAAAAAAn4//9yAAAAAAAAAAAAADT///+UAAAAtf//aAB8//+gAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAGhQAAAAAAEX///+vAOj///8IBG/N8+/NexQAAAAAMP///+sKAAAAAAAj2KZzMAAAAAAEVrrk+OCWGwCs////RAAw////swAAAAAAADH///+cAAAAAACY////VAAAAAAAOv///+8NAAAAAAAt/////0wA6P//+AAFaMft9taJFQAAAAAAAAAAAAAAAAAAAAAAAADo////CAAAAAAf5////5cAAOj///8IAOj///82AAAAAA/////8BwAAAAA9////zgDo////SAAAAAAARf///9AAMP///+oLAAAAAAAd+f//+hMA6P///4IAAAAAAACe////oQBH////6wkAAAAAACr/////RADo////0w8AAAAAACX////ZAgAAAAALHgAAAAC0///////////sAADo////CAAAAAAAEP///+QAAABf////oQAAAABi////kwAAAAAAtP///zAAAED//9DR//9IAAAy////uAAAAAAAAABz////d7r///kqAAAAAAAAUP///6kAAAAAcf///4cAAAAAAAAAAAAAN/r///1BAAAAAAAAev///z8AAAAASP///2QAAAAAJ////44AAAAAhv//uQAAABzF///////0OwAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAj////EAAAAAAAAvP//twAAAAAAAAAAAAA0////lAAAMv//6ggAEfP/+yEAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABCip////uADo////Dr7////////sPwAAAHL///+bAAAAAAAAAAAAAAAAAAAUw////////+wtrP///0QAcv///2cAAAAAAAAA5///1gAAtP////////////wAAHX///+jAAAAAAAAANT///9MAOj///gNvP///////+cvAAAA6P///wgAAAAA7P///wgA6P///wgAAAAQ1v///7MDAADo////CADo////EAAAAAAA+P//4gAAAAAAIP///9QA6P///xIAAAAAABz////fAHL///+eAAAAAAAAAL3///9RAOj///8tAAAAAAAARf///9QAev///50AAAAAAAAA0////0QA6P///0oAAAAAAAAB4v///7JBBwAAAAAAAAAAtP//////////7AAA6P///wgAAAAAABD////kAAAADPT///AGAAAAtv///zQAAAAAAGj///9wAACB//+Vlf//iAAAcf///2wAAAAAAAAAA87///L///+CAAAAAAAAAATp///1CwAAAMv///8lAAAAAAAAAAAAEuH///+AAAAAAAAAAIP///8lAAAAAEj///9kAAAAAAz///+XAAAAAER8fE4AAAAAA2fN9+6sKwAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAI////xAAAAAAAAHf///UGAAAAAAAAAAAANP///5QAAK7//30AAACQ//+ZAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAnbJ7D4fz//////7gA6P///4////////////o1AACO////bQAAAAAAAAAAAAAAAAAG0v//////////1bb///9EAI7///////////////////gAALT////////////8AACN////cwAAAAAAAACn////TADo///4mf//////////3woAAOj///8IAAAAAOz///8IAOj///8IAAAGv////8oKAAAA6P///wgA6P///wgAAAAAAPj//+AAAAAAACD////UAOj///8IAAAAAAAQ////4ACO////bwAAAAAAAACN////bADo///+BAAAAAAAABn////sAJH///9wAAAAAAAAAKj///9EAOj///8QAAAAAAAAAEz8//////rNmmAYAAAAAB4sav///7MsLCgAAOj///8IAAAAAAAQ////5AAAAACh////TAAAEPr//9QAAAAAAAAc////qwAAwf//WVn//8UAAK////8gAAAAAAAAAAA0/P/////YBwAAAAAAAAAAjP///1cAACT////BAAAAAAAAAAAAAbX////AAwAAAAAAAACE////IAAAAABI////ZAAAAAAI////mAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACP///8QAAAAAAAAz////QQAAAAAAAAAAADT///+UACv+//USAAAAHvv/+RsAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACC6//////////b///+4AOj/////7XQ3On30////0wUAof///2AAAAAAAAAAAAAAAAAAgf////+rSjJWyP//////RACh////////////////////BwC0/////////////AAAof///2MAAAAAAAAAl////0wA6P///v7QWTNTvv////9oAADo////CAAAAADs////CADo////CAABpP///94WAAAAAOj///8IAOj///8IAAAAAAD4///gAAAAAAAg////1ADo////CAAAAAAAEP///+AAof///2AAAAAAAAAAff///4EA6P//9wAAAAAAAAAM/////QCi////YwAAAAAAAACc////RADo////CAAAAAAAAAAAPMv//////////KQVAAAAAEz///+kAAAAAADo////CAAAAAAAEP///+QAAAAAQv///6IAAF////91AAAAAAAAAND//+UAB/j//xkZ///5CADr///TAAAAAAAAAAAAAM//////bQAAAAAAAAAAACv///+uAAB+////XgAAAAAAAAAAAHr////qGgAAAAAAAAAAhP///yAAAAAASP///2QAAAAACP///5gAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAj////EAAAAAAAAAez//4UAAAAAAAAAAAA0////lACm//+SAAAAAACj//+RAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABfr////7rGEYTY1////uADo////8igAAAAAOvv///9LAI7///9wAAAAAAAAAAAAAAAABe7///+OAAAAAAW+/////0QAj////////////////////wwAHiwsqf///3EsLCsAAJX///9tAAAAAAAAAKL///9MAOj////JCAAAAAG8////sQAA6P///wgAAAAA7P///wgA6P///wgAhf///+wmAAAAAADo////CADo////CAAAAAAA+P//4AAAAAAAIP///9QA6P///wgAAAAAABD////gAI7///9vAAAAAAAAAIz///9sAOj///8FAAAAAAAAG////+sAkf///3EAAAAAAAAAqf///0QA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//8tAAAAAAAARf///9QAMf///+sMAAAAAAAi9cmXTQB6////nQAAAAAAAADT////RAA2////jAAAAAAAAAAAAAAAAAAAAACY////VAAAAAAAVP///+UGAAAAAAAf/f///0wA6P///xIAAAAAABz////jAADo////CAAAAADs////CADo////UPv///1UAAAAAAAAAOj///8IAOj///8IAAAAAAD4///gAAAAAAAg////1ADo////CAAAAAAAEP///+AAMf///+kKAAAAAAAc+f//+hQA6P///4cAAAAAAACj////ngBF////7QsAAAAAAC7/////RADo////CAAAAAAAAAAFLFgNAAAAAABg////tgAAAEz///+kAAAAAADa////PAAAAAAAUf///+QAAAAAACb///+LR////1cAAAAAAAAAAALq//+Rr///SAAASf//spT//+wCAAAAAAAAAACt////PbP///9CAAAAAAAAAAAP9v//j27///81AAAAAAAAAAO+////yAUAAAAAAAAAAAAG5P//9QQAAAAASP///2QAAAAAAOD///QVAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAj////EAAAAAAAAAB////9UAAAAAAAAAAA0////lAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAMv///8pAAAAABbc////uADo///+BAAAAAAAABn////sAADV////lgAAAAACsP///4EAkf///3AAAAAAAAAAqP///0QAANv///U1AAAAAAAnzKmAQwAAAAAAmP///1QAAAAAAAv2////hAAAAAADtP////9MAOj///8IAAAAAAAQ////5AAA6P///wgAAAAA7P///wgA6P////////+qAAAAAAAAAADo////CADo////CAAAAAAA+P//4AAAAAAAIP///9QA6P///wgAAAAAABD////gAADV////lAAAAAADsf///7EAAOj////1LAAAAAA//f///0sABO7///+RAAAAAAbC/////0QA6P///wgAAAAAAAB8+v//gwAAAAAAe////6QAAABM////pAAAAAAAtv///7QBAAAACs/////kAAAAAAAAx///zYj///AIAAAAAAAAAAAAof//xuX/9QgAAAj1/+jG//+iAAAAAAAAAABT////twAt/P//3gsAAAAAAAAAAKX//8y1///SAAAAAAAAAACE////7yAAAAAAAAAAAClOvv///5EAAAAAAEj///9kAAAAAAB0////zFcvAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAI////xAAAAAAAAAAA2v//mQAAAAAAAAAANP///5QAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACl////3mQ2RHrt/////7gA6P//9wAAAAAAAAAM/////QAASf////+2TzVVw/////YaAKL///9jAAAAAAAAAJz///9EAABS////+5xSNEGA8P///28AAAAAAJj///9UAAAAAAAAl/////+nSDFTwv//////TADo////CAAAAAAAEP///+QAAOj///8IAAAAAOz///8IAOj//////////DsAAAAAAAAA6P///wgA6P///wgAAAAAAPj//+AAAAAAACD////UAOj///8IAAAAAAAQ////4AAASf////+zTjRWxP////csAADo/////+92NzqA9v///9IEAAB//////61KMlbK//////9EAOj///8IAAAAAAAAPv////+jSzJFkfz///9hAAAATP///6QAAAAAAG//////ulEzW9P89f//5AAAAAAAAGj///3V//+ZAAAAAAAAAAAAAFb///v//7MAAAAAtP//+///VgAAAAAAAAAR5////C0AAJf///+SAAAAAAAAAABD///89f//bwAAAAAAAABI/v///30sLCwsLCwsHgDc////+pIFAAAAAABI////ZAAAAAAAAHny////9AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACP///8QAAAAAAAAAAJX//94AAAAAAAAAADT///+UAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAP////////////6H///+4AOj///8FAAAAAAAAG////+sAAACL//////////////9iAACR////cQAAAAAAAACp////RAAAAJP//////////////8MEAAAAAACY////VAAAAAAAAA3f///////////cq////0wA6P///wgAAAAAABD////kAADo////CAAAAADs////CADo//////f////hEQAAAAAAAOj///8IAOj///8IAAAAAAD4///gAAAAAAAg////1ADo////CAAAAAAAEP///+AAAACL//////////////5nAAAA6P///5b///////////o2AAAABtP//////////9m6////RADo////CAAAAAAAAACl///////////////GAwAAAEz///+kAAAAAAAN5f//////////kt7//+QAAAAAAAAR+P//////OQAAAAAAAAAAAAAP+v////9pAAAAAGr/////+g8AAAAAAAAAoP///48AAAAR6f///jwAAAAAAAAAAd//////+RMAAAAAAAAR7P///////////////7QA3P//5UAAAAAAAAAASP///2QAAAAAAAAAONv///QAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAj////EAAAAAAAAAABQ////IwAAAAAAAAA0////lAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAB1/f///////7QY////uADo////MQAAAAAAAEn////UAAAAAG36//////////FdAAAAev///58AAAAAAAAA1v///0QAAAAAcPr//////////6gNAAAAAAAAmP///1QAAAAAAAAAH8/////////wNZj///9MAOj///8IAAAAAAAQ////5AAA6P///wgAAAAA7P///wgA6P///8ck6f///60AAAAAAADo////CADo////CAAAAAAA+P//4AAAAAAAIP///9QA6P///wgAAAAAABD////gAAAAAG36//////////FPAAAAAOj///8Pv/////////BDAAAAAAAVx////////+0urP///0QA6P///wgAAAAAAAAAB5n+//////////+rDAAAAABM////pAAAAAAAADbr////////uArc///kAAAAAAAAAKr/////2gAAAAAAAAAAAAAAAL7/////HwAAAAAf/////74AAAAAAAAARv///+QNAAAAAFz////aCQAAAAAAAACA/////6kAAAAAAAAAKP////////////////+0ANz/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AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA6P///wgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACs////RADo////CAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAADD////3WzI9AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAADH////hAgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA0P///QwAAAAASP///2QAAAAAAPL//+UIAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAj////EAAAAAAAAAAAAgv//7gMAAAAAAAA0////lAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAADo/////+92NzqA9v///9IEAAAAAAAAAAAAAAAAAAAAAAAAAH//////rUoyVsr//////0QAAAAAAAAAAAAAAAAAAAAAAAAAAAAAmP///1QAAAAAAAADNHVwAAAAAAAAJ/X///oNAOj///8IAAAAAAAQ////5AAA6P///wgAAAAA7P///wgA6P///wgAAAbO////1AkAAADo////CAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAOj///8IAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAArP///0QAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAC4f//////8AEAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACH////gAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAJj///8fAAAAAEj///9kAAAAAAf///+uAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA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AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAI////xAAAAAAAAAAAAABu///5CwAAAAAANP///5QAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAJj///9UAAAAAAAAAAAGX63d9vvpz5A+AAAAAAAAAAAAAAAAAAAAAAAAAAAAAOj///8IAAAAAOz///8IAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAADo////CAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAKz///9EAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAALB7PvvvlkAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAB+////OQAAAABI////ZAAAAAAi////kgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACP///8QAAAAAAAAAAAAAKf///0oAAAAAADT///+UAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAADt////BwAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAaf///4UAAAAASP///2QAAAAAbf///34AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAj////OLCwoAAAAAAAAAADk//+PAAAPLCxX////lAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAQ/v//+AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAADb////5gT0UAEj///9kAA86dvP///9KAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAI////////7AAAAAAAAAAAn///1AAAWP///////5QAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABw/s////8wAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABzv//////cABI////ZABY///////eBgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACP///////+wAAAAAAAAAAFr///8aAFj///////+UAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACk//////9rAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAB7e/////3AASP///2QAWP/////oKQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAj////////sAAAAAAAAAAAAAAAAAABY////////lAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAApP////+mAwAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAB2iw3/JuAEj///9kAFfz4rVyDAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAKT75rFRAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABI////ZAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAASP///2QAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAEj///9kAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABI////ZAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAASP///2QAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAEj///9kAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABI////ZAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAASP///2QAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAEj///9kAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACMlgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA3ja+OTImwQAAAAAAAAAAAAAAAAFV6zi+OKbJAAAAAAAAAAAAAAAAAAAJrz3xykAAAAAAAAAAAAAAAAAAAAAAAAAABiR5u2MAgAAAAAAAAAAAAAAAAAIjufywYgRAAAAAAAAACJkdAEAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABhMZHiQjGhAHAAAAAAAAAAB3/68AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAJb//////1AAAAAAAAAAAAAAAABN3f///7hv0PInAAAAAAAAAAAAAAAAD+L////PAAAAAAAAAAAAAAAAAAAAAAAAAE7u/////1UAAAAAAAAAAAAAAAABtf////tGAAAAAAAASsH//44AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAEy9LZ4Ofu9Xm9v////////////3048qymYB6/P+RAQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAADb+/////6wAAAAAAAAAAAAAAAeZ////8FAAAFP/iwAAAAAAAAAAAAAAAHT//////gQAAAAAAAAAAAAAAAAAAAAAAF/9//////+aAAAAAAAAAAAAAAAAcv////9vAAAAAAA5wv////ETAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAtAcJ/O9v////////////////////////////////////////XNpHhEDAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACy//////IaAAAAAAAAAAAAABDB////5SoAAABU/6UAAAAAAAAAAAAAAACY/////90AAAAAAAAAAAAAAAAAAAAAAEL8////sBn8rQAAAAAAAAAAAAAAHfT///+1AAAAABCb/v////98AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA0esD5///////////94sKhgWxYRTEgGBELBAAAAAAFFCJc/v////////////rAcB4AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAo/v////9xAAAAAAAAAAAAAA3K////6icAAAAAj/+HAAAAAAAAAAAAAAAAXv////9ZAAAAAAAAAAAAAAAAAAAAABLo////yQcC/ZoAAAAAAAAAAAAAAKX////xHAAAAEzn///////rDAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAHHnY/////////+u7ilopBQAAAAAAAAAAAAAAAAAAAAAAAAAU3v///1I2YpG/8P//////wVQDAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAm//////VBAAAAAAAAAAAAAO7////9TQAAAAACOn/OAAAAAAAAAAAAAAAAAKR8t1cAAAAAAAAAAAAAAAAAAAAAACf////7x8AJv9tAAAAAAAAAAAAAC3+////ZgAAB5D/////////dAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAqqP3//////++nZygAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAFwP///6oAAAAAAAAnZ7n8////200AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAF/j/////RAAAAAAAAAAAAACM/////1QAAAAAAHj/wAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAy/v///1sAAGj/LwAAAAAAAAAAAACu////ygEAGMfaWhK2////6goAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACCn/f/////2n0kFAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAif////EaAAAAAAAAAAAAH5X9////qgsAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAIT/////sQAAAAAAAAAAAAA9/v///5EAAAAAACf39ioAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAvv///7kAAADB4AAAAAAAAAAAAAAw/v///jgALuKbCAAArf///3UAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAnD0/////+RzEQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAARf7///9tAAAAAAAAAAAAAAAAOOj////QEQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA3v////+iUAAAAAAAAAAAAJ2v///9MGAAAAABTU/14AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAATP////onAAAf/oEAAAAAAAAAAAAAsv///6IAPO92AAAAIPj//+wLAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAHMb/////7XUIAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAFef////MAgAAAAAAAAAAAAAAAAAq8////8EDAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAB2/////5AAAAAAAAAAAAAAiP////w0AAAAABTQ/m8AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAtX///+TAAAAkfsbAAAAAAAAAAAANP////geQfVrAAAAALH///9+AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAP+n/////phUAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAKn////9NAAAAAAAAAAAAAAAAAAAAHj/////cAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAJ6f///+4SAAAAAAAAAAAAFfX///+MAAAAAE3n9VkAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAFj////0FgAAEvSgAAAAAAAAAAAAAK////+NOPN3AAAAAEz////yEQAAAAAAADwYAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAVPv////uTwAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAE7/////kwAAAAAAAAAAAAAAAAAAAAAW/v///+kDAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAcP////9yAAAAAAAAAAAAAIj////lDAAAQ7L/wyoAAAAAAEAyAAAAAAAANeTt9/vXLQAAAAAAAAAAAAAAAAAAAALV////iAAAAH39JwAAAAAAAAAAACn+///xNeuWAAAAAAXb////kQAAAAAAAAHYVAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAVPv////OIAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA/l////5g4AAAAAAAAAAAAAAAAAAAAAAOT/////PAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAB+X////eBgAAAAAAAAAAABDy////fU2M2v27SQAAAAAAAADOVwAAAAAAAADJ/////1wAAAAAAAAAAAAAAAAAAABX////8hMAAA7sqAAAAAAAAAAAAACg////kde9BAAAAABt/////iQAAAAAAABI6AYAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAOPr///+9DQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACR/////1cAAAAAAAAAAAAAAAAAAAAAAADb/////18AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAGv/////WQAAAAAAAAAAAABp///////7xnAYAAAAAAAAAABG3gMAAAAAAAAAu/////YQAAAAAAAAAAAAAAAAAAAB1P///4QAAACD/i0AAAAAAAAAAAAe+v//9MzhFAAAAAAG5v///7MAAAAAAAAAwn0AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAFOP////ABwAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAq+////7kAAAAAAAAAAAAAAAAAAAAAAAAE9f////9aAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAXi////zAEAAAAAAAAAAAAAwP///6IzCgAAAAAAAAAAAAAAxGsAAAAAAAAADPP///+bAAAAAAAAAAAAAAAAAAAATf////QUAAAW87AAAAAAAAAAAAAAkv////37NgAAAAAAX/////9EAAAAAAAAPfIRAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAKj////UDwAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAuv////cjAAAAAAAAAAAAAAAAAAAAAAAAPf//////NgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABl/////0MAAAAAAAAAAAAAC/r///87AAAAAAAAAAAAAAAASegIAAAAAAAAAGP/////LQAAAAAAAAAAAAAAAAAAAMD///+NAAAAk/4zAAAAAAAAAAAAFPX/////egAAAAAAAM7////VAAAAAAAAAcqHAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAD7////2KgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAATf////98AAAAAAAAAAAAAAAAAAAAAAAAAKP/////5QIAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAE3v///70AAAAAAAAAAAAAADv////2BQAAAAAAAAAAAAAABNZ1AAAAAAAAAADH////twAAAAAAAAAAAAAAAAAAADP////4GQAAK/uiAAAAAAAAAAAAAIL/////yQIAAAAAADn/////cwAAAAAAAGDuEQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAADG////cgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA9f////ZBgAAAAAAAAAAAAAAAAAAAAAAAC39/////3kAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAYf////84AAAAAAAAAAAAAABi////zwAAAAAAAAAAAAAAAHHjCQAAAAAAAAAq/////0IAAAAAAAAAAAAAAAAAAACo////mgAAAL/1GwAAAAAAAAAAAAzt////+y8AAAAAAACA/////RoAAAAAAA3ncgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAz////2QUAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAGj/////RAAAAAAAAAAAAAAAAAAAAAAAAATM/////98IAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABNz///+yAAAAAAAAAAAAAAAAdf///7AAAAAAAAAAAAAAACf2XgAAAAAAAAAAj////84AAAAAAAAAAAAAAAAAAAAb+////icAAFn/fgAAAAAAAAAAAABy/////4wAAAAAAAAAuv///8YAAAAAAACJ0gUAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAlP///2UAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAzo////pwAAAAAAAAAAAAAAAAAAAAAAAACW//////g0AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAGP////+LgAAAAAAAAAAAAAAAHL///+kAAAAAAAAAAAAAAfKvAEAAAAAAAAABuv///9cAAAAAAAAAAAAAAAAAAAAgP///7AAAA/k4gkAAAAAAAAAAAAF4////+oPAAAAAAAAANX///+FAAAAAAA29zYAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAANj///UJAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACC////8RkAAAAAAAAAAAAAAAAAAAAAAAB9//////xYAAAAAAAAAAAAAAAAAAAAABRwtOT49tyrXhDg////pwAAAAAAAAAAAAAAAABb////swAAAAAAAAAAAAGn7x0AAAAAAAAAAFb////kBQAAAAAAAAAAAAAAAAAAA+P///88AACd/1oAAAAAAAAAAAAAYv////9nAAAAAAAAAADe////WAAAAAAR334AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABD///+1AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAZ9f///28AAAAAAAAAAAAAAAAAAAAAAAGH//////pXAAAAAAAAAAAAAAAAAAAAEpD5////34ppftj4/////CUAAAAAAAAAAAAAAAAAH////9QAAAAAAAAAAAGO+0sAAAAAAAAAAAC6////eAAAAAAAAAAAAAAAAAAAAE/////NAABG/78BAAAAAAAAAAAAAdf////YAwAAAAAAAAAAxf///zwAAAAMxq8BAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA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AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAP////fAAAAAAAAAAAAAAAAAAAAAAAnoIAAAAAAAAAAAAAAAAAAEL/////NgAAAAAAAAAAAAAAAAAjmfv////kaQUAAAAAAAAAAAAAAAAAAAAAjP/////YFgAAAAAAAHX////7IgAAAAAAAAAAAAAAAAAAAAAAAAZiu+z78M2SOAAAAAAAAAAAAAAAAEn////CAAAAAAAAAACwlQAAAAAAAM3///0gMvjgEgAAAAAAAAAAAAAAFwMAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAANv//68AAAAAAAAAAAAAAAAAAAAAM/wqAAAAAAAAAAAAAAAAAAHO////qQAAAAAAAAAAAAAAFGrG/////8haBQAAAAAAAAAAAAAAAAAAAAAAZf/////iGwAAAAAAAA/t////oAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACq////XQAAAAAAAAAz+R8AAAAAACj///+2F9/4NQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACL///0DwAAAAAAAAAAAAAAAAAAENa9AAAAAAAAAAAAAAAAAABd////+iQAAAACChMpQWyh1v3////ZgywAAAAAAAAAAAAAAAAAAAAAAAAAKvj////3NAAAAAAAAACI/////SYAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAG8///8wsAAAAAAAAAvJMAAAAAAACB////X8z+VQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAIPn//40AAAAAAAAAAAAAAAAACr78NAAAAAAAAAAAAAAAAAAI4v///+q+3u/5///////////qrmomAAAAAAAAAAAAAAAAAAAAAAAAAAAAA8r/////YAAAAAAAAAAh+P///6sAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAQv///6EAAAAAAAAATfEVAAAAAAAA0f//8L7/cQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACB///+XwAAAAAAAAAAAAAAFcn/dwAAAAAAAAAAAAAAAAAAeP//////////////682ogFAdAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAHj/////pwAAAAAAAAAAq/////8zAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAGn///9NAAAAAAAAC+FuAAAAAAAAIP//////iAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA7X///6MCAAAAAAAAAACYOT/hQAAAAAAAAAAAAAAAAAAFPH/////////zSMXBQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABr3////6RMAAAAAAAAAPf////+6AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACF///7CwAAAAAAAJjCAQAAAAAAAHD/////iQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAIp////+mDOhMFGz2G2f/wWQAAAAAAAAAAAAAAAAAAAJP////z3f////MCAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACN/////1UAAAAAAAAAAsz/////RAAAAAAAAAAPAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAhP//1AAAAAAAAFzsIQAAAAAAAAC+////iQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABb4v////////////aVFgAAAAAAAAAAAAAAAAAAACf6////gKH/////KgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAS8////8MAAAAAAAAAAGX/////1AAAAAAAAABDygAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAFn//8gAAAAAAErzQQAAAAAAAAAO+v//5QMAAAAAAAAAAAAAjk0AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAARSotr8//3eqmMRAAAAAAAAAAAAAAAAAAAAAAC1////6g1v/////2MAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAff////42AAAAAAAAABHr/////2UAAAAAAAAAs4EAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAO8v/yDwAAAGDyVQAAAAAAAAAAUf///4gAAAAAAAAAAAAAGfYhAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAgBAAAAAAAAAAAAAAAAAAAAAAAAAABH/////24AOv////+hAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAANv///+xAAAAAAAAAACY/////+0JAAAAAAAALfYXAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAGf//85zeMjrQQAAAAAAAAAAAJf///8yAAAAAAAAAAAAAImuAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAE1f///98GAAn6////3wAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAC//////PgAAAAAAAAA3/f////+QAAAAAAAAAKqYAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAU8Lx+dmHFQAAAAAAAAAAAADb///nAQAAAAAAAAAAABfzNgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAbf////9cAAAAyf////8iAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABx////zgAAAAAAAAAF0f//////LgAAAAAAADH5IgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAS////pQAAAAAAAAAAAACVuQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAFO3////SAgAAAIn/////agAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAApf///3UAAAAAAAAAe//4////zAAAAAAAAAC5mQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAARf///3EAAAAAAAAAAAAp+TUAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAJ//////SwAAAABI/////7EAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAMv///8lAAAAAAAAK/nI2f///3QAAAAAAABN9RsAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAGn///9EAAAAAAAAAAABw6QAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAADz+////wgAAAAAADPr////1CgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAADe///wAAAAAAAAB8/5LPn///8lAAAAAAAJ23gAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAB7////LAAAAAAAAAAAa/AcAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAATT/////zoAAAAAAAC7/////1QAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA5P//0AAAAAAAAJv/eQH////lAAAAAAAAj9QFAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAh////yQAAAAAAAAAMvhgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAB1/////68AAAAAAAAAbP////+nAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAANL//9IAAAAAAHv/wAMA7f//uAAAAAAARPQtAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAHX///86AAAAAAAAGt+rAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAg9P////chAAAAAAAAAB3/////9AwAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACg///2DQAAA4n/5BYAALb//7AAAAAAKu9hAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA7////cgAAAAAAFtTECAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAu/////9/AAAAAAAAAAAAy/////9jAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAO////6s2VM3/6CsAAABU///lBAAALuN2AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAND//98PAAAAOOK+EQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAZP/////WCAAAAAAAAAAAAG3/////xgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAGxg4AAABx////////3CcAAAAAALP//7xumfRuAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAx8f//23l0s/mDAwAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAoXDgAAAAAAAAAAAAAAAAAAAAAAAAAAJPP////7NAAAAAAAAAAAAAAT+v////8sAAAAAAAAAAAAAAAAAAAAAAAAAAAAY84AAAAAADyv6/jUfQ0AAAAAAAAHftr566gvAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACSh5PvyzIciAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABN5v/T////0zZRQBwAAAAAAAAAAAAAAAAAABcn/////gAAAAAAAAAAAAAAAAK//////oAAAAAAAAAAAAAAAAAAAAAAAAAAABN1bAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAGv2////4YxcTmaIzvB3AAAAAAAAAAAAAAAAAI//////vgMAAAAAAAAAAAAAAABJ//////seAAAAAAAAAAAAAAAAAAAAAAAAAGXfBAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAJH/////igcAAAAAAAAYJwAAAAAAAAAAAAAAAFT/////5hcAAAAAAAAAAAAAAAAAAdT/////kwAAAAAAAAAAAAAAAAAAAAAAAAvmaQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAGf/////kQAAAAAAAAAAAAAAAAAAAAAAAAAAADD0////+DoAAAAAAAAAAAAAAAAAAABh//////gjAAAAAAAAAAAAAAAAAAAAAACE4wcAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA7v////5ggAAAAAAAAAAAAAAAAAAAAAAAAAABni/////1oAAAAAAAAAAAAAAAAAAAAABub/////tAAAAAAAAAAAAAAAAAAAAAAr+mcAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABe/////4cAAAAAAAAAAAAAAAAAAAAAAAAAABLT/////3wAAAAAAAAAAAAAAAAAAAAAAABt//////9NAAAAAAAAAAAAAAAAAAAEyNUDAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAjv////9SAAAAAAAAAAAAAAAAAAAAAAAAABHK/////4cAAAAAAAAAAAAAAAAAAAAAAAAABdv/////4A8AAAAAAAAAAAAAAAAAiP9JAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAJX/////TQAAAAAAAAAAAAAAAAAAAAAAABzU/////4sAAAAAAAAAAAAAAAAAAAAAAAAAAABF//////+oAAAAAAAAAAAAAAAATP66AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABv/////3sAAAAAAAAAAAAAAAAAAAAAADvl/////XAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAJv//////2gAAAAAAAAAAAAAN/X4KgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAHPr////cBQAAAAAAAAAAAAAAAAAABHj7////70sAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAK0//////8UAAAAAAAAAAANuz/eQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACM/////4kAAAAAAAAAAAAAAAAAPND/////uxwAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACHo//////hQAAAAAAAAXPX/uQMAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABsH/////iQUAAAAAAAAAAAZMvv/////nZQEAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAL+j//////qE2CRZSvv//0BIAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAKqP/////kiE41LDlMeKvw/////+p+CwAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAh2f//////////////vA4AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABHwv7////////////////6vFwHAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAqI+v/////////rawMAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAbZJbB1+j4+erZs4dRDQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABx2w+b437JfDgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAEBAgMEBAQDAwMDAwMCAgEBAQICAwMDAwMDAwQEAwICAQAAAAMAP6AhAAEAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABAQIDBAQDAgEAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABAgMAbfX/XQAEAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAQECBAQCAAAAAAAAAAAABBYnOUpbboCQnaq1vcPHyMrKx8TBvbKklYd4YUw8LBoEAAAAgf/+/VIDCAMCAQEAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAIDBAEAAAAAAAMPKUNeeZi0zN3p9f////////////////////////////////////fr3cilq//8/vYiAAAAAAAABAMCAQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAEDAwEAAAAAEjZliq/V7fj////////////8+fj4+Pv9///////////////////////////////////+///7wpt5UykQAAAAAAADAwEAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAwMAAAAAIVCPv+r//////////fn3+Pr8////////////+vLp4dvW0MjDwb29wcXJztHU2uHo8v///fz8///////////95sCYYi0GAAAAAgMBAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAEEAAAABjyCxvX///////z5+fn7/////////+3Ww6yPdV9KOi0jGA0FAAAAAAAAAAAAAAAAAAUOFycxe//+/////P/////////////+0phNFAAAAAMBAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAgMAAAA8i9j//////fv7+/v////////nwp92UDAbCAAAAAAAAAAAAAAAAAABAQICAgICAgEBAQAAAAAAFdP+/f/9/VIqW4et0fP//////////+WjTQcAAAMBAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABAwAAFWnF/////vz8/Pz9/////+q9jV8sEQAAAAAAAAACAwMDAwMDAgIBAQEAAAAAAAAAAAAAAAAAAQIDD8///f/8/6IAAAAAAAYYPW6b0vf////////YfBwAAAMAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAEDAAAgheX////7/f38/f///+azcj4PAAAAAAAABAQDAgIBAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAADAKr/+//9/e0dAgQDBAMAAAAAAAMlZbb1///6///rhhYAAQEAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAMAABmH7v///P3+/fz////Zk0kRAAAAAAEEBAIBAQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAADAH3/+////P9xAAMAAAAAAQEDBAMAAAAAKYns//v7///kZAAAAgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAQMAB3Pp///8/v/9/f//6ZxECgAAAAIEAwEAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAADAEj//P7//P/PBgIBAAAAAAAAAAAAAQIEAgAAHp////38//+tFgADAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAgAAP8j///z+//39///OahUAAAADAwEAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACAB3n/v3//vz+QQADAAAAAAAAAAAAAAAAAAACBAAAYPb//v78/9UmAAMAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABAAIi////P7//vv//8RTAwAAAwMBAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABAwK5//z///z/owADAAAAAAAAAAAAAAAAAAAAAAACBABL+P3+//v/4iQAAgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAwAwy//+/P///P//1loBAAAEAQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABAB4//v///797h0BAgAAAAAAAAAAAAAAAAAAAAAAAAAFAG3//f//+//UEgIBAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABAgBd8v/7///+/P/xewwAAQMBAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAwA0+fz+///8/3EABAAAAAAAAAAAAAAAAAAAAAAAAAAAAQMAxf/8///6/6QAAgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABAQCB///8///9//+5KwAAAwAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAQIJzv/8///9/80HAgEAAAAAAAAAAAAAAAAAAAAAAAAAAAADAFf//f///vz/RwADAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABAgICAQEAAAAAAAAAAAAAAAAAAAECAgEAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABAQCX//3+///8//dxAAAEAQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAMAhP/8///+/Pw9AAMAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAQAZ7f/+///8/8EBAgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAEDAAAAAAAAAwIAAAAAAAAAAAAAAgMAAAAAAwAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABAQCi//v+///7/9Y3AAICAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAMAM/j8/v///P+WAAMAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABAM///f////77LgADAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAIAAA0nLCUUAQAAAAAAAAAAAAAAAwAACigrCwABAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABBACY//v+///7/7UTAAQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAECA8j//P///f7jEwIBAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAgC6//z////8/2wAAwAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAIAGJHb/f/85su5mAoBAAAAAAABAQAfidf//9pdAAEAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABAB+//r////8/5wDAAMAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAADAG7//P////z/VgADAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAIAu//8/////P+YAAQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAIAJt7////+/////1gAAgAAAAACAABx7v////7//0gAAwAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAwBS//z+///7/5AAAAIAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACAR3u/f3///z/sgADAQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABANH//f////z/qQAEAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAECCMv/+v3////7/5AAAwAAAAACABGu///7/f78+f/AAAIAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAgEf7P79///7/5YAAwEAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAwCi//z///798SQBAgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACABnu//7////8/6IABAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAADAHT/+v/////9/9sNAgIAAAACABfJ//v+//7/////6hcAAgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAMAtv/8///8/6wBAwEAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAwA9/fz////8/3UAAwAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAwFQ//3//////P6FAAMAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABARTo/f3//////P9KAAMAAAABAQzG//r///7/+6Lm//krAAIAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAMAW//8///9/9AMAQIAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAQIExf/8///9/8wFAgEAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAIAqv/8//////3/UQADAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAwB0//z//////P+jAAMAAAAAAwCp//v///7+9k4Ajv/4LAACAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAEBDd/+/f/+/fMsAAMAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAMAXv/8///+/Ps6AAIAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAMBJvX+/v////7/7RgAAgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAQEK3P79/////v7rGQECAAAAAwBv//r///77/1cAA4D/7CEAAgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAADAHf//P///P9tAAQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAECDt7+/f///P+TAAMAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAADAKP//P/////8/6IAAwAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAMAX//8//////z/aQADAAAAAgAr9f3+///7/4UABwCW/9kKAAEAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABAQ/i/v3//P/EAgMAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAADAHz//P///f7jEgIBAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAADAEf9/f/////+/fsxAAMAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAEBBM7//f////z/xwQDAAAAAQIAu//8///8/78DAwIAv/+3AAIAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABABg//z///38OwADAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACARzv/f7///z/VwADAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACARHe//3/////+/+ZAAMAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAADAEv//f////79/ToAAwAAAAMAV//8///9/e4hAAMAFOn/fAAEAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAIBvP78//z/sQADAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAwCb//z///z/tAADAQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABAwCs//z//////f/gFAIBAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAgC7//z////8/5wAAwAAAAECC9z+/f///P9iAAMDAU3+/D0AAwAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAIAIfb////+/0IBAwAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAgAx+v3+//799CcAAgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABBACH//v//////v37QQADAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAwA5/f7////+/uwaAQIAAAADAHv//P///P+7AAMAAwCV/9YIAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAEAGD//P/9/9IFAQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAIAt//8///8/4QAAwAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABAwB4//z+/////vz/ZgAEAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAIAqv/8/////P9vAAMAAAACARrt/f7//v33LQACAQAS5P+GAAMAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABACX//v//P+FAAMAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAMATP/8///9/uAOAgEAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACAgB4//z+/////vz/eAADAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAIBLPn+/v///f/RBgIBAAAAAwCU//z///z/kAADAAMAZf/3KwACAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAEAvf/8//3/QwADAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACAwAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAECB9H//f///P9ZAAMAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAADAACP//z+/////f7/dgAEAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAADAJ3//P////z+SQADAAAAAwEp9/3+//3+6RUBAgABBcv+rwACAAAAAAIEBAQDAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAEABtj//f7/8R8AAgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAADAGn//P///P+/AQIBAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAEDABew//z/////+//4YgADAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACASb1/v7///z/sAADAAAAAAIApf/8///8/3YAAwADAEn//kIAAwAAAAMAAAAAAAIAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABAAzm//79/9sHAAEAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABAClJAAEAAAAAAAAAAAAAAAAAAAAAAAAAAAACARLl/v3//v38NwADAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAMAAEDa//z////+/P/cPgADAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAwCX//z///799ikAAgAAAAMAMPr9///9/uANAgEAAgC4/78CAgAAAAIAH3WXjD0AAQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAQAO6//+/f/OAAEAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABQGG7wQAAQAAAAAAAAAAAAAAAAAAAAAAAAAAAwCI//z///z/owADAAAAAAAAAAAAAAAAAAAAAAAAAAAAAwIADIf7//v///78//+oFwADAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAgEj9f7+///8/4wAAwAAAAACAK3//P///P9rAAMAAwA8/f9PAAMAAAIAY+3/////gAACAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAEADOX//vz/xAACAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAMArOYCAAAAAAAAAAAAAAAAAAAAAAAAAAAAAwEk9P3+//7+9CMBAgAAAAAAAAAAAAAAAAAAAAAAAAEDAgAAUdP///3//vz//+NfAAADAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAMAlv/8///9/uYTAQEAAAADATT8/f7//f7bCwIBAAIAsP7LBAEBAAIAYP//+/v7/v9EAAMAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABAAXU//38/8kAAgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAEBDPCrAAMAAAAAAAAAAAAAAAAAAAAAAAAAAAIAp//8///8/4kAAwAAAAAAAAAAAAAAAAAAAAAAAQMAAAA6s////P7+/P//+pMXAAIBAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAIBIvT+/v///P9pAAMAAAAAAgCs//z///z/ZgADAAMAOfr/XAADAAEAGe/+/P////r+kAAFAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAEAuv/8/f/XAwAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAEAGX/YQAEAAAAAAAAAAAAAAAAAAAAAAAAAAMAPfz9///9/ucTAQIAAAAAAAAAAAAAAAAAAAIDAwAAAUSy///+/f78////rjUAAAMAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAADAJX//P///f/PBwIBAAAAAwAy+v3///3+2goBAQACALT/0AgCAQAEAF7//P/////7/ZIABAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAEAJP++/7/7hwAAgAAAAAAAAAAAAAAAAAAAAAAAAAAAAABAwzf9h0AAgAAAAAAAAAAAAAAAAAAAAAAAAACAsT//f///P90AAMAAAAAAAAAAAABAQMEAwEAAAAZacX////8/Pz///qrOgAAAwEAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACASHz/v7///3/SgADAAAAAAIAp//8///8/2cAAwADAED7/1gAAwAABAB2/fr//////P9eAAMAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAwBY//3//f9HAQMAAAAAAAAAAAAAAAAAAAAAAAAAAAAABACH/6wAAgAAAAAAAAAAAAAAAAAAAAAAAAADAFn//P///f7gDgICAgIDAwQFBAIAAAAAAAAAJF6t6v///fr7////6pYwAAACAgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAwCT//z///z/tQACAAAAAAIBKvj+/v/9/t0LAQEAAgK+/8sEAgAAAAQAVf/6/v/++v/dDwEBAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAEAGPD+/vz/mgADAAAAAAAAAAAAAAAAAAAAAAAAAAAABABK/P1DAAMAAAAAAAAAAAAAAAAAAAAAAAABAgvc/v3///z/bgABAAAAAAAAAAAAAAMYPF6TzfL////5+f/////DbBkAAAIDAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAgEg8v7+//79+TEAAgAAAAADAJj//P///P9sAAMAAwBT//9SAAMAAAABAQzV//z9///wOQACAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAwCi//z+/vAdAQIAAAAAAAAAAAAAAAAAAAAAAAAABAAs6v+8AQIAAAAAAAAAAAAAAAAAAAAAAAAAAwB5//z///3/ygAACRIiNUVXaXqOqMLc7///////+Pv////5yX8xAAAAAwIAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAMAkf/8///8/5wAAwAAAAACAR/y/v7//f7iDQEBAQII0v/CAwIAAAAAAAIAKMv///m/MwACAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAIAMfv8/vz/pQAEAQAAAAAAAAAAAAAAAAAAAAAABAAj3v/7NAACAAAAAAAAAAAAAAAAAAAAAAAAAgEb7v39///9/7+Vv9jv+v/////////////8+f7/////47BrLAAAAAADAQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAIBH/L+/v/+/fEgAQIAAAAAAwCF//z///z/dwADAAMAb//8PwADAAAAAAAAAQAEQ1MuAAACAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAgCR//v//P9vAAQCAAAAAAAAAAAAAAAAAAABBAAq2///fAADAAAAAAAAAAAAAAAAAAAAAAAAAAMAmf/8//////////////77+vr5+fv////////10qpvPA4AAAAABAIBAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAADAJD/+////P+EAAMAAAAAAQAQ5v79//7+6RQBAQIBGen/qQADAAAAAAAAAAACAAAAAAECAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAECCc3/+//9/3AAAAQBAAAAAAAAAAAAAAIEAABN6f//oAADAAAAAAAAAAAAAAAAAAAAAAAAAAMAMfn9/v///////vv8/f7/////////8da6m3BDJAQAAAAAAgQCAQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACAR7x/v7//f7lEwEBAAAAAAMAaf/8///8/4UAAwADAJj/9CgBAgAAAAAAAAAAAAEDBAIAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAgAm5f/7//3/oBkAAAMDAwICAgIDBAEAABuW/f//lwABAQAAAAAAAAAAAAAAAAAAAAAAAAACALf//P////7/////////tI6BblpEKhgJAAAAAAAAAwMDAQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAQECAQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABAQEBAAAAAAAAAwCR//z///z/bQADAAAAAAABBdL+/P/+/vEeAQEDADj5/40AAwAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAQECAQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACAC7i//v9/f/icBUAAAAAAAAAAAAALYjo///8egABAQAAAAAAAAAAAAAAAAAAAAAAAAADAEz//f/////////////9/08AAAAAAAAAAAIEAwMCAQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAEDAwAAAAABAwEAAAAAAAAAAAAAAAAAAAAAAAAAAAABAwMDAAAAAAIDAwEAAgEg8/7+//3+1gkCAQAAAAADAEn//f//+/+YAAMBAwTH/+ESAQEAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAIDAwAAAAACAwEAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAMAIL////v6///ppGQ3JiAkMFCJwvr////URAADAQAAAAAAAAAAAAAAAAAAAAAAAAABAgfS//3///3/weD//v//+/+QBQgEAwMCAgEAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAgMAAAABFRwUAAAAAgAAAAAAAAAAAAAAAAAAAAAAAAIDAAAAAAAKDAMAAAAAAwQAlv/8///8/1oAAwAAAAAAAgCx//z//v75LAECAwBs//9dAAMAAAACBAQEBAQDAwQBAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAgMAAAADFhwSAAAAAgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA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AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAQICAgIBAQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAADAFH//P////z/egADAgDC//z///3/4QoAAQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAEAFz6//v///z/1SYABAECAC7//+wMAAEAAAAAAAAEAELk//v+///7/+1XAAADAgAAAQMBs//8///9/DoAAwAAAAAAAgAn+P/+//z/ggAHAGr//4gAAwAAAAAAAAQBYv/7///+/vQiAAIAAAAAAAAAAAAAAwBH//v9///8/3kABQAAAAACAgADXs/////6+98NAQEAAAAAAAAAAAEDAG3///z///v/xRkABAEDAET//9kAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABAgzZ/v3///3+4Q8BAQMAjv/8/////vw3AAMAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAEAGf///3///z/1BwABAAAAwBK///iBgABAAAAAAAEAFn4//z////8/9YsAAMCAAAAAAMAP//9///8/7EAAgAAAAAAAAQAff/8//7+9SMBADDz/8kHAgEAAAAAAAACAKn//P//+/+nAAMAAAAAAAAAAAAAAQER4P79///9/64AAwEAAAEEAABKxv///Pz//P9jAAMAAAAAAAAAAAADAHz//f3///z/whAABAAAAwFi///OAAEAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAwB+//z////8/2cAAwADAFT//P////v/dAAEAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAEAF7//f3///3/2xwABAAAAAQAiP/+ugABAAAAAAAEAGH+//3////7/8QXAAQAAAAAAAECAMH//P/+/fs2AAMAAAAAAAEBBdT//f/7/6oAAgrP/+4oAAIAAAAAAAACAB3x//7///7+PQADAAAAAAAAAAAAAAMAlP/7///9/+QUAQIAAAIAACaq///8/f///f/OBgIAAAAAAAAAAAAEAHP//P7///z/zBEAAgAAAAMAoP/+owADAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAgAk9P3+///9/9AGAgEAAgAj9f/+///8/7kAAgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAADAEj7/f7///3/6SkAAwAAAAEBBtX//3cABAAAAAAEAFr+/f3////7/7wNAAMAAAAAAAADAFH//P///P+uAAIAAAAAAAADAED//v///f5FAgCa//9XAAMAAAAAAAAAAwBy//z///z+wwECAAAAAAAAAAAAAAMANvv9/v///P9MAAMAAAMAAnDu//39//////3/TgADAAAAAAAAAAADAF7//P7///z/2xoAAwAAAAEBEeb//10ABAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAMAsf/8/////f9LAAMAAAAAAc///f///v/tGAABAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACACfs//3///79+D8ABAAAAAADAEz//vUhAAIAAAADAEP6/v3////8/8ELAAMAAAAAAAABAgfT//3//v38NgADAAAAAAAAAwCV//v//f/RCABq//+FAAQAAAAAAAAAAQEEz//9///9/1QABAAAAAAAAAAAAAACAr3//P//+/+aAAQAAQMAJ7j///z///////z/vwECAAAAAAAAAAADADj3/f3///3+7y0AAwAAAAADAGX//ugSAAEAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAMAU//8/////P+4AAIBAAAAAwCP//v////9/1EAAwAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABAgvO//z///78/2EABAAAAAAAAwHC/v+XAAMAAAACACTp//3////9/84TAAMAAAAAAAAAAwBp//z///z/rwACAAAAAAAAAQAM4v/9//z/dQBA9f+vAAMBAAAAAAAAAAMAPv/+///8/tQGAQEAAAAAAAAAAAADAE3//f///f7iEgECAgAAYvD////////////9/T4AAwAAAAAAAAACARXg//3///78/UwABAAAAAABAgfV/v99AAMAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAECDt3+/f///v37MgADAAAAAAQAUP/9////+/6cAAMAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAwCU//v////8/5UAAwAAAAAABABY//7tHQECAAABAwfH//z////9/+QfAAMAAAAAAAAAAQER5P79//7+/DYAAwAAAAAAAAQATf/9//7/9BQh5v/KDwEBAAAAAAAAAAADAJ7/+////P9mAAMAAAAAAAAAAAABAgXM//z///z/VQADAwAOnf//uHSp//7////8/7MAAgAAAAAAAAAAAwCs//z////8/30ABAAAAAAABABx///fDwECAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAADAIz//P////z/nQACAAAAAAABABXv//7///3/4AsAAQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAwBN//v////8/84IAwEAAAAAAgAY4vz/ZAADAAAAAwCK//v////+/fY6AAMAAAAAAAAAAAMAh//8///8/7IAAgAAAAAAAAADAJ///P/7/58Dz//eHgACAAAAAAAAAAABABbt//7//f7gDQEBAAAAAAAAAAAAAwBa//z///z/tAADBAAs0P+1NwAADOf//f/+/fw1AAMAAAAAAAAAAwBk//v////8/7kBAwEAAAAAAwAl7/z/TAADAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAADADX7/f7///798B8BAgAAAAAAAAIAs//8/////v9DAAMAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAQIP3v/9///+/fYuAAIAAAAAAQMCsv//oQADAAAAAwBG/vz+////+/9kAAQAAAAAAAAAAAIBJfT9/v///v06AAMAAAAAAAABAA/j//3//ftHrP/oLwADAAAAAAAAAAAABABp//z///z/dwADAAAAAAAAAAAAAQII1v79//799igBBgBK8/1oAAADBRjr//7//P+rAAIAAAAAAAAAAgEc7P3+///9/eofAQIAAAAAAgEIx///igADAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABAwbI//3////8/4EAAwAAAAAAAAAEAG3//P////v+lgADAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAMAiv/8/////P92AAMAAAAAAgMAkf//wAkCAQAAAgIK2P/9/////P+aAAQAAAAAAAAAAAACAKr//P///P+3AAIAAAAAAAAAAwBK//3//f/YsP/vOQAEAAAAAAAAAAAAAAEBx//8//7+6hUBAgAAAAAAAAAAAAMAY//8///8/4kABQBn/+Q4AAEDBABR//3///76MQEDAAAAAAAAAAIAo//8/////P9eAAMAAAAAAgIApv//rQACAQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABABy//z////9/t8PAQEAAAAAAAAAAgAl+f/////9/+MLAAEAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAIBK/j9/v///P/IBAMBAAAAAwAAif//yBMAAgAAAAMAhP/8/////f/VDAIBAAAAAAAAAAADAEL+/f////3/QgADAAAAAAAAAAQAmf/7////9v/wQgADAAAAAAAAAAAAAAMAN/3+///8/4oAAwAAAAAAAAAAAAEBCtn+/f/9/uMRAgCB/9EfAAQAAQIGzf/9//z/qQADAAAAAAAAAAMAPv/8/v///P+yAAMAAAAAAwAAnP//tQkBAQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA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AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAEDBAMDAwMDAwMDAgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAEDB8j//f////3/wgQDAQAAAAAAAAAAAAAAAAMAaf/8/////f/XCAEBAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAMAmf/7///8/7sAFTt/yP//8ZcxAAAEAAAAAAAAAwAz/P7////8/6wAAwAAAAAAAAAAAAMAPv38/v///f/gCwEBAAAAAAAAAAMBNf3+//7/8hwCAQAAAAAAAAAAAAAAAAMALvr+///9/00AAwAAAAAAAAAAAAIAt//8//79/y1h/+svAAMAAAABAgXN//z///3/RQADAAAAAAAAAAMApP/7///8/6UAF0GG0P//7I0oAAADAAAAAAAAAwA8/6sAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABAwIAAAAAAAAAAAAAAAAAAwQBAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAEAIv//P////798SkAAgAAAAAAAAAAAAAAAAABABvw//7////9/0wAAwAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAIBG+/+/v///v3QvO/////HaRoAAAICAAAAAAAAAAMApP/8///+/vcpAQMAAAAAAAAAAAEDBs7//P////z/fQADAAAAAAAAAAACAJ7/+//8/60AAgAAAAAAAAAAAAAAAAADAIz/+//9/9MGAQEAAAAAAAAAAAMBNP39/v/8/6BJ+/tKAAQAAAAAAwBh//3///z/xgICAAAAAAAAAAIAGvD+/v///v3IwfP///+/XxQAAAMBAAAAAAAAAAIAtvsoAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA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AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAADAIX//fz//vz9agAAAQQEAwMEBAIAAAAAAAAAAAAAAAAAAAAAAAAAAAAABABq//v////+/P9UAAQAAAAAAAAAAAAAAAAAAAAAAAAAAQEP5f79/////P+vAAMAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAMAnf/8////+/+WAAQAAAAAAAAAAAAAAAAAAAAAAwBK/v3////8/7wAAgAAAAAAAAAAAgEa5/3+//////z/cgADAAAAAAAAAAMAR/78/////v9AAAMAAAAAAAAAAAAAAAADAcH//P/9/80DAQAAAAAAAAAAAAMAr//8//////z/YAADAAAAAAAAAgC6//z///z/lAADAAAAAAAAAAMAfP/8////+/99AQQAAAAAAAAAAAAAAAAAAAAAAwBe/64AAgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAADAGr/+/7///z/bgADAwAAAAAAAAAAAQMDAgEAAAAAAAAAAAAAAAAAAAAABABL/v3+////+/97AAQAAAAAAAAAAAAAAAAAAAAAAAAAAAADAH///P////79/j8AAwAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAMAOfv8/v////z/YQAEAAAAAAAAAAAAAAAAAAAAAQIJ1//9/////P9fAAQAAAAAAAAAAAQAqP/+//////7/8yAAAgAAAAAAAAECB9D//P///v/uEgABAAAAAAAAAAAAAAADAFf//P///P9zAAMAAAAAAAAAAAMAQv79//////z/qgADAAAAAAAAAgAx+v7+///++zMBAwAAAAAAAAIBH+/9/v////7/SgADAAAAAAAAAAAAAAAAAAAAAgEV5foyAAMAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAASv2/f7///z/rAAEAQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAwAw7/79////+/+eAAMAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAgEY7f7+/////P/JAwIBAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAEDBcn/9f7////+/zQAAgAAAAAAAAAAAAAAAAAAAAMAiv/4/////v/wGAABAAAAAAAAAAMAWP//zOv//v/8/7UAAgAAAAAAAAADAHT/5O3//v3/xwIAAQAAAAAAAAAAAAABAg/f/v3//v/2IgACAAAAAAAAAAEDBcz//f////3+6RkBAgAAAAAAAAMAiP/7///8/8QBAQAAAAAAAAADAKP/+f////7/+iAAAgAAAAAAAAAAAAAAAAAAAAMAnv+hAAMAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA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AwARzf+zAwUALPr+/v7//iwAAgAAAAAAAAAAAAMBAIP//4wAAwAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAGT//f////v/kAAEAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAEAAB5/f/9///9/v+mCAACAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACARrn//3//////P+VAAQBAAAAAAAAAAAAAAAAAwAm4v//oQADAgCp//z/+/+FAAQAAAAAAAAAAQQAAIf//7cFAQQAO/7+/vv/jAAHBAMAAFHv/v+7BAICABPs//77/4QABgEBBAAGrf/5QwAFABvw//7+/+YMAgEAAAAAAgMAX/v/dQABaf/7+/+TAQQAAAABBAAw4v/j/v////z/zgQCAAAAAAAAAAAAAAMAWP/8//7//CsAAgAABAANv//YGAECAgLB//z//P9rAQQAAAAAAAAAAQQAB5r//6MAAwEAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAd8P7+///9/+UQAgIAAAAAAAAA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AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAADACep/v///fv5//////v29Pb6///////++Pr+////03YaAAADAQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAgAAe/r//Pz////9+//////9+fv//5AFAAIAAAAAAAAAAAAAAAEEAAAAAAAAAAAAAAQCAAAAAAAAAAAAAAAAAAABAwMAAAACBAIAAAAAAAAAAAAAAAAAAwMAAAAAAgMBAAAAAAAAAAAAAAABAwAAAAAAAAAAAwIAAAAAAAAAAAAAAAEEAAAAAAACAwEAAQAAAAAAAAEBAAAAAAAAAAAAAAAAAAAAAAAAAAIBAAAAAAAAAAMAAAAAAAAAAAAAAAAAAAEEAAAAAAAAAAAAAAQCAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAMAADme5v/////++/3+///+/v37+vz//////9mXQgMAAAMCAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABAgA5wP////38/f79/Pv8////zkkAAAIAAAAAAAAAAAAAAAAAAAECBAUFBQQDAgEAAAAAAAAAAAAAAAAAAAAAAAAAAQEBAAAAAAAAAAAAAAAAAAAAAAAAAQEBAQAAAAAAAAAAAAAAAAAAAAABAgMEBAMCAQAAAAAAAAAAAAAAAAAAAAEBAQEBAAAAAAAEAwMCAgEAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAIEBQUEAgEAAAAAAAAAAAAAAAAAAAAAAAECBAUFBQQDAgEAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAgIAABZMj7vh+v//////////////9NGrdDcJAAAAAwEAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAADAAFUufj///////////m9XAYAAwEAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAwMAAAAAEydFXnaEjJKNhXNdPB4IAAAAAAMDAQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAIAAAAsdajO39/NqHQsAAAAAwAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA";
}
