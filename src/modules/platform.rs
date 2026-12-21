// Redline platform: the shared State and the Horizon-facing services
// (settings IO, cape frame application, effect/hitbox pushes) built on it.
//
// Plain `//` and not `//!`: horizon-mixins rejects a module source that opens
// with a file attribute, and a `//!` doc comment is one.

use std::cell::RefCell;

use super::redline::{
    Category, FREECAM_ENABLED, ID, MEDIA_ENABLED, MODULE_SLOTS, Module, WP_COLORS, View,
    active_modules,
};
use super::redline_maplogic::MapView;
use super::redline_settings::{Settings, tr};
use super::redline_theme::{IMAGE_UPLOAD_H, IMAGE_W, ROWS_PER_MODULE};

/// The hitbox colours, in the order the chips list them.
const HITBOX_COLORS: [u32; 4] = [0xFFF2F4F8, 0xFFFF5A5A, 0xFF5AA9FF, 0xFF63E6A0];

/// Sprite names the cape model looks up, one per frame.
pub(super) const CAPE_SPRITE: &str = "redline/cape";

/// The values Horizon had before Redline changed them.
#[derive(Clone, Copy)]
struct Before {
    fullbright: bool,
    totem_size: u8,
    weather: Option<crate::pvp::ViewWeather>,
    damage_tilt: f64,
    view_bobbing: bool,
}

/// One place the player marked, or the game marked where they died.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Waypoint {
    pub(super) id: u64,
    pub(super) name: String,
    pub(super) x: i32,
    pub(super) y: i32,
    pub(super) z: i32,
    pub(super) color: u8,
    pub(super) symbol: u8,
    /// A soft aurora column instead of a highlighted block.
    pub(super) beacon: bool,
    pub(super) death: bool,
}

impl Waypoint {
    pub(super) fn color(&self) -> u32 {
        WP_COLORS[usize::from(self.color).min(WP_COLORS.len() - 1)]
    }

    pub(super) fn rgb(&self) -> u32 {
        self.color() & 0x00FF_FFFF
    }
}

/// The waypoints of one world and dimension, and the file they live in.
pub(super) struct Waypoints {
    pub(super) key: String,
    pub(super) items: Vec<Waypoint>,
    pub(super) next_id: u64,
    pub(super) dirty: bool,
}

impl Default for Waypoints {
    fn default() -> Self {
        Self {
            key: String::new(),
            items: Vec::new(),
            next_id: 1,
            dirty: false,
        }
    }
}

/// The small window that creates or edits one waypoint.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Field {
    Name,
    X,
    Y,
    Z,
    /// The Cape page's URL-import field (its text lives in
    /// `State::cape_import_url`, not in the create form).
    CapeImport,
}

#[derive(Clone)]
pub(super) struct CreateForm {
    pub(super) name: String,
    pub(super) x: String,
    /// The typed Y field: blank means "auto" (the player's own Y for an
    /// at-my-position form, else the surface height — see `submit_create`).
    pub(super) y: String,
    pub(super) z: String,
    /// The player's own Y when the wpAdd (at-my-position) key opened the
    /// form; `submit_create` uses it (while the submitted X/Z are still
    /// the player's tile) instead of the surface height. `None` for
    /// every other way of opening the form.
    pub(super) at_y: Option<i32>,
    pub(super) color: u8,
    pub(super) symbol: u8,
    pub(super) beacon: bool,
    /// Eased position of the Aurora/Block highlight (0 aurora, 1 block) and
    /// the menu-clock time it was last stepped at.
    pub(super) anim: f32,
    pub(super) anim_clock: f32,
    pub(super) field: Field,
    /// Editing this waypoint instead of making a new one.
    pub(super) editing: Option<u64>,
    /// Return here after Create: the map, or the manage list.
    pub(super) back: View,
}

impl Default for CreateForm {
    fn default() -> Self {
        Self {
            name: String::new(),
            x: String::new(),
            y: String::new(),
            z: String::new(),
            at_y: None,
            color: 0,
            symbol: 0,
            beacon: true,
            anim: 0.0,
            anim_clock: 0.0,
            field: Field::Name,
            editing: None,
            back: View::Map,
        }
    }
}

/// The detached free camera while it flies: where it is and where it looks,
/// the body pose and dimension it left behind (mouse turn and any physics
/// drift are handed back each frame only while still in that dimension and
/// place — see the guard in `freecam_frame`).
pub(super) struct Freecam {
    pub(super) pos: [f64; 3],
    pub(super) yaw: f32,
    pub(super) pitch: f32,
    pub(super) anchor_pos: [f64; 3],
    pub(super) anchor_yaw: f32,
    pub(super) anchor_pitch: f32,
    pub(super) dimension: String,
    pub(super) last: std::time::Instant,
}

/// What the media poll last saw: the player it asked, whether it is
/// playing, and sanitized title/artist for the HUD line. An empty player
/// means the poll found nobody playing.
#[derive(Clone, Debug)]
#[allow(dead_code)] // `playing` is polled for the HUD line to come.
pub(super) struct MediaNow {
    pub(super) player: String,
    pub(super) playing: bool,
    pub(super) title: String,
    pub(super) artist: String,
}

pub(super) struct State {
    pub(super) settings: Option<Settings>,
    /// The `stored()` key/value list last written to the launcher store.
    /// Saves diff against it: writing all ~65 keys per toggle (the old
    /// behaviour) dropped the game to ~1 FPS under V-key spam on NTFS.
    #[allow(dead_code)]
    saved_kvs: Vec<(&'static str, String)>,
    before: Option<Before>,
    pub(super) dirty: bool,
    pub(super) image: bool,
    pub(super) zoom_held: bool,
    /// Wheel-adjusted zoom factor for the current hold; `None` uses the
    /// `zoom_level` slider. Runtime only, never persisted.
    pub(super) zoom_factor: Option<f32>,
    /// The toggle-sprint latch: true while the module keeps the player sprinting.
    pub(super) sprint_on: bool,
    /// The free camera, while detached; `None` is attached to the player.
    pub(super) freecam: Option<Freecam>,
    /// The media poll's last answer, its in-flight reply channel while a
    /// poll thread runs, and when the next poll may start.
    pub(super) media_now: Option<MediaNow>,
    pub(super) media_rx: Option<std::sync::mpsc::Receiver<MediaNow>>,
    /// UUIDs known to run Redline, populated by the opt-in presence
    /// worker (Step 2); empty until then, so only the local player
    /// badges. Runtime-only, never persisted.
    pub(super) redline_users: std::collections::HashSet<u128>,
    pub(super) media_next_poll: std::time::Instant,
    /// The module whose settings page is open.
    pub(super) page: Option<Module>,
    pub(super) filter: Category,
    pub(super) search: String,
    /// The module list's scroll target in rows (fractional: wheel
    /// deltas land here directly) and its eased display offset, which
    /// the draw path moves toward the target each frame. Both are
    /// reset together on page/category change and clamped to the
    /// list's overflow on use.
    pub(super) menu_scroll_target: f32,
    pub(super) menu_scroll_f: f32,
    /// Each switch's knob, 0 to 1, by module slot.
    pub(super) knob: [f32; MODULE_SLOTS],
    /// Each card's hover, 0 to 1.
    pub(super) lift: [f32; MODULE_SLOTS],
    /// A Performance control the frame loop has to apply to the engine.
    pub(super) perf: Option<Perf>,
    /// Adaptive resolution, while a target is set.
    pub(super) auto: Auto,
    /// The close button was clicked: only `frame` holds the game mutably.
    pub(super) close: bool,
    pub(super) last: Option<std::time::Instant>,
    /// Everything that eases over time in the menu.
    pub(super) fx: Fx,
    /// The cape's frames, the pictures found in `capes/`, and which one is
    /// loaded. `cape_since` is the clock its animation runs on.
    pub(super) cape: Option<crate::game::redline_cape::Frames>,
    pub(super) cape_names: Vec<String>,
    pub(super) cape_key: Option<u8>,
    /// Registration cache for `register_cape_sprites`: atlas dims,
    /// base-rect bits, frame dims, count and cape key as last
    /// registered. A hit skips the per-frame origins clone and
    /// sprite inserts entirely; any atlas reload or cape change
    /// changes the key and re-registers.
    pub(super) cape_sprites_key: Option<(u32, u32, [u32; 4], u32, u32, usize, Option<u8>)>,
    pub(super) cape_reload: bool,
    cape_since: Option<std::time::Instant>,
    cape_worn: bool,
    /// A Lunar import the menu asked for: true = the newest cached cloak.
    pub(super) lunar: Option<bool>,
    /// The background conversion is running.
    pub(super) lunar_running: bool,
    /// The last import's result, shown in place of the Cape hint.
    pub(super) cape_note: Option<String>,
    /// The Cape page's URL-import field: the typed link, the download
    /// thread's reply channel while it runs, and the outcome line shown
    /// under the field.
    pub(super) cape_import_url: String,
    pub(super) cape_import_rx:
        Option<std::sync::mpsc::Receiver<Result<String, String>>>,
    pub(super) cape_import_status: Option<String>,
    /// The file an import just saved, to select on the next folder rescan
    /// (the rescan re-sorts names, so the old index would point elsewhere).
    pub(super) cape_import_want: Option<String>,
    /// The Cape page's delete-all confirmation modal is open (runtime
    /// only, never persisted).
    pub(super) cape_delete_confirm: bool,
    /// A clipboard paste the Paste chip asked for, while its thread reads
    /// the system clipboard.
    pub(super) cape_paste_rx: Option<std::sync::mpsc::Receiver<String>>,
    /// Which view of the one native screen is showing.
    pub(super) view: View,
    /// A view a click or key asked for, applied once `frame` has the game.
    pub(super) pending_view: Option<View>,
    /// A waypoint window a click asked to open.
    pub(super) pending_create: Option<(i32, i32, String, String, Option<u64>, View)>,
    pub(super) pending_submit: bool,
    pub(super) pending_delete: bool,
    pub(super) map: Option<MapView>,
    /// The waypoints of the world and dimension being played.
    pub(super) wps: Waypoints,
    pub(super) create: CreateForm,
    /// The waypoint the manage window has selected.
    pub(super) manage_sel: Option<u64>,
    /// The player's last living position, for a death waypoint.
    pub(super) last_alive: Option<[f64; 3]>,
    /// A death was seen and not yet marked.
    pub(super) death_armed: bool,
    /// A short line shown at the top of the map or a waypoint window.
    pub(super) toast: Option<(String, f32)>,
    /// The local player's name, cached once on the title screen for the
    /// welcome line (`player_name()` does disk IO on its fallback path,
    /// so it is read a single time in `frame`, never per draw).
    pub(super) title_name: Option<String>,
    /// A custom-title button a click asked for, applied in `frame` where
    /// the game is mutable (clicks only hold `&Game`) — the `st.close`
    /// pattern, for screens we do not own.
    pub(super) pending_title: Option<TitleAction>,
    /// When the custom title screen was first drawn, for its entrance
    /// rise; cleared in `frame` once the title screen is gone.
    pub(super) title_since: Option<std::time::Instant>,
    /// The title wallpaper photo: the player's chosen file in
    /// `wallpapers/` (filename only, rescanned at startup and on cycle),
    /// the decoded 2048×1152 gradient-dimmed cover crop (tiled into the
    /// atlas, see `title_wall_tiled`), which wanted key it belongs to,
    /// and the decode thread's reply channel.
    pub(super) title_wall_custom: Option<String>,
    pub(super) title_wall_scanned: bool,
    pub(super) title_wall_px: Option<Vec<u8>>,
    pub(super) title_wall_loaded: Option<String>,
    pub(super) title_wall_want: Option<String>,
    pub(super) title_wall_rx: Option<std::sync::mpsc::Receiver<Option<Vec<u8>>>>,
    /// The decoded photo has been tiled into `horizon/map` slots 64..208
    /// (the minimap's full-screen map uses 0..64 from the same pool) and
    /// pushed as atlas patches. Reset on every new decode so the tiles
    /// are pushed once per photo, never per frame.
    pub(super) title_wall_tiled: bool,
    /// Identity of the atlas those tiles were pushed into (pixel-buffer
    /// allocation + dims, see `title_wall_atlas_id` in redline.rs). A
    /// resource reload replaces the atlas and clears queued patches, so
    /// a mismatch resets `title_wall_tiled` and the tiles re-push.
    pub(super) title_wall_tiled_atlas: Option<(usize, usize, u32, u32)>,
    /// A world was entered since the tiles were pushed: server
    /// resources/maps reuse the shared atlas slots in-world and
    /// corrupt the title photo, so returning to the title re-pushes
    /// the tiles once (see `title_wall_frame`).
    pub(super) title_wall_world_seen: bool,
    /// The wallpaper picker: a click asked for it, its reply channel
    /// (Some(Ok(path)) picked, Some(Err) picker unavailable, None
    /// cancelled), and the folder rescan clock (every ~2 s on title).
    pub(super) title_pick_want: bool,
    pub(super) title_pick_rx:
        Option<std::sync::mpsc::Receiver<Option<Result<std::path::PathBuf, ()>>>>,
    pub(super) title_rescan_at: Option<std::time::Instant>,
    /// The one-time "click the grid icon" hint has been shown this session.
    pub(super) title_tip_shown: bool,
    /// Eased hover progress per title control (Singleplayer, Multiplayer,
    /// Options, Quit, wallpaper), driven in `draw_title`.
    pub(super) title_hover: [f32; 5],
}

/// A custom-title button press, carried to `frame` like `Perf`: the click
/// only holds `&Game`, and opening vanilla screens needs the mutable game.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum TitleAction {
    Singleplayer,
    Multiplayer,
    Options,
    Quit,
}

/// The menu's small motions: an opening stagger, page cross-fade, hovered
/// pills, and the knobs and sliders on a module's page.
pub(super) struct Fx {
    pub(super) time: f32,
    /// 0 to 1: list rows rise into place when the menu opens.
    pub(super) intro: f32,
    /// 0 to 1: a page fades in over the list.
    pub(super) page: f32,
    /// The menu is hidden and the whole screen is the HUD canvas.
    pub(super) edit: bool,
    /// Eased hover per pill (All/Visual/Utility — one per
    /// `CATEGORIES` entry — then Cape at index `CATEGORIES.len()`,
    /// then Performance at `CATEGORIES.len() + 1`).
    pub(super) pill_hover: [f32; 5],
    /// X and width of the category pills' sliding highlight, eased
    /// toward the active pill. X of −1 means "not placed yet": the
    /// first frame snaps it to the pill.
    pub(super) pill_x: f32,
    pub(super) pill_w: f32,
    /// Indexed by module * ROWS_PER_MODULE + row.
    pub(super) toggles: [f32; MODULE_SLOTS * ROWS_PER_MODULE],
    pub(super) sliders: [f32; MODULE_SLOTS * ROWS_PER_MODULE],
    /// A segmented row's sliding highlight, like the pills': eased X and
    /// width per page row. X of −1 means "not placed yet" (first frame,
    /// or no chip selected): the next selected chip snaps it.
    pub(super) seg_x: [f32; MODULE_SLOTS * ROWS_PER_MODULE],
    pub(super) seg_w: [f32; MODULE_SLOTS * ROWS_PER_MODULE],
    /// A key row is waiting for the player to press its new binding.
    pub(super) binding: Option<usize>,
    /// The HUD element being dragged, if any.
    pub(super) hud_drag: Option<usize>,
    /// Where inside that element the drag started, so it moves with the
    /// pointer instead of jumping its corner to the cursor.
    pub(super) hud_drag_grab: Option<[f32; 2]>,
    /// The dragged element's smooth float percent position while a
    /// drag is live (persisted storage is integer percent, which steps
    /// ~18px at 1080p; this keeps the motion continuous and is rounded
    /// into the stored percent on release).
    pub(super) hud_drag_pos: Option<(f32, f32)>,
    /// The player-list key is currently held (tracked from the key
    /// hook; the tab badge pass gates on it).
    pub(super) tab_held: bool,
    /// Where the press that started the drag landed, screen pixels: a
    /// release near it was a click on the element, not a drag of it.
    pub(super) hud_press: Option<[f32; 2]>,
    /// The slider held down on a module's page: its module and row.
    pub(super) slider_grab: Option<(Module, usize)>,
}

