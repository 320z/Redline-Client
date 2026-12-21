// Redline map logic: the full-screen map, its tile memory and worker compose.
//
// Plain `//` and not `//!`: horizon-mixins rejects a module source that opens
// with a file attribute, and a `//!` doc comment is one.

use super::redline::{
    CHIP, CHIP_ON, ID, I_CLOSE, I_GEAR, THUMB, View, inside, overlaps, piece, world_key,
};
use super::redline_platform::{STATE, current, ease};
use super::redline_settings::tr;
use super::redline_ui::*;
use super::redline_waypoints::{marker_color, marker_shape, sync_waypoints};

/// The world span, in blocks, that the old 512-texel map showed at zoom 1.
/// The texture is 2048 texels now, so this stays the zoom reference and only
/// the sharpness changes.
pub(super) const MAP_SPAN_TEXELS: f32 = 512.0;
/// The map's zoom range, in blocks per reference texel, and its opening zoom.
const MAP_ZOOM_MIN: f32 = 0.25;
const MAP_ZOOM_MAX: f32 = 8.0;
pub(super) const MAP_ZOOM_START: f32 = 2.0;

/// Layer controls in the full-screen map's bottom-right row (left of the
/// `C` recenter chip): the Follow toggle, the layer slider track, and the
/// selected-layer label. Drawing and hit-testing share `map_layout`.
const LAYER_SLIDER_W: f32 = 120.0;
// Sized for the Russian labels in F_LABEL: "Следование" is 61.5px and
// "Поверхность" 66.1px, so both chips keep ~12px padding per side.
const LAYER_FOLLOW_W: f32 = 88.0;
const LAYER_LABEL_W: f32 = 90.0;
const LAYER_ROW_H: f32 = 22.0;
/// Knob travel inset inside the slider chip, on both ends.
const LAYER_SLIDER_PAD: f32 = 10.0;
/// Frames between forced rebuilds of the slider's stop list, on top of the
/// rebuild on tile-version change (see `MapView::refresh_available_layers`).
const LAYER_REFRESH_FRAMES: u32 = 30;

/// Route-A fork (in-file): the pristine `crate::minimap::Minimap` cannot
/// snapshot tiles, track dirty bounds or compose on a worker, so the patched
/// `0001-minimap-compose.patch` behaviour is reimplemented here over our own
/// store instead of patching upstream. Scan/compose logic below is ported
/// from pristine `crates/horizon-client-render/src/minimap.rs` (N22) plus
/// that patch (radius retention, `MAX_TILES` eviction, `scan_cursor` budget
/// resume, 4 s `RESCAN`, worker `compose_tiles` with pan-shift reuse).
/// `Layer`/`View` stay the upstream pub types; everything else is local.
const FORK_SIZE: usize = 1024;
/// Side of the atlas slot upstream allocates for `MINIMAP_SPRITE`
/// (`crate::minimap::SIZE`, 128 in `hud.rs` `slots()`). The fork composes at
/// `FORK_SIZE` on the CPU/worker; the landing upload downscales into this
/// slot (see `downscale_to_slot`) because the slot size is fixed at atlas
/// pack time upstream and cannot be enlarged from a mod module. The
/// full-screen map instead tiles the 1024 image across same-sized
/// `horizon/map{0..64}` slots (`crate::hud::map_slot_sprite`) at full
/// quality; only the HUD corner minimap keeps the downscaled slot.
const UPLOAD_SIZE: usize = crate::minimap::SIZE;
/// Tiles per row when the fork image is quartered into map slots:
/// `FORK_SIZE / UPLOAD_SIZE` = 8, so 64 tiles of 128x128.
const MAP_TILE_COLS: usize = FORK_SIZE / UPLOAD_SIZE;
const MAP_TILES: usize = MAP_TILE_COLS * MAP_TILE_COLS;
type Layer = crate::minimap::Layer;
type Chunk = crate::chunk::Chunk;
type World = crate::world::World;
type BlockFacts = crate::blocks::BlockFacts;
type Duration = std::time::Duration;
type Instant = std::time::Instant;

/// The layer half of a tile's storage key.
///
/// Tiles are stored per chunk *and* per layer, so a rescan at a new height
/// adds that layer's tile beside the old one instead of overwriting it: the
/// surface of a chunk and a cave under it stay on the map together.
///
/// `Layer` is upstream and derives no `Hash`, so this local mirror carries
/// the derive. Mirroring (instead of ranking the layer into an `i32`) keeps
/// the key lossless: a rank would fold `Below(i32::MAX)` into `Surface`.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum TileLayer {
    Surface,
    Below(i32),
}
impl TileLayer {
    fn of(layer: Layer) -> Self {
        match layer {
            Layer::Surface => Self::Surface,
            Layer::Below(head) => Self::Below(head),
        }
    }
    fn layer(self) -> Layer {
        match self {
            Self::Surface => Layer::Surface,
            Self::Below(head) => Layer::Below(head),
        }
    }
}
/// One tile per chunk per scanned layer.
type TileKey = ((i32, i32), TileLayer);
type TileStore = std::collections::HashMap<TileKey, OwnTile>;
/// Marks a column the map cuts through (a wall at the player's height).
const WALL: u8 = 0x80;
/// Water's and lava's map colours (`MapColor.WATER`, `FIRE`).
const WATER: u8 = 12;
const LAVA: u8 = 4;
/// Texels an explored edge fades over (patch `EDGE_FADE`).
const EDGE_FADE: usize = 5;
/// A tile whose chunk changed is rescanned at most this often (patch: 4 s).
const RESCAN: Duration = Duration::from_secs(4);
/// How many explored chunks a map keeps (patch `MAX_TILES`).
const MAX_TILES: usize = 60_000;
/// Unknown columns are transparent, so the map screen's own backdrop shows
/// through instead of a grey "not loaded" border.
const UNKNOWN: [u8; 4] = [0, 0, 0, 0];
/// Ordering key for slider layers: shallowest last. `Surface` sits above
/// every `Below(y)` head, so ascending rank is deepest-first.
fn layer_rank(layer: Layer) -> i32 {
    match layer {
        Layer::Surface => i32::MAX,
        Layer::Below(head) => head,
    }
}
/// The stored layer nearest `want` (exact match wins; ties take the deeper
/// layer). `None` only when `layers` is empty.
fn closest_layer(layers: &[Layer], want: Layer) -> Option<Layer> {
    let want_rank = i64::from(layer_rank(want));
    layers.iter().copied().min_by_key(|layer| {
        (
            (i64::from(layer_rank(*layer)) - want_rank).abs(),
            layer_rank(*layer),
        )
    })
}
/// Index into the sorted `layers` nearest `want`, for the slider knob when
/// the displayed layer itself is not stored (follow mode at a fresh head).
fn nearest_layer_index(layers: &[Layer], want: Layer) -> usize {
    let want_rank = i64::from(layer_rank(want));
    layers
        .iter()
        .enumerate()
        .min_by_key(|(_, layer)| {
            (
                (i64::from(layer_rank(**layer)) - want_rank).abs(),
                layer_rank(**layer),
            )
        })
        .map_or(0, |(index, _)| index)
}
/// Slider label for a layer: `Surface`, or the underground head `Y -30`.
fn layer_label(layer: Layer) -> String {
    match layer {
        Layer::Surface => tr(current().language == 1, "Surface", "Поверхность").to_owned(),
        Layer::Below(head) => format!("Y {head}"),
    }
}
/// The layer the player is standing in, by the one rule both map scans
/// share: the Nether, or a covered (skylight 0) head position, shows the
/// floor below the player's head; open sky shows the surface.
fn scan_layer_of(game: &crate::game::Game<'_>, x: f64, y: f64, z: f64) -> Layer {
    let head = (y + f64::from(1.62)).floor() as i32;
    let covered = game.world.light(x.floor() as i32, head, z.floor() as i32) >> 4 == 0;
    if game.dim == crate::game::Dim::Nether || covered {
        Layer::Below(head)
    } else {
        Layer::Surface
    }
}
/// The tile for chunk `key` scanned at `layer`, or `None` when that chunk has
/// never been scanned at that layer. A lookup never falls through to another
/// layer's scan: cave tiles can never draw in a surface view or the reverse.
#[inline]
fn tile_at<'a>(tiles: &'a TileStore, key: (i32, i32), layer: Layer) -> Option<&'a OwnTile> {
    tiles.get(&tile_key(key, layer))
}
/// The store key for `layer` in chunk `chunk`.
#[inline]
fn tile_key(chunk: (i32, i32), layer: Layer) -> TileKey {
    (chunk, TileLayer::of(layer))
}

/// What a composed pixel mostly is, for the shading pass.
const KIND_LAND: u8 = 0;
const KIND_WATER: u8 = 1;
const KIND_LAVA: u8 = 2;
const KIND_WALL: u8 = 3;

/// What the scan needs of each block state.
pub struct ForkPalette {
    /// Map colour id, 0 for none.
    color: Vec<u8>,
    /// 0 none, 1 water, 2 lava; | 4 for air; | 8 when sturdy on top.
    flags: Vec<u8>,
}
const FLUID: u8 = 3;
const AIR: u8 = 4;
const STURDY_TOP: u8 = 8;
impl ForkPalette {
    pub fn new(facts: &BlockFacts) -> Self {
        let mut color = Vec::with_capacity(facts.states.len());
        let mut flags = Vec::with_capacity(facts.states.len());
        for (i, f) in facts.states.iter().enumerate() {
            color.push(f.map_color);
            let mut b = match f.fluid {
                // A mod's fluid shows its block's map colour, as any block does.
                crate::blocks::Fluid::None | crate::blocks::Fluid::Modded => 0,
                crate::blocks::Fluid::Water => 1,
                crate::blocks::Fluid::Lava => 2,
            };
            if matches!(&*f.name, "minecraft:air" | "minecraft:cave_air" | "minecraft:void_air") {
                b |= AIR;
            }
            // isFaceSturdy(UP, FULL): Direction.UP's ordinal is 1.
            if f.sturdy_full >> 1 & 1 != 0 {
                b |= STURDY_TOP;
            }
            flags.push(b);
        }
        Self { color, flags }
    }
    #[inline]
    fn get(&self, id: u32) -> (u8, u8) {
        let i = id as usize;
        (
            self.color.get(i).copied().unwrap_or(0),
            self.flags.get(i).copied().unwrap_or(AIR),
        )
    }
}


/// One chunk's scan at one layer. The layer it was scanned at is the second
/// half of its store key (`TileKey`), not a field here, so the two can never
/// disagree.
#[derive(Clone)]
struct OwnTile {
    /// Map colour id per column (`z * 16 + x`), `| WALL` for cut walls.
    color: [u8; 256],
    height: [i16; 256],
    /// Water depth below the surface, for the map's water shading.
    depth: [u8; 256],
    revision: u64,
    scanned: Instant,
}
/// `MapItem.update` for one column: the first block with a map colour
/// going down, the fluid's colour over a fluid unless the block is sturdy on
/// top (`getCorrectStateForFluidBlock`), and the fluid's depth.
fn scan_column(
    chunk: &Chunk,
    palette: &ForkPalette,
    x: i32,
    z: i32,
    top: i32,
    layer: Layer,
) -> (u8, i16, u8) {
    let mut y = top;
    if let Layer::Below(head) = layer {
        let (color, flags) = palette.get(chunk.get(x, head, z));
        if flags & AIR == 0 && color != 0 && flags & FLUID == 0 {
            return (color | WALL, head as i16, 0);
        }
    }
    let bottom = chunk.min_y();
    while y > bottom {
        let (mut color, flags) = palette.get(chunk.get(x, y, z));
        if color == 0 {
            y -= 1;
            continue;
        }
        let mut depth = 0u8;
        let fluid = flags & FLUID;
        if fluid != 0 {
            let mut below = y - 1;
            while below > bottom && palette.get(chunk.get(x, below, z)).1 & FLUID != 0 {
                depth = depth.saturating_add(1);
                below -= 1;
            }
            depth = depth.saturating_add(1);
            if flags & STURDY_TOP == 0 {
                color = if fluid == 2 { LAVA } else { WATER };
            }
        }
        return (color, y as i16, depth);
    }
    (0, bottom as i16, 0)
}
/// The highest block of a chunk worth scanning from.
fn top_of(chunk: &Chunk, air: u32, layer: Layer) -> i32 {
    let surface = (0..chunk.sections.len())
        .rev()
        .find(|&s| {
            chunk
                .sections
                .get(s)
                .is_some_and(|sec| !sec.is_uniform(air))
        })
        .map_or(chunk.min_y(), |s| chunk.min_y() + s as i32 * 16 + 15);
    match layer {
        Layer::Surface => surface,
        Layer::Below(head) => surface.min(head),
    }
}
fn scan_tile(chunk: &Chunk, palette: &ForkPalette, air: u32, layer: Layer, revision: u64) -> OwnTile {
    let top = top_of(chunk, air, layer);
    let mut tile = OwnTile {
        color: [0; 256],
        height: [chunk.min_y() as i16; 256],
        depth: [0; 256],
        revision,
        scanned: Instant::now(),
    };
    for z in 0..16 {
        for x in 0..16 {
            let (c, h, d) = scan_column(chunk, palette, x, z, top, layer);
            let i = (z * 16 + x) as usize;
            tile.color[i] = c;
            tile.height[i] = h;
            tile.depth[i] = d;
        }
    }
    tile
}


/// `View::axes` replica (private upstream): the world's right and forward
/// directions as the map's x and up.
fn fork_view_axes(view: &crate::minimap::View) -> ([f64; 2], [f64; 2]) {
    if !view.rotate {
        return ([1.0, 0.0], [0.0, -1.0]);
    }
    let (s, c) = f64::from(view.yaw).to_radians().sin_cos();
    ([-c, -s], [-s, c])
}

/// `View::differs` replica with the patch's zoom tolerance: a zoom ease
/// changes blocks-per-pixel every frame, so only a visible change counts.
fn fork_view_differs(view: &crate::minimap::View, other: &crate::minimap::View) -> bool {
    let moved = ((view.x - other.x).abs().max((view.z - other.z).abs()) as f32)
        >= view.blocks_per_pixel / 4.0;
    let turned = view.rotate && (view.yaw - other.yaw).abs() >= 0.5;
    let zoomed = (view.blocks_per_pixel - other.blocks_per_pixel).abs()
        > other.blocks_per_pixel * 0.0075;
    moved
        || turned
        || zoomed
        || view.rotate != other.rotate
        || view.round != other.round
}

