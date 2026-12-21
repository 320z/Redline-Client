<p align="center"><img src="assets/redline/logo.png" width="128" alt="Redline Logo"/></p>

# Redline

**Client-side native mixin mod for Horizon 26.3** — Dec 20 update
(`c666da0ce8ba97d5542e9d321d40f9df10455e29`), version 0.6.1.

Redline is a Rust mod compiled against the exact Horizon revision it runs
on, through Horizon's native mixin system. It declares `side = "client"`:
it never appears in a server's mod-match list, so it is safe to use on
multiplayer servers, including the official SMP.

Design commitments:

- **Zero packets.** Client-side only; Redline sends no packets.
- **Lightweight.** One native mod, built with the launcher's own pinned
  Rust toolchain. No separate toolchain, runtime, or registry dependencies.
- **Frame control.** FPS / frame-time / 1%-low HUD instrumentation, plus
  Performance presets (Max FPS, Balanced, Looks) with optional frame-rate
  targets (60, 120, 144, 180, 240 FPS), Horizon upscaling controls, and
  GPU / scene culling, chunk-smoothing and low-latency toggles.
- **Native UI, EN | RU.** Everything is drawn in-game on the HUD batch
  with a baked Inter atlas (full English/Russian interface, native
  Cyrillic/IME typing) — no external overlay, no web view.

## Features

### ClickGUI (`Right Shift`)

- Module cards in a 3-column grid (15 cards, 5 rows) with per-module
  options pages, category pills, search, and eased scrolling. The
  Performance module lives on its own pill; Cape is a cosmetic page.
- Obsidian glass panel design (theme `GLASS` gradients) set in Inter
  Medium / SemiBold.

### World map and minimap (`M`)

- Full-screen map and HUD minimap with explored-area persistence, a
  follow toggle, and a layer slider.
- Terrain relief uses a north-west hillshade ramp; water is depth-graded
  (bathymetry) instead of flat vanilla map colours.
- Waypoints with beams and labels: add (`N`), show/hide (`V`), manage
  (`J`).

### HUD, capes, and identity

- Custom title screen, with optional wallpaper backgrounds on the title,
  world-select, world-create, multiplayer, and server screens.
- Floating HUD editor: every HUD element (FPS, coordinates, frame time)
  is individually draggable.
- Custom capes: picture capes (GIF/PNG/APNG) plus cloth-physics cape
  flow. Paste an image URL — or a shop product page link, whose preview
  stills are perspective-cropped automatically — on the Cape page and it
  downloads into the capes folder.
- Tab list and nametags: known Redline users (yourself, plus UUIDs
  recorded by opt-in presence reporting) get a coral `R` badge in the tab
  list and a coral `[R]` prefix on their nametag.

### Modules

- Fullbright; zoom; toggle sprint; no hurt cam / view bobbing
- Screen effects (fire, vignette, water, powder snow, portal, pumpkin)
  reduced or off
- Held-item scaling (totem / shield / sword / axe / util)
- Hitbox styles: vanilla, custom box, eye point, view arrow
- Motion Blur: subtle reversed-Z depth-reprojection blur while the
  camera moves (intensity, max blur, samples, min speed; can disable
  in menus)