impl Default for Fx {
    fn default() -> Self {
        Self {
            time: 0.0,
            intro: 0.0,
            page: 1.0,
            edit: false,
            pill_hover: [0.0; 5],
            pill_x: -1.0,
            pill_w: 0.0,
            toggles: [0.0; MODULE_SLOTS * ROWS_PER_MODULE],
            sliders: [0.0; MODULE_SLOTS * ROWS_PER_MODULE],
            seg_x: [-1.0; MODULE_SLOTS * ROWS_PER_MODULE],
            seg_w: [0.0; MODULE_SLOTS * ROWS_PER_MODULE],
            binding: None,
            hud_drag: None,
            hud_drag_grab: None,
            hud_drag_pos: None,
            tab_held: false,
            hud_press: None,
            slider_grab: None,
        }
    }
}

pub(super) fn ease(current: f32, target: f32, dt: f32) -> f32 {
    current + (target - current) * (1.0 - (-dt * 16.0).exp())
}

/// One frame's delta for the menu's animations. This is the same clock the
/// card switches used before; it just has more readers now.
pub(super) fn tick_dt() -> f32 {
    let now = std::time::Instant::now();
    STATE.with_borrow_mut(|st| {
        let dt = st
            .last
            .map(|t| (now - t).as_secs_f32().min(0.05))
            .unwrap_or(0.016);
        st.last = Some(now);
        st.fx.time += dt;
        dt
    })
}

/// The adaptive resolution: the world is drawn smaller while the frame rate
/// falls short of the target, and at full size when there is room again.
pub(super) struct Auto {
    /// 0.5 to 1.0 of the resolution the graphics settings ask for.
    pub(super) factor: f32,
    pub(super) frames: u32,
    pub(super) since: Option<std::time::Instant>,
    /// Last `(scale_bits, antialias, taa, upscale_bits, sharpness)`
    /// actually pushed via `set_world_post`; unchanged values skip
    /// the per-frame setter churn entirely.
    pub(super) pushed: Option<(u32, bool, bool, u32, u32)>,
}

impl Default for Auto {
    fn default() -> Self {
        Self {
            factor: 1.0,
            frames: 0,
            since: None,
            pushed: None,
        }
    }
}

/// A Performance page control that writes engine settings, which `frame` can
/// do and a click cannot: clicks only hold `&Game`.
pub(super) enum Perf {
    Preset(usize),
    Target,
    Upscale(usize),
    FrameGen(bool),
    Entities(usize),
    GpuCulling(u8),
    SceneCulling(u8),
    ChunkSmoothing(bool),
    LowLatency(bool),
}

impl Default for State {
    fn default() -> Self {
        Self {
            settings: None,
            saved_kvs: Vec::new(),
            before: None,
            dirty: true,
            image: false,
            zoom_held: false,
            zoom_factor: None,
            sprint_on: false,
            freecam: None,
            media_now: None,
            redline_users: std::collections::HashSet::new(),
            media_rx: None,
            media_next_poll: std::time::Instant::now(),
            page: None,
            filter: Category::All,
            search: String::new(),
            menu_scroll_target: 0.0,
            menu_scroll_f: 0.0,
            knob: [1.0; MODULE_SLOTS],
            lift: [0.0; MODULE_SLOTS],
            perf: None,
            auto: Auto::default(),
            close: false,
            last: None,
            fx: Fx::default(),
            cape: None,
            cape_names: Vec::new(),
            cape_key: None,
            cape_sprites_key: None,
            cape_reload: false,
            cape_since: None,
            cape_worn: false,
            lunar: None,
            lunar_running: false,
            cape_note: None,
            cape_import_url: String::new(),
            cape_import_rx: None,
            cape_import_status: None,
            cape_import_want: None,
            cape_delete_confirm: false,
            cape_paste_rx: None,
            view: View::Menu,
            pending_view: None,
            pending_create: None,
            pending_submit: false,
            pending_delete: false,
            map: None,
            wps: Waypoints::default(),
            create: CreateForm::default(),
            manage_sel: None,
            last_alive: None,
            death_armed: false,
            toast: None,
            title_name: None,
            pending_title: None,
            title_since: None,
            title_wall_custom: None,
            title_wall_scanned: false,
            title_wall_px: None,
            title_wall_loaded: None,
            title_wall_want: None,
            title_wall_rx: None,
            title_wall_tiled: false,
            title_wall_tiled_atlas: None,
            title_wall_world_seen: false,
            title_pick_want: false,
            title_pick_rx: None,
            title_rescan_at: None,
            title_tip_shown: false,
            title_hover: [0.0; 5],
        }
    }
}

thread_local! {
    pub(super) static STATE: RefCell<State> = RefCell::new(State::default());
}

pub(super) fn ensure(game: &crate::game::Game<'_>) {
    if STATE.with_borrow(|st| st.settings.is_some()) {
        return;
    }
    // Bypass `game.setting`: it refuses keys the mod never registered, and
    // this mod registers none, so every read used to fall back to defaults.
    // Missing files (and directories named like a key) read as `None`.
    let dir = game.native_data_dir(ID);
    let mut read = Settings::read(move |key| std::fs::read_to_string(dir.join(key)).ok());
    let names = scan_capes(game);
    let (file, frames) = pick_cape(game, read.cape_file, &names);
    read.cape_file = file;
    let knob = {
        let mut k = [0.0f32; MODULE_SLOTS];
        for m in active_modules() {
            k[m.index()] = if m.enabled(&read) { 1.0 } else { 0.0 };
        }
        k
    };
    // Seed the save diff from what was just read: those values are already
    // on disk, so the first saves only write what actually changes.
    let stored = read.stored();
    let show_string = read.show_string;
    STATE.with_borrow_mut(|st| {
        st.saved_kvs = stored;
        st.settings = Some(read);
        st.knob = knob;
        // The HUD can draw before the menu is ever opened, so bake the sheet
        // on the first frame rather than waiting for `open`.
        st.image = true;
        st.cape_names = names;
        st.cape_key = Some(file);
        st.cape = Some(frames);
        st.cape_since = Some(std::time::Instant::now());
    });
    mod_redline_next::string_state::set(show_string);
}

/// Where the player drops their cape pictures.
pub(super) fn cape_dir(game: &crate::game::Game<'_>) -> std::path::PathBuf {
    game.native_data_dir(ID).join("capes")
}

/// The pictures in `capes/`, sorted so "Next" always walks the same order.
/// PNG and APNG share the extension; GIF is read too.
pub(super) fn scan_capes(game: &crate::game::Game<'_>) -> Vec<String> {
    let dir = cape_dir(game);
    let _ = std::fs::create_dir_all(&dir);
    let Ok(entries) = std::fs::read_dir(&dir) else {
        return Vec::new();
    };
    let mut names: Vec<String> = entries
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.file_type().ok().is_some_and(|t| t.is_file()))
        .filter_map(|entry| {
            let name = entry.file_name().into_string().ok()?;
            let lower = name.to_lowercase();
            (lower.ends_with(".png") || lower.ends_with(".gif")).then_some(name)
        })
        .collect();
    names.sort();
    names
}

/// Where the player drops their title wallpaper photos.
pub(super) fn wallpaper_dir(game: &crate::game::Game<'_>) -> std::path::PathBuf {
    game.native_data_dir(ID).join("wallpapers")
}

/// The player's picked wallpaper, persisted as its own per-key file
/// (`titleWallFile`, beside the settings keys in the mod data dir — the
/// same direct-file route `save`/`ensure` use, kept out of
/// `SETTINGS_SCHEMA` because a filename is not a bool/number/pair and
/// the schema's positional save-diff must not gain a trailing key other
/// lanes' on-disk files are compared against). Written on pick (see
/// `persist_title_wall_file`); read back here so Custom survives a
/// relaunch instead of reverting to whichever file sorts first.
fn persisted_title_wall_file(game: &crate::game::Game<'_>) -> Option<String> {
    let raw = std::fs::read_to_string(game.native_data_dir(ID).join("titleWallFile")).ok()?;
    let name = raw.trim();
    (!name.is_empty()).then(|| name.to_owned())
}

/// Record the picked wallpaper key (a `wallpapers/` filename when the
/// pick copied in, else the picked absolute path) for the next launch.
pub(super) fn persist_title_wall_file(game: &crate::game::Game<'_>, key: &str) {
    let dir = game.native_data_dir(ID);
    let _ = std::fs::create_dir_all(&dir);
    let _ = std::fs::write(dir.join("titleWallFile"), key);
}

/// The custom wallpaper to show: the persisted pick when it still
/// exists, else the first photo in `wallpapers/` (sorted, so the
/// fallback is always the same file). The folder is created on scan,
/// like `capes/`.
pub(super) fn scan_title_wallpaper(game: &crate::game::Game<'_>) -> Option<String> {
    let dir = wallpaper_dir(game);
    let _ = std::fs::create_dir_all(&dir);
    let entries = std::fs::read_dir(&dir).ok()?;
    let mut names: Vec<String> = entries
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.file_type().ok().is_some_and(|t| t.is_file()))
        .filter_map(|entry| {
            let name = entry.file_name().into_string().ok()?;
            let lower = name.to_lowercase();
            (lower.ends_with(".jpg")
                || lower.ends_with(".jpeg")
                || lower.ends_with(".png")
                || lower.ends_with(".webp"))
            .then_some(name)
        })
        .collect();
    names.sort();
    // Restore the persisted pick: a bare filename must be one of the
    // files just scanned (which also keeps a hand-edited key from
    // escaping the folder); an absolute key is a pick whose copy into
    // the folder failed, restored while its file still exists.
    if let Some(saved) = persisted_title_wall_file(game) {
        if names.contains(&saved) {
            return Some(saved);
        }
        let path = std::path::PathBuf::from(&saved);
        if path.is_absolute() && path.is_file() {
            return Some(saved);
        }
    }
    names.into_iter().next()
}

/// The frames for the selected picture, falling back to the baked cape when
/// the file is gone or unreadable.
fn pick_cape(
    game: &crate::game::Game<'_>,
    file: u8,
    names: &[String],
) -> (u8, crate::game::redline_cape::Frames) {
    if file > 0 && usize::from(file) <= names.len() {
        let path = cape_dir(game).join(&names[usize::from(file) - 1]);
        match crate::game::redline_cape::load(&path) {
            Ok(frames) => return (file, frames),
            Err(err) => log::warn!("Redline cape {}: {err}", path.display()),
        }
    }
    (0, crate::game::redline_cape::default_frames())
}

pub(super) fn current() -> Settings {
    STATE.with_borrow(|st| st.settings.unwrap_or_default())
}

/// Put the renderer's fullbright flag back after vanilla's
/// `hold_fullbright` has had its say this tick: the module setting wins
/// over the server-connection hold `hold_fullbright` applies.
pub(super) fn restore_fullbright(game: &mut crate::game::Game<'_>) {
    let wanted = STATE.with_borrow(|st| st.settings.as_ref().is_some_and(|s| s.fullbright));
    if wanted && let Some(r) = game.renderer.as_mut() {
        r.fullbright = true;
    }
}

pub(super) fn save(game: &crate::game::Game<'_>, settings: &Settings) {
    // Write only what changed. Every write is a file write on
    // NTFS, and a toggle used to rewrite all ~65 keys (twice, via commit
    // and the frame flush) — spamming V dropped the game to 1 FPS.
    // Bypass `game.set_setting` for the same reason as the read in
    // `ensure`: it drops writes for unregistered keys.
    let now_kvs = settings.stored();
    let changed: Vec<(&'static str, String)> = STATE.with_borrow(|st| {
        if st.saved_kvs.len() != now_kvs.len() {
            now_kvs.clone()
        } else {
            now_kvs
                .iter()
                .zip(&st.saved_kvs)
                .filter(|(a, b)| a != b)
                .map(|(a, _)| a.clone())
                .collect()
        }
    });
    let dir = game.native_data_dir(ID);
    let _ = std::fs::create_dir_all(&dir);
    for (key, value) in &changed {
        let path = dir.join(key);
        if path.is_dir() {
            continue;
        }
        let _ = std::fs::write(&path, value);
    }
    STATE.with_borrow_mut(|st| st.saved_kvs = now_kvs);
}

pub(super) fn commit(_game: &crate::game::Game<'_>, s: Settings) {
    let show_string = s.show_string;
    STATE.with_borrow_mut(|st| {
        st.settings = Some(s);
        st.dirty = true;
        for m in active_modules() {
            st.knob[m.index()] = if m.enabled(&s) { 1.0 } else { 0.0 };
        }
    });
    mod_redline_next::string_state::set(show_string);
    // No immediate save: frame() flushes dirty settings (diffed) once.
}

/// Sets the options the modules drive.
pub(super) fn apply_settings(game: &mut crate::game::Game<'_>, settings: Settings) {
    let before = STATE.with_borrow_mut(|st| {
        let damage_tilt = match game.settings.file.get("damageTiltStrength") {
            Some(crate::options_file::V::Double(v)) => *v,
            _ => 1.0,
        };
        *st.before.get_or_insert_with(|| Before {
            fullbright: game.settings.extras.fullbright,
            totem_size: game.settings.extras.pvp.tweaks.totem_size,
            weather: game.settings.extras.pvp.tweaks.weather,
            damage_tilt,
            view_bobbing: game.settings.view_bobbing,
        })
    });

    game.settings.extras.fullbright = settings.fullbright || before.fullbright;
    game.settings.extras.pvp.tweaks.totem_size = if settings.held {
        settings.totem_pop
    } else {
        before.totem_size
    };
    game.settings.extras.pvp.tweaks.weather = match settings.weather {
        1 => Some(crate::pvp::ViewWeather::Clear),
        2 => Some(crate::pvp::ViewWeather::Rain),
        3 => Some(crate::pvp::ViewWeather::Thunder),
        _ => before.weather,
    };
    game.settings.file.set(
        "damageTiltStrength",
        crate::options_file::V::Double(if settings.no_shake {
            0.0
        } else {
            before.damage_tilt
        }),
    );
    game.settings.view_bobbing = if settings.no_bob {
        false
    } else {
        before.view_bobbing
    };
    if !settings.sprint {
        STATE.with_borrow_mut(|st| st.sprint_on = false);
        set_sprint(game, false);
    }
    if !FREECAM_ENABLED || !settings.freecam {
        // The camera reattaches: the pose hook stops overriding and the
        // held-key sample goes with the flight state.
        STATE.with_borrow_mut(|st| st.freecam = None);
    }
    game.apply_ui_settings();
}

/// Put the sprint mapping where the toggle latch wants it. The engine's own
/// toggle option is bypassed: the module's key is the only thing that flips it.
/// Vanilla keeps sprinting while forward is held even after the key is let go,
/// so turning the latch off stops the sprint itself.
pub(super) fn set_sprint(game: &mut crate::game::Game<'_>, on: bool) {
    use horizon_client::keymapping::SPRINT;
    game.toggles.0[SPRINT].is_down = on;
    game.sync_toggle(SPRINT);
    if !on {
        if let Some(player) = game.player.as_mut() {
            let _ = player.set_sprinting(false);
        }
    }
}

/// Publish the effect strengths for the renderer's quad builder. The builder
/// lives in another crate, so it reads them from atomics rather than from here.
pub(super) fn sync_fx(s: &Settings) {
    mod_redline_next::fx_state::set(
        s.fx,
        s.fx_fire,
        s.fx_block,
        s.fx_water,
        s.fx_pumpkin,
        s.fx_portal,
        s.fx_vignette,
        s.fx_powder,
    );
}