/// Shade buckets per palette id: nine land outcomes (north×west slope
/// sign combinations, saturated one step either side of level — the
/// bucketed twin of `compose_smooth`'s NW hillshade), water by clamped
/// depth, lava by clamped depth, and one wall factor. `shaded` has only
/// these outcomes, so a compose builds the
/// `crate::blocks::MAP_COLORS × buckets` table once and then copies
/// three bytes per texel instead of redoing the float maths a million
/// times (measured: about half the direct compose cost).
const SHADE_BUCKETS: usize = 32;
const SHADE_WATER: usize = 9;
const SHADE_LAVA: usize = 22;
const SHADE_WALL: usize = 31;
#[inline]
fn shade_bucket(color: u8, base: u8, height: i16, north: i16, west: i16, depth: u8) -> usize {
    if color & WALL != 0 {
        SHADE_WALL
    } else if base == WATER {
        SHADE_WATER + usize::from(depth.min(12))
    } else if base == LAVA {
        SHADE_LAVA + usize::from(depth.min(8))
    } else {
        // Sign of (height - neighbour) per axis: 0 = rises toward the
        // neighbour, 1 = level, 2 = falls toward it. Bucket = n*3 + w.
        let sn = if height <= north - 1 {
            0
        } else if height >= north + 1 {
            2
        } else {
            1
        };
        let sw = if height <= west - 1 {
            0
        } else if height >= west + 1 {
            2
        } else {
            1
        };
        sn * 3 + sw
    }
}
fn shade_table() -> Vec<[u8; 3]> {
    let factor = |bucket: usize| -> f32 {
        match bucket {
            // Land buckets 0..9 = north×west signs (see `shade_bucket`):
            // the same NW hillshade ramp as `compose_smooth` (flat
            // lands mid-scale, NW-facing slopes sunlit past 1.0).
            0..9 => {
                let sn = (bucket / 3) as f32;
                let sw = (bucket % 3) as f32;
                0.68 + 0.42 * ((sn + sw) / 4.0)
            }
            SHADE_WALL => 135.0 / 255.0,
            b if b >= SHADE_WATER && b < SHADE_LAVA => {
                1.0 - 0.28 * (f32::from((b - SHADE_WATER) as u8) / 12.0)
            }
            b if b >= SHADE_LAVA && b < SHADE_WALL => {
                1.0 - 0.12 * (f32::from((b - SHADE_LAVA) as u8) / 8.0)
            }
            _ => 1.0,
        }
    };
    let mut table = Vec::with_capacity(crate::blocks::MAP_COLORS.len() * SHADE_BUCKETS);
    for (ci, col) in crate::blocks::MAP_COLORS.iter().enumerate() {
        let col = *col;
        let (r, g, b) = (
            f32::from((col >> 16 & 255) as u8),
            f32::from((col >> 8 & 255) as u8),
            f32::from((col & 255) as u8),
        );
        for bucket in 0..SHADE_BUCKETS {
            // Water bathymetry: ignore vanilla's neon map blue. Grade
            // from a natural clear teal-blue at the shore to deep
            // slate-navy by depth (the shore end sits a touch bright).
            if ci == usize::from(WATER) && (SHADE_WATER..SHADE_LAVA).contains(&bucket) {
                let t = (bucket - SHADE_WATER) as f32 / 12.0;
                let lerp = |hi: f32, lo: f32| (hi + (lo - hi) * t).clamp(0.0, 255.0) as u8;
                table.push([lerp(48.0, 18.0), lerp(106.0, 42.0), lerp(154.0, 66.0)]);
                continue;
            }
            let shade = factor(bucket);
            table.push([
                (r * shade).clamp(0.0, 255.0) as u8,
                (g * shade).clamp(0.0, 255.0) as u8,
                (b * shade).clamp(0.0, 255.0) as u8,
            ]);
        }
    }
    table
}

/// Which of the four shading rules a column belongs to.
fn kind(color: u8, base: u8) -> u8 {
    if color & WALL != 0 {
        KIND_WALL
    } else if base == WATER {
        KIND_WATER
    } else if base == LAVA {
        KIND_LAVA
    } else {
        KIND_LAND
    }
}

#[derive(Default)]
struct ForkMinimap {
    tiles: TileStore,
    palette: Option<ForkPalette>,
    composed: Option<crate::minimap::View>,
    /// Tiles changed since the image was composed.
    changed: bool,
    /// The composed image, `FORK_SIZE` x `FORK_SIZE` RGBA.
    pub image: Vec<u8>,
    /// Where a budget-cut tile scan stopped: ring, next offset in that ring,
    /// and the centre/radius/layer it was for. Resuming here keeps a cold
    /// map's fill linear instead of re-walking every scanned ring on each
    /// call (which made opening the map trickle tiles in for minutes).
    scan_cursor: Option<(i32, usize, (i32, i32), i32, Layer)>,
    /// Scratch buffers for the edge feather, reused between composes.
    feather_a: Vec<u8>,
    feather_b: Vec<u8>,
    /// World centre (x, z), blocks-per-pixel and `rotate` the current image
    /// was composed for, snapped to the texel grid: the anchor panning
    /// reuses by shifting whole texels instead of recomposing everything.
    anchor: Option<(f64, f64, f32, bool)>,
    /// Chunk bounds (min x, min z, max x, max z) of tiles changed since the
    /// image was composed; `None` is clean. A compose only needs to redraw
    /// the texels those chunks cover.
    dirty: Option<(i32, i32, i32, i32)>,
    /// Monotonic tile-content version: bumped on every insert, eviction
    /// and restore, so saves can tell churn from tile count alone (at the
    /// cap the count stays fixed while the geography changes).
    version: u64,
}
#[allow(dead_code)]
impl ForkMinimap {
    /// Forget everything (a new world or dimension, or the minimap turned off).
    pub fn clear(&mut self) {
        let palette = self.palette.take();
        *self = Self {
            palette,
            ..Self::default()
        };
    }
    fn note_changed(&mut self, key: (i32, i32)) {
        self.changed = true;
        self.version = self.version.wrapping_add(1);
        match &mut self.dirty {
            Some(bounds) => {
                bounds.0 = bounds.0.min(key.0);
                bounds.1 = bounds.1.min(key.1);
                bounds.2 = bounds.2.max(key.0);
                bounds.3 = bounds.3.max(key.1);
            }
            None => self.dirty = Some((key.0, key.1, key.0, key.1)),
        }
    }
    fn note_everything_changed(&mut self) {
        self.changed = true;
        self.dirty = Some((i32::MIN / 32, i32::MIN / 32, i32::MAX / 32, i32::MAX / 32));
    }
    /// The anchor the current image was composed at, if any.
    pub fn anchor(&self) -> Option<(f64, f64, f32, bool)> {
        self.anchor
    }
    pub fn set_anchor(&mut self, anchor: (f64, f64, f32, bool)) {
        self.anchor = Some(anchor);
    }
    /// Chunk bounds changed since the last compose, without clearing them.
    pub fn dirty_bounds(&self) -> Option<(i32, i32, i32, i32)> {
        self.dirty
    }
    /// Take the dirty bounds (the next compose owns them) and merge a set
    /// back in, for handing a compose to another thread.
    pub fn take_dirty_bounds(&mut self) -> Option<(i32, i32, i32, i32)> {
        let taken = self.dirty.take();
        self.changed = self.dirty.is_some();
        taken
    }
    pub fn restore_dirty(&mut self, bounds: Option<(i32, i32, i32, i32)>) {
        let Some(incoming) = bounds else {
            return;
        };
        self.changed = true;
        match &mut self.dirty {
            Some(current) => {
                current.0 = current.0.min(incoming.0);
                current.1 = current.1.min(incoming.1);
                current.2 = current.2.max(incoming.2);
                current.3 = current.3.max(incoming.3);
            }
            None => self.dirty = Some(incoming),
        }
    }
    /// Fill and refresh tiles around chunk `center` within `radius` chunks,
    /// nearest first, until `budget` is spent. Returns the tiles scanned.
    pub fn update(
        &mut self,
        world: &World,
        facts: &BlockFacts,
        center: (i32, i32),
        radius: i32,
        layer: Layer,
        budget: Duration,
    ) -> usize {
        let palette = self.palette.get_or_insert_with(|| ForkPalette::new(facts));
        let started = Instant::now();
        let air = world.air.0;
        // Tiles are a memory: keep scanned chunks even after the client
        // unloads them, so panning back over explored ground still shows it.
        // The cap counts tiles, not chunks: every layer scanned at a chunk
        // holds its own tile, so a two-layer world reaches it in half the
        // ground. A cap keeps a long session from growing without bound; the
        // farthest tiles from the player go first.
        if self.tiles.len() > MAX_TILES {
            let mut keys: Vec<TileKey> = self.tiles.keys().copied().collect();
            keys.sort_unstable_by_key(|&((x, z), _)| {
                let dx = i64::from(x - center.0);
                let dz = i64::from(z - center.1);
                std::cmp::Reverse(dx * dx + dz * dz)
            });
            for key in keys.into_iter().take(self.tiles.len() - MAX_TILES * 9 / 10) {
                self.tiles.remove(&key);
            }
            // Inlined note_everything_changed: `palette` above borrows
            // self.palette, so a &mut self method cannot run here.
            self.changed = true;
            self.version = self.version.wrapping_add(1);
            self.dirty = Some((i32::MIN / 32, i32::MIN / 32, i32::MAX / 32, i32::MAX / 32));
            self.scan_cursor = None;
        }
        // Resume an interrupted scan for the same centre/radius/layer where
        // it stopped; anything else starts again from the nearest ring.
        let (ring_start, skip) = match self.scan_cursor {
            Some((ring, at, c, r, l)) if c == center && r == radius && l == layer => {
                (ring, at)
            }
            _ => (0, 0),
        };
        let mut scanned = 0;
        let mut visited = 0usize;
        for ring in ring_start..=radius {
            for (idx, (dx, dz)) in ring_offsets(ring).enumerate() {
                let next = (ring, idx + 1, center, radius, layer);
                if ring == ring_start && idx < skip {
                    continue;
                }
                visited += 1;
                // The budget also caps the walk itself: a warm map re-walks
                // thousands of unscanned-or-fresh chunks before finding work.
                if visited % 512 == 0 && started.elapsed() >= budget {
                    self.scan_cursor = Some(next);
                    return scanned;
                }
                let key = (center.0 + dx, center.1 + dz);
                let Some(chunk) = world.chunks.get(&key) else {
                    continue;
                };
                // Staleness is per layer: another layer's tile in this chunk
                // says nothing about this one's age.
                let store_key = tile_key(key, layer);
                let stale = match self.tiles.get(&store_key) {
                    None => true,
                    Some(t) => t.revision != world.revision && t.scanned.elapsed() >= RESCAN,
                };
                if !stale {
                    continue;
                }
                let tile = scan_tile(chunk, palette, air, layer, world.revision);
                if self.tiles.get(&store_key).is_none_or(|t| {
                    t.color != tile.color || t.height != tile.height || t.depth != tile.depth
                }) {
                    // Inlined note_changed (see the eviction note above).
                    self.changed = true;
                    self.version = self.version.wrapping_add(1);
                    match &mut self.dirty {
                        Some(bounds) => {
                            bounds.0 = bounds.0.min(key.0);
                            bounds.1 = bounds.1.min(key.1);
                            bounds.2 = bounds.2.max(key.0);
                            bounds.3 = bounds.3.max(key.1);
                        }
                        None => self.dirty = Some((key.0, key.1, key.0, key.1)),
                    }
                }
                self.tiles.insert(store_key, tile);
                scanned += 1;
                if started.elapsed() >= budget {
                    self.scan_cursor = Some(next);
                    return scanned;
                }
            }
        }
        self.scan_cursor = None;
        scanned
    }
    /// Whether the last scan walked the whole radius instead of stopping on
    /// its budget. Callers loop `update` while this is false (bounded by
    /// their own per-frame budget) so a cold map fills promptly.
    pub fn settled(&self) -> bool {
        self.scan_cursor.is_none()
    }
    /// OwnTile-content version (see the `version` field): changes on every
    /// insert, eviction and restore, even when the tile count does not.
    pub fn tile_version(&self) -> u64 {
        self.version
    }
    /// Recompose the image if the view or the tiles changed; true when it did.
    ///
    /// One pass over the texels. Each texel takes the vanilla map colour of
    /// its column, shaded by the same north-facing slope the map item uses;
    /// while zoomed in the four surrounding columns are blended bilinearly so
    /// the result reads as terrain instead of a mosaic of block squares. When
    /// zoomed out a texel averages a 2x2 footprint. `layer` picks the scan
    /// layer to draw: only tiles stored at exactly that layer are read, so
    /// a cave view never shows surface tiles and the reverse. The worker
    /// path applies the same rule to its snapshot.
    pub fn compose(&mut self, view: crate::minimap::View, layer: Layer) -> bool {
        if !self.changed
            && self.composed.is_some_and(|c| !fork_view_differs(&view, &c))
            && !self.image.is_empty()
        {
            return false;
        }
        self.changed = false;
        self.composed = Some(view);
        let texels = FORK_SIZE * FORK_SIZE;
        self.image.resize(texels * 4, 0);

        let (r, f) = fork_view_axes(&view);
        let bpp = f64::from(view.blocks_per_pixel);
        compose_with_tiles(
            &self.tiles,
            &mut self.image,
            view,
            r,
            f,
            bpp,
            &[(0, 0, FORK_SIZE as i32, FORK_SIZE as i32)],
            layer,
        );
        feather_edges(&mut self.image, &mut self.feather_a, &mut self.feather_b);
        self.anchor = Some((view.x, view.z, view.blocks_per_pixel, view.rotate));
        self.dirty = None;
        true
    }

    /// Tiles held: one per chunk per scanned layer (see `TileStore`).
    pub fn tile_count(&self) -> usize {
        self.tiles.len()
    }
    /// Every tile as (chunk key, layer, colour, height, depth), for the
    /// caller to persist explored terrain between sessions.
    pub fn tile_snapshot(
        &self,
    ) -> Vec<((i32, i32), Layer, [u8; 256], [i16; 256], [u8; 256])> {
        self.tiles
            .iter()
            .map(|(key, t)| (key.0, key.1.layer(), t.color, t.height, t.depth))
            .collect()
    }
    /// Every tile of `layer` whose chunk key lies within `bounds` (min x,
    /// min z, max x, max z), inclusive. A compose only reads tiles its view
    /// can reach (plus the margin its caller folds into the bounds), so a
    /// worker request need not clone the whole explored memory, and it only
    /// ever gets the layer it is about to draw.
    pub fn tile_snapshot_in(
        &self,
        bounds: (i32, i32, i32, i32),
        layer: Layer,
    ) -> Vec<((i32, i32), Layer, [u8; 256], [i16; 256], [u8; 256])> {
        self.tiles
            .iter()
            .filter(|((key, _), _)| {
                key.0 >= bounds.0
                    && key.1 >= bounds.1
                    && key.0 <= bounds.2
                    && key.1 <= bounds.3
            })
            .filter(|((_, tile_layer), _)| tile_layer.layer() == layer)
            .map(|(key, t)| (key.0, key.1.layer(), t.color, t.height, t.depth))
            .collect()
    }
    /// The distinct layers any stored tile was scanned at, deepest first
    /// and `Surface` last: the layer slider's stops. A continuous Y slider
    /// would rarely equal a stored `Below(head)`, so the slider indexes
    /// this list instead of a Y range.
    pub fn available_layers(&self) -> Vec<Layer> {
        let mut below = std::collections::BTreeSet::new();
        let mut surface = false;
        for (_, layer) in self.tiles.keys() {
            match layer {
                TileLayer::Surface => surface = true,
                TileLayer::Below(head) => {
                    below.insert(*head);
                }
            }
        }
        let mut layers: Vec<Layer> = below.into_iter().map(Layer::Below).collect();
        if surface {
            layers.push(Layer::Surface);
        }
        layers
    }
    /// Restore a tile from a snapshot. It starts with revision 0, so the
    /// usual staleness rules rescan it once it is inside the viewed radius
    /// and its rescan age passes; outside that radius it simply shows what
    /// was explored last session.
    pub fn restore_tile(
        &mut self,
        key: (i32, i32),
        layer: Layer,
        color: [u8; 256],
        height: [i16; 256],
        depth: [u8; 256],
    ) {
        self.tiles.insert(
            tile_key(key, layer),
            OwnTile {
                color,
                height,
                depth,
                revision: 0,
                scanned: Instant::now(),
            },
        );
        self.note_changed(key);
    }
}