- My Weather: cycle world / clear / rain / thunder on your screen only
- **Personal builds only:** FreeCam (`F6`) and Media controls
  (play/pause/next/previous/stop keys and a now-playing HUD line via
  MPRIS / `playerctl`). See [Public vs personal builds](#public-vs-personal-builds).

## Requirements

- Horizon launcher (https://playhorizon.dev) with the Dec 20 update
  installed: Horizon 26.3, revision
  `c666da0ce8ba97d5542e9d321d40f9df10455e29`.
- Your own Minecraft: Java Edition 26.3, played at least once through the
  official launcher. Horizon prepares its resources from your copy;
  it ships no Minecraft code, textures, or sounds.
- **Linux filesystems:** the launcher data folder, the game folder, and
  the Redline source folder must be on a supported filesystem (ext4,
  btrfs, tmpfs, XFS, F2FS, FAT/exFAT). NTFS/FUSE/SMB homes make 12-20
  builds fail to launch ("unexpected end of file" from the launcher's
  holder handshake), and a source tree on an NTFS mount fails the
  launcher's executable-bit packaging scan.
- Linux only, all optional: `playerctl` for the Media module,
  `wl-paste` or `xclip` for pasting cape image URLs, and
  `ffmpeg`/`ffprobe` for animated MP4 cape import.

## Installation

Redline is built from source on your machine: `native-build` compiles it
with the launcher's pinned Rust against your instance's exact Horizon
revision, installs the result as a `native-c666da0-<hash>` version, and
selects it for the instance (the selected instance by default; pass
`--instance <name>` to choose another).

### Linux

1. Unzip the source package into a folder on a native Linux filesystem,
   e.g. `~/redline`.
2. Build it:

   ```sh
   export HORIZON_LAUNCHER_HOME=/path/to/launcher-data  # only if non-default
   export HORIZON_HOME=/path/to/game-folder            # only if non-default
   horizon-launcher native-build ~/redline --trust-native-code
   ```

   The build output names the installed version
   (`native-c666da0-<hash>` built and selected for its instance).
3. Launch it by version, from the terminal:

   ```sh
   horizon-launcher play --instance horizon --version native-c666da0-<hash>
   ```

   On launcher 0.2.110 the GUI Play button resolves a native pin to its
   clean base and launches vanilla (no Redline); the CLI `play` command
   above is the working path. For a desktop shortcut, point it at a
   wrapper script containing the same exports and `play` command
   (`chmod +x` it, then set it as `Exec=` in a `.desktop` entry).

### Windows

1. Unzip the source package into a folder, e.g. `C:\redline`.
2. In PowerShell (or CMD), from the folder containing
   `horizon-launcher.exe` (or with it on `PATH`), build it:

   ```powershell
   horizon-launcher.exe native-build C:\redline --trust-native-code
   ```

   As on Linux, the output names the installed
   `native-c666da0-<hash>` version.
3. Launch it by version:

   ```powershell
   horizon-launcher.exe play --instance horizon --version native-c666da0-<hash>
   ```

   A desktop shortcut can target `horizon-launcher.exe` with the same
   `play --instance … --version …` arguments.

## Default keys (all rebindable)

| Action | Key |
| --- | --- |
| Redline menu | Right Shift |
| Zoom | C |
| Toggle sprint | R |
| Hitboxes | B |
| World map / minimap | M |
| Add waypoint | N |
| Show waypoints | V |
| Waypoint list | J |
| Freecam * | F6 |
| Media previous / play-pause / next / stop * | F8 / F9 / F10 / F12 |

\* Personal builds only; absent from public builds.

Rebind in the Redline menu's key rows or in Options → Controls.
Waypoint-at-position (`N`) keeps your actual Y; a waypoint created from
the manager without a Y defaults to the surface height.
Settings and cape pictures live in
`<game folder>/horizon-mods/.horizon-mod-data/redline/`.

## Public vs personal builds

Personal builds include every module, including **FreeCam** and **Media**.
A public build strips both at compile time, so they are absent from the
binary rather than merely hidden:

```sh
scripts/build-public.sh                 # stage a stripped copy, then native-build it
scripts/build-public.sh --stage-only    # just prepare the copy and print its path
scripts/build-public.sh --out DIR       # stage into a new DIR instead of a temp dir
```

The script copies the working tree to a temp directory (excluding `.git`,
`.horizon`, `data` and `target`), flips `MEDIA_ENABLED` and
`FREECAM_ENABLED` to `false` in the copy's `src/modules/redline.rs` and
`src/lib.rs`, removes the `freecam` and `freecam-input`
`[[native.mixin]]` blocks from the copy's `horizon-mod.toml`,
sanity-checks the result, and runs
`HORIZON_LAUNCHER_HOME=… horizon-launcher native-build <copy> --trust-native-code`.

What public builds leave out:

- **FreeCam**: the `freecam` and `freecam-input` mixin rows are stripped
  from the staged `horizon-mod.toml` and `FREECAM_ENABLED` is flipped to
  `false` in the staged copy; the F6 key, its menu page and all freecam
  behaviour are gone. The empty `movement_input` subscription in
  `src/lib.rs` remains and is a harmless no-op.
- **Media**: the now-playing HUD line and its HUD-editor handle, the
  F8/F9/F10/F12 keys, and `playerctl` polling/control.

Your personal tree and `horizon-mod.toml` are not modified. Saved
settings keep the same schema (including the freecam/media keys) so
profiles stay compatible; the keys for disabled modules are simply inert.

`scripts/build-public.sh` defaults `HORIZON_LAUNCHER_HOME` and its
launcher binary path to the maintainer machine's paths; elsewhere, set
`HORIZON_LAUNCHER_HOME` and edit the `LAUNCHER` path in the script.

## Troubleshooting

- **"Your game is an older Horizon build"** — you launched a different
  (older) version than the server runs. Launch the Dec 20 native build.
- **"Could not complete game launch: unexpected end of file"** — a
  launcher/game folder is on an unsupported filesystem (NTFS/FUSE/SMB).
  Move both homes to ext4/btrfs/etc. and relaunch.
- **"unsupported executable file in a content mod"** while building on
  Linux — the source tree is on an NTFS/FUSE mount, where every file
  carries executable bits. Move the source to a native filesystem (this
  repo's `scripts/native-build.sh` stages a mode-normalized copy for
  exactly this case).
- **Game launches without Redline** — the GUI Play button on launcher
  0.2.110 resolves a native pin to its clean base. Launch with
  `horizon-launcher play --instance <instance> --version native-c666da0-<hash>`
  instead.
- **"These mods are not on this server: redline"** — you are running an
  old build with `side = "both"`. Rebuild from this source (≥ 0.5.0 is
  `side = "client"`).