/// Publish the Motion Blur knobs for the world-drawn pass. The pass
/// lives spliced into the render crate, so the knobs cross as atomics
/// rather than a call, like the effect strengths. `gui_open` is any
/// screen over the world, computed by the caller: `playing()` drops
/// under every vanilla screen (pause, inventory, chat…) and the mod's
/// own screen reports through `mod_screen` — the same pair the HUD's
/// `gui_hidden` test uses in `hud_logic`.
pub(super) fn sync_motionblur(s: &Settings, gui_open: bool) {
    mod_redline_next::motionblur_state::set(
        s.motion_blur,
        s.motion_blur_no_gui,
        gui_open,
        s.motion_blur_intensity,
        s.motion_blur_max,
        s.motion_blur_samples,
        s.motion_blur_min_speed,
    );
}

/// Publish the Show String toggle for the tint hooks in `lib.rs`. The
/// hooks live in the mod crate, so the toggle crosses as an atomic rather
/// than a call, like the effect strengths and the hitbox style.
pub(super) fn sync_string(s: &Settings) {
    mod_redline_next::string_state::set(s.show_string);
}

/// The Show String button's rect on the resource pack page, or `None`
/// anywhere else. `ScreenView` carries no Options page (its `id` is the
/// whole "options" window), so the page is read from the game itself:
/// `game.ui.options.page()` is `Page::Packs` only on the pack-selection
/// page (`game.ui` is the UI state holding the options UI; plain
/// `game.options` is the unrelated launch options). The geometry
/// mirrors the pack screen's own footer (its two
/// 150x20 buttons sit at the centered pair's left edge, y = height-26):
/// ours is a third footer button one slot left of "Open Pack Folder",
/// hidden when the window is too narrow to give it room.
pub(super) fn show_string_button_rect(
    game: &crate::game::Game<'_>,
    screen_rect: [f32; 4],
) -> Option<[f32; 4]> {
    const BUTTON_W: f32 = 150.0;
    const BUTTON_H: f32 = 20.0;
    /// The footer pair's total span, and the pitch between its buttons.
    const FOOTER_SPAN: f32 = 308.0;
    const FOOTER_PITCH: f32 = 158.0;
    /// Keep a small margin between our button's left edge and the
    /// window's: the footer's left edge must clear a full slot plus it.
    const MIN_LEFT_MARGIN: f32 = 8.0;
    if game.ui.options.page() != horizon_client::options_ui::Page::Packs {
        return None;
    }
    let frame = screen_rect[2].max(FOOTER_SPAN);
    let footer_x = ((frame - FOOTER_SPAN) * 0.5) as i32 as f32;
    if footer_x < FOOTER_PITCH + MIN_LEFT_MARGIN {
        return None;
    }
    Some([
        screen_rect[0] + footer_x - FOOTER_PITCH,
        screen_rect[1] + screen_rect[3] - 26.0,
        BUTTON_W,
        BUTTON_H,
    ])
}

/// Publish the box style for the gizmo hook. The gizmos live in the reusable
/// client library, so the style crosses as atomics rather than a call.
pub(super) fn sync_hitbox(s: &Settings) {
    mod_redline_next::hitbox_state::set(
        s.hitbox,
        s.hitbox_eye,
        s.hitbox_arrow,
        HITBOX_COLORS[(s.hitbox_color as usize).min(3)],
        s.hitbox_width,
    );
}

/// The frame the cape's own clock shows right now.
pub(super) fn cape_preview_index(s: &Settings) -> usize {
    STATE.with_borrow(|st| {
        let Some(frames) = st.cape.as_ref() else {
            return 0;
        };
        let since = st.cape_since.unwrap_or_else(std::time::Instant::now);
        let ms = since.elapsed().as_secs_f64() * 1000.0 * f64::from(s.cape_speed) / 100.0;
        crate::game::redline_cape::frame_index(frames, ms)
    })
}

/// The worn cape's back-design rect inside its frame (sprite texels, as
/// `[x, y, w, h]`), for the Cape page preview card: the loaded cape's
/// own recorded design rect at its scale — 120x192 at (12,12) for a
/// static cape, 80x128 at (8,8) / 60x96 at (6,6) / 50x80 at (5,5) for a
/// tiered animated cape, 40x64 at (4,4) at the legacy animated scale.
/// Defaults to the 4x rect before any cape loads.
pub(super) fn cape_preview_rect() -> [f32; 4] {
    let design = STATE.with_borrow(|st| {
        st.cape
            .as_ref()
            .map(|frames| frames.design)
            .unwrap_or([4, 4, 40, 64])
    });
    design.map(|v| v as f32)
}

/// Point `redline/cape0..n` at their slots in the mod image's cape strip.
/// The atlas is rebuilt on a resource reload, so this runs every frame: the
/// map is small and the lookups are what the cape model does later.
fn register_cape_sprites(game: &mut crate::game::Game<'_>, count: usize) {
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
    // Registration cache: with atlas, cape and count unchanged the
    // sprites already point at the right slots, so the origins clone
    // and per-frame inserts below can be skipped entirely. An atlas
    // reload (dims/base change) or a different cape misses the key.
    let (cape_key, frame_w_key, frame_h_key) = STATE.with_borrow(|st| {
        (
            st.cape_key,
            st.cape.as_ref().map_or(
                crate::game::redline_cape::FRAME_W as u32,
                |frames| frames.frame_w as u32,
            ),
            st.cape.as_ref().map_or(
                crate::game::redline_cape::FRAME_H as u32,
                |frames| frames.frame_h as u32,
            ),
        )
    });
    let cache_key = (
        aw as u32,
        ah as u32,
        [
            base.u0.to_bits(),
            base.v0.to_bits(),
            base.u1.to_bits(),
            base.v1.to_bits(),
        ],
        frame_w_key,
        frame_h_key,
        count,
        cape_key,
    );
    // Sentinel: a sprite-map reload at identical dims/UVs (our key
    // alone cannot see it) must re-register, so a hit also requires
    // cape sprite 0 to still be present.
    if STATE.with_borrow(|st| st.cape_sprites_key.as_ref() == Some(&cache_key))
        && game
            .gui
            .atlas
            .sprites
            .contains_key(&format!("{CAPE_SPRITE}0"))
    {
        return;
    }
    // The uploaded mod-image slot is only IMAGE_UPLOAD_H rows tall, so
    // sprite UVs divide by that, not the full sheet height: the
    // recorded origins are absolute sheet texels inside the uploaded
    // band.
    let (size_w, size_h) = (IMAGE_W as f32, IMAGE_UPLOAD_H as f32);
    // Frame dims and slot origins are the loaded cape's own, recorded
    // at load for its scale (see `Frames` in cape.rs): a static cape's
    // sprite is the big 768x384 frame, a tiered animated cape's is
    // 64*s by 32*s (512x256 at 8x, 384x192 at 6x, 320x160 at 5x), a
    // legacy 4x cape's the 256x128 frame. The model samples only the
    // corner's UV extent (22/64 by 17/32 of the sprite), so the
    // registered frame must match the painted frame at every scale —
    // registering a fixed 256x128 for a tiered cape would crop its
    // sampled corner to a quarter of the artwork.
    let (frame_w, frame_h, origins) = STATE.with_borrow(|st| {
        st.cape.as_ref().map_or_else(
            || {
                (
                    crate::game::redline_cape::FRAME_W as u32,
                    crate::game::redline_cape::FRAME_H as u32,
                    Vec::new(),
                )
            },
            |frames| {
                (
                    frames.frame_w as u32,
                    frames.frame_h as u32,
                    frames.origins.clone(),
                )
            },
        )
    });
    for i in 0..count.min(crate::game::redline_cape::MAX_FRAMES) {
        let (fx, fy) = origins
            .get(i)
            .copied()
            .unwrap_or_else(|| crate::game::redline_cape::frame_at(i));
        let left = base.u0 + (base.u1 - base.u0) * (fx as f32 / size_w);
        let top = base.v0 + (base.v1 - base.v0) * (fy as f32 / size_h);
        let right =
            base.u0 + (base.u1 - base.u0) * ((fx + frame_w) as f32 / size_w);
        let bottom =
            base.v0 + (base.v1 - base.v0) * ((fy + frame_h) as f32 / size_h);
        game.gui.atlas.sprites.insert(
            format!("{CAPE_SPRITE}{i}"),
            crate::hud::Rect {
                u0: left,
                v0: top,
                u1: right,
                v1: bottom,
                w: frame_w,
                h: frame_h,
            },
        );
    }
    STATE.with_borrow_mut(|st| st.cape_sprites_key = Some(cache_key));
}

/// Load the selected picture when it changes, then put its current frame on
/// the local player's model. Off restores no cape of our own; a profile cape
/// comes back the next time the game refreshes skins.
pub(super) fn cape_frame(game: &mut crate::game::Game<'_>, s: &Settings) {
    // Pick up a finished URL import: success rescans the folder (via
    // `cape_reload`, handled just below) and reports under the field.
    STATE.with_borrow_mut(|st| {
        let mut arrived = None;
        let mut disconnected = false;
        if let Some(rx) = st.cape_import_rx.as_ref() {
            match rx.try_recv() {
                Ok(result) => arrived = Some(result),
                Err(std::sync::mpsc::TryRecvError::Disconnected) => disconnected = true,
                Err(std::sync::mpsc::TryRecvError::Empty) => {}
            }
        }
        if let Some(result) = arrived {
            st.cape_import_rx = None;
            match result {
                Ok(name) => {
                    st.cape_import_status = Some(format!("{}: {name}", tr(s.language == 1, "Imported", "Импортировано")));
                    st.cape_import_want = Some(name);
                    st.cape_reload = true;
                }
                Err(err) => st.cape_import_status = Some(err),
            }
        } else if disconnected {
            // The worker died without answering (a panic there used to
            // strand the status at None — silent). Say so, unless a
            // result line is already showing.
            st.cape_import_rx = None;
            if st.cape_import_status.is_none() {
                st.cape_import_status = Some(tr(s.language == 1, "download failed", "не удалось скачать").to_owned());
            }
        }
    });
    // Pick up a finished clipboard paste into the URL field.
    STATE.with_borrow_mut(|st| {
        if let Some(rx) = st.cape_paste_rx.take() {
            match rx.try_recv() {
                Ok(text) => {
                    if !text.is_empty() {
                        st.cape_import_url = text;
                    }
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {
                    st.cape_paste_rx = Some(rx);
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {}
            }
        }
    });
    if STATE.with_borrow(|st| st.cape_reload) {
        let names = scan_capes(game);
        STATE.with_borrow_mut(|st| {
            // The rescan re-sorts the folder, so indexes shift: remember
            // what was selected (by name) and restore it in the new list,
            // unless an import just landed — that file wins.
            let old_idx = st
                .settings
                .as_ref()
                .map(|set| usize::from(set.cape_file));
            let old_selected = old_idx
                .and_then(|idx| idx.checked_sub(1))
                .and_then(|i| st.cape_names.get(i).cloned());
            let target = st
                .cape_import_want
                .take()
                .and_then(|want| names.iter().position(|n| n == &want))
                .or_else(|| {
                    old_selected
                        .as_ref()
                        .and_then(|old| names.iter().position(|n| n == old))
                });
            st.cape_names = names;
            if let (Some(pos), Some(settings)) = (target, st.settings.as_mut())
                && pos + 1 <= 255
            {
                settings.cape_file = (pos + 1) as u8;
                st.dirty = true;
            }
            st.cape_reload = false;
            st.cape_key = None;
        });
    }
    let names_len = STATE.with_borrow(|st| st.cape_names.len());
    let want = if usize::from(s.cape_file) > names_len {
        // The picture was deleted from under the selection: fall back to the
        // baked cape and fix the setting so the menu stops saying "missing".
        STATE.with_borrow_mut(|st| {
            if let Some(settings) = st.settings.as_mut() {
                settings.cape_file = 0;
            }
            st.dirty = true;
        });
        0
    } else {
        s.cape_file
    };
    if STATE.with_borrow(|st| st.cape_key) != Some(want) {
        let names = STATE.with_borrow(|st| st.cape_names.clone());
        let (_, frames) = pick_cape(game, want, &names);
        STATE.with_borrow_mut(|st| {
            st.cape = Some(frames);
            // The key is the request, not the fallback: a broken file is not
            // re-read every frame.
            st.cape_key = Some(want);
            st.cape_since = Some(std::time::Instant::now());
            st.image = true;
        });
    }
    let count = STATE.with_borrow(|st| st.cape.as_ref().map_or(0, |f| f.pixels.len()));
    if count == 0 {
        return;
    }
    register_cape_sprites(game, count);
    // Off restores no cape of our own: the vanilla/profile cape comes back.
    if !s.cape {
        if STATE.with_borrow_mut(|st| std::mem::take(&mut st.cape_worn)) {
            if let Some(m) = game.player_model.as_mut() {
                m.cape = None;
            }
        }
        return;
    }
    let idx = cape_preview_index(s);
    if let Some(m) = game.player_model.as_mut() {
        // Horizon uses `m.cape` as the elytra's wing texture too. Pointing it
        // at a cape frame makes both disappear, so leave the slot clear while
        // an elytra is worn and let the wings use their own sprite.
        if wearing_elytra(m) {
            m.cape = None;
            STATE.with_borrow_mut(|st| st.cape_worn = false);
            return;
        }
        m.cape = Some(format!("{CAPE_SPRITE}{idx}"));
    }
    STATE.with_borrow_mut(|st| st.cape_worn = true);
}

/// Why `url` cannot be imported, as a line for the Cape page — or `None`
/// when it is fit to hand to the download thread.
fn cape_import_url_error(url: &str, ru: bool) -> Option<String> {
    if url.is_empty() {
        Some(tr(ru, "enter an image URL", "введите URL изображения").to_owned())
    } else if url.chars().count() > 2048 {
        Some(tr(ru, "URL too long", "URL слишком длинный").to_owned())
    } else if !url.starts_with("http://") && !url.starts_with("https://") {
        Some(tr(ru, "URL must start with http:// or https://", "URL должен начинаться с http:// или https://").to_owned())
    } else if url.chars().any(|c| c.is_whitespace() || c.is_control()) {
        Some(tr(ru, "URL contains spaces or control characters", "URL содержит пробелы или управляющие символы").to_owned())
    } else {
        None
    }
}

/// The clipboard's first token: `wl-paste` on Wayland, `xclip` on X11,
/// whichever answers with something. Trimmed, cut at the first whitespace
/// (a copied link is one token; surrounding prose is not), capped at the
/// field's 2048 characters.
fn clipboard_text() -> String {
    let stdout_of = |program: &str, args: &[&str]| {
        std::process::Command::new(program)
            .args(args)
            .output()
            .ok()
            .filter(|out| !out.stdout.is_empty())
            .map(|out| String::from_utf8_lossy(&out.stdout).into_owned())
    };
    let raw = stdout_of("wl-paste", &["--no-newline"])
        .or_else(|| stdout_of("xclip", &["-selection", "clipboard", "-o"]))
        .unwrap_or_default();
    let trimmed = raw.trim();
    let first = trimmed
        .split(|c: char| c.is_whitespace())
        .next()
        .unwrap_or("");
    first.chars().take(2048).collect()
}

/// Ask for the system clipboard on a worker thread (the Paste chip); the
/// answer lands in the URL field from `cape_frame`. A paste already in
/// flight is left alone.
pub(super) fn cape_import_paste() {
    if STATE.with_borrow(|st| st.cape_paste_rx.is_some()) {
        return;
    }
    let (tx, rx) = std::sync::mpsc::channel();
    let worker = std::thread::Builder::new()
        .name("redline-paste".to_owned())
        .spawn(move || {
            let _ = tx.send(clipboard_text());
        });
    STATE.with_borrow_mut(|st| {
        st.cape_paste_rx = match worker {
            Ok(_) => Some(rx),
            Err(_) => None,
        };
    });
}

/// Start importing the Cape page's typed URL on a worker thread. The link
/// is validated on the spot (the outcome lands in `cape_import_status`);
/// the fetch itself runs off-thread and `cape_frame` picks the result up.
pub(super) fn cape_import_start(game: &crate::game::Game<'_>) {
    let url = STATE.with_borrow(|st| st.cape_import_url.trim().to_owned());
    let ru = current().language == 1;
    if let Some(err) = cape_import_url_error(&url, ru) {
        STATE.with_borrow_mut(|st| st.cape_import_status = Some(err));
        return;
    }
    let dir = cape_dir(game);
    let data_dir = game.native_data_dir(ID);
    let (tx, rx) = std::sync::mpsc::channel();
    let worker = std::thread::Builder::new()
        .name("redline-capeimp".to_owned())
        .spawn(move || {
            let _ = tx.send(cape_import_run(&url, &dir, &data_dir, ru));
        });
    let failed = tr(ru, "could not start download", "не удалось начать загрузку").to_owned();
    STATE.with_borrow_mut(|st| {
        st.cape_import_status = None;
        st.cape_import_rx = match worker {
            Ok(_) => Some(rx),
            Err(_) => {
                st.cape_import_status = Some(failed.clone());
                None
            }
        };
    });
}

/// The URL path with any `?query` and `#fragment` cut off, lower-cased
/// only where the caller asks — this keeps the original case.
fn url_path(url: &str) -> &str {
    url.split(['?', '#']).next().unwrap_or(url)
}

fn url_path_lower(url: &str) -> String {
    url_path(url).to_lowercase()
}

/// Resolve an image reference found on a page against the page's own URL,
/// for the common shapes (`//host/…` and `/…`); absolute URLs pass through.
fn resolve_image_url(page_url: &str, found: &str) -> String {
    if found.starts_with("http://") || found.starts_with("https://") {
        return found.to_owned();
    }
    let scheme_end = page_url.find("://").map(|i| i + 3).unwrap_or(0);
    let origin_end = page_url[scheme_end..]
        .find('/')
        .map(|i| scheme_end + i)
        .unwrap_or(page_url.len());
    let origin = &page_url[..origin_end];
    if let Some(rest) = found.strip_prefix("//") {
        let scheme = &page_url[..scheme_end];
        format!("{scheme}{rest}")
    } else if found.starts_with('/') {
        format!("{origin}{found}")
    } else {
        format!("{origin}/{found}")
    }
}

/// The image a page URL points at: an `og:image` meta URL when the page
/// has one, else the first `https://` link in the page naming a picture.
/// HTML entities in the extracted URL (`&amp;`) are decoded.
fn page_image_url(page_url: &str, html: &str) -> Option<String> {
    let decode = |raw: &str| raw.replace("&amp;", "&");
    if let Some(meta) = html.find("og:image") {
        let rest = &html[meta..];
        if let Some(content) = rest.find("content=\"") {
            let value = &rest[content + "content=\"".len()..];
            if let Some(end) = value.find('"')
                && !value[..end].is_empty()
            {
                return Some(resolve_image_url(page_url, &decode(&value[..end])));
            }
        }
    }
    let mut rest = html;
    while let Some(start) = rest.find("https://") {
        let tail = &rest[start..];
        let end = tail
            .find(|c: char| {
                c.is_whitespace() || matches!(c, '"' | '\'' | '<' | '>' | '\\')
            })
            .unwrap_or(tail.len());
        let candidate = &tail[..end];
        let lower = url_path_lower(candidate);
        if lower.ends_with(".gif") || lower.ends_with(".png") || lower.ends_with(".webp") {
            return Some(decode(candidate));
        }
        // `tail` already starts at the match: advance past "https://" in
        // it, never by `start` again — that double offset panics once the
        // match sits past the string's midpoint.
        rest = match tail.get("https://".len()..) {
            Some(next) => next,
            None => break,
        };
    }
    None
}

/// Download `url` to `out` with curl (8 MiB cap, no shell). Every failure
/// — curl missing, non-2xx (`-f`), timeout, oversize — is one message.
fn curl_download(url: &str, out: &std::path::Path, ru: bool) -> Result<(), String> {
    let output = std::process::Command::new("curl")
        .args([
            "-L",
            "-f",
            "--max-time",
            "30",
            "--max-filesize",
            "8388608",
            "-s",
            "-o",
        ])
        .arg(out)
        .arg(url)
        .output()
        .map_err(|_| tr(ru, "download failed", "не удалось скачать").to_owned())?;
    if output.status.success() {
        Ok(())
    } else {
        Err(tr(ru, "download failed", "не удалось скачать").to_owned())
    }
}

/// The picture format a file's first bytes claim, as the extension the
/// capes folder scan accepts. WebP is deliberately not one of them.
fn sniffed_image_ext(path: &std::path::Path) -> Option<&'static str> {
    use std::io::Read;
    let mut magic = [0u8; 8];
    let read = std::fs::File::open(path)
        .and_then(|mut file| file.read_exact(&mut magic))
        .is_ok();
    if !read {
        return None;
    }
    if &magic[..6] == b"GIF87a" || &magic[..6] == b"GIF89a" {
        Some(".gif")
    } else if magic == [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A] {
        Some(".png")
    } else {
        None
    }
}

/// A folder-safe version of the image URL's last path segment, with the
/// sniffed extension forced (a `.webp` name on PNG bytes would sort as a
/// picture it is not). Falls back to `cape-import{ext}` when the URL
/// names nothing usable.
fn cape_import_name(image_url: &str, ext: &str) -> String {
    let base = url_path(image_url).rsplit('/').next().unwrap_or_default();
    let clean: String = base
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-') {
                c
            } else {
                '-'
            }
        })
        .collect();
    let clean = clean.trim_matches('.');
    if clean.is_empty() {
        return format!("cape-import{ext}");
    }
    if clean.to_lowercase().ends_with(ext) {
        clean.to_owned()
    } else if let Some(dot) = clean.rfind('.') {
        format!("{}{ext}", clean.get(..dot).unwrap_or(""))
    } else {
        format!("{clean}{ext}")
    }
}