/// Compose an image from a tile snapshot on the caller's thread of
/// choice, reusing `image` where the view only panned: at constant zoom
/// and rotation the previous image shifts by whole texels and only the
/// exposed strips plus texels covered by `dirty` chunk bounds are
/// redrawn. Returns the image and the anchor it was composed at.
/// The caller owns `changed` bookkeeping: pass the bounds taken at
/// request time; tiles changed after that stay dirty on their side.
/// `layer` is the only layer the snapshot holds, and the only one drawn.
fn compose_tiles(
    snapshot: Vec<((i32, i32), Layer, [u8; 256], [i16; 256], [u8; 256])>,
    mut image: Vec<u8>,
    prev_anchor: Option<(f64, f64, f32, bool)>,
    dirty: Option<(i32, i32, i32, i32)>,
    view: crate::minimap::View,
    layer: Layer,
) -> (Vec<u8>, (f64, f64, f32, bool)) {
    let mut tiles: TileStore = TileStore::default();
    for (key, layer, color, height, depth) in snapshot {
        tiles.insert(
            tile_key(key, layer),
            OwnTile {
                color,
                height,
                depth,
                revision: 0,
                scanned: Instant::now(),
            },
        );
    }
    let (r, f) = fork_view_axes(&view);
    let bpp = f64::from(view.blocks_per_pixel);
    let size = FORK_SIZE as i32;
    let texels = FORK_SIZE * FORK_SIZE;
    let mut anchor = (view.x, view.z, view.blocks_per_pixel, view.rotate);
    let mut rects: Vec<(i32, i32, i32, i32)> = Vec::new();
    let shift = prev_anchor.and_then(|(ax, az, abpp, arot)| {
        if arot || view.rotate || abpp != view.blocks_per_pixel {
            return None;
        }
        let sx = ((view.x - ax) / bpp).round() as i32;
        let sy = ((view.z - az) / bpp).round() as i32;
        if sx.abs() >= size || sy.abs() >= size {
            return None;
        }
        Some((sx, sy, ax, az))
    });
    let dirty_rect = dirty.map(|(x0, z0, x1, z1)| {
        let half = FORK_SIZE as f64 / 2.0;
        let i0 = (((f64::from(x0 * 16) - view.x) / bpp) + half).floor() as i32;
        let i1 = (((f64::from(x1 * 16 + 15) - view.x) / bpp) + half).ceil() as i32;
        let j0 = (((f64::from(z0 * 16) - view.z) / bpp) + half).floor() as i32;
        let j1 = (((f64::from(z1 * 16 + 15) - view.z) / bpp) + half).ceil() as i32;
        (
            i0.clamp(0, size),
            j0.clamp(0, size),
            i1.clamp(0, size),
            j1.clamp(0, size),
        )
    });
    if let Some((sx, sy, ax, az)) = shift.filter(|_| image.len() == texels * 4) {
        // Shift the previous image by whole texels, then redraw only
        // what panning exposed. North-up: texel rows run +Z, so a view
        // centre moving +Z shifts content up by sy rows.
        let old = std::mem::take(&mut image);
        image.resize(texels * 4, 0);
        for px in image.chunks_exact_mut(4) {
            px.copy_from_slice(&UNKNOWN);
        }
        // The centre moved +sx texels, so a fixed world point sits sx
        // texels lower: new[u] = old[u + sx] (likewise rows). Getting
        // this backwards shifts content against the markers and tears
        // the map into strips on every pan.
        let (du0, su0) = if sx > 0 { (0, sx) } else { (-sx, 0) };
        let width = (size - sx.abs()) as usize;
        for v in 0..size {
            let sv = v + sy;
            if !(0..size).contains(&sv) {
                continue;
            }
            let src = (sv as usize * FORK_SIZE + su0 as usize) * 4;
            let dst = (v as usize * FORK_SIZE + du0 as usize) * 4;
            image[dst..dst + width * 4].copy_from_slice(&old[src..src + width * 4]);
        }
        anchor = (
            ax + f64::from(sx) * bpp,
            az + f64::from(sy) * bpp,
            view.blocks_per_pixel,
            view.rotate,
        );
        if sx > 0 {
            rects.push((size - sx, 0, size, size));
        } else if sx < 0 {
            rects.push((0, 0, -sx, size));
        }
        if sy > 0 {
            rects.push((0, size - sy, size, size));
        } else if sy < 0 {
            rects.push((0, 0, size, -sy));
        }
    } else {
        image.resize(texels * 4, 0);
        rects.push((0, 0, size, size));
    }
    if let Some(rect) = dirty_rect.filter(|rect| rect.2 > rect.0 && rect.3 > rect.1) {
        rects.push(rect);
    }
    compose_with_tiles(&tiles, &mut image, view, r, f, bpp, &rects, layer);
    let mut scratch_a = Vec::new();
    let mut scratch_b = Vec::new();
    feather_edges(&mut image, &mut scratch_a, &mut scratch_b);
    (image, anchor)
}

/// Soften the boundary between mapped and unexplored texels by blurring only
/// the alpha channel. Terrain colours stay crisp; the explored region
/// dissolves into the dark map rather than ending on a rectangle.
fn feather_edges(image: &mut [u8], alpha: &mut Vec<u8>, blurred: &mut Vec<u8>) {
    let texels = FORK_SIZE * FORK_SIZE;
    alpha.resize(texels, 0);
    blurred.resize(texels, 0);
    let mut unknown = 0usize;
    for (i, px) in image.chunks_exact(4).enumerate() {
        let a = if px[3] == 0 { 0 } else { 255 };
        if a == 0 {
            unknown += 1;
        }
        alpha[i] = a;
    }
    // Nothing to dissolve when the view is fully mapped or fully unknown;
    // that is the common case once the neighbourhood has been scanned.
    if unknown == 0 || unknown == texels {
        return;
    }
    // Division by the kernel diameter per texel dominated the blur; the sum
    // range is tiny, so build the averages once and look them up.
    let diameter = (EDGE_FADE * 2 + 1) as u32;
    let mut average = [0u8; 255 * (EDGE_FADE * 2 + 1) + 1];
    for (sum, slot) in average.iter_mut().enumerate() {
        *slot = (sum as u32 / diameter) as u8;
    }
    blur_alpha(alpha, blurred, 1, &average);
    blur_alpha(blurred, alpha, FORK_SIZE, &average);
    for (i, px) in image.chunks_exact_mut(4).enumerate() {
        if alpha[i] < px[3] {
            px[3] = alpha[i];
        }
    }
}
/// One separable box-blur pass over `src` along `stride` (1 for a row, `FORK_SIZE`
/// for a column), clamping to the nearest texel at the borders so a mapped
/// region that reaches the screen edge does not fade there.
fn blur_alpha(src: &[u8], dst: &mut [u8], stride: usize, average: &[u8]) {
    let radius = EDGE_FADE as isize;
    let last = FORK_SIZE as isize - 1;
    let clamp = |i: isize| i.clamp(0, last) as usize;
    for line in 0..FORK_SIZE {
        let offset = if stride == 1 { line * FORK_SIZE } else { line };
        let mut sum = 0u32;
        for i in -radius..=radius {
            sum += u32::from(src[offset + clamp(i) * stride]);
        }
        for x in 0..FORK_SIZE {
            dst[offset + x * stride] = average[sum as usize];
            let x = x as isize;
            let remove = src[offset + clamp(x - radius) * stride];
            let add = src[offset + clamp(x + radius + 1) * stride];
            sum = sum - u32::from(remove) + u32::from(add);
        }
    }
}
/// Compose the given texel rects (x0, y0, x1, y1, exclusive) of `image`
/// from `tiles`, choosing the path by blocks-per-pixel as `compose` does.
fn compose_with_tiles(
    tiles: &TileStore,
    image: &mut [u8],
    view: crate::minimap::View,
    r: [f64; 2],
    f: [f64; 2],
    bpp: f64,
    rects: &[(i32, i32, i32, i32)],
    layer: Layer,
) {
    if (0.55..=1.4).contains(&bpp) {
        compose_direct(tiles, image, view, r, f, bpp, rects, layer);
    } else if bpp < 0.55 {
        compose_smooth(tiles, image, view, r, f, bpp, rects, layer);
    } else {
        compose_coarse(tiles, image, view, r, f, bpp, rects, layer);
    }
}

/// One block per texel: shade each texel's own column, no blending. Used at
/// the default zoom, where bilinear sampling only costs four lookups and a
/// buffer for a result that is a block colour either way.
fn compose_direct(
    tiles: &TileStore,
    image: &mut [u8],
    view: crate::minimap::View,
    r: [f64; 2],
    f: [f64; 2],
    bpp: f64,
    rects: &[(i32, i32, i32, i32)],
    layer: Layer,
) {
    let half = FORK_SIZE as f64 / 2.0;
    let table = shade_table();
    // One-tile cache, misses included: a cold map's unknown chunks repeat
    // the same key for sixteen texels, and re-hashing each was a large part
    // of the first compose. The north neighbour usually lives in this same
    // tile, so it is read by index instead of a second lookup.
    let mut cur_key = (i32::MIN, i32::MIN);
    let mut cur_tile: Option<&OwnTile> = None;
    // Step the world position texel by texel instead of recomputing both
    // axes with multiplies per texel; at a million texels that was the hot
    // loop of every recompose during a pan or zoom.
    let step_x = bpp * r[0];
    let step_z = bpp * r[1];
    let row_step_x = -bpp * f[0];
    let row_step_z = -bpp * f[1];
    for &(rx0, ry0, rx1, ry1) in rects {
    let mut row_wx = view.x + bpp * ((rx0 as f64 + 0.5 - half) * r[0] - (ry0 as f64 + 0.5 - half) * f[0]);
    let mut row_wz = view.z + bpp * ((rx0 as f64 + 0.5 - half) * r[1] - (ry0 as f64 + 0.5 - half) * f[1]);
    for j in ry0..ry1 {
        let v = j as f64 + 0.5 - half;
        let row = j as usize * FORK_SIZE;
        let (mut wx, mut wz) = (row_wx, row_wz);
        let mut u = rx0 as f64 + 0.5 - half;
        for i in rx0..rx1 {
            let o = (row + i as usize) * 4;
            if view.round && (u * u + v * v).sqrt() > half {
                image[o..o + 4].copy_from_slice(&UNKNOWN);
                wx += step_x;
                wz += step_z;
                u += 1.0;
                continue;
            }
            let x = wx.floor() as i32;
            let z = wz.floor() as i32;
            wx += step_x;
            wz += step_z;
            u += 1.0;
            let key = (x >> 4, z >> 4);
            if key != cur_key {
                cur_key = key;
                cur_tile = tile_at(tiles, key, layer);
            }
            let Some(tile) = cur_tile else {
                image[o..o + 4].copy_from_slice(&UNKNOWN);
                continue;
            };
            let idx = ((z & 15) * 16 + (x & 15)) as usize;
            let (color, height, depth) = (tile.color[idx], tile.height[idx], tile.depth[idx]);
            let base = color & !WALL;
            if base == 0 {
                image[o..o + 4].copy_from_slice(&UNKNOWN);
                continue;
            }
            let north = if base == WATER || base == LAVA || color & WALL != 0 {
                height
            } else if z & 15 != 0 {
                tile.height[idx - 16]
            } else {
                tile_at(tiles, (x >> 4, (z - 1) >> 4), layer)
                    .map_or(height, |t| t.height[(((z - 1) & 15) * 16 + (x & 15)) as usize])
            };
            let west = if base == WATER || base == LAVA || color & WALL != 0 {
                height
            } else if x & 15 != 0 {
                tile.height[idx - 1]
            } else {
                tile_at(tiles, ((x - 1) >> 4, z >> 4), layer)
                    .map_or(height, |t| t.height[((z & 15) * 16 + ((x - 1) & 15)) as usize])
            };
            let rgb = table[usize::from(base) * SHADE_BUCKETS
                + shade_bucket(color, base, height, north, west, depth)];
            image[o..o + 4].copy_from_slice(&[rgb[0], rgb[1], rgb[2], 255]);
        }
        row_wx += row_step_x;
        row_wz += row_step_z;
    }
    }
}

/// The view's block rectangle, with one block of margin on each side for the
/// north-facing slope lookup.
fn visible_blocks(view: crate::minimap::View, r: [f64; 2], f: [f64; 2], bpp: f64) -> (i32, i32, i32, i32) {
    let half = FORK_SIZE as f64 / 2.0;
    let (mut min_x, mut max_x) = (f64::INFINITY, f64::NEG_INFINITY);
    let (mut min_z, mut max_z) = (f64::INFINITY, f64::NEG_INFINITY);
    for (u, v) in [
        (-half, -half),
        (half, -half),
        (-half, half),
        (half, half),
    ] {
        let wx = view.x + bpp * (u * r[0] - v * f[0]);
        let wz = view.z + bpp * (u * r[1] - v * f[1]);
        min_x = min_x.min(wx);
        max_x = max_x.max(wx);
        min_z = min_z.min(wz);
        max_z = max_z.max(wz);
    }
    (
        min_x.floor() as i32 - 1,
        max_x.floor() as i32 + 1,
        min_z.floor() as i32 - 1,
        max_z.floor() as i32 + 1,
    )
}

