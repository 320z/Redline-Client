# Changelog

All notable changes to Redline are recorded here.

## [0.6.1] - 2026-12-21

### Fixed

- **Module page row layout/clipping.** Pages are fit-scaled and
  clipped to a viewport above the footer divider, so bottom rows
  (e.g. Low Latency on the 10-row Performance tab) sit cleanly
  above the footer line and never intercept footer clicks.

## [0.6.0] - 2026-12-21

English/Russian interface, Motion Blur, and the Horizon 12-20 port on
top of 0.5.1.

### Added

- **Full English / Russian UI.** `EN | RU` header pill switches the
  whole interface; the Inter atlas gained Cyrillic + Russian
  typographic punctuation, waypoint/media/welcome text is UTF-8 safe,
  and text fields accept native Cyrillic/IME keyboard input
  (`screen_char_typed`).
- **Motion Blur module.** Reversed-Z depth-reprojection WGSL velocity
  pass with Intensity / Max Blur / Samples / Min Speed controls and
  Disable-in-Menus; depth retention is moving-gated so idle frames
  pay nothing.
- **Horizon 12-20 compatibility.** Repinned to Dec 20 (`c666da0`,
  wgpu 31); updated `loading-bg` and hitbox hooks.
- **Performance & stutter fixes.** GPU Culling, Scene Culling, Chunk
  Smoothing and Low Latency rows in the Performance page; crisp
  presets (Hidden leaves, forced GPU culling on Balanced/Max FPS,
  unbudgeted chunk streaming); hot-path caching (cape sprites,
  `perf_auto` pushes, menu visibility); map explore slice tightened
  to 350 µs so it never hitches a frame.

## [0.5.1] - 2026-12-15

Pages, menu polish and map/cape work on top of 0.5.0.

### Added

- **FPS module.** New `FPS` card and page (the 15th module): toggles for
  `FPS`, `1% low`, `Frame time` and `Snap to grid`, plus an `Edit HUD layout`
  action. Media keeps animation slot 13 and FPS takes slot 14; Cape remains
  the last slot.
- **Cape URL import.** The Cape page has a URL field under the Folder row with
  `Paste` and `Download` actions. It downloads direct image URLs, and for
  product/shop pages extracts the page's `og:image` or package stills and
  perspective-warps the cape preview plane flat; animated MP4 previews are
  sampled with `ffprobe`/`ffmpeg` into an APNG when those tools are available.
  Imports are saved into the `capes/` folder under unique names, selected
  after the folder rescan, reported in a status line, and logged to
  `cape-import.log`. `Paste` reads the clipboard via `wl-paste` (Wayland) or
  `xclip` (X11).
- **Cape sheet resolution and packing.** Single-frame capes are painted at
  12× (264×204 visible corner in the 448×212 free strip). Animated capes pick
  the largest uniform scale among 8×, 6× and 5× whose 22×17 corners
  shelf-pack into verified free rects of the uploaded sheet band, falling
  back to the legacy 4× slots when the frame count does not fit. Each loaded
  cape records its frame origins and its own design rect; pixel art is
  resampled nearest-neighbour while photos keep the box filter. The Cape
  page preview uses the loaded cape's real back-design rect instead of a
  fixed top-left crop.
- **Smooth menu list scrolling.** Module lists that overflow now scroll at
  full row height instead of shrinking rows: wheel input moves a fractional
  target, the draw path eases toward it, and a thin scrollbar with a
  draggable thumb appears on the right edge. Rows are clipped with the
  batch scissor so partial edge rows never paint over the footer; hover and
  click hit-test only the visible clipped portion. Scroll position survives a
  search that shrinks the list and resets on page/category changes.
- **Full-screen map layers and per-layer map data.** Map tiles are keyed by
  chunk *and* layer, so surface and underground scans coexist instead of
  overwriting each other. Map persistence is now `RLMAP2`, one record per
  chunk per layer; `RLMAP1` files are still read. The full-screen map gained
  layer controls in the bottom-right row: a `Follow` chip, a layer slider
  whose stops are the stored layers, and a layer label (`Surface` or
  `Y <head>`). Follow tracks the player's scan layer (Nether or a covered
  head position shows the floor below the head; open sky shows the surface),
  choosing a layer by hand turns follow off, and the new `mapFollowLayer`
  setting (default on) persists the follow toggle. The HUD minimap keeps
  showing the follow/scan layer; a hand-picked layer only affects the
  full-screen map.