/// `name` made unique in `dir` by inserting `-1`, `-2`, … before `ext`.
fn cape_import_unique_name(dir: &std::path::Path, name: &str, ext: &str) -> String {
    // strip_suffix, not split_at(len-ext): no length arithmetic to panic on.
    let stem = name.strip_suffix(ext).unwrap_or(name);
    let mut candidate = name.to_owned();
    let mut clash = 0;
    while dir.join(&candidate).exists() {
        clash += 1;
        candidate = format!("{stem}-{clash}{ext}");
    }
    candidate
}

/// One cape-import attempt's trail. Segments are appended as the attempt
/// moves through its stages and written as a single line when it ends, so
/// `cape-import.log` in the mod's data folder says why a page import failed
/// where the menu only has room for a status line.
struct ImportLog {
    path: std::path::PathBuf,
    line: String,
}

/// The log's ceiling: past this the file is truncated rather than grown
/// without bound.
const IMPORT_LOG_MAX: u64 = 256 * 1024;

impl ImportLog {
    fn new(data_dir: &std::path::Path, page_url: &str) -> Self {
        Self {
            path: data_dir.join("cape-import.log"),
            line: format!("{} url={page_url}", utc_timestamp()),
        }
    }

    /// Append one segment to the attempt's line.
    fn note(&mut self, segment: impl std::fmt::Display) {
        self.line.push(' ');
        self.line.push_str(&segment.to_string());
    }

    /// Write the attempt's line. IO errors are dropped: a log that cannot be
    /// written must never take the import down with it.
    fn finish(self) {
        if std::fs::metadata(&self.path).is_ok_and(|meta| meta.len() > IMPORT_LOG_MAX) {
            let _ = std::fs::remove_file(&self.path);
        }
        if let Some(parent) = self.path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        use std::io::Write as _;
        if let Ok(mut file) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)
        {
            let _ = writeln!(file, "{}", self.line);
        }
    }
}

/// The current UTC time as `YYYY-MM-DDTHH:MM:SSZ`, from the system clock
/// alone — this crate carries no date library.
fn utc_timestamp() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs());
    let (days, rem) = ((secs / 86_400) as i64, secs % 86_400);
    let (year, month, day) = civil_from_days(days);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        rem / 3600,
        rem % 3600 / 60,
        rem % 60
    )
}

/// Days since 1970-01-01 as a civil (year, month, day) — Howard Hinnant's
/// `civil_from_days`, which is valid for every date the clock can report.
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let year = yoe + era * 400 + i64::from(month <= 2);
    (year, month, day)
}

/// Fetch the picture at `url` into the capes folder and name it there.
/// Runs on the import thread; the caller sends the result back. Every
/// attempt leaves one line in `<data dir>/cape-import.log`.
fn cape_import_run(
    url: &str,
    dir: &std::path::Path,
    data_dir: &std::path::Path,
    ru: bool,
) -> Result<String, String> {
    let mut log = ImportLog::new(data_dir, url);
    let result = cape_import_attempt(url, dir, &mut log, ru);
    match &result {
        Ok(name) => log.note(format!("saved-as={name}")),
        Err(err) => log.note(format!("fail={err}")),
    }
    log.finish();
    result
}

/// One import attempt; `log` collects its trail.
fn cape_import_attempt(
    url: &str,
    dir: &std::path::Path,
    log: &mut ImportLog,
    ru: bool,
) -> Result<String, String> {
    if std::fs::create_dir_all(dir).is_err() {
        return Err(tr(ru, "capes folder unavailable", "папка с плащами недоступна").to_owned());
    }
    let image_url = if is_direct_image_url(url) {
        log.note(format!("direct={url}"));
        url.to_owned()
    } else {
        let output = std::process::Command::new("curl")
            .args([
                "-L",
                "--max-time",
                "20",
                "--max-filesize",
                "8388608",
                "-s",
                "-A",
                "Mozilla/5.0",
            ])
            .arg(url)
            .output()
            .map_err(|_| tr(ru, "download failed", "не удалось скачать").to_owned())?;
        if !output.status.success() {
            return Err(tr(ru, "download failed", "не удалось скачать").to_owned());
        }
        let html = String::from_utf8_lossy(&output.stdout);
        match page_image_url(url, &html) {
            // The page's own og asset, whatever its kind: even a PNG og
            // is a scene/preview render whose cape plane must be warped
            // straight, never saved flat — so every page URL goes
            // through preview extraction.
            Some(og) => return cape_preview_extract(url, &og, &html, dir, log, ru),
            None => return Err(tr(ru, "no image found at that link", "по этой ссылке изображение не найдено").to_owned()),
        }
    };

    let tmp = dir.join(".import-tmp");
    let _ = std::fs::remove_file(&tmp);
    if let Err(err) = curl_download(&image_url, &tmp, ru) {
        let _ = std::fs::remove_file(&tmp);
        return Err(err);
    }
    let Some(ext) = sniffed_image_ext(&tmp) else {
        let _ = std::fs::remove_file(&tmp);
        return Err(
            if url_path_lower(&image_url).ends_with(".webp") {
                tr(ru, "not a GIF/PNG image (WebP unsupported)", "не изображение GIF/PNG (WebP не поддерживается)").to_owned()
            } else {
                tr(ru, "not an image", "это не изображение").to_owned()
            },
        );
    };
    log.note(format!("kind={ext}"));

    let name = cape_import_name(&image_url, ext);
    let candidate = cape_import_unique_name(dir, &name, ext);
    if std::fs::rename(&tmp, dir.join(&candidate)).is_err() {
        let _ = std::fs::remove_file(&tmp);
        return Err(tr(ru, "could not save cape picture", "не удалось сохранить изображение плаща").to_owned());
    }
    Ok(candidate)
}

/// Whether `url` names a picture the direct download can use as-is.
fn is_direct_image_url(url: &str) -> bool {
    let lower = url_path_lower(url);
    lower.ends_with(".gif") || lower.ends_with(".png") || lower.ends_with(".apng")
}

/// The raw form of a Lunar asset URL: scheme+host plus everything from
/// the first `/packages/` onward, dropping any CDN transform segment
/// (`/cdn-cgi/media/mode=frame,width=512,...` and friends). Those
/// transform URLs serve an image render, not the asset itself — a
/// `.mp4` through the transform comes back a JPEG still, which ffprobe
/// cannot read and ffmpeg cannot frame — while the raw URL serves the
/// real file. URLs without `/packages/` (and without a scheme) pass
/// through unchanged.
fn normalize_package_url(url: &str) -> String {
    let Some(packages) = url.find("/packages/") else {
        return url.to_owned();
    };
    let Some(scheme_end) = url.find("://") else {
        return url.to_owned();
    };
    let host_end = match url[scheme_end + "://".len()..].find('/') {
        Some(off) => scheme_end + "://".len() + off,
        None => return url.to_owned(),
    };
    if host_end > packages {
        return url.to_owned();
    }
    format!("{}{}", &url[..host_end], &url[packages..])
}

/// Fallback stills for a page import, after the page's own og asset:
/// every `https://…/packages/<id>.png` the page links, in page order,
/// deduplicated by id (a raw URL beats its `cdn-cgi` twin), capped at
/// 32 ids. Ids the page lists under `relatedProducts` are excluded —
/// those are other products' media, and warping one would wear the
/// wrong cape. Shop pages JSON-escape their markup, so parsing runs on
/// the unescaped text.
fn cape_preview_candidates(html: &str) -> Vec<String> {
    let unescaped = html.replace("\\\"", "\"");
    fn id_of(lower: &str) -> Option<&str> {
        let rest = lower.split("/packages/").nth(1)?;
        let id = rest.split('.').next()?;
        (!id.is_empty()
            && id
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_'))
        .then_some(id)
    }
    let mut excluded: Vec<String> = Vec::new();
    if let Some(rel) = unescaped.find("\"relatedProducts\"") {
        let seg_end = (rel + 200_000).min(unescaped.len());
        if let Some(segment) = unescaped.get(rel..seg_end) {
            for part in segment.split("/packages/").skip(1) {
                if let Some(id) = part.split('.').next().and_then(|raw| {
                    (!raw.is_empty()
                        && raw.chars().all(|c| {
                            c.is_ascii_alphanumeric() || c == '-' || c == '_'
                        }))
                    .then_some(raw)
                }) && !excluded.iter().any(|known| known == id)
                {
                    excluded.push(id.to_owned());
                }
            }
        }
    }
    let mut by_id: Vec<(String, String)> = Vec::new();
    let mut rest = unescaped.as_str();
    while let Some(start) = rest.find("https://") {
        let tail = &rest[start..];
        let end = tail
            .find(|c: char| {
                c.is_whitespace() || matches!(c, '"' | '\'' | '<' | '>' | '\\')
            })
            .unwrap_or(tail.len());
        let candidate = &tail[..end];
        let lower = url_path_lower(candidate);
        if lower.ends_with(".png")
            && let Some(id) = id_of(&lower)
            && !excluded.iter().any(|known| known == id)
        {
            // Downloaded form: the raw `/packages/` URL (see
            // `normalize_package_url`), so a CDN-transform twin and its
            // raw original store identically.
            let stored = normalize_package_url(&candidate.replace("&amp;", "&"));
            match by_id.iter().position(|(known, _)| known == id) {
                Some(slot) => {
                    // Same still through the image CDN proxy and raw:
                    // the raw URL is the one other tools resolve alike.
                    if by_id[slot].1.contains("cdn-cgi") && !lower.contains("cdn-cgi") {
                        by_id[slot].1 = stored;
                    }
                }
                None if by_id.len() < 32 => {
                    by_id.push((id.to_owned(), stored));
                }
                _ => {}
            }
        }
        // `tail` already starts at the match: advance past "https://" in
        // it, never by `start` again — that double offset panics once the
        // match sits past the string's midpoint.
        rest = match tail.get("https://".len()..) {
            Some(next) => next,
            None => break,
        };
    }
    by_id.into_iter().map(|(_, url)| url).collect()
}

/// The file stem for a preview import: the product URL's last path
/// segment, folder-sanitised, or a plain fallback when it names nothing.
fn cape_preview_slug(product_url: &str) -> String {
    let base = url_path(product_url).rsplit('/').next().unwrap_or_default();
    let clean: String = base
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-') {
                c
            } else {
                '-'
            }
        })
        .collect();
    let clean = clean.trim_matches('.');
    if clean.is_empty() {
        "cape".to_owned()
    } else {
        clean.to_owned()
    }
}