/// Zoomed-in compose: colour comes from the texel's own block (nearest), so
/// boundaries stay crisp instead of melting one block wide, while shading is
/// continuous — the heightfield is bilinearly interpolated and its north
/// derivative drives the slope factor per texel. Hillsides therefore grade
/// smoothly instead of three flat bands, and height steps (canopy edges,
/// cliffs) pick up a bright/dark rim. Neighbours of a different kind (land,
/// water, lava, wall) are excluded from the value taps, so shorelines stay
/// crisp instead of bleeding into each other.
fn compose_smooth(
    tiles: &TileStore,
    image: &mut [u8],
    view: crate::minimap::View,
    r: [f64; 2],
    f: [f64; 2],
    bpp: f64,
    rects: &[(i32, i32, i32, i32)],
    layer: Layer,
) {
    let (x0, x1, z0, z1) = visible_blocks(view, r, f, bpp);
    let cols = (x1 - x0 + 1).max(1) as usize;
    let rows = (z1 - z0 + 1).max(1) as usize;
    // One entry per visible block: [base colour id, kind, value lo, value hi]
    // where value is the column height for land/wall and the depth for
    // fluids — the shading inputs, kept per block so the texel loop can
    // interpolate them. kind 255 = unknown (no tile / air column).
    let mut buf = vec![0u8; cols * rows * 4];
    for p in buf.chunks_exact_mut(4) {
        p[1] = 255;
    }

    let mut cur_key = (i32::MIN, i32::MIN);
    let mut cur_tile: Option<&OwnTile> = None;
    for z in z0..=z1 {
        for x in x0..=x1 {
            let key = (x >> 4, z >> 4);
            if key != cur_key {
                cur_key = key;
                cur_tile = tile_at(tiles, key, layer);
            }
            let Some(tile) = cur_tile else {
                continue;
            };
            let idx = ((z & 15) * 16 + (x & 15)) as usize;
            let (color, height, depth) = (tile.color[idx], tile.height[idx], tile.depth[idx]);
            let base = color & !WALL;
            if base == 0 {
                continue;
            }
            let value = if base == WATER || base == LAVA {
                i16::from(depth)
            } else {
                height
            };
            let o = (((z - z0) as usize) * cols + (x - x0) as usize) * 4;
            buf[o] = base;
            buf[o + 1] = kind(color, base);
            buf[o + 2] = (value & 0xff) as u8;
            buf[o + 3] = (value >> 8) as u8;
        }
    }

    // Integer block sample: (base id, kind, value); None outside the buffer
    // or unknown. `value_of` falls back to the centre block's value for
    // taps that are missing or of another kind.
    let sample = |x: i32, z: i32| -> Option<(u8, u8, i16)> {
        if x < x0 || x > x1 || z < z0 || z > z1 {
            return None;
        }
        let o = (((z - z0) as usize) * cols + (x - x0) as usize) * 4;
        let p = &buf[o..o + 4];
        (p[1] != 255).then_some((p[0], p[1], i16::from_le_bytes([p[2], p[3]])))
    };
    let value_of = |x: i32, z: i32, want_kind: u8, fallback: i16| -> i16 {
        match sample(x, z) {
            Some((_, k, v)) if k == want_kind => v,
            _ => fallback,
        }
    };

    let half = FORK_SIZE as f64 / 2.0;
    // Step the world position texel by texel instead of recomputing both
    // axes with multiplies per texel, as in compose_direct.
    let step_x = bpp * r[0];
    let step_z = bpp * r[1];
    let row_step_x = -bpp * f[0];
    let row_step_z = -bpp * f[1];
    for &(rx0, ry0, rx1, ry1) in rects {
    let mut row_wx = view.x + bpp * ((rx0 as f64 + 0.5 - half) * r[0] - (ry0 as f64 + 0.5 - half) * f[0]);
    let mut row_wz = view.z + bpp * ((rx0 as f64 + 0.5 - half) * r[1] - (ry0 as f64 + 0.5 - half) * f[1]);
    for j in ry0..ry1 {
        let v = j as f64 + 0.5 - half;
        let (mut wx, mut wz) = (row_wx, row_wz);
        let mut u = rx0 as f64 + 0.5 - half;
        for i in rx0..rx1 {
            let o = (j as usize * FORK_SIZE + i as usize) * 4;
            if view.round && (u * u + v * v).sqrt() > half {
                image[o..o + 4].copy_from_slice(&UNKNOWN);
                wx += step_x;
                wz += step_z;
                u += 1.0;
                continue;
            }
            let bx = wx.floor() as i32;
            let bz = wz.floor() as i32;
            let fx = (wx - f64::from(bx)) as f32;
            let fz = (wz - f64::from(bz)) as f32;
            wx += step_x;
            wz += step_z;
            u += 1.0;
            let Some((base, ckind, centre_value)) = sample(bx, bz) else {
                image[o..o + 4].copy_from_slice(&UNKNOWN);
                continue;
            };
            // Bilinear value (height, or depth for fluids) at this texel
            // from kind-matching taps only.
            let v00 = value_of(bx, bz, ckind, centre_value) as f32;
            let v10 = value_of(bx + 1, bz, ckind, centre_value) as f32;
            let v01 = value_of(bx, bz + 1, ckind, centre_value) as f32;
            let v11 = value_of(bx + 1, bz + 1, ckind, centre_value) as f32;
            let value = v00 * (1.0 - fx) * (1.0 - fz) + v10 * fx * (1.0 - fz)
                + v01 * (1.0 - fx) * fz + v11 * fx * fz;
            let factor = if ckind == KIND_WATER {
                1.0 - 0.28 * (value / 12.0).clamp(0.0, 1.0)
            } else if ckind == KIND_LAVA {
                1.0 - 0.12 * (value / 8.0).clamp(0.0, 1.0)
            } else if ckind == KIND_WALL {
                135.0 / 255.0
            } else {
                // NW hillshade: north and west neighbour rows at the
                // same fractional texel position, averaged into one
                // slope input against a NW sun (the bucket-table twin
                // uses the same ramp over sign combinations). Slopes
                // falling to the NW catch a sunlit ridge past 1.0;
                // slopes rising to the NW fall into shade.
                let n0 = value_of(bx, bz - 1, ckind, centre_value) as f32;
                let n1 = value_of(bx + 1, bz - 1, ckind, centre_value) as f32;
                let north = n0 * (1.0 - fx) + n1 * fx;
                let w0 = value_of(bx - 1, bz, ckind, centre_value) as f32;
                let w1 = value_of(bx - 1, bz + 1, ckind, centre_value) as f32;
                let west = w0 * (1.0 - fz) + w1 * fz;
                let diff = ((value - north) * 0.8 + (value - west) * 0.8) * 0.5;
                let t = ((diff + 0.6) / 1.2).clamp(0.0, 1.0);
                0.68 + 0.42 * t
            };
            // Water grades teal -> deep slate-navy by depth instead of
            // darkening vanilla's neon blue (see `shade_table`).
            let (cr, cg, cb) = if ckind == KIND_WATER {
                let t = (value / 12.0).clamp(0.0, 1.0);
                let lerp = |hi: f32, lo: f32| hi + (lo - hi) * t;
                (lerp(48.0, 18.0), lerp(106.0, 42.0), lerp(154.0, 66.0))
            } else {
                let col = crate::blocks::MAP_COLORS.get(usize::from(base)).copied().unwrap_or(0);
                (
                    (col >> 16 & 255) as f32 * factor,
                    (col >> 8 & 255) as f32 * factor,
                    (col & 255) as f32 * factor,
                )
            };
            image[o..o + 4].copy_from_slice(&[
                cr.clamp(0.0, 255.0) as u8,
                cg.clamp(0.0, 255.0) as u8,
                cb.clamp(0.0, 255.0) as u8,
                255,
            ]);
        }
        row_wx += row_step_x;
        row_wz += row_step_z;
    }
    }
}
/// Zoomed-out compose: each texel averages a 2x2 footprint of blocks.
fn compose_coarse(
    tiles: &TileStore,
    image: &mut [u8],
    view: crate::minimap::View,
    r: [f64; 2],
    f: [f64; 2],
    bpp: f64,
    rects: &[(i32, i32, i32, i32)],
    layer: Layer,
) {
    let half = FORK_SIZE as f64 / 2.0;
    let table = shade_table();
    // One-tile cache, misses included: a cold map's unknown chunks repeat
    // the same key for sixteen texels, and re-hashing each was a large part
    // of the first compose. The north neighbour usually lives in this same
    // tile, so it is read by index instead of a second lookup.
    let mut cur_key = (i32::MIN, i32::MIN);
    let mut cur_tile: Option<&OwnTile> = None;
    // Four taps smooth the block mosaic at a marginal zoom-out, but beyond
    // two blocks per texel they mostly cost time. One tap keeps the map
    // responsive while panning at the default zoom.
    let samples = if bpp > 1.5 { 1usize } else { 2usize };
    let inv = 1.0 / samples as f64;
    let step_x = bpp * r[0];
    let step_z = bpp * r[1];
    let row_step_x = -bpp * f[0];
    let row_step_z = -bpp * f[1];
    for &(rx0, ry0, rx1, ry1) in rects {
    let mut row_wx = view.x + bpp * ((rx0 as f64 + 0.5 - half) * r[0] - (ry0 as f64 + 0.5 - half) * f[0]);
    let mut row_wz = view.z + bpp * ((rx0 as f64 + 0.5 - half) * r[1] - (ry0 as f64 + 0.5 - half) * f[1]);
    for j in ry0..ry1 {
        let v = j as f64 + 0.5 - half;
        let (mut wx, mut wz) = (row_wx, row_wz);
        let mut u = rx0 as f64 + 0.5 - half;
        for i in rx0..rx1 {
            let o = (j as usize * FORK_SIZE + i as usize) * 4;
            if view.round && (u * u + v * v).sqrt() > half {
                image[o..o + 4].copy_from_slice(&UNKNOWN);
                wx += step_x;
                wz += step_z;
                u += 1.0;
                continue;
            }
            let (texel_wx, texel_wz) = (wx, wz);
            wx += step_x;
            wz += step_z;
            u += 1.0;
            let mut sum = [0.0f64; 3];
            let mut count = 0u32;
            for sy in 0..samples {
                for sx in 0..samples {
                    let ox = (sx as f64 + 0.5) * inv - 0.5;
                    let oz = (sy as f64 + 0.5) * inv - 0.5;
                    let x = (texel_wx + ox * bpp).floor() as i32;
                    let z = (texel_wz + oz * bpp).floor() as i32;
                    let key = (x >> 4, z >> 4);
                    if key != cur_key {
                        cur_key = key;
                        cur_tile = tile_at(tiles, key, layer);
                    }
                    let Some(tile) = cur_tile else {
                        continue;
                    };
                    let idx = ((z & 15) * 16 + (x & 15)) as usize;
                    let (color, height, depth) =
                        (tile.color[idx], tile.height[idx], tile.depth[idx]);
                    let base = color & !WALL;
                    if base == 0 {
                        continue;
                    }
                    // Water, lava and wall shading do not read the north
                    // or west slopes, so skip the extra tile lookups.
                    let north = if base == WATER || base == LAVA || color & WALL != 0 {
                        height
                    } else if z & 15 != 0 {
                        tile.height[idx - 16]
                    } else {
                        tile_at(tiles, (x >> 4, (z - 1) >> 4), layer).map_or(height, |t| {
                            t.height[(((z - 1) & 15) * 16 + (x & 15)) as usize]
                        })
                    };
                    let west = if base == WATER || base == LAVA || color & WALL != 0 {
                        height
                    } else if x & 15 != 0 {
                        tile.height[idx - 1]
                    } else {
                        tile_at(tiles, ((x - 1) >> 4, z >> 4), layer).map_or(height, |t| {
                            t.height[((z & 15) * 16 + ((x - 1) & 15)) as usize]
                        })
                    };
                    let rgb = table[usize::from(base) * SHADE_BUCKETS
                        + shade_bucket(color, base, height, north, west, depth)];
                    for k in 0..3 {
                        sum[k] += f64::from(rgb[k]);
                    }
                    count += 1;
                }
            }
            if count == 0 {
                image[o..o + 4].copy_from_slice(&UNKNOWN);
                continue;
            }
            let alpha = (count as f32 / (samples * samples) as f32 * 255.0).round() as u8;
            let n = f64::from(count);
            image[o..o + 4].copy_from_slice(&[
                (sum[0] / n).round() as u8,
                (sum[1] / n).round() as u8,
                (sum[2] / n).round() as u8,
                alpha,
            ]);
        }
        row_wx += row_step_x;
        row_wz += row_step_z;
    }
    }
}

/// Chunk offsets at Chebyshev distance `ring`.
fn ring_offsets(ring: i32) -> impl Iterator<Item = (i32, i32)> {
    (-ring..=ring).flat_map(move |dz| {
        (-ring..=ring)
            .filter(move |&dx| dx.abs() == ring || dz.abs() == ring)
            .map(move |dx| (dx, dz))
    })
}


/// Box-downscale the `FORK_SIZE` fork image into the upstream
/// `MINIMAP_SPRITE` atlas slot (`UPLOAD_SIZE` texels; see the const note).
/// Runs on the compose worker, off the render thread.
fn downscale_to_slot(image: &[u8]) -> Vec<u8> {
    let to = UPLOAD_SIZE;
    if image.len() != FORK_SIZE * FORK_SIZE * 4 {
        return Vec::new();
    }
    let mut out = vec![0u8; to * to * 4];
    for ty in 0..to {
        let y0 = ty * FORK_SIZE / to;
        let y1 = ((ty + 1) * FORK_SIZE / to).max(y0 + 1);
        for tx in 0..to {
            let x0 = tx * FORK_SIZE / to;
            let x1 = ((tx + 1) * FORK_SIZE / to).max(x0 + 1);
            // Premultiplied-alpha average: a transparent texel's rgb is
            // meaningless, so weight rgb by alpha and un-premultiply by
            // the average alpha (straight averaging halos dark fringes).
            let mut sum = [0f32; 4];
            for y in y0..y1 {
                for x in x0..x1 {
                    let o = (y * FORK_SIZE + x) * 4;
                    let a = f32::from(image[o + 3]);
                    for c in 0..3 {
                        sum[c] += f32::from(image[o + c]) * a;
                    }
                    sum[3] += a;
                }
            }
            let n = ((x1 - x0) * (y1 - y0)) as f32;
            let avg_a = sum[3] / n;
            let o = (ty * to + tx) * 4;
            for c in 0..3 {
                out[o + c] = if avg_a > 0.0 {
                    ((sum[c] / n) / avg_a).round().clamp(0.0, 255.0) as u8
                } else {
                    0
                };
            }
            out[o + 3] = avg_a.round().clamp(0.0, 255.0) as u8;
        }
    }
    out
}