- **Wallpaper backgrounds on all title-family menus.** A new `menu-bg` mixin
  (subscribed via `screen_render_background` in `lib.rs` and wired in
  `horizon-mod.toml`) draws the selected wallpaper behind the world select,
  multiplayer, world create, add/edit server and direct-connect screens.
  Wallpaper photos are now 2048×1152 (16:9), uploaded as 144 tiles of 128×128
  in `horizon/map` slots 64..208 (16 across, 9 down) instead of the old
  1024×576/40-tile layout. The tiling detects atlas replacement after a
  resource reload and re-pushes the tiles. The picked custom wallpaper is
  persisted in a `titleWallFile` per-key file and restored on relaunch while
  the file still exists.
- **Waypoint form Y field.** The create/edit waypoint form gained a Y field
  with automatic/surface behaviour: a typed Y wins; a waypoint opened with
  the add-at-position key keeps the player's actual Y while the submitted
  X/Z remain the player's tile; otherwise a blank Y resolves to the surface
  height. Tab order runs Name → X → Y → Z; the form's X closes the whole
  Redline screen while Cancel returns to the view it was opened from.

### Changed

- **HUD editor cleanup.** The editor's bottom glass bar and its row of
  toggles were removed. Reset and Done are now floating chips at the bottom
  corners, and the HUD element toggles live on their module pages (the FPS
  page carries `Snap to grid` and `Edit HUD layout`). Unused editor bar
  constants were dropped from `theme.rs`.
- **Cape folder rescans** preserve the selected cape by name, and a newly
  imported cape is selected after the rescan.
- **README** documents the Cape URL import and the waypoint Y behaviour.

### Fixed

- **Hitbox entry ownership.** The `entity_hitboxes` debug entry now reports
  the module's own on/off state only, instead of OR-ing the vanilla F3+B
  value, so stale vanilla debug state cannot keep boxes drawing while the
  module is off. Other debug entries pass through unchanged. The `B` key is a
  plain hitbox toggle and never changes the eye-slab or view-arrow settings.
- **Theme comment** for the wallpaper photo now describes the atlas map-slot
  tile route (`horizon/map` slots 64..208) instead of the removed sheet-strip
  copy.

### Known rough edges

- **Waypoint world art at close range.** Beam waypoints draw aurora ribbons up
  to 3.4 blocks wide and a rune ring of radius 1.15 blocks around the base, so
  standing on a death point reads as thick red dashes and arcs across the
  grass. It is intended geometry with alpha shimmer, but it looks like
  rendering garbage within a few blocks; shrinking the ring/ribbon widths is
  the obvious follow-up.

## [0.5.0] - 2026-12-14

Nov 22 port feature-complete milestone (`640e635`).

- Ported Redline to the Horizon Nov 22 build
  (`f1bb66f353cf67f2aa4665293fc75c8d91186fc7`, game 26.3), `side = "client"`
  so servers do not flag it in mod matching.
- Restored the hitbox box overwrite hook and the cloth-physics cape-flow wrap
  hook with its hosted module; added the `screen_render_post` subscription for
  the custom title/menu gate.
- Settings persistence through direct per-key files (Nov 22 refuses
  unregistered setting keys); fullbright override on SMP; aurora/world hook
  after the buffer reset.
- Minimap fork with explored-area persistence, worker-thread compose and
  64-slot tiling for full-quality full-screen map rendering.
- Mod-image top-band upload, 4× cape repack into free sheet rects, title
  wallpaper via map-slot tiles, and the Cape page's folder button.
- Media module: MPRIS playback controls (`playerctl`) with rebindable keys
  and a now-playing HUD line.
- Feature set at this milestone: custom title screen, HUD (FPS / coordinates
  / frame time / now-playing) and settings menu with draggable HUD editor;
  fullbright, zoom, toggle sprint, freecam, no hurt cam / view bobbing;
  screen effects; held-item scaling; hitbox styles; full-screen map, HUD
  minimap and waypoints; custom capes (GIF/PNG/APNG picture capes, cloth
  physics and thickness, Lunar cloak-cache import); media controls.
- Version aligned to 0.5.0 and README added for distribution.