/// Decode a preview image's first frame and apply the gates every
/// preview warp shares: the 200px size floor and the opaque-backdrop
/// alpha gate (transparent-background icons can pass quad detection
/// but are not capes). Each rejection is noted in `log`.
fn preview_decode_gated(data: &[u8], log: &mut ImportLog) -> Option<(usize, usize, Vec<u8>)> {
    let frames = match crate::game::redline_cape::decode_png(data) {
        Ok(frames) => frames,
        Err(err) => {
            log.note(format!("decode=fail({err})"));
            return None;
        }
    };
    let frame = match frames.into_iter().next() {
        Some(frame) => frame,
        None => {
            log.note("decode=fail(no frames)");
            return None;
        }
    };
    if frame.w < 200 || frame.h < 200 {
        log.note(format!("size={}x{} reject(<200)", frame.w, frame.h));
        return None;
    }
    let corner_alpha = |x0: usize, y0: usize| -> u64 {
        let mut sum = 0u64;
        for y in y0..y0 + 5 {
            for x in x0..x0 + 5 {
                sum += u64::from(frame.rgba[(y * frame.w + x) * 4 + 3]);
            }
        }
        sum
    };
    let mean_alpha = (corner_alpha(0, 0)
        + corner_alpha(frame.w - 5, 0)
        + corner_alpha(0, frame.h - 5)
        + corner_alpha(frame.w - 5, frame.h - 5)) as f64
        / 100.0;
    if mean_alpha < 128.0 {
        log.note(format!("alpha={mean_alpha:.0} reject(<128)"));
        return None;
    }
    Some((frame.w, frame.h, frame.rgba))
}

/// One preview image's warp, when it holds a cape plane: decode and
/// gates (`preview_decode_gated`), then the plane warp itself.
fn preview_try_warp(data: &[u8], log: &mut ImportLog) -> Option<(u32, u32, Vec<u8>)> {
    let (w, h, rgba) = preview_decode_gated(data, log)?;
    warp_cape_plane(w, h, &rgba, log)
}

/// The most samples an imported animated preview takes — and so the
/// most frames it can store. Capped at 14 so imported capes stay in
/// the 9-14 frame 5x tier (50x80 frame); 15-29 would use the legacy
/// 4x slots. The seek step is derived from the source duration and
/// this cap (`max(0.1, duration / 14)` seconds), so even a long
/// `.mp4` never produces more seeks than this.
const PREVIEW_ANIM_MAX_FRAMES: usize = 14;

/// A warped sample counts as a new animation frame when its mean
/// absolute RGB difference from the last kept frame, over opaque
/// pixels, exceeds this; at or below it the sample is merged into the
/// kept frame's delay instead.
const PREVIEW_ANIM_MIN_DIFF: f64 = 2.0;

/// The mean absolute RGB difference between two warped designs over
/// the pixels opaque (alpha > 0) in both. Mismatched sizes report
/// 0.0: a differently sized warp is never a new animation frame.
fn warped_mean_abs_diff(a: &(u32, u32, Vec<u8>), b: &(u32, u32, Vec<u8>)) -> f64 {
    if a.0 != b.0 || a.1 != b.1 || a.2.len() != b.2.len() {
        return 0.0;
    }
    let (mut sum, mut count) = (0u64, 0u64);
    for (pa, pb) in a.2.chunks_exact(4).zip(b.2.chunks_exact(4)) {
        if pa[3] == 0 || pb[3] == 0 {
            continue;
        }
        for c in 0..3 {
            sum += u64::from(pa[c].abs_diff(pb[c]));
        }
        count += 1;
    }
    if count == 0 {
        0.0
    } else {
        sum as f64 / (count as f64 * 3.0)
    }
}

/// How long each collected sample stays up, in milliseconds, before
/// dedupe merges duplicates: until the next sample's seek time, with
/// the last sample getting one nominal interval (the sampling step,
/// or the fallback seeks' gap) so the loop wraps at the sampled rate.
fn anim_sample_delays_ms(times: &[f64], nominal_interval: f64) -> Vec<u32> {
    times
        .iter()
        .enumerate()
        .map(|(i, &t)| {
            let gap = match times.get(i + 1) {
                Some(&next) => next - t,
                None => nominal_interval,
            };
            ((gap * 1000.0).round() as i64).clamp(1, 65_535) as u32
        })
        .collect()
}

/// Dedupe consecutive near-identical warped samples: a sample whose
/// mean absolute RGB difference from the last kept frame is at most
/// `PREVIEW_ANIM_MIN_DIFF` (over co-opaque pixels) folds into that
/// frame, adding its sample interval to the frame's delay, so a
/// still passage holds one frame for its whole sampled span. Each
/// comparison is logged as a `seek=… mad=…` segment. Returns the kept
/// frames paired with their display delays in milliseconds.
fn dedupe_anim_samples(
    samples: Vec<(f64, (u32, u32, Vec<u8>))>,
    nominal_interval: f64,
    log: &mut ImportLog,
) -> Vec<((u32, u32, Vec<u8>), u32)> {
    let times: Vec<f64> = samples.iter().map(|(t, _)| *t).collect();
    let delays = anim_sample_delays_ms(&times, nominal_interval);
    let mut kept: Vec<((u32, u32, Vec<u8>), u32)> = Vec::new();
    for ((t, warped), delay) in samples.into_iter().zip(delays) {
        let merge = match kept.last() {
            Some((last, _)) => {
                let diff = warped_mean_abs_diff(last, &warped);
                log.note(format!("seek={t:.3} mad={diff:.2}"));
                diff <= PREVIEW_ANIM_MIN_DIFF
            }
            None => false,
        };
        if merge {
            let last_delay = &mut kept.last_mut().expect("merge needs a kept frame").1;
            *last_delay = (*last_delay + delay).min(65_535);
        } else {
            kept.push((warped, delay));
        }
    }
    kept
}

/// Encode a warped plane and save it as `<slug>-preview.png` (clash-
/// suffixed), via the import tmp file like the direct path.
fn preview_save_warp(
    product_url: &str,
    dir: &std::path::Path,
    tmp: &std::path::Path,
    warped: &(u32, u32, Vec<u8>),
    log: &mut ImportLog,
    ru: bool,
) -> Result<String, String> {
    let png = encode_png_rgba(warped.0, warped.1, &warped.2);
    preview_write_warp(product_url, dir, tmp, &png, warped.0, warped.1, log, ru)
}

/// Encode warped frames as an APNG (same `<slug>-preview.png` name —
/// the capes scan and loader already read APNG) and save it like
/// `preview_save_warp`, noting the frame count, the effective frame
/// rate (frames over the summed delays) and the first/last delays
/// for the import log.
fn preview_save_warp_apng(
    product_url: &str,
    dir: &std::path::Path,
    tmp: &std::path::Path,
    frames: &[(u32, u32, Vec<u8>)],
    delays_ms: &[u32],
    log: &mut ImportLog,
    ru: bool,
) -> Result<String, String> {
    let png = encode_apng_rgba(frames, delays_ms);
    let (w, h) = frames.first().map(|f| (f.0, f.1)).unwrap_or((0, 0));
    let name = preview_write_warp(product_url, dir, tmp, &png, w, h, log, ru)?;
    let total_ms: u32 = delays_ms.iter().sum();
    let fps = if total_ms > 0 {
        frames.len() as f64 * 1000.0 / f64::from(total_ms)
    } else {
        0.0
    };
    log.note(format!(
        "anim={} fps={fps:.1} delays={},{}ms",
        frames.len(),
        delays_ms.first().copied().unwrap_or(0),
        delays_ms.last().copied().unwrap_or(0)
    ));
    Ok(name)
}

/// Write encoded cape bytes to the input tmp file and rename them
/// into place as `<slug>-preview.png` (clash-suffixed).
fn preview_write_warp(
    product_url: &str,
    dir: &std::path::Path,
    tmp: &std::path::Path,
    png: &[u8],
    w: u32,
    h: u32,
    log: &mut ImportLog,
    ru: bool,
) -> Result<String, String> {
    let name = cape_import_unique_name(
        dir,
        &format!("{}-preview.png", cape_preview_slug(product_url)),
        ".png",
    );
    if std::fs::write(tmp, png).is_err() || std::fs::rename(tmp, dir.join(&name)).is_err() {
        let _ = std::fs::remove_file(tmp);
        return Err(tr(ru, "could not save cape picture", "не удалось сохранить изображение плаща").to_owned());
    }
    log.note(format!("saved={name} {w}x{h}"));
    Ok(name)
}

/// The Lunar texture CDN that serves a cloak's texture sheet and its
/// animation meta by content hash (`<base>/<hash>` for the meta,
/// `<base>/<hash>.png` for the sheet).
const LUNAR_TEXTURE_CDN: &str = "https://textures.lunarclientcdn.com/file";

/// A cloak texture/meta id is a 40-hex content hash. Store pages carry
/// dozens of unrelated 40-hex strings, so only hashes parsed from the
/// cloak preview item's own `texture`/`meta` fields are ever fetched.
const LUNAR_CLOAK_HASH_LEN: usize = 40;

/// How long one game tick lasts, in milliseconds: a meta file's
/// `frametime` counts ticks (3 ticks is the usual 150 ms cloak pace).
const LUNAR_CLOAK_TICK_MS: u32 = 50;

/// How many enclosing JSON objects a cloak preview item may nest in
/// while its `texture`/`meta` fields are looked for (the item itself,
/// then its parents) before the item is given up as unfindable.
const LUNAR_CLOAK_OBJECT_LEVELS: usize = 3;

/// Sanity ceiling on frames sliced from one sheet: a bogus meta frame
/// size (say 1x1 over a real sheet) must fall through to the preview
/// path, not allocate a frame per pixel. Real Lunar sheets run to a
/// few dozen frames.
const LUNAR_CLOAK_MAX_SHEET_FRAMES: usize = 1024;

/// A Lunar cloak preview item's direct texture ids.
struct LunarCloakTexture {
    texture: String,
    meta: String,
}

/// The animation a cloak meta file declares: one frame's size and how
/// many ticks each frame stays up.
struct LunarCloakMeta {
    frame_w: u32,
    frame_h: u32,
    frametime: u32,
}

/// The rest of `text` after `"key"` and its colon, leading whitespace
/// trimmed, when only whitespace sits between the key and the colon.
/// `at`/`needle` are the key's position and spelling in `text`.
fn json_value_rest_at<'a>(text: &'a str, at: usize, needle: &str) -> Option<&'a str> {
    let after_key = text.get(at + needle.len()..)?;
    let colon = after_key.find(':')?;
    if !after_key[..colon].trim().is_empty() {
        return None;
    }
    Some(after_key[colon + 1..].trim_start())
}

/// `json_value_rest_at` at the first `"key"` in `text`.
fn json_value_rest<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    let needle = format!("\"{key}\"");
    let at = text.find(&needle)?;
    json_value_rest_at(text, at, &needle)
}

/// The string value of `"key"` in JSON-ish `text`: the text between the
/// quotes after its colon. Hash/id values carry no escapes.
fn json_field_str<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    let value = json_value_rest(text, key)?.strip_prefix('"')?;
    let end = value.find('"')?;
    Some(&value[..end])
}

/// The unsigned-integer value of `"key"` in JSON-ish `text`.
fn json_field_u32(text: &str, key: &str) -> Option<u32> {
    let rest = json_value_rest(text, key)?;
    let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
    if digits.is_empty() {
        None
    } else {
        digits.parse().ok()
    }
}

/// Whether `value` is one 40-hex Lunar content hash.
fn is_cloak_hash(value: &str) -> bool {
    value.len() == LUNAR_CLOAK_HASH_LEN && value.bytes().all(|b| b.is_ascii_hexdigit())
}

/// Whether a preview item is a shader cloak — rendered by a shader on
/// top of a base model, so no texture sheet reproduces it. Markers: a
/// `modelType` naming a shader, a non-null `shaderCloak`, or non-empty
/// `transformations` (an empty list/object, `null` and `false` all mean
/// none). Such items fall through to the preview-video path, which
/// shows the shader's actual output.
fn cloak_item_is_shader(item: &str) -> bool {
    if let Some(model) = json_field_str(item, "modelType")
        && model.to_ascii_lowercase().contains("shader")
    {
        return true;
    }
    if let Some(rest) = json_value_rest(item, "shaderCloak")
        && !rest.starts_with("null")
        && !rest.starts_with("false")
    {
        return true;
    }
    if let Some(rest) = json_value_rest(item, "transformations")
        && !rest.starts_with("null")
        && !rest.starts_with("false")
    {
        for (open, close) in [('[', ']'), ('{', '}')] {
            if let Some(inner) = rest.strip_prefix(open) {
                return !inner.trim_start().starts_with(close);
            }
        }
        // A scalar transformations value is not the empty list/object.
        return true;
    }
    false
}

/// The end (just past the matching `}`) of the JSON object opening at
/// `start`. String contents are skipped, escapes included, so braces
/// inside strings never unbalance the count.
fn json_object_end(text: &str, start: usize) -> Option<usize> {
    let bytes = text.as_bytes();
    let (mut depth, mut in_str, mut escaped) = (0usize, false, false);
    let mut i = start;
    while i < bytes.len() {
        let byte = bytes[i];
        if in_str {
            if escaped {
                escaped = false;
            } else if byte == b'\\' {
                escaped = true;
            } else if byte == b'"' {
                in_str = false;
            }
        } else {
            match byte {
                b'"' => in_str = true,
                b'{' => depth += 1,
                b'}' => {
                    depth -= 1;
                    if depth == 0 {
                        return Some(i + 1);
                    }
                }
                _ => {}
            }
        }
        i += 1;
    }
    None
}

/// The `(start, end)` span of the smallest JSON object enclosing byte
/// `pos` in `text`. The opening brace is found by scanning backwards
/// with a brace count (strings before `pos` can still miscount it if
/// they hold braces — ids and hashes in these items never do); called
/// with `pos` at an object's own `{` it finds that object's parent.
fn enclosing_json_object(text: &str, pos: usize) -> Option<(usize, usize)> {
    let bytes = text.as_bytes();
    let mut depth = 0usize;
    let mut start = None;
    let mut i = pos.min(bytes.len());
    while i > 0 {
        i -= 1;
        match bytes[i] {
            b'}' => depth += 1,
            b'{' => {
                if depth == 0 {
                    start = Some(i);
                    break;
                }
                depth -= 1;
            }
            _ => {}
        }
    }
    let start = start?;
    let end = json_object_end(text, start)?;
    Some((start, end))
}

/// The first non-shader cloak preview item in a Lunar store page, as
/// its `texture`/`meta` hashes. The page JSON-escapes its markup, so
/// parsing runs on the unescaped text. Each `"type":"cloak"` is taken
/// in page order and looked for in its own enclosing object first,
/// then its parents (`LUNAR_CLOAK_OBJECT_LEVELS` deep), so a field
/// spelled before or after `type`, or nested one level in, still
/// belongs to the item — while hashes from other items on the page
/// never pair with this cloak. Shader items are skipped (logged) and
/// the search moves to the next cloak item. `None` when no cloak item
/// yields both hashes.
fn lunar_cloak_texture(html: &str, log: &mut ImportLog) -> Option<LunarCloakTexture> {
    let text = html.replace("\\\"", "\"");
    let type_key = "\"type\"";
    let mut search_from = 0usize;
    while let Some(rel) = text[search_from..].find(type_key) {
        let key_at = search_from + rel;
        search_from = key_at + type_key.len();
        let Some(rest) = json_value_rest_at(&text, key_at, type_key) else {
            continue;
        };
        let Some(value) = rest.strip_prefix('"') else {
            continue;
        };
        let Some(end) = value.find('"') else {
            continue;
        };
        if &value[..end] != "cloak" {
            continue;
        }
        let mut span = enclosing_json_object(&text, key_at);
        let mut shader = false;
        for _ in 0..LUNAR_CLOAK_OBJECT_LEVELS {
            let Some((start, stop)) = span else {
                break;
            };
            let item = &text[start..stop];
            if cloak_item_is_shader(item) {
                shader = true;
                break;
            }
            if let Some(texture) = json_field_str(item, "texture")
                && let Some(meta) = json_field_str(item, "meta")
                && is_cloak_hash(texture)
                && is_cloak_hash(meta)
            {
                return Some(LunarCloakTexture {
                    texture: texture.to_owned(),
                    meta: meta.to_owned(),
                });
            }
            span = enclosing_json_object(&text, start);
        }
        if shader {
            log.note("cloak=shader-skip");
        }
    }
    None
}