/// Slice the `FORK_SIZE` fork image into `MAP_TILES` exact 128x128 tile
/// buffers (row-major: tile `ty * MAP_TILE_COLS + tx` is the texels at
/// `(tx * UPLOAD_SIZE, ty * UPLOAD_SIZE)`), for the upstream map slots
/// the full-screen map draws. Exact copies, no filtering. Runs on the
/// compose worker, off the render thread.
fn tile_image(image: &[u8]) -> Vec<Vec<u8>> {
    if image.len() != FORK_SIZE * FORK_SIZE * 4 {
        return vec![Vec::new(); MAP_TILES];
    }
    let mut tiles = Vec::with_capacity(MAP_TILES);
    for ty in 0..MAP_TILE_COLS {
        for tx in 0..MAP_TILE_COLS {
            let mut tile = vec![0u8; UPLOAD_SIZE * UPLOAD_SIZE * 4];
            for row in 0..UPLOAD_SIZE {
                let s = ((ty * UPLOAD_SIZE + row) * FORK_SIZE + tx * UPLOAD_SIZE) * 4;
                let d = row * UPLOAD_SIZE * 4;
                tile[d..d + UPLOAD_SIZE * 4].copy_from_slice(&image[s..s + UPLOAD_SIZE * 4]);
            }
            tiles.push(tile);
        }
    }
    tiles
}
/// The full-screen map: its tiles, where it looks, and its eased zoom.
pub(super) struct MapView {
    minimap: ForkMinimap,
    /// The `world_key` (world + dimension) this view belongs to. Keying by
    /// dimension alone reused one world's tiles in another world that
    /// shares the dimension (leaving a server for singleplayer overworld).
    world: String,
    /// Blocks per texel: the target, and where the ease has got to.
    zoom: f32,
    pub(super) zoom_now: f32,
    /// Where the map looks, in world blocks. Dragging detaches it from the
    /// player; the recenter button puts follow mode back.
    pub(super) center_x: f64,
    pub(super) center_z: f64,
    pub(super) follow: bool,
    last: Option<std::time::Instant>,
    /// A compose running on a worker thread: its result swaps into
    /// `minimap.image` when it lands. Composing on the render thread cost
    /// a ~34 ms hitch every recompose; the worker never stalls a frame.
    pending: Option<
        std::sync::mpsc::Receiver<(Vec<u8>, Vec<Vec<u8>>, Vec<u8>, (f64, f64, f32, bool))>,
    >,
    last_request: Option<std::time::Instant>,
    /// When the tiles were last refreshed, and the view they were refreshed
    /// for. A still map does not need to rescan chunks every frame.
    last_update: Option<std::time::Instant>,
    update_at: (f64, f64, f32),
    /// Explored-tile memory: the tile version the persisted file holds,
    /// when it was last written, and when travelling (map closed) last
    /// scanned. Version, not tile count: at the cap the count stays fixed
    /// while tiles churn, which froze saves entirely.
    saved_version: u64,
    last_save: Option<std::time::Instant>,
    last_explore: Option<std::time::Instant>,
    /// Chunk + layer the last background explore scan actually ran
    /// for: a settled scan in the same chunk on the same layer has
    /// nothing new to find, so the 400ms tick can skip the walk.
    last_explore_at: Option<((i32, i32), Layer)>,
    /// Display layer chosen with the slider; `None` follows the player.
    /// Runtime only: the persisted on/off is `Settings::map_follow_layer`,
    /// and dragging the slider turns that off (see `effective_layer`).
    layer_manual: Option<Layer>,
    /// The layer slider is grabbed (press started on it): drags then move
    /// the slider instead of panning. Set/cleared by the click/drag/release
    /// hooks below.
    layer_drag: bool,
    /// Last player-derived scan layer (what follow displays), refreshed by
    /// `map_frame`/`map_explore` through `scan_layer_of`.
    scan_layer: Layer,
    /// Distinct layers in the tile store, deepest first (`Surface` last),
    /// refreshed when the tile version moves: the slider's stops.
    available_layers: Vec<Layer>,
    available_version: Option<u64>,
    /// Calls since the stop list was last rebuilt. The version compare above
    /// can miss a change (a caller bumping `version` while the list stayed
    /// empty), so the list is also rebuilt every `LAYER_REFRESH_FRAMES`
    /// calls and can never stay stale for long.
    available_ticks: u32,
    /// The layer the current image/anchor were composed for. A mismatch
    /// with `effective_layer` forces a full recompose (no pan-shift reuse
    /// of the old layer's texels).
    composed_layer: Option<Layer>,
}

impl MapView {
    fn new(world: &str, x: f64, z: f64) -> Self {
        Self {
            minimap: ForkMinimap::default(),
            world: world.to_owned(),
            zoom: MAP_ZOOM_START,
            zoom_now: MAP_ZOOM_START,
            center_x: x,
            center_z: z,
            follow: true,
            last: None,
            pending: None,
            last_request: None,
            last_update: None,
            update_at: (f64::NAN, f64::NAN, f32::NAN),
            saved_version: 0,
            last_save: None,
            last_explore: None,
            last_explore_at: None,
            layer_manual: None,
            layer_drag: false,
            scan_layer: Layer::Surface,
            available_layers: Vec::new(),
            available_version: None,
            available_ticks: 0,
            composed_layer: None,
        }
    }

    /// The layer the full-screen map displays now. Follow on with nothing
    /// chosen by hand: the player's current scan layer, exactly. Otherwise
    /// the hand-chosen layer, snapped to the closest stored one when its
    /// tiles are gone (evicted), and the scan layer when nothing is stored
    /// yet or follow was just switched off with no choice made.
    fn effective_layer(&self, follow_enabled: bool) -> Layer {
        if follow_enabled && self.layer_manual.is_none() {
            return self.scan_layer;
        }
        match self.layer_manual {
            Some(manual) => {
                closest_layer(&self.available_layers, manual).unwrap_or(self.scan_layer)
            }
            None => self.scan_layer,
        }
    }

    /// Refresh the slider's stop list when the tile store changed, and at
    /// least every `LAYER_REFRESH_FRAMES` calls besides: a version that never
    /// moved (a store that fails to bump it) must not leave the stops empty.
    fn refresh_available_layers(&mut self) {
        self.available_ticks = self.available_ticks.wrapping_add(1);
        let version = self.minimap.tile_version();
        if self.available_version != Some(version) || self.available_ticks >= LAYER_REFRESH_FRAMES {
            self.available_layers = self.minimap.available_layers();
            self.available_version = Some(version);
            self.available_ticks = 0;
        }
    }

    /// The slider stop under `mouse_x` within `slider` (clamped to the
    /// track ends, so a drag can run past the chip). `None` with fewer than
    /// two stored layers: a single stop has nothing to choose between, so
    /// the slider still draws (visible and labelled) but dragging is a no-op.
    fn slider_layer_at(&self, slider: [f32; 4], mouse_x: f32) -> Option<Layer> {
        let stops = self.available_layers.len();
        if stops < 2 {
            return None;
        }
        let travel = (slider[2] - 2.0 * LAYER_SLIDER_PAD).max(1.0);
        let t = ((mouse_x - slider[0] - LAYER_SLIDER_PAD) / travel).clamp(0.0, 1.0);
        let index = (t * (stops - 1) as f32).round() as usize;
        self.available_layers.get(index).copied()
    }

    fn step(&mut self, dt: f32, smooth: bool) {
        self.zoom_now = if smooth {
            ease(self.zoom_now, self.zoom, dt)
        } else {
            self.zoom
        };
    }
}

/// The map is the screen: a square as wide as the display's long side, its
/// overhang cropped. Everything else floats over it.
pub(super) fn map_rect(width: f32, height: f32) -> [f32; 4] {
    let side = width.max(height);
    [
        ((width - side) * 0.5).floor(),
        ((height - side) * 0.5).floor(),
        side,
        side,
    ]
}

/// Where the floating map controls sit. Drawing and clicking share this, so a
/// button can never be painted somewhere other than its hit box.
pub(super) struct MapLayout {
    pub(super) map: [f32; 4],
    pub(super) gear: [f32; 4],
    pub(super) close: [f32; 4],
    /// Compass centre and radius.
    compass: [f32; 2],
    compass_r: f32,
    pub(super) recenter: [f32; 4],
    /// Layer controls, the row left of `recenter`: Follow toggle chip,
    /// slider track chip, and selected-layer label chip. The slider and
    /// label draw whenever at least one layer is stored (see `draw_map`).
    pub(super) layer_follow: [f32; 4],
    pub(super) layer_slider: [f32; 4],
    pub(super) layer_label: [f32; 4],
}

pub(super) fn map_layout(width: f32, height: f32) -> MapLayout {
    let m = 14.0;
    let button = 26.0;
    let gap = 6.0;
    let close = [width - m - button, m, button, button];
    let gear = [close[0] - gap - button, m, button, button];
    let compass_r = 30.0;
    let compass = [
        gear[0] + button + gap * 0.5,
        m + button + 10.0 + compass_r,
    ];
    let recenter = [width - m - 30.0, height - m - 30.0, 30.0, 30.0];
    // The layer row shares the recenter chip's centre line: Follow, then
    // the slider, then its label, reading away from the right edge.
    let row_y = recenter[1] + (recenter[3] - LAYER_ROW_H) * 0.5;
    let layer_label = [
        recenter[0] - gap - LAYER_LABEL_W,
        row_y,
        LAYER_LABEL_W,
        LAYER_ROW_H,
    ];
    let layer_slider = [
        layer_label[0] - gap - LAYER_SLIDER_W,
        row_y,
        LAYER_SLIDER_W,
        LAYER_ROW_H,
    ];
    let layer_follow = [
        layer_slider[0] - gap - LAYER_FOLLOW_W,
        row_y,
        LAYER_FOLLOW_W,
        LAYER_ROW_H,
    ];
    MapLayout {
        map: map_rect(width, height),
        gear,
        close,
        compass,
        compass_r,
        recenter,
        layer_follow,
        layer_slider,
        layer_label,
    }
}

/// A wheel turn zooms about the pointer, so the block under it stays put.
pub(super) fn map_zoom_at(direction: f32, mouse: [f32; 2], rect: [f32; 4]) {
    let scale = if direction > 0.0 { 0.8 } else { 1.25 };
    let side = MAP_SPAN_TEXELS;
    STATE.with_borrow_mut(|st| {
        let Some(map) = st.map.as_mut() else {
            return;
        };
        let next = (map.zoom * scale).clamp(MAP_ZOOM_MIN, MAP_ZOOM_MAX);
        if next == map.zoom {
            return;
        }
        let u = (mouse[0] - rect[0] - rect[2] * 0.5) / rect[2];
        let v = (mouse[1] - rect[1] - rect[3] * 0.5) / rect[3];
        let world_x = map.center_x + f64::from(u * side * map.zoom);
        let world_z = map.center_z + f64::from(v * side * map.zoom);
        map.center_x = world_x - f64::from(u * side * next);
        map.center_z = world_z - f64::from(v * side * next);
        map.follow = false;
        map.zoom = next;
    });
}

/// Put the map back on the player and let it follow again.
pub(super) fn map_recenter() {
    STATE.with_borrow_mut(|st| {
        if let Some(map) = st.map.as_mut() {
            map.follow = true;
            if let Some(at) = st.last_alive {
                map.center_x = at[0];
                map.center_z = at[2];
            }
        }
    });
}

/// Layer-control clicks in the full-screen map: the Follow chip toggles
/// `Settings::map_follow_layer` (persisted via the dirty flag the frame
/// flush saves), and a press on the slider grabs it and jumps to that
/// stop — choosing a layer by hand turns follow off. Returns true when
/// the press was consumed here, so the caller must not pan or open the
/// waypoint form for it. Left button only; right-click stays the map's.
pub(super) fn map_layer_click(width: f32, height: f32, mouse: [f32; 2], button: i32) -> bool {
    if button != 0 {
        return false;
    }
    let layout = map_layout(width, height);
    let on_follow = inside(layout.layer_follow, mouse);
    let on_slider = inside(layout.layer_slider, mouse);
    if !on_follow && !on_slider {
        return false;
    }
    let follow_on = STATE.with_borrow(|st| {
        st.settings
            .as_ref()
            .map_or(true, |settings| settings.map_follow_layer)
    });
    if on_follow {
        STATE.with_borrow_mut(|st| {
            if let Some(map) = st.map.as_mut() {
                map.refresh_available_layers();
                // Switching follow off freezes the layer on screen;
                // switching it on drops the hand choice.
                map.layer_manual = if follow_on {
                    Some(map.effective_layer(true))
                } else {
                    None
                };
                map.layer_drag = false;
            }
            if let Some(settings) = st.settings.as_mut() {
                settings.map_follow_layer = !follow_on;
            }
            st.dirty = true;
        });
        return true;
    }
    let mut grabbed = false;
    STATE.with_borrow_mut(|st| {
        if let Some(map) = st.map.as_mut() {
            map.refresh_available_layers();
            if let Some(chosen) = map.slider_layer_at(layout.layer_slider, mouse[0]) {
                map.layer_manual = Some(chosen);
                map.layer_drag = true;
                grabbed = true;
            }
        }
        if grabbed {
            if let Some(settings) = st.settings.as_mut() {
                settings.map_follow_layer = false;
            }
            st.dirty = true;
        }
    });
    grabbed
}

/// Layer-slider drags: while the slider is grabbed, pointer motion moves
/// the chosen layer (track ends clamp) instead of panning the map.
/// Returns true when the drag belongs to the slider. A grab whose pointer
/// has left the slider's row band is dropped, so a stale grab can never
/// swallow a later pan.
pub(super) fn map_layer_drag(width: f32, height: f32, mouse: [f32; 2]) -> bool {
    let layout = map_layout(width, height);
    let in_band = mouse[1] >= layout.layer_slider[1] - 24.0
        && mouse[1] <= layout.layer_slider[1] + layout.layer_slider[3] + 24.0;
    let mut consumed = false;
    STATE.with_borrow_mut(|st| {
        let Some(map) = st.map.as_mut() else {
            return;
        };
        if !map.layer_drag {
            return;
        }
        if !in_band {
            map.layer_drag = false;
            return;
        }
        map.refresh_available_layers();
        if let Some(chosen) = map.slider_layer_at(layout.layer_slider, mouse[0]) {
            map.layer_manual = Some(chosen);
        }
        consumed = true;
        if let Some(settings) = st.settings.as_mut() {
            settings.map_follow_layer = false;
        }
        st.dirty = true;
    });
    consumed
}

/// End a slider grab. The choice made while dragging is already persisted
/// through the dirty flag; this only releases the pan for the next drag.
pub(super) fn map_layer_release() {
    STATE.with_borrow_mut(|st| {
        if let Some(map) = st.map.as_mut() {
            map.layer_drag = false;
        }
    });
}

