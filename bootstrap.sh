#!/usr/bin/env bash
# bootstrap.sh -- one-time, idempotent dev setup. Independent process (does NOT need
# to be sourced); it never pollutes the caller shell.
#
# Stages:
#   1. pixi (if present): install the environment; if absent: WARN + native mode (no fail)
#   2. git hooks: install pre-commit / commit-msg
#   3. agent layers: `agents sync` (advisory; pure python, never needs pixi)
#   4. verification hints (pixi when available, else native)
#
# Nothing here blocks on pixi: stages 2/3 are the governance layer and run on a bare
# machine. This is the R2 native fallback, not a degraded mode.
#
# Opt-in China cargo mirror: OPENDIADS_CN_MIRROR=1 (default OFF; writing the user's
# cargo config is a host-policy decision, not the repo's).

set -uo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")" || exit 1
ROOT="$PWD"

warn() { echo "[bootstrap] WARN: $*" >&2; }

# 1. pixi / environment ------------------------------------------------------
PIXI="$(command -v pixi 2>/dev/null || true)"
[ -z "$PIXI" ] && [ -x "$HOME/.pixi/bin/pixi" ] && PIXI="$HOME/.pixi/bin/pixi"

if [ -n "$PIXI" ]; then
  if [ -f pixi.toml ]; then
    echo "[bootstrap] 1/4 pixi install"
    "$PIXI" install --manifest-path "$ROOT/pixi.toml" || warn "pixi install failed; continuing in native mode"
  else
    echo "[bootstrap] 1/4 pixi present, pixi.toml not yet (P3) -- native mode"
  fi
else
  if [ -f pixi.toml ] && [ "${OPENDIADS_BOOTSTRAP_INSTALL_PIXI:-1}" = "1" ]; then
    echo "[bootstrap] 1/4 pixi absent -- provisioning via scripts/pixi-init.sh"
    bash scripts/pixi-init.sh --manifest-path "$ROOT/pixi.toml" || warn "pixi provisioning failed; staying in native mode"
    PIXI="$(command -v pixi 2>/dev/null || true)"
    [ -z "$PIXI" ] && [ -x "$HOME/.pixi/bin/pixi" ] && PIXI="$HOME/.pixi/bin/pixi"
  else
    echo "[bootstrap] 1/4 pixi absent -- native mode (set OPENDIADS_BOOTSTRAP_INSTALL_PIXI=0 to skip auto-provision)"
  fi
fi

# 2. git hooks ---------------------------------------------------------------
if git rev-parse --is-inside-work-tree >/dev/null 2>&1; then
  echo "[bootstrap] 2/4 install git hooks"
  bash scripts/install-hooks.sh || warn "git hook install failed"
fi

# 3. agent layers (advisory) -------------------------------------------------
echo "[bootstrap] 3/4 agent layers (agents sync)"
python3 scripts/agents/agents-cli.py sync || warn "agents sync failed; run: ./opendiads.sh agents sync"

# 4. verification hints ------------------------------------------------------
echo "[bootstrap] 4/4 verify:"
echo "    ./opendiads.sh check            # the whole local gate"
echo "    ./opendiads.sh agents status    # generated-layer state"
if [ -n "$PIXI" ] && [ -f pixi.toml ]; then
  echo "    $PIXI run cargo --version"
else
  echo "    cargo --version (native fallback)"
fi
echo "[bootstrap] done. Daily entry: ./opendiads.sh   (activate a shell: source scripts/pixi.sh)"
if ! command -v arm-none-eabi-gcc >/dev/null 2>&1 || ! command -v renode >/dev/null 2>&1; then
  echo "[bootstrap] the steel target needs two more tools (not required for the default gate):"
  echo "            bash scripts/provision-cross.sh   # ARM compiler + Renode, needs your password"
fi