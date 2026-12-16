#!/usr/bin/env bash
# Native-build gate for the NTFS-resident source tree.
#
# Why staging: this repo lives on ntfs-3g, where every file is mode 0777
# (chmod is a no-op). The launcher's content scan rejects exec bits on
# files under assets/ and data/ ("unsupported executable file in a
# content mod"), so the gate cannot run against the NTFS tree directly.
# This script stages a copy on btrfs (launcher-home tmp), clears exec
# bits under assets/, runs the exact top-note gate command there, and
# cleans up. The installed version/pin land in the launcher home as usual.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
LAUNCHER_HOME="${HORIZON_LAUNCHER_HOME:-/home/ibrahim/horizon-launcher-home}"
LAUNCHER="/home/ibrahim/ntfs-ssd/games/horizon/horizon-launcher"

STAGE="$(mktemp -d "$LAUNCHER_HOME/tmp/redline-stage.XXXXXX")"
trap 'chmod -R u+w "$STAGE" 2>/dev/null; rm -rf "$STAGE"' EXIT

tar --exclude=./target --exclude=./.git --exclude=./.serena -cf - -C "$ROOT" . \
  | (cd "$STAGE" && tar -xf -)
# NTFS tar extraction preserves 0777 everywhere; normalize for the scan.
find "$STAGE" -type d -exec chmod 755 {} +
find "$STAGE" -type f -exec chmod 644 {} +

HORIZON_LAUNCHER_HOME="$LAUNCHER_HOME" "$LAUNCHER" native-build "$STAGE" --trust-native-code