/// A cloak meta file's frame size and frametime. Only the `animation`
/// object is read when the meta has one, so a stray top-level `width`
/// can never pose as the frame width. A missing frametime is one tick;
/// missing/zero frame sizes are not a meta.
fn lunar_cloak_meta(text: &str) -> Option<LunarCloakMeta> {
    let mut scope = text;
    if let Some(at) = text.find("\"animation\"")
        && let Some(rest) = json_value_rest_at(text, at, "\"animation\"")
        && rest.starts_with('{')
    {
        // `rest` is a suffix of `text`, so this is its absolute start.
        let start = text.len() - rest.len();
        if let Some(end) = json_object_end(text, start) {
            scope = &text[start..end];
        }
    }
    let frame_w = json_field_u32(scope, "width")?;
    let frame_h = json_field_u32(scope, "height")?;
    if frame_w == 0 || frame_h == 0 {
        return None;
    }
    Some(LunarCloakMeta {
        frame_w,
        frame_h,
        frametime: json_field_u32(scope, "frametime").unwrap_or(1),
    })
}

/// Slice a cloak sheet into its frames in sheet order: rows top to
/// bottom, columns left to right within a row. Lunar CDN sheets are
/// one frame wide (176x136 frames stacked), so there this is plain
/// row slicing; a multi-column sheet slices whole frame rows the same
/// way. `None` when the sheet is not a whole number of frames, holds
/// nothing, or holds more frames than `LUNAR_CLOAK_MAX_SHEET_FRAMES`.
fn slice_cloak_sheet(
    sheet_w: usize,
    sheet_h: usize,
    rgba: &[u8],
    frame_w: usize,
    frame_h: usize,
) -> Option<Vec<(u32, u32, Vec<u8>)>> {
    if frame_w == 0 || frame_h == 0 || sheet_w % frame_w != 0 || sheet_h % frame_h != 0 {
        return None;
    }
    let (cols, rows) = (sheet_w / frame_w, sheet_h / frame_h);
    let total = cols.checked_mul(rows)?;
    if total == 0 || total > LUNAR_CLOAK_MAX_SHEET_FRAMES {
        return None;
    }
    let stride = sheet_w.checked_mul(4)?;
    if rgba.len() < stride.checked_mul(sheet_h)? {
        return None;
    }
    let mut frames = Vec::with_capacity(total);
    for row in 0..rows {
        for col in 0..cols {
            let mut frame = Vec::with_capacity(frame_w * frame_h * 4);
            for y in 0..frame_h {
                let src = ((row * frame_h + y) * sheet_w + col * frame_w) * 4;
                frame.extend_from_slice(&rgba[src..src + frame_w * 4]);
            }
            frames.push((frame_w as u32, frame_h as u32, frame));
        }
    }
    Some(frames)
}

/// Cap sliced frames at the loader's own frame ceiling, mirroring the
/// loader's over-ceiling step: keep every step-th frame and sum the
/// skipped frames' delays into the kept frame's, so the loop keeps the
/// sheet's pace less often sampled. At or under the ceiling the frames
/// pass through untouched, for the loader's tier choice by count.
fn step_cloak_frames(
    frames: Vec<(u32, u32, Vec<u8>)>,
    delay_ms: u32,
) -> (Vec<(u32, u32, Vec<u8>)>, Vec<u32>) {
    let max_frames = crate::game::redline_cape::MAX_FRAMES;
    let count = frames.len();
    if count <= max_frames {
        let delays = vec![delay_ms; count];
        return (frames, delays);
    }
    let step = count.div_ceil(max_frames);
    let kept: Vec<(u32, u32, Vec<u8>)> = frames
        .into_iter()
        .enumerate()
        .filter(|(i, _)| i % step == 0)
        .map(|(_, frame)| frame)
        .collect();
    let mut delays = Vec::with_capacity(kept.len());
    let mut i = 0;
    while i < count {
        let end = (i + step).min(count);
        delays.push(delay_ms.saturating_mul((end - i) as u32));
        i += step;
    }
    (kept, delays)
}

/// A Lunar store page's direct cloak texture, when its preview JSON
/// names one: fetch the meta (frame size + frametime) and the `.png`
/// sheet by content hash, slice the sheet into frames, and save them
/// flat — the exact asset at its own size, no preview warp. The
/// `.png` suffix is mandatory (the bare hash serves WebP, which this
/// crate cannot decode). One frame saves as the plain PNG, more as an
/// APNG, both under the preview naming. Every failure — no cloak item,
/// a shader cloak, a failed or unreadable meta/sheet, a bad meta, an
/// undecodable or unsliceable sheet, a failed save — is logged and
/// returns `Ok(None)`, leaving the preview-video path to run exactly
/// as before.
fn preview_direct_cloak(
    html: &str,
    product_url: &str,
    dir: &std::path::Path,
    log: &mut ImportLog,
    ru: bool,
) -> Result<Option<String>, String> {
    let Some(cloak) = lunar_cloak_texture(html, log) else {
        log.note("cloak=none");
        return Ok(None);
    };
    log.note(format!("texture={} meta={}", cloak.texture, cloak.meta));
    let tmp = dir.join(".import-tmp");
    let meta_tmp = dir.join(".import-tmp-meta");
    let sheet_tmp = dir.join(".import-tmp-sheet");
    let meta_url = format!("{LUNAR_TEXTURE_CDN}/{}", cloak.meta);
    let sheet_url = format!("{LUNAR_TEXTURE_CDN}/{}.png", cloak.texture);
    let _ = std::fs::remove_file(&meta_tmp);
    if curl_download(&meta_url, &meta_tmp, ru).is_err() {
        log.note("cloak-meta=download-failed");
        let _ = std::fs::remove_file(&meta_tmp);
        return Ok(None);
    }
    let Ok(meta_text) = std::fs::read_to_string(&meta_tmp) else {
        log.note("cloak-meta=unreadable");
        let _ = std::fs::remove_file(&meta_tmp);
        return Ok(None);
    };
    let _ = std::fs::remove_file(&meta_tmp);
    let Some(meta) = lunar_cloak_meta(&meta_text) else {
        log.note("cloak-meta=invalid");
        return Ok(None);
    };
    // A zero frametime would encode as an unspecified delay; one tick
    // is the meta format's own minimum pace.
    let delay_ms = meta.frametime.max(1).saturating_mul(LUNAR_CLOAK_TICK_MS);
    log.note(format!(
        "cloak-frame={}x{} frametime={} delay={}ms",
        meta.frame_w, meta.frame_h, meta.frametime, delay_ms
    ));
    let _ = std::fs::remove_file(&sheet_tmp);
    if curl_download(&sheet_url, &sheet_tmp, ru).is_err() {
        log.note("cloak-sheet=download-failed");
        let _ = std::fs::remove_file(&sheet_tmp);
        return Ok(None);
    }
    let Ok(sheet_data) = std::fs::read(&sheet_tmp) else {
        log.note("cloak-sheet=unreadable");
        let _ = std::fs::remove_file(&sheet_tmp);
        return Ok(None);
    };
    let _ = std::fs::remove_file(&sheet_tmp);
    // The sheet is a static PNG, so this is its one canvas-sized frame.
    let sheet = match crate::game::redline_cape::decode_png(&sheet_data) {
        Ok(mut raws) if !raws.is_empty() => raws.remove(0),
        Ok(_) => {
            log.note("cloak-decode=fail(no frames)");
            return Ok(None);
        }
        Err(err) => {
            log.note(format!("cloak-decode=fail({err})"));
            return Ok(None);
        }
    };
    log.note(format!("cloak-sheet={}x{}", sheet.w, sheet.h));
    let Some(sliced) = slice_cloak_sheet(
        sheet.w,
        sheet.h,
        &sheet.rgba,
        meta.frame_w as usize,
        meta.frame_h as usize,
    ) else {
        log.note(format!(
            "cloak-layout=reject({}x{}vs{}x{})",
            sheet.w, sheet.h, meta.frame_w, meta.frame_h
        ));
        return Ok(None);
    };
    let (frames, delays) = step_cloak_frames(sliced, delay_ms);
    let saved = match frames.split_first() {
        Some((only, [])) => {
            log.note("anim=1");
            preview_save_warp(product_url, dir, &tmp, only, log, ru)
        }
        _ => preview_save_warp_apng(product_url, dir, &tmp, &frames, &delays, log, ru),
    };
    match saved {
        Ok(name) => Ok(Some(name)),
        Err(err) => {
            log.note(format!("cloak-save=fail({err})"));
            Ok(None)
        }
    }
}

/// The page's own og asset as a cape: an `.mp4` is sampled evenly
/// across its whole duration — step `max(0.1, duration / 14)` seconds
/// (so at most `PREVIEW_ANIM_MAX_FRAMES` seeks at `step * k`, landing
/// the 5x tier), or the fixed 0.2s/1.0s seeks when the probe yields no
/// duration — and each
/// seek is pulled with ffmpeg and tried in order. The first frame
/// holding a cape plane is warped; later frames are warped with the
/// same quad (the preview plane does not move across seeks — only
/// the design on it changes; a differently sized frame detects its
/// own quad). Consecutive near-identical warps (MAD at most
/// `PREVIEW_ANIM_MIN_DIFF` from the last kept frame) merge into that
/// frame's delay, and each frame's delay is its actual sampled
/// interval (the last frame gets one nominal step, then the loop
/// wraps) — so a 2.4s clip samples at ~171ms steps for a ~6fps APNG
/// instead of fewer sparse seeks stretched over the loop. Two or more
/// distinct frames save as an APNG animation (logged
/// `anim=N fps=… delays=…,…ms`); a single distinct frame saves as
/// the plain PNG it always was (logged `anim=static …` when later
/// frames were compared and matched). A still og image is tried
/// flat. A JPEG/WebP still is logged and skipped: this crate has no
/// decoder for those. `Ok(None)` = nothing usable (or no
/// ffmpeg/ffprobe) — the caller falls back to the page's other
/// stills.
fn preview_og_asset(
    og_image: &str,
    product_url: &str,
    dir: &std::path::Path,
    log: &mut ImportLog,
    ru: bool,
) -> Result<Option<String>, String> {
    let tmp = dir.join(".import-tmp");
    // Download/probe the raw asset URL, never a CDN transform of it
    // (see `normalize_package_url`); the log keeps both forms.
    let og_raw = normalize_package_url(og_image);
    let lower = url_path_lower(&og_raw);
    log.note(format!(
        "og={og_image} ograw={og_raw} kind={}",
        og_kind(&lower)
    ));
    if lower.ends_with(".mp4") {
        let mp4 = dir.join(".import-tmp.mp4");
        let png_tmp = dir.join(".import-tmp.png");
        let _ = std::fs::remove_file(&mp4);
        if curl_download(&og_raw, &mp4, ru).is_err() {
            log.note("mp4=download-failed");
            return Ok(None);
        }
        // A missing ffprobe skips the whole mp4 step; a probe that runs
        // but yields no duration falls back to fixed seeks.
        let probe = std::process::Command::new("ffprobe")
            .args([
                "-v",
                "error",
                "-show_entries",
                "format=duration",
                "-of",
                "csv=p=0",
            ])
            .arg(&mp4)
            .output();
        // Even sampling across the whole duration: up to 10fps where
        // the clip allows (`step` floored at 0.1s), stretched once
        // `duration / 14` exceeds the floor — either way at most 14
        // seeks at `step * k` (the 5x tier), the last still inside the
        // clip. A
        // probe with no duration falls back to two fixed seeks, whose
        // 0.8s gap is the nominal interval the last frame loops on.
        let (seeks, nominal_interval): (Vec<f64>, f64) = match probe {
            Err(_) => {
                log.note("ffprobe=missing");
                let _ = std::fs::remove_file(&mp4);
                return Ok(None);
            }
            Ok(out) if out.status.success() => {
                let text = String::from_utf8_lossy(&out.stdout);
                match text.trim().parse::<f64>() {
                    Ok(d) if d > 0.0 => {
                        log.note(format!("dur={d:.3}"));
                        let step = (d / PREVIEW_ANIM_MAX_FRAMES as f64).max(0.1);
                        let count =
                            ((d / step).ceil() as usize).clamp(1, PREVIEW_ANIM_MAX_FRAMES);
                        (
                            (0..count).map(|k| step * k as f64).collect(),
                            step,
                        )
                    }
                    _ => {
                        log.note("dur=unknown");
                        (vec![0.2, 1.0], 0.8)
                    }
                }
            }
            Ok(_) => {
                log.note("dur=unknown");
                (vec![0.2, 1.0], 0.8)
            }
        };
        let mut result = Ok(None);
        // The first frame holding a plane fixes the quad (with its
        // source size); later frames warp with that same quad — the
        // preview plane does not move across seeks, only the design
        // on it changes, so re-detecting per frame would only add
        // quad jitter between animation frames. Every warped sample
        // is kept with its seek time, in seek order; consecutive
        // near-identical samples are merged into one frame (with a
        // summed delay) after the loop by `dedupe_anim_samples`.
        let mut plane: Option<([(f64, f64); 4], usize, usize)> = None;
        let mut samples: Vec<(f64, (u32, u32, Vec<u8>))> = Vec::new();
        for t in seeks {
            let _ = std::fs::remove_file(&png_tmp);
            let pulled = std::process::Command::new("ffmpeg")
                .args(["-ss", &format!("{t:.3}"), "-i"])
                .arg(&mp4)
                .args(["-frames:v", "1", "-y"])
                .arg(&png_tmp)
                .output();
            match pulled {
                // No ffmpeg: the whole mp4 step is skipped, silently.
                Err(_) => {
                    log.note(format!("seek={t:.3} ffmpeg=missing"));
                    break;
                }
                Ok(out) if !out.status.success() => {
                    log.note(format!("seek={t:.3} decode=fail"));
                    continue;
                }
                Ok(_) => {}
            }
            let Ok(data) = std::fs::read(&png_tmp) else {
                log.note(format!("seek={t:.3} decode=fail(no file)"));
                continue;
            };
            log.note(format!("seek={t:.3} decode=ok"));
            let Some((w, h, rgba)) = preview_decode_gated(&data, log) else {
                continue;
            };
            match plane {
                None => {
                    let Some(inset) = cape_plane_inset(w, h, &rgba, log) else {
                        continue;
                    };
                    let Some(warped) = warp_with_inset(w, h, &rgba, inset, log) else {
                        continue;
                    };
                    plane = Some((inset, w, h));
                    samples.push((t, warped));
                }
                Some((inset, src_w, src_h)) => {
                    if samples.len() >= PREVIEW_ANIM_MAX_FRAMES {
                        break;
                    }
                    // Same plane, same quad — unless this frame is a
                    // different size, where the quad's coordinates
                    // mean nothing and the frame detects its own.
                    let warped = if (w, h) == (src_w, src_h) {
                        warp_with_inset(w, h, &rgba, inset, log)
                    } else {
                        warp_cape_plane(w, h, &rgba, log)
                    };
                    let Some(warped) = warped else {
                        continue;
                    };
                    // Only warps on the first sample's grid can join
                    // the animation; a differently sized own-quad
                    // warp (from a size-changing frame) is skipped.
                    let first_dims = samples.first().map(|(_, f)| (f.0, f.1));
                    if first_dims != Some((warped.0, warped.1)) {
                        continue;
                    }
                    samples.push((t, warped));
                }
            }
        }
        let compared = samples.len() > 1;
        let kept = dedupe_anim_samples(samples, nominal_interval, log);
        if kept.len() >= 2 {
            let (frames, delays): (Vec<(u32, u32, Vec<u8>)>, Vec<u32>) =
                kept.into_iter().unzip();
            result =
                preview_save_warp_apng(product_url, dir, &tmp, &frames, &delays, log, ru).map(Some);
        } else if let Some((warped, _)) = kept.into_iter().next() {
            // One distinct frame: the plain PNG it always was. Say why
            // it is not animated when later frames were actually
            // compared against it (not when none could be pulled).
            if compared {
                log.note("anim=static (source frames identical)");
            }
            result = preview_save_warp(product_url, dir, &tmp, &warped, log, ru).map(Some);
        }
        let _ = std::fs::remove_file(&mp4);
        let _ = std::fs::remove_file(&png_tmp);
        return result;
    }
    if lower.ends_with(".jpg") || lower.ends_with(".jpeg") || lower.ends_with(".webp") {
        // Only PNG/APNG and GIF have decoders here, so a JPEG/WebP og still
        // cannot be read at all: note it and let the page's stills take over.
        log.note("still=unsupported(no jpeg/webp decoder)");
        return Ok(None);
    }
    if is_direct_image_url(&og_raw) {
        let _ = std::fs::remove_file(&tmp);
        if curl_download(&og_raw, &tmp, ru).is_err() {
            log.note("still=download-failed");
            return Ok(None);
        }
        let Ok(data) = std::fs::read(&tmp) else {
            log.note("still=unreadable");
            return Ok(None);
        };
        return match preview_try_warp(&data, log) {
            Some(warped) => preview_save_warp(product_url, dir, &tmp, &warped, log, ru).map(Some),
            None => Ok(None),
        };
    }
    Ok(None)
}

