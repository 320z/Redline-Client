# Redline — agent notes

Redline is a client-side native mixin mod for Horizon 26.3 (Nov 22 update,
`f1bb66f…`), not a standalone client and not Fabric. It sends no packets.
GitHub: private `320z/redline`, branch `master` is current/default (`main`
is only the old 0.4.0 backup tree — do not mix them). `.serena/` is local
tooling state; never commit it. Commit/push only when the user says so.

Deeper project memory: `/home/ibrahim/ntfs-ssd/games/horizon/redline/REDLINE_MEMORY.md` (this repo: `/home/ibrahim/ntfs-ssd/redline-next/`; git `core.fileMode=false` — NTFS files always look executable)
— only its top 0.5.1 layout note is current; deeper sections describe the
pre-port monolith and are stale. Code wins; fix that file when it disagrees.

## Build gate (the only real typecheck)

`src/modules/*` and `src/mixins/*` are injected into the game crate by the
launcher; `cargo check` typechecks only the `src/lib.rs` stub. The gate:

```
scripts/native-build.sh        # from the repo root — this IS the gate
```

The repo lives on NTFS (all files mode 0777; the packaging scan rejects
exec bits), so the wrapper stages a mode-normalized copy on btrfs
(launcher-home tmp) and runs the exact `native-build` command there.
Do not gate-build directly from the NTFS path.

- Errors: `~/horizon-launcher-home/native/build.log`. Success installs
  `~/horizon-launcher-home/versions/native-f1bb66f-<hash>` and moves the
  `instances.json` pin to it.
- After every gate, prune superseded `native-f1bb66f-*` dirs, keeping the
  final build, any dir a running `horizon-client` uses (`ps` first), and
  the pinned dir. Disk space is tight.
- Gate-green ≠ works in-game. The user tests via the shortcut below; only
  claim success after run-records/logs or the user confirms.
- Public build (strips Media/FreeCam): `scripts/build-public.sh [--stage-only]`
  — operates on a staged copy, never the working tree.

## Launching — read this before touching anything launch-related

- Homes must stay on btrfs: `HORIZON_LAUNCHER_HOME=~/horizon-launcher-home`,
  `HORIZON_HOME=~/.local/share/horizon-game`. NTFS homes silently break
  launches. **Never switch launcher home, instance, or version dir without
  the user's explicit OK** — a wrong-instance launch has wiped settings.
- `~/.local/bin/horizon-redline-nov22` (desktop shortcut “Redline Horizon”):
  no-args now CLI-plays the instance-pinned native build directly
  (pin read from `instances.json`: `redline` if present else `horizon`;
  fallback newest `native-f1bb66f-*`). Any explicit arg passes through to
  the GUI. Backup of the old script: `horizon-redline-nov22.bak-before-capefix`.
- Do NOT rely on GUI Play: launcher 0.2.110 resolves a native pin to its
  clean nightly base and launches vanilla (no Redline). CLI
  `play --version native-f1bb66f-<hash>` is the working path.
- `~/.local/bin/horizon-redline` is an older direct-client bypass (skips
  launcher session); fallback only, not wired to the shortcut.

## Layout / entrypoints

- `src/lib.rs` — mod Hooks (`impl Hooks for Mod`): tint-source and
  pack-finder registrations live here; `src/*_state.rs` are lib-side
  `AtomicBool` bridges the injected modules sync into (`fx_state`,
  `cape_flow_state`, `hitbox_state`, `string_state`).
- `src/modules/` — injected submodules: `redline.rs` (module registry,
  `KEYS`, frame/key logic, generated `fontdata`), `platform.rs`
  (STATE/settings/cape import), `settings.rs`, `menu_logic.rs`,
  `hud_logic.rs` (HUD + HUD editor), `map_logic.rs`, `cape.rs` (cape
  loader), `title_logic.rs`, `theme.rs`, `ui_primitives.rs`.
- `src/mixins/*.rs` — one shim per `[[native.mixin]]` row in
  `horizon-mod.toml` (bindings syntax there is load-bearing). Mixin-only
  features need no `lib.rs` stub. Multiple HEAD mixins may share one
  target (e.g. `native_screen_render_post`).
