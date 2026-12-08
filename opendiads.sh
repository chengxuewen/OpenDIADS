#!/usr/bin/env bash
# opendiads.sh -- execution front door.
#
# Design: a handful of NON-pixi static commands are handled before any pixi
# resolution (so agents/mcp/init/check work on a fresh machine or in a container
# with no pixi -- R2 native fallback). EVERYTHING ELSE is forwarded verbatim to
# `pixi run`; there is deliberately NO task table here, so adding a pixi task can
# never drift this file.
#
#   ./opendiads.sh <task> [args...]   ==   pixi run <task> [args...]
#
# Not source-able; use `source scripts/pixi.sh` to activate an interactive shell.
#
# Exit codes owned by THIS file: -h/--help -> 0, no args -> 2, pixi missing on a
# forwarded task -> 127. Static commands own their own exit codes.

set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
cd "$ROOT"

usage() {
  cat <<'EOF'
usage: ./opendiads.sh <command> [args...]

static (no pixi needed):
  -h, --help          this help
  version             print the workspace version (from Cargo.toml; "dev" before it lands)
  init [--sync]       init/update git submodules under 3rdparty/ (--sync syncs URLs first)
  agents <sub>        agent layer generator: sync | check | status
  mcp <sub>           MCP registry: status (read-only) | pins (print the registry)
  check [legs...]     local gate (single census: scripts/check.sh)
  ci [legs...]        alias of check

forwarded (toolchain selected by OPENDIADS_TOOLCHAIN: auto|pixi|native):
  <task> [args...]    auto: pixi if present else native (loud warning)
                      pixi: pixi run <task> (missing pixi -> 127)
                      native: run the argv directly on the system toolchain

env:
  OPENDIADS_TOOLCHAIN   pixi | native | auto (default auto)
  examples:
  ./opendiads.sh cargo test --workspace        auto -> pixi run cargo ... (or native cargo ...)
  OPENDIADS_TOOLCHAIN=native ./opendiads.sh cargo test   force the system cargo
EOF
}

# --- static commands: handled BEFORE pixi resolution ------------------------
case "${1:-}" in
  '') usage >&2; exit 2 ;;
  -h|--help) usage; exit 0 ;;
  version)
    if [ -f Cargo.toml ]; then
      v="$(sed -n '/\[workspace.package\]/,/^\[/p' Cargo.toml | sed -n 's/^version *= *"\(.*\)"/\1/p' | head -1)"
      [ -n "$v" ] && { echo "$v"; exit 0; }
    fi
    echo "dev"; exit 0
    ;;
  init)
    shift
    sync=0
    for a in "$@"; do
      case "$a" in
        --sync) sync=1 ;;
        -h|--help) echo "usage: ./opendiads.sh init [--sync]"; exit 0 ;;
        *) echo "init: unknown argument: $a" >&2; exit 2 ;;
      esac
    done
    if [ "$sync" = 1 ]; then git submodule sync --recursive; fi
    git submodule update --init --recursive
    n="$(git submodule status 2>/dev/null | wc -l | tr -d ' ')"
    echo "init: ${n} submodule(s) initialised"
    exit 0
    ;;
  agents)
    shift
    exec python3 scripts/agents/agents-cli.py "${@:-status}"
    ;;
  mcp)
    shift
    exec python3 scripts/agents/mcp_cli.py "${@:-status}"
    ;;
  check|ci)
    shift
    exec bash scripts/check.sh "$@"
    ;;
esac

# --- forwarded: toolchain selection (auto+loud | forced) -------------------
# OPENDIADS_TOOLCHAIN=pixi   -> require pixi (missing = exit 127); lock reproducibility
# OPENDIADS_TOOLCHAIN=native -> run the argv directly (system toolchain; container/bare)
# unset (auto)               -> pixi if present, else native WITH a loud stderr warning
#                               (a silent toolchain switch would make gates unfalsifiable)
MODE="${OPENDIADS_TOOLCHAIN:-auto}"
PIXI="$(command -v pixi 2>/dev/null || true)"
[ -z "$PIXI" ] && [ -x "$HOME/.pixi/bin/pixi" ] && PIXI="$HOME/.pixi/bin/pixi"

case "$MODE" in
  pixi)
    [ -n "$PIXI" ] || { echo "opendiads.sh: OPENDIADS_TOOLCHAIN=pixi but pixi not found (run ./bootstrap.sh)" >&2; exit 127; }
    exec "$PIXI" run "$@"
    ;;
  native)
    exec "$@"
    ;;
  auto)
    if [ -n "$PIXI" ]; then
      exec "$PIXI" run "$@"
    fi
    echo "opendiads.sh: pixi not found; running via NATIVE toolchain (versions may differ from pixi.toml; provision with ./bootstrap.sh, or set OPENDIADS_TOOLCHAIN=pixi to require it)" >&2
    exec "$@"
    ;;
  *)
    echo "opendiads.sh: bad OPENDIADS_TOOLCHAIN=$MODE (use pixi|native, or unset for auto)" >&2
    exit 2
    ;;
esac