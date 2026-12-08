#!/usr/bin/env bash
# pixi-init.sh -- provision pixi and install the project environment.
#
# Three stages (adapted from the PolyOrch standard bootstrap; the generic
# mechanism only, no host-specific cargo-mirror policy):
#   [1/3] locate pixi or install it via an AUDITABLE download (downloaded to a
#         file and executed -- never curl|sh), pinned version with a hard assert.
#   [2/3] pixi install --manifest-path <pixi.toml>; on lock drift, regenerate the
#         lock once and retry (the archived proven recovery pattern).
#   [3/3] smoke: print the pixi version.
#
# Usage:
#   bash scripts/pixi-init.sh                                  # repo pixi.toml
#   bash scripts/pixi-init.sh --manifest-path /path/pixi.toml
# Env knobs:
#   PIXI_VERSION  (default 0.78.0; keep in sync with CI)
#   PIXI_INSTALL_URL (default https://pixi.sh/install.sh; point at a mirror for CN)
#
# Idempotent: already-satisfied is a no-op. Exits non-zero only on a real failure.

set -u

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]:-$0}")" && pwd)"
ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
PIXI_VERSION="${PIXI_VERSION:-0.78.0}"
PIXI_BIN="$HOME/.pixi/bin/pixi"
INSTALL_URL="${PIXI_INSTALL_URL:-https://pixi.sh/install.sh}"

pixi_version() { "$1" --version 2>/dev/null | grep -oE '[0-9]+\.[0-9]+\.[0-9]+' | head -n1; }
ver_ge() { [ "$(printf '%s\n%s\n' "$1" "$2" | sort -V | head -n1)" = "$2" ]; }

# ---- resolve the manifest ----
MANIFEST=""
while [ $# -gt 0 ]; do
  case "$1" in
    --manifest-path) MANIFEST="${2:-}"; shift 2 ;;
    -h|--help) echo "usage: scripts/pixi-init.sh [--manifest-path <pixi.toml>]"; exit 0 ;;
    *) echo "ERROR: unknown argument '$1'" >&2; exit 1 ;;
  esac
done
if [ -z "$MANIFEST" ]; then MANIFEST="$ROOT/pixi.toml"; fi
if [ ! -f "$MANIFEST" ]; then
  echo "ERROR: manifest not found: $MANIFEST" >&2
  exit 1
fi
MANIFEST="$(cd "$(dirname "$MANIFEST")" && pwd)/$(basename "$MANIFEST")"

echo "=== pixi-init: manifest = $MANIFEST (pin $PIXI_VERSION) ==="

# ---- [1/3] locate or install pixi ----
PIXI=""
if command -v pixi >/dev/null 2>&1; then PIXI="$(command -v pixi)"
elif [ -x "$PIXI_BIN" ]; then PIXI="$PIXI_BIN"; fi

if [ -n "$PIXI" ]; then
  have="$(pixi_version "$PIXI")"
  if ver_ge "${have:-0}" "$PIXI_VERSION"; then
    echo "[1/3] pixi ${have} ready (${PIXI})"
  else
    echo "[1/3] existing pixi ${have:-?} below pinned ${PIXI_VERSION}; reinstalling into ~/.pixi ..."
    PIXI=""
  fi
fi

if [ -z "$PIXI" ]; then
  echo "[1/3] network preflight: conda-forge reachability..."
  if ! curl -sI --max-time 10 https://conda.anaconda.org/conda-forge/noarch/repodata.json >/dev/null 2>&1; then
    echo "ERROR: cannot reach conda-forge (network/mirror). Set a mirror and retry." >&2
    exit 1
  fi
  tmp_inst="$(mktemp)"
  if ! curl -fsSL --proto '=https' --tlsv1.2 "$INSTALL_URL" -o "$tmp_inst"; then
    echo "ERROR: pixi installer download failed from $INSTALL_URL" >&2
    rm -f "$tmp_inst"; exit 1
  fi
  # execute from a downloaded file (auditable), never curl|sh
  PIXI_VERSION="v${PIXI_VERSION}" bash "$tmp_inst"
  rc=$?
  rm -f "$tmp_inst"
  [ "$rc" -eq 0 ] || { echo "ERROR: pixi installer execution failed (rc=$rc)" >&2; exit 1; }
  PIXI="$PIXI_BIN"
fi

got="$(pixi_version "$PIXI")"
if ! ver_ge "${got:-0}" "$PIXI_VERSION"; then
  echo "ERROR: pixi version assert failed: got '${got:-none}', need >= ${PIXI_VERSION}" >&2
  exit 1
fi

# ---- [2/3] resolve and install the environment ----
echo "[2/3] pixi install (first solve downloads; may take minutes)..."
if ! "$PIXI" install --manifest-path "$MANIFEST"; then
  echo "      first solve failed -> regenerate the lock and retry once (lock-drift recovery)"
  "$PIXI" update --manifest-path "$MANIFEST" || { echo "ERROR: pixi update failed" >&2; exit 1; }
  "$PIXI" install --manifest-path "$MANIFEST" || { echo "ERROR: pixi install failed after lock regen" >&2; exit 1; }
fi

# ---- [3/3] smoke ----
echo "[3/3] smoke: $(pixi_version "$PIXI")"
echo "=== pixi-init done ==="
echo "  activate:   source scripts/pixi.sh"
echo "  daily use:  ./opendiads.sh <task>   (auto uses pixi now)"