- `assets/redline/resourcepacks/showstring/` — hidden always-active pack
  (model overrides only) registered in `lib.rs`.
- Horizon reference source (hooks/API signatures):
  `/home/ibrahim/ntfs-ssd/games/horizon/data/build/native/source/f1bb66f353cf67f2aa4665293fc75c8d91186fc7/`

## Settings schema is position-sensitive — append only

`SETTINGS_SCHEMA` in `settings.rs` order IS the save-diff order. Never
reorder/insert; append new keys last (current tail ends `…hudOffhandDurY`,
`showString`). A new key needs all four aligned positions: schema entry,
`Settings` field, `Default`, read arm, stored arm. Runtime-only state goes
in `platform.rs` `State`, not settings.

## Adding a module (touch-list, compiler forces most)

`settings.rs` (append) → `redline.rs` (`Module` variant, `MODULES`,
`icon/title/hint/category/enabled/toggle/index` arms; module count strings)
→ `menu_logic.rs` (`rows_for` + `apply` arms — indices are positional) →
drawing in `hud_logic.rs` (append `EDIT_*` indices; drag match in
`redline.rs` must be explicit, no default arm) → mixin + toml row if a hook
is needed. No keybind unless asked (see `KEYS` in `redline.rs`/`lib.rs`).

## Icons / font atlas regeneration

- Generator vendored at `tools/gen_font.py`; output splices into the
  `fontdata` block in `redline.rs`. Fonts live OUTSIDE the repo at
  `~/.local/share/redline-font-assets/` (`$REDLINE_FONT_DIR` overrides) —
  font binaries under `assets/` are rejected by packaging (exec-bit check).
- Before any redraw, baseline-regenerate and confirm byte-identical output.
  After: assert decoded `ALPHA_B64` suffix from byte 44032 is unchanged
  (all text strips), `ICO_RECTS`/offsets identical, chrome cells unchanged.
- 23 icon cells max at stride 41 (cell 23 fits, 24 overflows 1024px).
  Repurpose unused cells in place; never change strip heights — downstream
  `*_AT` offsets and cape free-rects (`cape.rs`) anchor to them.
- `tools/*.py` is packaging-exempt; stray `.rs` outside `src/` is rejected.

## Packaging constraints (gate enforces)

Content scan covers only top-level `assets/` and `data/`: no exec bits
(`chmod 644` everything added), lowercase paths, no font/binary files —
JSON/PNG models only. Source walk rejects unexpected `.rs`/`.toml` paths.

## Game-API traps (already paid for)

- `game.options` is launch options; the Options UI is `game.ui.options`
  (`game.ui.options.page() == Page::Packs` is the packs-page test).
- `native_text` takes true ARGB `0xFFRRGGBB`; the internal `hud::rgba()`
  packs ABGR — don't mix them. Vanilla button sprite key is
  `"gui/sprites/widget/button"` (exact atlas key; short names miss).
- Cape loader accepts PNG/GIF only — Lunar CDN texture must be fetched as
  `<hash>.png` (bare URL serves WebP). Slice tall sheets to 176×136 frames
  (`CAPE_SHEETS`); feeding the whole sheet gets cover-cropped.
- Block tints bake at mesh time: Show String’s tripwire tint applies on
  world join / F3+T, not instantly (item tint is instant).
- Sound from mixins: `game.play_local_sound(&SoundPlay::ui("minecraft:ui.button.click"), 0)`.

## Session rules

- **No pasted images** (ask for a file path instead): a “corrupted image
  data” error poisons the session permanently. Evidence = dimensions,
  frame counts, logs, `identify` output.
- Data dir: `~/.local/share/horizon-game/horizon-mods/.horizon-mod-data/redline/`
  (`capes/`, `cape-import.log`, per-key settings).
- Version lives in three places — bump all together:
  `horizon-mod.toml`, `Cargo.toml`, `redline.rs` `VERSION` (all `0.5.1`).
- One user goal at a time; inspect diffs yourself before claiming a lane's
  work is done; never commit without the user saying so.
