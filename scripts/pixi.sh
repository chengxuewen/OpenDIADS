#!/usr/bin/env bash
# pixi.sh -- activate an interactive shell against the project pixi environment.
#
# Usage:  source scripts/pixi.sh
#
# This is NOT the front door (that is ./opendiads.sh) and NOT bootstrap (that is
# ./bootstrap.sh). It only exists for a long-lived interactive shell that wants the
# toolchain (cargo/node) already on PATH. No-op with a clear message if pixi or the
# manifest is absent -- activation is a convenience, never a hard requirement (R2).

# Resolve pixi (PATH first, then ~/.pixi/bin) -- same order as opendiads.sh.
_pixi="$(command -v pixi 2>/dev/null || true)"
[ -z "$_pixi" ] && [ -x "$HOME/.pixi/bin/pixi" ] && _pixi="$HOME/.pixi/bin/pixi"

_root="$(cd "$(dirname "${BASH_SOURCE[0]:-$0}")/.." && pwd -P)"

if [ -z "$_pixi" ]; then
  echo "pixi.sh: pixi not found; using native toolchain (run ./bootstrap.sh to provision)" >&2
elif [ ! -f "$_root/pixi.toml" ]; then
  echo "pixi.sh: pixi.toml not present yet (P3); native toolchain it is" >&2
else
  # Activate in the CALLING shell (source-only script). pixi prints the activation
  # for us; `pixi shell` is interactive, so use the env-hook form.
  eval "$("$_pixi" shell-hook --manifest-path "$_root/pixi.toml" 2>/dev/null)" \
    && echo "pixi.sh: activated $(basename "$_root") env"
fi

unset _pixi _root