/// The og asset's file extension (query and fragment already cut), for the
/// log; `unknown` when the URL ends in nothing extension-shaped.
fn og_kind(lower: &str) -> String {
    let ext = lower.rsplit('.').next().unwrap_or("");
    if !ext.is_empty() && ext.len() <= 5 && ext.chars().all(|c| c.is_ascii_alphanumeric()) {
        ext.to_owned()
    } else {
        "unknown".to_owned()
    }
}

/// Extract a flat cape from a product page: first the page's direct
/// cloak texture when its preview JSON names one (`preview_direct_cloak`
/// — every failure there falls through), then the page's own og asset
/// (the product's media — an mp4 plane render or a still), then the
/// page's other package stills. Saved as `<slug>-preview.png`; the
/// first source that yields a cape wins.
fn cape_preview_extract(
    product_url: &str,
    og_image: &str,
    html: &str,
    dir: &std::path::Path,
    log: &mut ImportLog,
    ru: bool,
) -> Result<String, String> {
    if let Some(name) = preview_direct_cloak(html, product_url, dir, log, ru)? {
        return Ok(name);
    }
    if let Some(name) = preview_og_asset(og_image, product_url, dir, log, ru)? {
        return Ok(name);
    }
    let tmp = dir.join(".import-tmp");
    for candidate in cape_preview_candidates(html) {
        log.note(format!("cand={candidate}"));
        let _ = std::fs::remove_file(&tmp);
        if curl_download(&candidate, &tmp, ru).is_err() {
            log.note("download=failed");
            continue;
        }
        let Ok(data) = std::fs::read(&tmp) else {
            log.note("read=failed");
            continue;
        };
        let Some(warped) = preview_try_warp(&data, log) else {
            continue;
        };
        return preview_save_warp(product_url, dir, &tmp, &warped, log, ru);
    }
    let _ = std::fs::remove_file(&tmp);
    Err(tr(ru, "no usable preview still with a cape plane found", "не найден подходящий кадр для превью плаща").to_owned())
}

/// One plane-detection attempt: mask, extremes, inset corners, area
/// gates. Pass 1 (`use_extreme = false`) is saturation or well below the
/// backdrop luminance; pass 2 widens the luminance side to a symmetric
/// band, which rescues pale capes. `None` when the mask is under 5% of
/// the frame or the inset quad's area fraction falls outside
/// (0.07, 0.35] — preview planes sit small on a backdrop (~12-20%),
/// near-full-frame quads are character/accessory renders, not planes.
/// The verdict goes into `log` as one `passN=…` segment.
fn cape_plane_quad(
    w: usize,
    h: usize,
    rgba: &[u8],
    bg_lum: f64,
    use_extreme: bool,
    log: &mut ImportLog,
) -> Option<[(f64, f64); 4]> {
    let pass = if use_extreme { "pass2" } else { "pass1" };
    let (mut tl, mut tr, mut br, mut bl) = (None, None, None, None);
    let mut mask_count = 0usize;
    for y in 0..h {
        for x in 0..w {
            let d = (y * w + x) * 4;
            let (r, g, b) = (rgba[d], rgba[d + 1], rgba[d + 2]);
            let sat = i32::from(r.max(g).max(b)) - i32::from(r.min(g).min(b));
            // Per-channel f64 sum: `r + g + b` in u8 wraps mod 256, which
            // put every bright backdrop pixel in the mask.
            let lum = (f64::from(r) + f64::from(g) + f64::from(b)) / 3.0;
            let in_mask = sat > 48
                || if use_extreme {
                    (lum - bg_lum).abs() >= 25.0
                } else {
                    lum <= bg_lum - 60.0
                };
            if in_mask {
                mask_count += 1;
                let sum = x as i32 + y as i32;
                let diff = x as i32 - y as i32;
                if tl.is_none_or(|p: (i32, i32)| sum < p.0 + p.1) {
                    tl = Some((x as i32, y as i32));
                }
                if br.is_none_or(|p: (i32, i32)| sum > p.0 + p.1) {
                    br = Some((x as i32, y as i32));
                }
                if tr.is_none_or(|p: (i32, i32)| diff > p.0 - p.1) {
                    tr = Some((x as i32, y as i32));
                }
                if bl.is_none_or(|p: (i32, i32)| diff < p.0 - p.1) {
                    bl = Some((x as i32, y as i32));
                }
            }
        }
    }
    let mask_pct = mask_count as f64 / (w * h) as f64 * 100.0;
    if mask_count as f64 <= 0.05 * (w * h) as f64 {
        log.note(format!("{pass}=mask {mask_pct:.1}% reject(<5%)"));
        return None;
    }
    let (Some(tl), Some(tr), Some(br), Some(bl)) = (tl, tr, br, bl) else {
        log.note(format!("{pass}=mask {mask_pct:.1}% reject(no corners)"));
        return None;
    };
    let corners = [tl, tr, br, bl];
    let centroid = (
        corners.iter().map(|p| f64::from(p.0)).sum::<f64>() / 4.0,
        corners.iter().map(|p| f64::from(p.1)).sum::<f64>() / 4.0,
    );
    let diag = ((corners[2].0 - corners[0].0) as f64).hypot(f64::from(corners[2].1 - corners[0].1));
    // Inset every edge by the same perpendicular distance, then take
    // each corner where its two neighbouring offset edges meet.
    // Moving each corner toward the centroid by a fixed step (the old
    // inset) does not do this: on the tall template quad it cropped
    // ~9-13px from the top/bottom edges but only ~4px from the sides
    // (measured against the mask's own edge lines on a 420x420
    // frame), because the centroid direction of the long-diagonal
    // corners runs mostly along the long axis. An equal per-edge
    // inset crops every side the same. The distance
    // `0.03 * diag / sqrt(2)` is what the old corner step inset each
    // edge of a square quad by, clamped to a tenth of the shortest
    // edge so a thin quad cannot invert.
    let min_edge = (0..4)
        .map(|i| {
            let a = corners[i];
            let b = corners[(i + 1) % 4];
            f64::from(a.0 - b.0).hypot(f64::from(a.1 - b.1))
        })
        .fold(f64::INFINITY, f64::min);
    let inset_dist = (0.03 * diag / std::f64::consts::SQRT_2).min(0.1 * min_edge);
    // Offset edge i (corners[i] -> corners[i + 1]) as a point on the
    // offset line plus its unit direction; the inward normal is the
    // perpendicular facing the centroid.
    let offset_edges: [((f64, f64), (f64, f64)); 4] = std::array::from_fn(|i| {
        let (px, py) = (f64::from(corners[i].0), f64::from(corners[i].1));
        let (qx, qy) = (
            f64::from(corners[(i + 1) % 4].0),
            f64::from(corners[(i + 1) % 4].1),
        );
        let len = (qx - px).hypot(qy - py).max(1e-9);
        let dir = ((qx - px) / len, (qy - py) / len);
        let mut normal = (-dir.1, dir.0);
        if normal.0 * (centroid.0 - px) + normal.1 * (centroid.1 - py) < 0.0 {
            normal = (-normal.0, -normal.1);
        }
        (
            (px + normal.0 * inset_dist, py + normal.1 * inset_dist),
            dir,
        )
    });
    let inset: [(f64, f64); 4] = std::array::from_fn(|i| {
        // Corner i joins offset edges i-1 and i: solve
        // p1 + t*d1 = p2 + u*d2 for t (u unused beyond the crossing).
        let (p1, d1) = offset_edges[(i + 3) % 4];
        let (p2, d2) = offset_edges[i];
        let cross = |a: (f64, f64), b: (f64, f64)| a.0 * b.1 - a.1 * b.0;
        let rhs = (p2.0 - p1.0, p2.1 - p1.1);
        let denom = cross(d1, (-d2.0, -d2.1));
        if denom.abs() < 1e-9 {
            // Parallel neighbouring edges (a degenerate corner):
            // fall back to stepping this corner toward the centroid.
            let (px, py) = (f64::from(corners[i].0), f64::from(corners[i].1));
            let (dx, dy) = (centroid.0 - px, centroid.1 - py);
            let len = dx.hypot(dy);
            if len <= 0.0 {
                (px, py)
            } else {
                let step = 0.03 * diag;
                (px + dx / len * step, py + dy / len * step)
            }
        } else {
            let t = cross(rhs, (-d2.0, -d2.1)) / denom;
            (p1.0 + t * d1.0, p1.1 + t * d1.1)
        }
    });
    let mut twice_area = 0.0;
    for i in 0..4 {
        let (x1, y1) = inset[i];
        let (x2, y2) = inset[(i + 1) % 4];
        twice_area += x1 * y2 - x2 * y1;
    }
    let area_fraction = twice_area.abs() / 2.0 / (w * h) as f64;
    if !(0.07 < area_fraction && area_fraction <= 0.35) {
        log.note(format!(
            "{pass}=mask {mask_pct:.1}% quad={corners:?} area={:.1}% reject(area)",
            area_fraction * 100.0
        ));
        return None;
    }
    log.note(format!(
        "{pass}=mask {mask_pct:.1}% quad={corners:?} area={:.1}% accept",
        area_fraction * 100.0
    ));
    Some(inset)
}

/// The cape plane's inset corners in a preview still, or `None` when
/// the still holds no convincing plane. The plane is whatever is
/// saturated (colour against a grey backdrop) or well darker than the
/// backdrop the four corners average to — with a second, symmetric
/// luminance-band pass for pale capes that fail the first (`cape_plane_quad`) —
/// its corners are the mask's extremes, with every edge inset by the
/// same perpendicular distance so rotated edges and soft shadows at
/// the rim stay out of the flat cape without cropping one side more
/// than another. Split from the warp itself so an `.mp4` import can
/// detect the quad once and reuse it for every seek frame.
fn cape_plane_inset(
    w: usize,
    h: usize,
    rgba: &[u8],
    log: &mut ImportLog,
) -> Option<[(f64, f64); 4]> {
    if w < 10 || h < 10 || rgba.len() < w * h * 4 {
        log.note("warp=reject(tiny)");
        return None;
    }
    let corner_avg = |x0: usize, y0: usize| -> [f64; 3] {
        let mut sum = [0u64; 3];
        for y in y0..y0 + 5 {
            for x in x0..x0 + 5 {
                let d = (y * w + x) * 4;
                for c in 0..3 {
                    sum[c] += u64::from(rgba[d + c]);
                }
            }
        }
        [sum[0] as f64 / 25.0, sum[1] as f64 / 25.0, sum[2] as f64 / 25.0]
    };
    let blocks = [
        corner_avg(0, 0),
        corner_avg(w - 5, 0),
        corner_avg(0, h - 5),
        corner_avg(w - 5, h - 5),
    ];
    let bg: [f64; 3] = [
        blocks.iter().map(|b| b[0]).sum::<f64>() / 4.0,
        blocks.iter().map(|b| b[1]).sum::<f64>() / 4.0,
        blocks.iter().map(|b| b[2]).sum::<f64>() / 4.0,
    ];
    let bg_lum = (bg[0] + bg[1] + bg[2]) / 3.0;

    // Two mask attempts: the strict one first; pale capes (neither
    // saturated nor 60-under the backdrop) fail it and retry with a
    // symmetric luminance band around the backdrop.
    cape_plane_quad(w, h, rgba, bg_lum, false, log)
        .or_else(|| cape_plane_quad(w, h, rgba, bg_lum, true, log))
}

/// The aspect-native RGBA warp of `rgba` through a known plane quad
/// (destination sized from the quad's own edges), or `None` when the
/// quad is degenerate. Reusing one quad across frames keeps every
/// imported animation frame on the same output grid.
fn warp_with_inset(
    w: usize,
    h: usize,
    rgba: &[u8],
    inset: [(f64, f64); 4],
    log: &mut ImportLog,
) -> Option<(u32, u32, Vec<u8>)> {
    // Destination size from the quad itself: average opposing edge
    // lengths, scaled down preserving aspect when over 512, floored at
    // 16px a side — a preview crop keeps its own aspect (the loader's
    // design-wrap mode) instead of being squeezed to a fixed 2:1.
    let edge_len = |a: (f64, f64), b: (f64, f64)| (a.0 - b.0).hypot(a.1 - b.1);
    let (mut dw, mut dh) = (
        (edge_len(inset[0], inset[1]) + edge_len(inset[3], inset[2])) / 2.0,
        (edge_len(inset[0], inset[3]) + edge_len(inset[1], inset[2])) / 2.0,
    );
    let longest = dw.max(dh);
    if longest > 512.0 {
        let scale = 512.0 / longest;
        dw *= scale;
        dh *= scale;
    }
    let (dw, dh) = (
        (dw.round() as i32).clamp(16, 512) as u32,
        (dh.round() as i32).clamp(16, 512) as u32,
    );

    // Destination pixel (X, Y) -> source pixel (x, y), straight off the
    // flat cape's corners, so the warp is one homography lookup per
    // output pixel with bilinear sampling.
    let warp = match homography(
        [
            (0.0, 0.0),
            (f64::from(dw - 1), 0.0),
            (f64::from(dw - 1), f64::from(dh - 1)),
            (0.0, f64::from(dh - 1)),
        ],
        inset,
    ) {
        Some(warp) => warp,
        None => {
            log.note("warp=reject(degenerate quad)");
            return None;
        }
    };
    let (dwu, dhu) = (dw as usize, dh as usize);
    let mut out = vec![0u8; dwu * dhu * 4];
    for dy in 0..dhu {
        for dx in 0..dwu {
            let (x, y) = (dx as f64, dy as f64);
            let denom = warp[6] * x + warp[7] * y + 1.0;
            if denom == 0.0 {
                log.note("warp=reject(degenerate quad)");
                return None;
            }
            let sx = (warp[0] * x + warp[1] * y + warp[2]) / denom;
            let sy = (warp[3] * x + warp[4] * y + warp[5]) / denom;
            let d = (dy * dwu + dx) * 4;
            out[d..d + 4].copy_from_slice(&sample_bilinear(rgba, w, h, sx, sy));
        }
    }
    Some((dw, dh, out))
}