/// Explored-terrain memory, Lunar-style: scanned tiles persist per
/// world+dimension under the mod data dir, so terrain explored in an
/// earlier session is still on the map after a relaunch and everything
/// never loaded stays dark.
///
/// Record layout, both versions: magic, u32 count, then per tile chunk x/z,
/// layer tag + head, colour[256], height[256] i16, depth[256] — 1035 bytes.
///
/// Both versions tag each record with the layer its tile was scanned at, and
/// a record's colours are that layer's: `Below(head)` holds a cave scan taken
/// at `head`, so restoring it as `Surface` would paint cave colours into the
/// surface view. What v1 lacks is per-layer *history* — one tile per chunk,
/// so a cave scan overwrote the surface tile it replaced — not the tag. v2
/// stores one record per chunk *per layer*, so cave and surface tiles both
/// survive a relaunch. Either way the tag is read as-is, never assumed.
const MAP_MAGIC_V1: &[u8; 8] = b"RLMAP1\0\0";
const MAP_MAGIC_V2: &[u8; 8] = b"RLMAP2\0\0";
const MAP_HEADER: usize = 12;
const MAP_RECORD: usize = 4 + 4 + 1 + 2 + 256 + 512 + 256;

fn map_path_for(game: &crate::game::Game<'_>, key: &str) -> std::path::PathBuf {
    game.native_data_dir(ID)
        .join("mapdata")
        .join(format!("{key}.bin"))
}

fn map_data_path(game: &crate::game::Game<'_>) -> std::path::PathBuf {
    map_path_for(game, &world_key(game))
}

fn load_map_tiles(game: &crate::game::Game<'_>, map: &mut MapView) {
    let path = map_data_path(game);
    let Ok(bytes) = std::fs::read(&path) else {
        return;
    };
    // A file that fails to parse is moved aside once, so the next save
    // overwriting it never silently destroys the only copy of a history.
    let aside = |path: &std::path::Path| {
        let _ = std::fs::rename(path, path.with_extension("bin.bad"));
    };
    if bytes.len() < MAP_HEADER {
        aside(&path);
        return;
    }
    let magic: [u8; 8] = bytes[..8].try_into().unwrap();
    if magic != *MAP_MAGIC_V1 && magic != *MAP_MAGIC_V2 {
        aside(&path);
        return;
    }
    let count = u32::from_le_bytes(bytes[8..12].try_into().unwrap()) as usize;
    // Restore what the file actually holds, never all-or-nothing: an
    // over-cap header or torn tail used to discard the whole history.
    let available = (bytes.len() - MAP_HEADER) / MAP_RECORD;
    let n = count.min(available);
    if n < count {
        aside(&path);
    }
    for i in 0..n {
        let at = MAP_HEADER + i * MAP_RECORD;
        let rec = &bytes[at..at + MAP_RECORD];
        let key = (
            i32::from_le_bytes(rec[0..4].try_into().unwrap()),
            i32::from_le_bytes(rec[4..8].try_into().unwrap()),
        );
        // Both versions tag a record with the layer its tile was scanned at,
        // and its colours are that layer's, so the tag is read as-is.
        let layer = if rec[8] == 1 {
            Layer::Below(i16::from_le_bytes(rec[9..11].try_into().unwrap()) as i32)
        } else {
            Layer::Surface
        };
        let mut color = [0u8; 256];
        color.copy_from_slice(&rec[11..267]);
        let mut height = [0i16; 256];
        for (slot, pair) in height.iter_mut().zip(rec[267..779].chunks_exact(2)) {
            *slot = i16::from_le_bytes(pair.try_into().unwrap());
        }
        let mut depth = [0u8; 256];
        depth.copy_from_slice(&rec[779..1035]);
        map.minimap.restore_tile(key, layer, color, height, depth);
    }
    map.saved_version = map.minimap.tile_version();
    map.last_save = Some(std::time::Instant::now());
}

fn save_map_tiles(game: &crate::game::Game<'_>, map: &mut MapView) {
    // Belt guard mirroring `maybe_save_map`: never clone the whole
    // tile store for a snapshot if nothing changed since the file
    // was written (callers already gate on this; keep it airtight).
    if map.minimap.tile_version() == map.saved_version {
        return;
    }
    let path = map_data_path(game);
    save_map_tiles_to(&path, map);
}

/// Write unsaved tiles of a view that is about to be dropped (world or
/// dimension switch), to that view's own file — `map_data_path` would
/// name the *new* world by mistake.
fn flush_map(game: &crate::game::Game<'_>, map: &mut MapView) {
    if map.minimap.tile_version() != map.saved_version {
        let path = map_path_for(game, &map.world.clone());
        save_map_tiles_to(&path, map);
    }
}

fn save_map_tiles_to(path_in: &std::path::Path, map: &mut MapView) {
    let path = path_in.to_path_buf();
    let version = map.minimap.tile_version();
    let snapshot = map.minimap.tile_snapshot();
    let count = snapshot.len();
    // Serialising and writing the snapshot must not hitch the frame it
    // happens on; a worker does it from the snapshot (already cloned).
    map.saved_version = version;
    map.last_save = Some(std::time::Instant::now());
    let _ = std::thread::Builder::new()
        .name("redline-mapsave".to_owned())
        .spawn(move || {
            let Some(parent) = path.parent() else {
                return;
            };
            if std::fs::create_dir_all(parent).is_err() {
                return;
            }
            let mut out = Vec::with_capacity(MAP_HEADER + count * MAP_RECORD);
            out.extend_from_slice(MAP_MAGIC_V2);
            out.extend_from_slice(&(count as u32).to_le_bytes());
            for (key, layer, color, height, depth) in snapshot {
                out.extend_from_slice(&key.0.to_le_bytes());
                out.extend_from_slice(&key.1.to_le_bytes());
                match layer {
                    Layer::Surface => {
                        out.push(0);
                        out.extend_from_slice(&0i16.to_le_bytes());
                    }
                    Layer::Below(head) => {
                        out.push(1);
                        out.extend_from_slice(
                            &(head.clamp(i16::MIN as i32, i16::MAX as i32) as i16).to_le_bytes(),
                        );
                    }
                }
                out.extend_from_slice(&color);
                for h in height {
                    out.extend_from_slice(&h.to_le_bytes());
                }
                out.extend_from_slice(&depth);
            }
            // Per-version tmp name: overlapping save workers must never
            // share (and tear) one tmp file. The rename onto `path` is the
            // only thing that touches the real file, so a torn write or a
            // kill mid-write leaves the previous mapdata intact rather than
            // a half-written 20 MB history.
            let tmp = path.with_extension(format!("bin.tmp{version}"));
            if std::fs::write(&tmp, &out).is_ok() {
                let _ = std::fs::rename(&tmp, &path);
            }
        });
}

/// Write the explored tiles out when there is anything new and the last
/// write was a while ago. Deliberately not gated on the scan having
/// settled: while travelling the scan never settles (the centre keeps
/// moving), and gating on it meant explored ground was lost unsaved.
fn maybe_save_map(game: &crate::game::Game<'_>, map: &mut MapView) {
    if map.minimap.tile_version() == map.saved_version {
        return;
    }
    let due = map
        .last_save
        .is_none_or(|at| at.elapsed() >= std::time::Duration::from_secs(15));
    if due {
        save_map_tiles(game, map);
    }
}

/// Advance the map's eased zoom and refresh its tiles, then upload the image
/// into the GUI atlas sprite the map draws. `frame` owns the game mutably, so
/// this is the one place the upload can happen.
pub(super) fn map_frame(game: &mut crate::game::Game<'_>) {
    if STATE.with_borrow(|st| st.view != View::Map) {
        return;
    }
    let Some(player) = game.native_player() else {
        return;
    };
    let world = world_key(game);
    let fresh = STATE.with_borrow(|st| {
        st.map
            .as_ref()
            .is_none_or(|map| map.world != world)
    });
    if fresh {
        // Flush the outgoing world's unsaved tiles before dropping its
        // view; the 15 s cadence alone loses them on every switch.
        if let Some(mut old) = STATE.with_borrow_mut(|st| st.map.take()) {
            flush_map(game, &mut old);
        }
        let mut created = MapView::new(&world, player.x, player.z);
        load_map_tiles(game, &mut created);
        STATE.with_borrow_mut(|st| st.map = Some(created));
    }
    let mut map = match STATE.with_borrow_mut(|st| st.map.take()) {
        Some(map) => map,
        None => MapView::new(&world, player.x, player.z),
    };
    let now = std::time::Instant::now();
    let dt = map
        .last
        .map(|last| (now - last).as_secs_f32().min(0.05))
        .unwrap_or(0.016);
    map.last = Some(now);
    map.step(dt, current().map_smooth);
    if map.follow {
        map.center_x = player.x;
        map.center_z = player.z;
    }
    // The layer follow mode displays, and the layer the scans below write:
    // one rule (`scan_layer_of`), kept on the view so the worker dispatch,
    // the slider and its label all agree on it between frames.
    let scan_layer = scan_layer_of(game, player.x, player.y, player.z);
    map.scan_layer = scan_layer;

    let bpp = map.zoom_now * (MAP_SPAN_TEXELS / FORK_SIZE as f32);
    let view = crate::minimap::View {
        x: map.center_x,
        z: map.center_z,
        yaw: player.yaw,
        rotate: false,
        blocks_per_pixel: bpp,
        round: false,
    };
    // Rescan chunks only when the zoom changed the covered radius or the
    // tiles had time to age. A pan used to reopen this gate every 1.5
    // blocks, but the scan below is centred on the PLAYER chunk, not the
    // view centre — panning a still player re-walked the same settled disc
    // (up to the 3 ms cap per frame while unsettled) for no view benefit,
    // which was the sustained frame cost of dragging the map. Player travel
    // is picked up by the 400 ms tick, the same cadence `map_explore` uses.
    // While a scan is unfinished (`settled` is false) keep feeding it a few
    // milliseconds per frame: the old pacing — 1.5 ms every 400 ms, with the
    // ring walk restarting each call — took minutes to fill a cold map,
    // which read as the map lagging and staying half-empty after a pan.
    let moved = (map.zoom_now - map.update_at.2).abs() > 0.01;
    if moved
        || !map.minimap.settled()
        || map
            .last_update
            .is_none_or(|at| now.duration_since(at) >= std::time::Duration::from_millis(400))
    {
        let (bx, bz) = (player.x.floor() as i32, player.z.floor() as i32);
        // Cover the whole composed image. The texture is a square
        // (`round: false`), so the Chebyshev radius only needs the
        // half-side in chunks; using the corner distance inflated the
        // disc by sqrt(2) per axis — 2x the tiles for the same coverage,
        // which saturated the tile cap on short trips.
        let half_side = f64::from(FORK_SIZE as f32 / 2.0) * f64::from(bpp);
        let radius = ((half_side / 16.0).ceil() as i32 + 1)
            .min(game.settings.render_distance.max(2));
        let started = std::time::Instant::now();
        loop {
            map.minimap.update(
                &game.world,
                game.res.facts(),
                (bx >> 4, bz >> 4),
                radius,
                scan_layer,
                std::time::Duration::from_micros(1500),
            );
            if map.minimap.settled()
                || started.elapsed() >= std::time::Duration::from_millis(3)
            {
                break;
            }
        }
        if map.minimap.settled() {
            map.last_update = Some(now);
            map.update_at = (map.center_x, map.center_z, map.zoom_now);
        }
        maybe_save_map(game, &mut map);
    }
    // Land a finished worker compose: swap the image in and upload it.
    // The upload itself (64 tile patches totalling 4 MB, plus the HUD
    // minimap's downscaled patch) is the only main-thread cost left; the
    // compose, feather and tiling happen off-thread.
    if let Some(rx) = map.pending.take() {
        match rx.try_recv() {
            // The worker cloned its result for the atlas patch before
            // sending, so landing needs no 4 MiB copy on this thread.
            Ok((patch_rgba, tiles, image, anchor)) => {
                map.minimap.image = image;
                map.minimap.set_anchor(anchor);
                let (width, height) =
                    (game.gui.atlas.width as f32, game.gui.atlas.height as f32);
                // The HUD corner minimap always shows the follow (current
                // scan) layer; a layer chosen by hand in the full-screen
                // map must not leak into its shared atlas slot. This
                // compose was for `composed_layer`, set at dispatch.
                if map.composed_layer == Some(map.scan_layer)
                    && let Some(rect) = game
                        .gui
                        .atlas
                        .sprites
                        .get(crate::hud::MINIMAP_SPRITE)
                        .copied()
                {
                    game.map_patches.push(crate::font::Patch {
                        x: (rect.u0 * width).round() as u32,
                        y: (rect.v0 * height).round() as u32,
                        width: UPLOAD_SIZE as u32,
                        height: UPLOAD_SIZE as u32,
                        rgba: patch_rgba,
                    });
                }
                // Full-screen tiles into the shared `horizon/map` slot pool.
                // Vanilla map items claim slots from this same pool (least
                // recently shown first), so a slot claimed in between
                // overwrites one of these tiles — and the next landing
                // (every compose, 60 ms while moving / 250 ms on dirty
                // tiles) re-uploads all 64, so it self-heals while the
                // map is open. No extra timers.
                for (i, rgba) in tiles.into_iter().enumerate() {
                    let Some(name) = crate::hud::map_slot_sprite(i) else {
                        break;
                    };
                    let Some(rect) = game.gui.atlas.sprites.get(name).copied() else {
                        continue;
                    };
                    game.map_patches.push(crate::font::Patch {
                        x: (rect.u0 * width).round() as u32,
                        y: (rect.v0 * height).round() as u32,
                        width: UPLOAD_SIZE as u32,
                        height: UPLOAD_SIZE as u32,
                        rgba,
                    });
                }
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => {
                map.pending = Some(rx);
            }
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                map.last_request = Some(now);
            }
        }
    }
    // The layer on screen now: follow tracks the scan layer as the player
    // climbs or descends; a hand choice holds until the slider or Follow
    // chip changes it. Resolved after this frame's scans, so the stop list
    // and the snapshot below agree.
    map.refresh_available_layers();
    let effective_layer = map.effective_layer(current().map_follow_layer);
    let layer_changed = map.composed_layer != Some(effective_layer);
    // Request a compose when the view moved a texel, the zoom changed, or
    // tiles changed since the last one — at most every 60 ms, and never
    // two at once. The worker shifts the old texture on a plain pan and
    // only recomposes exposed strips and changed tiles.
    let (moved, zoom_moving, dirty) = {
        let bpp = f64::from(view.blocks_per_pixel);
        let zoom_moving = match map.minimap.anchor() {
            Some((_, _, abpp, arot)) => {
                !arot && (abpp - view.blocks_per_pixel).abs() > abpp * 0.0075
            }
            None => false,
        };
        let moved = match map.minimap.anchor() {
            Some((ax, az, abpp, arot)) => {
                // 0.75% zoom tolerance, mirroring `View::differs`: the ease
                // is asymptotic, so an exact compare kept dispatching full
                // recomposes through its whole tail. `draw_map` scales the
                // stale texture to the live zoom, so a sub-0.75% remainder
                // is invisible.
                arot != view.rotate
                    || (abpp - view.blocks_per_pixel).abs() > abpp * 0.0075
                    || ((view.x - ax) / bpp).abs() >= 0.5
                    || ((view.z - az) / bpp).abs() >= 0.5
            }
            None => true,
        };
        (moved, zoom_moving, map.minimap.dirty_bounds().is_some())
    };
    let want = map.pending.is_none() && (moved || dirty || layer_changed);
    // A moving view wants a fresh texture promptly; tiles merely changing
    // under a still view (rescans) do not — 250 ms is plenty for those and
    // keeps the snapshot clone off the frame path. While the zoom ease is
    // actively running, anchors land at 20 ms instead: the sprite is
    // scaled to the live zoom between composes, so every extra 40 ms is
    // visible magnification of the stale texture.
    let interval = if zoom_moving {
        20
    } else if moved || layer_changed {
        60
    } else {
        250
    };
    let due = map
        .last_request
        .is_none_or(|at| now.duration_since(at) >= std::time::Duration::from_millis(interval));
    if want && due {
        map.last_request = Some(now);
        let dirty = map.minimap.take_dirty_bounds();
        // Hand the worker only the tiles this compose can reach: the view
        // rectangle in chunk coords, expanded by 2 chunks a side for the
        // north-edge lookups and rounding. The taken dirty bounds still go
        // to the worker (it clamps its redraw rect to the view), but they
        // must NOT widen this snapshot: dirty is player-disc-wide (and the
        // whole-world sentinel after an eviction), so unioning it cloned
        // up to the full ~20 MB memory on the main thread per request.
        // Tiles outside view ±2 chunks are never read by a compose.
        let half_blocks =
            f64::from(FORK_SIZE as f32 / 2.0) * f64::from(view.blocks_per_pixel);
        let bounds = (
            (((view.x - half_blocks).floor() as i32) >> 4) - 2,
            (((view.z - half_blocks).floor() as i32) >> 4) - 2,
            (((view.x + half_blocks).floor() as i32) >> 4) + 2,
            (((view.z + half_blocks).floor() as i32) >> 4) + 2,
        );
        let snapshot = map.minimap.tile_snapshot_in(bounds, effective_layer);
        // Take, don't clone: the image comes back with the result. While
        // it is away the atlas sprite keeps showing the last upload. A
        // layer change discards it instead: shifting the old layer's
        // texels into the new layer's image would leave them on screen.
        let taken = std::mem::take(&mut map.minimap.image);
        let (prev_image, anchor) = if layer_changed {
            (Vec::new(), None)
        } else {
            (taken, map.minimap.anchor())
        };
        map.composed_layer = Some(effective_layer);
        let (tx, rx) = std::sync::mpsc::channel();
        let spawned = std::thread::Builder::new()
            .name("redline-map".to_owned())
            .spawn(move || {
                let (image, anchor) = compose_tiles(
                    snapshot,
                    prev_image,
                    anchor,
                    dirty,
                    view,
                    effective_layer,
                );
                // Downscale here, off the render thread, for the HUD minimap's
                // atlas slot patch, and slice the full image into map-slot
                // tiles for the full-screen map; the main thread keeps the
                // original as the shift source.
                let patch_rgba = downscale_to_slot(&image);
                let tiles = tile_image(&image);
                let _ = tx.send((patch_rgba, tiles, image, anchor));
            });
        match spawned {
            Ok(_) => map.pending = Some(rx),
            Err(_) => {
                // No thread to be had: put the dirty bounds back and let
                // the next request retry (the last texture stays up).
                map.minimap.restore_dirty(dirty);
                map.composed_layer = None;
            }
        }
    }
    STATE.with_borrow_mut(|st| st.map = Some(map));
}

