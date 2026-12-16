#!/usr/bin/env bash
# Build the public Redline bundle: Media and FreeCam stripped at compile time.
#
#   scripts/build-public.sh                 # stage a public copy, then native-build it
#   scripts/build-public.sh --stage-only    # stage only; print the copy's path
#   scripts/build-public.sh --out DIR       # stage into a new DIR instead of a temp dir
#
# The working tree is never modified: every change happens in the staged copy.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
LAUNCHER_HOME="${HORIZON_LAUNCHER_HOME:-/home/ibrahim/horizon-launcher-home}"
LAUNCHER="/home/ibrahim/ntfs-ssd/games/horizon/horizon-launcher"

STAGE_ONLY=0
OUT=""

usage() {
  cat <<'USAGE'
Usage: scripts/build-public.sh [--stage-only] [--out DIR]

  --stage-only   prepare the stripped copy and print its directory; do not build
  --out DIR      stage into DIR (must not exist yet) instead of a temp directory
USAGE
}

while [ "$#" -gt 0 ]; do
  case "$1" in
    --stage-only)
      STAGE_ONLY=1
      shift
      ;;
    --out)
      [ "$#" -ge 2 ] || { echo "error: --out needs a directory" >&2; exit 2; }
      OUT="$2"
      shift 2
      ;;
    --out=*)
      OUT="${1#--out=}"
      shift
      ;;
    -h|--help)
      usage
      exit 0
      ;;
    *)
      echo "error: unknown argument: $1" >&2
      usage >&2
      exit 2
      ;;
  esac
done

if [ -z "$OUT" ]; then
  OUT="$(mktemp -d "${TMPDIR:-/tmp}/redline-public.XXXXXX")"
else
  if [ -e "$OUT" ]; then
    echo "error: output directory already exists: $OUT (remove it first)" >&2
    exit 1
  fi
  mkdir -p "$OUT"
fi

# 1. Copy the working tree without VCS, local SDK/cache, data, or build output.
rsync -a \
  --exclude='.git' \
  --exclude='.horizon' \
  --exclude='data' \
  --exclude='target' \
  "$ROOT"/ "$OUT"/

# 2. Flip both build-time switches to false in the copy.
for f in "$OUT/src/modules/redline.rs" "$OUT/src/lib.rs"; do
  [ -f "$f" ] || { echo "error: missing $f in staged copy" >&2; exit 1; }
  sed -i -E 's/(const (MEDIA|FREECAM)_ENABLED: bool = )true;/\1false;/g' "$f"
done

check_const() {
  local file="$1" name="$2"
  if ! grep -qE "^(pub )?const ${name}: bool = false;$" "$file"; then
    echo "error: ${name} was not flipped to false in $file" >&2
    exit 1
  fi
  if grep -qE "^(pub )?const ${name}: bool = true;$" "$file"; then
    echo "error: ${name} is still true in $file" >&2
    exit 1
  fi
}
for f in "$OUT/src/modules/redline.rs" "$OUT/src/lib.rs"; do
  check_const "$f" MEDIA_ENABLED
  check_const "$f" FREECAM_ENABLED
done

# 3. Remove the FreeCam mixin blocks from the copy's manifest.
TOML="$OUT/horizon-mod.toml"
[ -f "$TOML" ] || { echo "error: missing $TOML in staged copy" >&2; exit 1; }

mixins_before="$(grep -c '^\[\[native\.mixin\]\]' "$TOML" || true)"
awk 'BEGIN { RS = ""; ORS = "\n\n" }
{
  if (index($0, "[[native.mixin]]") == 1 &&
      (index($0, "id = \"freecam\"") > 0 || index($0, "id = \"freecam-input\"") > 0)) {
    next
  }
  print
}' "$TOML" > "$TOML.tmp"
mv "$TOML.tmp" "$TOML"
mixins_after="$(grep -c '^\[\[native\.mixin\]\]' "$TOML" || true)"

if [ "$((mixins_before - mixins_after))" -ne 2 ]; then
  echo "error: expected to remove 2 mixin blocks, removed $((mixins_before - mixins_after))" >&2
  exit 1
fi
if grep -qE '^id = "(freecam|freecam-input)"$' "$TOML"; then
  echo "error: freecam mixin still present in $TOML" >&2
  exit 1
fi
if ! grep -q '^\[\[native\.mixin\]\]' "$TOML" || ! grep -q '^id = "key"$' "$TOML"; then
  echo "error: mixin manifest looks damaged after editing" >&2
  exit 1
fi

# Validate the edited TOML and confirm the key mixins survived.
if python3 -c 'import tomllib' >/dev/null 2>&1; then
  python3 - "$TOML" <<'PY'
import sys, tomllib

with open(sys.argv[1], "rb") as handle:
    data = tomllib.load(handle)
mixins = data.get("native", {}).get("mixin", [])
ids = {m.get("id") for m in mixins}
assert "freecam" not in ids, "freecam mixin still present"
assert "freecam-input" not in ids, "freecam-input mixin still present"
assert "key" in ids, "key mixin missing"
assert "frame" in ids, "frame mixin missing"
PY
fi

echo "staged public source: $OUT" >&2
echo "  Media and FreeCam disabled; freecam/freecam-input mixins removed" >&2

if [ "$STAGE_ONLY" -eq 1 ]; then
  printf '%s\n' "$OUT"
  exit 0
fi

# 4. Build the staged copy with the launcher (the personal tree is untouched).
printf '%s\n' "$OUT"
exec env HORIZON_LAUNCHER_HOME="$LAUNCHER_HOME" \
  "$LAUNCHER" native-build "$OUT" --trust-native-code