/// The aspect-native RGBA warp of the cape plane in a preview still:
/// detect its quad (`cape_plane_inset`), then warp through it.
fn warp_cape_plane(
    w: usize,
    h: usize,
    rgba: &[u8],
    log: &mut ImportLog,
) -> Option<(u32, u32, Vec<u8>)> {
    let inset = cape_plane_inset(w, h, rgba, log)?;
    warp_with_inset(w, h, rgba, inset, log)
}

/// One bilinear sample of `rgba` at fractional `(sx, sy)`, clamped to
/// the image edges.
fn sample_bilinear(rgba: &[u8], w: usize, h: usize, sx: f64, sy: f64) -> [u8; 4] {
    let sx = sx.clamp(0.0, (w - 1) as f64);
    let sy = sy.clamp(0.0, (h - 1) as f64);
    let x0 = sx.floor() as usize;
    let y0 = sy.floor() as usize;
    let x1 = (x0 + 1).min(w - 1);
    let y1 = (y0 + 1).min(h - 1);
    let (fx, fy) = (sx - x0 as f64, sy - y0 as f64);
    let at = |x: usize, y: usize, c: usize| f64::from(rgba[(y * w + x) * 4 + c]);
    let mut out = [0u8; 4];
    for c in 0..4 {
        let v = at(x0, y0, c) * (1.0 - fx) * (1.0 - fy)
            + at(x1, y0, c) * fx * (1.0 - fy)
            + at(x0, y1, c) * (1.0 - fx) * fy
            + at(x1, y1, c) * fx * fy;
        out[c] = v.round().clamp(0.0, 255.0) as u8;
    }
    out
}

/// The homography (h33 = 1) taking `dst` points to `src` points, solved
/// from the eight equations the four correspondences give. `None` when
/// the system is singular (degenerate corners).
fn homography(dst: [(f64, f64); 4], src: [(f64, f64); 4]) -> Option<[f64; 8]> {
    let mut a = [[0.0f64; 9]; 8];
    for i in 0..4 {
        let (x, y) = dst[i];
        let (u, v) = src[i];
        a[2 * i] = [x, y, 1.0, 0.0, 0.0, 0.0, -u * x, -u * y, u];
        a[2 * i + 1] = [0.0, 0.0, 0.0, x, y, 1.0, -v * x, -v * y, v];
    }
    for col in 0..8 {
        let pivot = (col..8)
            .max_by(|&l, &r| a[l][col].abs().total_cmp(&a[r][col].abs()))?;
        if a[pivot][col].abs() < 1e-12 {
            return None;
        }
        a.swap(col, pivot);
        let div = a[col][col];
        for v in a[col].iter_mut() {
            *v /= div;
        }
        for row in 0..8 {
            if row != col {
                let factor = a[row][col];
                if factor != 0.0 {
                    for k in 0..9 {
                        let piv = a[col][k];
                        a[row][k] -= factor * piv;
                    }
                }
            }
        }
    }
    Some([
        a[0][8], a[1][8], a[2][8], a[3][8], a[4][8], a[5][8], a[6][8], a[7][8],
    ])
}

fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &byte in data {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    crc ^ 0xFFFF_FFFF
}

fn adler32(data: &[u8]) -> u32 {
    let (mut a, mut b) = (1u32, 0u32);
    for &byte in data {
        a = (a + u32::from(byte)) % 65521;
        b = (b + a) % 65521;
    }
    (b << 16) | a
}

fn png_chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    out.extend_from_slice(kind);
    out.extend_from_slice(data);
    let mut crc_data = Vec::with_capacity(4 + data.len());
    crc_data.extend_from_slice(kind);
    crc_data.extend_from_slice(data);
    out.extend_from_slice(&crc32(&crc_data).to_be_bytes());
}

fn png_write_ihdr(out: &mut Vec<u8>, w: u32, h: u32) {
    let mut ihdr = Vec::with_capacity(13);
    ihdr.extend_from_slice(&w.to_be_bytes());
    ihdr.extend_from_slice(&h.to_be_bytes());
    ihdr.extend_from_slice(&[8, 6, 0, 0, 0]);
    png_chunk(out, b"IHDR", &ihdr);
}

/// The scanlines of an RGBA image: a filter byte of 0 before each row.
fn png_raw_rgba(w: u32, h: u32, rgba: &[u8]) -> Vec<u8> {
    let stride = w as usize * 4;
    let mut raw = Vec::with_capacity((stride + 1) * h as usize);
    for y in 0..h as usize {
        raw.push(0);
        raw.extend_from_slice(&rgba[y * stride..(y + 1) * stride]);
    }
    raw
}

/// zlib stored blocks (no compression to implement) wrapping `raw`.
fn png_zlib_stored(raw: &[u8]) -> Vec<u8> {
    let mut zlib = vec![0x78, 0x01];
    let mut chunks = raw.chunks(65535).peekable();
    if chunks.peek().is_none() {
        zlib.extend_from_slice(&[1, 0, 0, 0xFF, 0xFF]);
    }
    while let Some(block) = chunks.next() {
        let last = chunks.peek().is_none();
        zlib.push(u8::from(last));
        let len = block.len() as u16;
        zlib.extend_from_slice(&len.to_le_bytes());
        zlib.extend_from_slice(&(!len).to_le_bytes());
        zlib.extend_from_slice(block);
    }
    zlib.extend_from_slice(&adler32(raw).to_be_bytes());
    zlib
}

/// A minimal truecolour PNG: signature, IHDR, one IDAT of zlib stored
/// blocks (no compression to implement), IEND.
fn encode_png_rgba(w: u32, h: u32, rgba: &[u8]) -> Vec<u8> {
    let mut out = Vec::from([0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]);
    png_write_ihdr(&mut out, w, h);
    png_chunk(&mut out, b"IDAT", &png_zlib_stored(&png_raw_rgba(w, h, rgba)));
    png_chunk(&mut out, b"IEND", &[]);
    out
}

/// A minimal APNG of same-sized RGBA frames: signature, IHDR, acTL
/// (loop forever), then per frame an fcTL — full-frame at (0, 0),
/// SOURCE blend, no disposal, so each frame replaces the canvas
/// outright — with its image data in IDAT for the first frame (the
/// default image is frame one, as APNG requires) and fdAT after.
/// Sequence numbers count fcTL/fdAT chunks from 0 in file order.
/// Frame delays are milliseconds, carried as num/1000.
fn encode_apng_rgba(frames: &[(u32, u32, Vec<u8>)], delays_ms: &[u32]) -> Vec<u8> {
    let mut out = Vec::from([0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]);
    let Some(&(w, h, _)) = frames.first() else {
        return out;
    };
    png_write_ihdr(&mut out, w, h);
    let mut actl = Vec::with_capacity(8);
    actl.extend_from_slice(&(frames.len() as u32).to_be_bytes());
    actl.extend_from_slice(&0u32.to_be_bytes());
    png_chunk(&mut out, b"acTL", &actl);
    let mut seq = 0u32;
    for (i, (fw, fh, rgba)) in frames.iter().enumerate() {
        let delay_ms = delays_ms.get(i).copied().unwrap_or(100).min(65_535);
        let mut fctl = Vec::with_capacity(26);
        fctl.extend_from_slice(&seq.to_be_bytes());
        fctl.extend_from_slice(&fw.to_be_bytes());
        fctl.extend_from_slice(&fh.to_be_bytes());
        fctl.extend_from_slice(&0u32.to_be_bytes());
        fctl.extend_from_slice(&0u32.to_be_bytes());
        fctl.extend_from_slice(&(delay_ms as u16).to_be_bytes());
        fctl.extend_from_slice(&1000u16.to_be_bytes());
        fctl.push(0); // dispose: none (the next SOURCE frame covers all)
        fctl.push(0); // blend: SOURCE
        png_chunk(&mut out, b"fcTL", &fctl);
        seq += 1;
        let data = png_zlib_stored(&png_raw_rgba(*fw, *fh, rgba));
        if i == 0 {
            png_chunk(&mut out, b"IDAT", &data);
        } else {
            let mut fdat = Vec::with_capacity(data.len() + 4);
            fdat.extend_from_slice(&seq.to_be_bytes());
            fdat.extend_from_slice(&data);
            png_chunk(&mut out, b"fdAT", &fdat);
            seq += 1;
        }
    }
    png_chunk(&mut out, b"IEND", &[]);
    out
}

pub(super) fn wearing_elytra(m: &crate::mobs::Mob) -> bool {
    m.extra
        .equipment
        .get(horizon_items::equipment::CHEST)
        .is_some_and(|stack| &*stack.item == "minecraft:elytra")
}

/// A title or artist made safe for the baked atlas: printable Unicode
/// only (control characters become `?`), trimmed, and capped at 48
/// chars so one line of HUD text stays one line. Non-Latin titles
/// (e.g. Cyrillic) survive intact — glyphs the atlas lacks render as
/// the usual blank advance, never mojibake.
fn sanitize_media(text: &str) -> String {
    let cleaned: String = text
        .chars()
        .map(|ch| if ch.is_control() { '?' } else { ch })
        .collect();
    cleaned.trim().chars().take(48).collect()
}

/// Ask the system media players what is on: `playerctl -l` picks the list,
/// `resona` when it is there, else the first player listed, else nobody.
/// Runs on the poll thread, never on the frame that asked.
fn poll_media() -> MediaNow {
    let nobody = || MediaNow {
        player: String::new(),
        playing: false,
        title: String::new(),
        artist: String::new(),
    };
    let Ok(listing) = std::process::Command::new("playerctl").arg("-l").output() else {
        return nobody();
    };
    let text = String::from_utf8_lossy(&listing.stdout);
    let players: Vec<String> = text
        .lines()
        .map(|line| line.trim().to_owned())
        .filter(|line| !line.is_empty())
        .collect();
    let Some(player) = players
        .iter()
        .find(|player| player.as_str() == "resona")
        .or_else(|| players.first())
    else {
        return nobody();
    };
    let player = player.clone();
    let Ok(meta) = std::process::Command::new("playerctl")
        .args([
            "-p",
            &player,
            "metadata",
            "--format",
            "{{status}}\t{{title}}\t{{artist}}",
        ])
        .output()
    else {
        return MediaNow {
            player,
            playing: false,
            title: String::new(),
            artist: String::new(),
        };
    };
    let text = String::from_utf8_lossy(&meta.stdout);
    let line = text.lines().next().unwrap_or("");
    let mut parts = line.split('\t');
    let status = parts.next().unwrap_or("");
    let title = parts.next().unwrap_or("");
    let artist = parts.next().unwrap_or("");
    MediaNow {
        player,
        playing: status.trim() == "Playing",
        title: sanitize_media(title),
        artist: sanitize_media(artist),
    }
}

/// One media poll step per frame: pick up a finished poll, and start the
/// next one (on its own thread) once a second has passed. Off drops what
/// was playing so the HUD line goes with the module.
pub(super) fn media_frame(settings: &Settings) {
    if !MEDIA_ENABLED {
        return;
    }
    if !settings.media {
        STATE.with_borrow_mut(|st| {
            st.media_now = None;
            st.media_rx = None;
        });
        return;
    }
    STATE.with_borrow_mut(|st| {
        let mut arrived = None;
        let mut disconnected = false;
        if let Some(rx) = st.media_rx.as_ref() {
            match rx.try_recv() {
                Ok(now) => arrived = Some(now),
                Err(std::sync::mpsc::TryRecvError::Disconnected) => disconnected = true,
                Err(std::sync::mpsc::TryRecvError::Empty) => {}
            }
        }
        if let Some(now) = arrived {
            st.media_now = Some(now);
            st.media_rx = None;
        } else if disconnected {
            st.media_rx = None;
        }
        if st.media_rx.is_none() {
            let now = std::time::Instant::now();
            if now >= st.media_next_poll {
                let (tx, rx) = std::sync::mpsc::channel();
                let worker = std::thread::Builder::new()
                    .name("redline-media".to_owned())
                    .spawn(move || {
                        let _ = tx.send(poll_media());
                    });
                match worker {
                    Ok(_) => {
                        st.media_rx = Some(rx);
                        st.media_next_poll = now + std::time::Duration::from_secs(1);
                    }
                    Err(_) => {
                        st.media_next_poll = now + std::time::Duration::from_secs(5);
                    }
                }
            }
        }
    });
}

/// Run one playback command (`previous`, `play-pause`, `next`, `stop`) on
/// the last player the poll saw, or `resona` before it has seen any. The
/// child is detached — spawned and left, like the capes folder's `xdg-open`.
pub(super) fn media_action(cmd: &str) {
    if !MEDIA_ENABLED {
        return;
    }
    let player = STATE
        .with_borrow(|st| {
            st.media_now
                .as_ref()
                .map(|now| now.player.clone())
                .filter(|player| !player.is_empty())
        })
        .unwrap_or_else(|| "resona".to_owned());
    let _ = std::process::Command::new("playerctl")
        .args(["-p", &player, cmd])
        .spawn();
}

/// The local player's UUID as a `u128` (0 outside a world).
pub(super) fn local_player_uuid(game: &crate::game::Game<'_>) -> u128 {
    game.level.player_uuid.map_or(0, |words| {
        words
            .iter()
            .fold(0u128, |a, &w| (a << 32) | u128::from(w as u32))
    })
}

/// Whether `uuid` is known to run Redline: the local player always
/// counts (so the badge is visible on yourself immediately), anyone
/// else only via the presence set Step 2's worker populates.
pub(super) fn is_redline_user(game: &crate::game::Game<'_>, uuid: u128) -> bool {
    (uuid != 0 && uuid == local_player_uuid(game))
        || STATE.with_borrow(|st| st.redline_users.contains(&uuid))
}

/// Tab-entry match: UUID presence/local as in `is_redline_user`, or
/// the entry is *us* by name — on offline-mode servers the tab list
/// carries server-assigned UUIDs that never equal the client profile
/// UUID `level.player_uuid` folds to, so the cached profile name
/// (`title_name`) is the only reliable self identifier there.
pub(super) fn is_redline_tab_entry(
    game: &crate::game::Game<'_>,
    uuid: u128,
    name: &str,
) -> bool {
    if is_redline_user(game, uuid) {
        return true;
    }
    let mine = STATE.with_borrow(|st| st.title_name.clone());
    matches!(mine, Some(ref n) if !n.is_empty() && (name == n.as_str() || strip_codes(name) == *n))
}

/// Record a presence sighting (Step 2's worker calls this; pruning of
/// expired entries happens there too).
pub(super) fn note_redline_user(uuid: u128) {
    if uuid != 0 {
        STATE.with_borrow_mut(|st| {
            st.redline_users.insert(uuid);
        });
    }
}

/// Strip legacy `§` formatting codes for plain-text comparison.
fn strip_codes(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        if c == '\u{00a7}' {
            chars.next();
        } else {
            out.push(c);
        }
    }
    out
}

/// Nametag badge hook logic: if the (plain) nametag text names a
/// listed player who runs Redline, prefix it with a coral `[R]` tag.
/// Matching by name against the tab entries is the Step 1 resolver
/// (the name tag hook gives only an entity id); custom display names
/// that differ from the account name won't match until presence data
/// carries names of its own.
pub(super) fn redline_nametag_prefix(game: &crate::game::Game<'_>, text: &mut Option<String>) {
    let Some(raw) = text.as_deref() else {
        return;
    };
    let plain = strip_codes(raw);
    let Some(remote) = game.remote.as_ref() else {
        // Integrated world: only ourselves can badge, matched by the
        // name cached from the title screen.
        let local_name = STATE.with_borrow(|st| st.title_name.clone());
        if local_player_uuid(game) != 0 && local_name.as_deref() == Some(plain.as_str()) {
            if let Some(t) = text.as_mut() {
                *t = format!("\u{a7}c[R]\u{a7}r {t}");
            }
        }
        return;
    };
    let hit = remote
        .listed_tab_players()
        .iter()
        .any(|p| p.name == plain && is_redline_user(game, p.uuid));
    if hit {
        if let Some(t) = text.as_mut() {
            *t = format!("\u{a7}c[R]\u{a7}r {t}");
        }
    }
}