/// Travelling exploration: with the map closed, keep scanning the chunks
/// around the player into tile memory a few times a second, so ground
/// walked over is remembered even if the map is never opened there. The
/// MapView (and its persisted tiles) is created on first need per world,
/// exactly as opening the map would.
pub(super) fn map_explore(game: &mut crate::game::Game<'_>) {
    let Some(player) = game.native_player() else {
        return;
    };
    let world = world_key(game);
    let fresh = STATE.with_borrow(|st| {
        st.map
            .as_ref()
            .is_none_or(|map| map.world != world)
    });
    if fresh {
        // Flush the outgoing world's unsaved tiles before dropping its
        // view; the 15 s cadence alone loses them on every switch.
        if let Some(mut old) = STATE.with_borrow_mut(|st| st.map.take()) {
            flush_map(game, &mut old);
        }
        let mut created = MapView::new(&world, player.x, player.z);
        load_map_tiles(game, &mut created);
        STATE.with_borrow_mut(|st| st.map = Some(created));
    }
    let mut map = match STATE.with_borrow_mut(|st| st.map.take()) {
        Some(map) => map,
        None => MapView::new(&world, player.x, player.z),
    };
    let now = std::time::Instant::now();
    let due = map
        .last_explore
        .is_none_or(|at| now.duration_since(at) >= std::time::Duration::from_millis(400));
    if due {
        map.last_explore = Some(now);
        let (bx, bz) = (player.x.floor() as i32, player.z.floor() as i32);
        let scan_layer = scan_layer_of(game, player.x, player.y, player.z);
        map.scan_layer = scan_layer;
        let chunk = (bx >> 4, bz >> 4);
        // Settled already for this chunk+layer: the walk would find
        // nothing new (standing still, or moving within the chunk on
        // the same layer), so skip it entirely. Unsettled scans (world
        // join, teleport, fresh ground) always run below.
        let already = map.last_explore_at == Some((chunk, scan_layer));
        if !(map.minimap.settled() && already) {
            // One tight slice for every target: 350 µs per 400 ms
            // tick, so the walk can never stack a periodic 2 ms
            // hitch on Horizon's paced chunk uploads while moving.
            // Exploration fills a little slower on a cold map, spread
            // smoothly across ticks instead of in visible bursts.
            let (slice, cap) = (
                std::time::Duration::from_micros(350),
                std::time::Duration::from_micros(350),
            );
            let radius = game.settings.render_distance.max(2).min(24);
            let started = std::time::Instant::now();
            loop {
                map.minimap.update(
                    &game.world,
                    game.res.facts(),
                    chunk,
                    radius,
                    scan_layer,
                    slice,
                );
                if map.minimap.settled() || started.elapsed() >= cap {
                    break;
                }
            }
            map.last_explore_at = Some((chunk, scan_layer));
        }
        maybe_save_map(game, &mut map);
    }
    STATE.with_borrow_mut(|st| st.map = Some(map));
}

pub(super) fn pretty_biome(name: &str) -> String {
    let name = name.strip_prefix("minecraft:").unwrap_or(name);
    let mut out = String::with_capacity(name.len());
    for (i, word) in name.split('_').enumerate() {
        if i > 0 {
            out.push(' ');
        }
        let mut chars = word.chars();
        if let Some(first) = chars.next() {
            out.extend(first.to_uppercase());
            out.push_str(chars.as_str());
        }
    }
    out
}

pub(super) fn draw_map(
    game: &crate::game::Game<'_>,
    batch: &mut crate::hud::HudBatch,
    mouse: [f32; 2],
) {
    sync_waypoints(game);
    let (width, height) = (batch.width, batch.height);
    let l = map_layout(width, height);

    let player = game.native_player();
    let side = MAP_SPAN_TEXELS;
    let (zoom_now, span, centre, anchor) = STATE.with_borrow(|st| {
        st.map
            .as_ref()
            .map(|map| {
                (
                    map.zoom_now,
                    side * map.zoom_now,
                    (map.center_x, map.center_z),
                    map.minimap.anchor(),
                )
            })
            .unwrap_or((MAP_ZOOM_START, side * MAP_ZOOM_START, (0.0, 0.0), None))
    });
    let scale = l.map[2] / span;
    let (cx, cy) = (width * 0.5, height * 0.5);
    // The atlas texture was composed for `anchor`, which lags the live
    // centre/zoom by up to a worker cycle (60 ms+). Draw the sprite at the
    // anchor's screen position and scale instead of the fixed map rect, so
    // the terrain tracks the drag/zoom every frame like the markers, grid
    // and player cone — landing a fresher compose then only changes
    // sharpness, never position. (Before this, terrain froze between
    // composes and snapped ~30 texels at a time under smooth overlays.)
    // A fast pan leaves a dark backdrop strip where the texture has not
    // caught up yet; that reads as unexplored ground and closes on landing.
    let bpp_live = zoom_now * (side / FORK_SIZE as f32);
    let dst = match anchor {
        Some((ax, az, abpp, arot)) if !arot && abpp > 0.0 && bpp_live > 0.0 => {
            let dst_side = l.map[2] * abpp / bpp_live;
            let dst_cx = cx + ((ax - centre.0) as f32) * scale;
            let dst_cy = cy + ((az - centre.1) as f32) * scale;
            [dst_cx - dst_side * 0.5, dst_cy - dst_side * 0.5, dst_side, dst_side]
        }
        _ => l.map,
    };
    let has_anchor = anchor.is_some();
    game.native_fill(batch, [0.0, 0.0, width, height], 0xFF0B_0D12);
    // The full 1024 fork image, tiled across the 64 map slots at full
    // quality instead of the single downscaled minimap slot (that one
    // still serves the HUD corner widget). The texture is never rotated
    // at draw time (north-up; yaw only drives the arrow/compass), so
    // axis-aligned subrects of `dst` are exact — unsnapped floats, the
    // same mechanism the single draw used.
    let tile_w = dst[2] / MAP_TILE_COLS as f32;
    let tile_h = dst[3] / MAP_TILE_COLS as f32;
    for ty in 0..MAP_TILE_COLS {
        for tx in 0..MAP_TILE_COLS {
            let Some(name) = crate::hud::map_slot_sprite(ty * MAP_TILE_COLS + tx) else {
                continue;
            };
            let _ = game.native_sprite(
                batch,
                name,
                [0.0, 0.0, UPLOAD_SIZE as f32, UPLOAD_SIZE as f32],
                [
                    dst[0] + tx as f32 * tile_w,
                    dst[1] + ty as f32 * tile_h,
                    tile_w,
                    tile_h,
                ],
                None,
            );
        }
    }
    // A soft shade unifies the bright terrain with the dark HUD. It sits
    // under the markers, so pins and labels keep their contrast.
    game.native_fill(batch, [0.0, 0.0, width, height], 0x2404080C);
    edge_scrim(game, batch, width, height);

    // A quiet grid every two chunks, aligned to world coordinates: enough to
    // read distance, faint enough not to look like graph paper. It is drawn
    // only over explored texels — unexplored ground stays plain dark.
    if current().map_grid && span > 0.0 {
        let step = 32.0 * scale;
        if step >= 14.0 {
            let mut gx = cx + ((centre.0 / 16.0).floor() * 16.0 - centre.0) as f32 * scale;
            let mut gy = cy + ((centre.1 / 16.0).floor() * 16.0 - centre.1) as f32 * scale;
            while gx > 0.0 {
                gx -= step;
            }
            while gy > 0.0 {
                gy -= step;
            }
            let mut xs = Vec::new();
            while gx < width {
                if gx > 0.0 {
                    xs.push(gx);
                }
                gx += step;
            }
            let mut ys = Vec::new();
            while gy < height {
                if gy > 0.0 {
                    ys.push(gy);
                }
                gy += step;
            }
            let seg = 32.0;
            let (x_marks, y_marks) = STATE.with_borrow(|st| {
                let image = st.map.as_ref().map(|m| m.minimap.image.as_slice());
                let size = FORK_SIZE as f32;
                let mapped = |px: f32, py: f32| -> bool {
                    let Some(image) = image else {
                        return false;
                    };
                    // Sample through the same shifted/scaled rect the sprite
                    // is drawn at, so the probe follows the texture.
                    let u = ((px - dst[0]) / dst[2] * size).floor() as i32;
                    let v = ((py - dst[1]) / dst[3] * size).floor() as i32;
                    if u < 0 || v < 0 || u as usize >= FORK_SIZE || v as usize >= FORK_SIZE {
                        return false;
                    }
                    let at = (v as usize * FORK_SIZE + u as usize) * 4 + 3;
                    if at >= image.len() {
                        // No CPU copy to probe yet (before the first
                        // compose): with no anchor draw no grid.
                        return has_anchor;
                    }
                    image[at] > 128
                };
                let rows = (height / seg).ceil() as usize;
                let cols = (width / seg).ceil() as usize;
                (
                    xs.iter()
                        .map(|&x| {
                            (0..rows)
                                .map(|k| mapped(x, k as f32 * seg + seg * 0.5))
                                .collect::<Vec<_>>()
                        })
                        .collect::<Vec<_>>(),
                    ys.iter()
                        .map(|&y| {
                            (0..cols)
                                .map(|k| mapped(k as f32 * seg + seg * 0.5, y))
                                .collect::<Vec<_>>()
                        })
                        .collect::<Vec<_>>(),
                )
            });
            for (line, marks) in xs.iter().zip(&x_marks) {
                for (k, &on) in marks.iter().enumerate() {
                    if on {
                        game.native_fill(batch, [*line, k as f32 * seg, 1.0, seg], 0x0CFFFFFF);
                    }
                }
            }
            for (line, marks) in ys.iter().zip(&y_marks) {
                for (k, &on) in marks.iter().enumerate() {
                    if on {
                        game.native_fill(batch, [k as f32 * seg, *line, seg, 1.0], 0x0CFFFFFF);
                    }
                }
            }
        }
    }

    // Waypoints first, then their labels, then the player on top of markers.
    let items = if current().map_wp {
        STATE.with_borrow(|st| st.wps.items.clone())
    } else {
        Vec::new()
    };
    let mut labels: Vec<(String, [f32; 2], f32)> = Vec::new();
    let mut occupied: Vec<[f32; 4]> = Vec::new();
    if let Some(player) = player.as_ref() {
        for wp in &items {
            let dx = f64::from(wp.x) + 0.5 - centre.0;
            let dz = f64::from(wp.z) + 0.5 - centre.1;
            if dx.abs() > f64::from(span) * 0.5 || dz.abs() > f64::from(span) * 0.5 {
                continue;
            }
            let at = [cx + (dx as f32) * scale, cy + (dz as f32) * scale];
            if at[0] < 0.0 || at[1] < 0.0 || at[0] > width || at[1] > height {
                continue;
            }
            marker_shape(game, batch, wp, at, 6.0, marker_color(wp, 0.95));
            let name = if wp.name.is_empty() {
                tr(current().language == 1, "Waypoint", "Метка").to_owned()
            } else {
                wp.name.clone()
            };
            let dist = ((f64::from(wp.x) + 0.5 - player.x).powi(2)
                + (f64::from(wp.z) + 0.5 - player.z).powi(2))
            .sqrt();
            labels.push((format!("{name}  {dist:.0}{}", tr(current().language == 1, "m", " м")), at, 0.95));
        }

        // The player: a soft view cone and a crisp navigation arrow. It moves
        // across the map when the view has been panned away from the player.
        let (px, py) = (
            cx + ((player.x - centre.0) as f32) * scale,
            cy + ((player.z - centre.1) as f32) * scale,
        );
        if px >= -24.0 && px <= width + 24.0 && py >= -24.0 && py <= height + 24.0 {
            let (yaw_sin, yaw_cos) = f64::from(player.yaw).to_radians().sin_cos();
            let forward = [-yaw_sin as f32, yaw_cos as f32];
            let right = [-forward[1], forward[0]];
            let p = [px, py];
            let mut cone = |length: f32, half: f32, color: u32| {
                fill_triangle(
                    game,
                    batch,
                    p,
                    [
                        p[0] + forward[0] * length - right[0] * half,
                        p[1] + forward[1] * length - right[1] * half,
                    ],
                    [
                        p[0] + forward[0] * length + right[0] * half,
                        p[1] + forward[1] * length + right[1] * half,
                    ],
                    color,
                );
            };
            cone(58.0, 32.0, 0x0FE8F4FF);
            cone(46.0, 20.0, 0x1AE8F4FF);
            let arrow = |k: f32| {
                (
                    [p[0] + forward[0] * 10.0 * k, p[1] + forward[1] * 10.0 * k],
                    [
                        p[0] - forward[0] * 7.0 * k - right[0] * 6.0 * k,
                        p[1] - forward[1] * 7.0 * k - right[1] * 6.0 * k,
                    ],
                    [p[0] - forward[0] * 2.5 * k, p[1] - forward[1] * 2.5 * k],
                    [
                        p[0] - forward[0] * 7.0 * k + right[0] * 6.0 * k,
                        p[1] - forward[1] * 7.0 * k + right[1] * 6.0 * k,
                    ],
                )
            };
            let (tip, left, notch, right_wing) = arrow(1.0);
            let (otip, oleft, onotch, oright) = arrow(1.24);
            fill_triangle(game, batch, otip, oleft, onotch, 0xB305070A);
            fill_triangle(game, batch, otip, onotch, oright, 0xB305070A);
            fill_triangle(game, batch, tip, left, notch, 0xFFF7FAFF);
            fill_triangle(game, batch, tip, notch, right_wing, 0xFFF7FAFF);
            occupied.push([px - 14.0, py - 14.0, 28.0, 28.0]);
        }
    }

    for (label, at, alpha) in labels {
        let text_w = text_width(F_LABEL, &label);
        let mut chip = [at[0] + 9.0, at[1] - 7.0, text_w + 8.0, 14.0];
        if chip[0] + chip[2] > width - 6.0 {
            chip[0] = at[0] - 9.0 - chip[2];
        }
        if chip[0] < 6.0 {
            chip[0] = 6.0;
        }
        if chip[1] < 6.0 {
            chip[1] = 6.0;
        }
        if chip[1] + chip[3] > height - 78.0 {
            chip[1] = height - 78.0 - chip[3];
        }
        if occupied.iter().any(|r| overlaps(*r, chip)) {
            chip[1] += 16.0;
        }
        if chip[1] + chip[3] > height - 78.0 || occupied.iter().any(|r| overlaps(*r, chip)) {
            continue;
        }
        occupied.push(chip);
        game.native_fill(batch, chip, ((alpha * 170.0) as u32) << 24);
        text(game, batch, F_LABEL, &label, chip[0] + 4.0, chip[1] + 10.5);
    }

    // Coordinates and biome, floating top-left.
    if let Some(player) = player.as_ref() {
        let coords = format!(
            "X {}   Y {}   Z {}",
            player.x.floor() as i32,
            player.y.floor() as i32,
            player.z.floor() as i32
        );
        let biome = game
            .native_client_level()
            .and_then(|level| {
                game.level_client_biome(
                    level,
                    [
                        player.x.floor() as i32,
                        player.y.floor() as i32,
                        player.z.floor() as i32,
                    ],
                )
            })
            .map(|name| pretty_biome(&name))
            .unwrap_or_else(|| tr(current().language == 1, "Unknown", "Неизвестно").to_owned());
        let chip_w = text_width(F_TITLE, &coords)
            .max(text_width(F_LABEL, &biome))
            + 24.0;
        let chip = [14.0, 14.0, chip_w, 50.0];
        nine_slice(game, batch, CHIP, 7.0, chip);
        text(game, batch, F_TITLE, &coords, 26.0, 33.0);
        text(game, batch, F_FAINT, &biome, 26.0, 50.0);
    }

    draw_compass(
        game,
        batch,
        l.compass,
        l.compass_r,
        player.as_ref().map(|p| f64::from(p.yaw)),
    );

    // Gear and close, the pair every screen shares.
    for (rect, index) in [(l.gear, I_GEAR), (l.close, I_CLOSE)] {
        let hot = inside(rect, mouse);
        nine_slice(game, batch, if hot { CHIP_ON } else { CHIP }, 7.0, rect);
        icon_in(game, batch, hot, index, rect);
    }

    // Recentre and the zoom readout, bottom-right.
    let hot = inside(l.recenter, mouse);
    nine_slice(
        game,
        batch,
        if hot { CHIP_ON } else { CHIP },
        7.0,
        l.recenter,
    );
    chip_text(game, batch, F_TITLE, "C", l.recenter);
    let zoom = format!("{zoom_now:.3}x");
    let zoom_w = text_width(F_FAINT, tr(current().language == 1, "ZOOM", "ЗУМ")) + 8.0 + text_width(F_BODY, &zoom);
    let zoom_chip = [
        width - 14.0 - zoom_w - 20.0,
        l.recenter[1] - 34.0,
        zoom_w + 20.0,
        22.0,
    ];
    nine_slice(game, batch, CHIP, 7.0, zoom_chip);
    let zoom_y = zoom_chip[1] + 15.0;
    text(
        game,
        batch,
        F_FAINT,
        tr(current().language == 1, "ZOOM", "ЗУМ"),
        zoom_chip[0] + 10.0,
        zoom_y,
    );
    text(
        game,
        batch,
        F_BODY,
        &zoom,
        zoom_chip[0] + 10.0 + text_width(F_FAINT, tr(current().language == 1, "ZOOM", "ЗУМ")) + 8.0,
        zoom_y,
    );

    // Layer controls, bottom-right left of the `C` chip: Follow toggles
    // whether the displayed layer tracks the player's height, the slider
    // picks among the layers actually stored, and the label names the one
    // on screen. Full-screen only: the HUD corner minimap widget is
    // unchanged and always shows the follow (current scan) layer. The
    // slider and label draw from one stored layer up — a world whose scans
    // have all landed on one layer still gets a visible, labelled control
    // (the knob sits centred and dragging selects nothing new).
    let layer_ui = STATE.with_borrow(|st| {
        let follow_on = st
            .settings
            .as_ref()
            .map_or(true, |settings| settings.map_follow_layer);
        st.map.as_ref().map(|map| {
            (
                follow_on && map.layer_manual.is_none(),
                map.effective_layer(follow_on),
                map.available_layers.clone(),
                map.layer_drag,
            )
        })
    });
    if let Some((following, effective, available, dragging)) = layer_ui {
        let hot_follow = inside(l.layer_follow, mouse);
        nine_slice(
            game,
            batch,
            if following || hot_follow { CHIP_ON } else { CHIP },
            7.0,
            l.layer_follow,
        );
        chip_text(game, batch, F_LABEL, tr(current().language == 1, "Follow", "Следование"), l.layer_follow);
        if !available.is_empty() {
            let hot_slider = inside(l.layer_slider, mouse);
            nine_slice(
                game,
                batch,
                if hot_slider || dragging { CHIP_ON } else { CHIP },
                7.0,
                l.layer_slider,
            );
            let travel = (l.layer_slider[2] - 2.0 * LAYER_SLIDER_PAD).max(1.0);
            // A lone stop has no travel: centre the knob instead of dividing
            // by `len - 1` (which is zero there).
            let knob_t = match available.len() {
                0 | 1 => 0.5,
                stops => nearest_layer_index(&available, effective) as f32 / (stops - 1) as f32,
            };
            let knob_x = l.layer_slider[0] + LAYER_SLIDER_PAD + travel * knob_t;
            let mid_y = l.layer_slider[1] + l.layer_slider[3] * 0.5;
            // Clean 4px rounded track + coral fill to the knob centre
            // + baked THUMB, matching the ClickGUI option sliders
            // (the old square fill + `fill_circle` knob read jagged).
            let track_x = l.layer_slider[0] + LAYER_SLIDER_PAD;
            rounded_fill(game, batch, [track_x, mid_y - 2.0, travel, 4.0], 2.0, 0xFF14_171F);
            let fill_w = knob_x - track_x;
            if fill_w > 2.0 {
                rounded_fill(game, batch, [track_x, mid_y - 2.0, fill_w, 4.0], 2.0, 0xFFB8_4745);
            }
            piece(game, batch, THUMB, [knob_x - 6.0, mid_y - 6.0]);
            nine_slice(game, batch, CHIP, 7.0, l.layer_label);
            chip_text(
                game,
                batch,
                F_LABEL,
                &layer_label(effective),
                l.layer_label,
            );
        }
    }

    // The hint, bottom-left, on its own chip so it never sits on the terrain.
    let hint = tr(current().language == 1, "Wheel zoom | Drag to pan | Right-click adds a waypoint", "Колесо — зум | перетаскивайте для панорамы | правый клик — метка");
    let hint_w = text_width(F_FAINT, hint);
    let hint_chip = [14.0, height - 14.0 - 22.0, hint_w + 20.0, 22.0];
    // The chip sprite is glassy; a dark fill behind it keeps the faint text
    // readable over bright terrain. Rounded like the sprite's own corners:
    // a square fill poked out past them as sharp dark corners.
    rounded_fill(game, batch, hint_chip, 10.0, 0x99000000);
    nine_slice(game, batch, CHIP, 7.0, hint_chip);
    text(
        game,
        batch,
        F_FAINT,
        hint,
        hint_chip[0] + 10.0,
        hint_chip[1] + 15.0,
    );
    // Scope guard: the title screen's one-time wallpaper tip (set in
    // `title_logic.rs`, ticked only there) must never render here —
    // ducking into the map inside its 3.4s window used to show it.
    if let Some((line, _)) = STATE.with_borrow(|st| st.toast.clone())
        && line != "Tip: click the grid icon to pick a wallpaper photo"
        && line != "Совет: нажмите значок сетки, чтобы выбрать фото"
    {
        let toast_w = text_width(F_LABEL, &line);
        // Not the hint bar's rect, but the same bottom-left bar stack
        // (aligned at x=14, just above it), so it takes the same rounding.
        rounded_fill(
            game,
            batch,
            [14.0, hint_chip[1] - 26.0, toast_w + 16.0, 18.0],
            9.0,
            0xA6000000,
        );
        text(game, batch, F_LABEL, &line, 22.0, hint_chip[1] - 13.0);
    }
}

/// A north-up compass rose: rim, ticks, cardinal letters, a needle and a dot
/// for the player's heading. The map itself never rotates, so north is fixed.
fn draw_compass(
    game: &crate::game::Game<'_>,
    batch: &mut crate::hud::HudBatch,
    centre: [f32; 2],
    radius: f32,
    yaw: Option<f64>,
) {
    use std::f32::consts::TAU;
    fill_circle(game, batch, centre, radius + 2.0, 0x16FFFFFF);
    fill_circle(game, batch, centre, radius, 0xE60A0D12);
    fill_circle(game, batch, centre, radius - 1.2, 0xE60D1118);

    for k in 0..16 {
        let angle = k as f32 * TAU / 16.0;
        let (s, c) = angle.sin_cos();
        let direction = [s, -c];
        let inner = radius - if k % 4 == 0 { 8.0 } else { 4.5 };
        let outer = radius - 2.5;
        let mid = (inner + outer) * 0.5;
        let at = [
            centre[0] + direction[0] * mid,
            centre[1] + direction[1] * mid,
        ];
        let (w, h) = if k % 4 == 0 {
            if k % 8 == 0 {
                (1.5, 4.5)
            } else {
                (4.5, 1.5)
            }
        } else {
            (1.5, 1.5)
        };
        game.native_fill(
            batch,
            [at[0] - w * 0.5, at[1] - h * 0.5, w, h],
            if k % 4 == 0 { 0x90FFFFFF } else { 0x38FFFFFF },
        );
    }

    let mut letter = |label: &str, x: f32, y: f32, face: Face| {
        let w = text_width(face, label);
        text(game, batch, face, label, snap(x - w * 0.5), snap(y));
    };
    let ring = radius - 12.0;
    letter("N", centre[0], centre[1] - ring + 3.5, F_BODY);
    letter("E", centre[0] + ring, centre[1] + 3.5, F_LABEL);
    letter("S", centre[0], centre[1] + ring + 3.5, F_LABEL);
    letter("W", centre[0] - ring, centre[1] + 3.5, F_LABEL);

    // The needle turns with the player: the red half points where they face,
    // the steel half trails behind. On a north-up map a compass card would
    // never move, so the needle itself is the heading indicator.
    let heading = yaw.unwrap_or(180.0);
    let (s, c) = heading.to_radians().sin_cos();
    let dir = [-s as f32, c as f32];
    let side = [-dir[1], dir[0]];
    let at = |along: f32, across: f32| {
        [
            centre[0] + dir[0] * along + side[0] * across,
            centre[1] + dir[1] * along + side[1] * across,
        ]
    };
    let tip = radius * 0.46;
    let tail = radius * 0.30;
    let half = 4.4;
    // A dark rim keeps the needle readable over the tick marks.
    fill_triangle(
        game,
        batch,
        at(tip + 1.2, 0.0),
        at(-0.4, half + 1.1),
        at(-0.4, -half - 1.1),
        0x80000000,
    );
    fill_triangle(
        game,
        batch,
        at(-tail - 1.2, 0.0),
        at(-0.4, half + 1.1),
        at(-0.4, -half - 1.1),
        0x80000000,
    );
    // The steel tail, split down the middle for a soft bevel.
    fill_triangle(
        game,
        batch,
        at(-tail, 0.0),
        at(0.0, half),
        [centre[0], centre[1]],
        0xFFE8EEF8,
    );
    fill_triangle(
        game,
        batch,
        at(-tail, 0.0),
        [centre[0], centre[1]],
        at(0.0, -half),
        0xFFA6B4C8,
    );
    // The red half points at the heading.
    fill_triangle(
        game,
        batch,
        at(tip, 0.0),
        at(0.0, half),
        [centre[0], centre[1]],
        0xFFFF7368,
    );
    fill_triangle(
        game,
        batch,
        at(tip, 0.0),
        [centre[0], centre[1]],
        at(0.0, -half),
        0xFFD8393C,
    );
    fill_circle(game, batch, centre, 3.2, 0xF20A0D12);
    fill_circle(game, batch, centre, 1.6, 0xFFF6F9FF);
}
