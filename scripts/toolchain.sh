#!/usr/bin/env bash
# toolchain.sh -- resolve how a cargo/node task should be crossed, for the gates.
# Sourced by check.sh legs (NOT a front door). Honors OPENDIADS_TOOLCHAIN:
#   pixi   -> print the pixi command prefix ("pixi run"); missing pixi => exit 127
#   native -> print nothing (run the tool from the system PATH)
#   auto   -> pixi if present, else native (caller warns if it cares)
# Prints a command prefix on stdout, one token per word, e.g. "pixi run".
# Exit 0 with a prefix; 127 when mode=pixi and pixi is absent; 2 on bad mode.

_opd_pixi() {
  local p
  p="$(command -v pixi 2>/dev/null || true)"
  [ -z "$p" ] && [ -x "$HOME/.pixi/bin/pixi" ] && p="$HOME/.pixi/bin/pixi"
  printf '%s' "$p"
}

opd_cargo_prefix() {
  case "${OPENDIADS_TOOLCHAIN:-auto}" in
    native)
      return 0
      ;;
    pixi)
      if [ -z "$(_opd_pixi)" ]; then
        echo "toolchain: OPENDIADS_TOOLCHAIN=pixi but pixi absent" >&2
        return 127
      fi
      # Print the RESOLVED path: pixi lives at ~/.pixi/bin/pixi on this box and is not
      # on PATH, so a bare "pixi run" prefix fails with 127 the moment a crate lands
      # (measured: three cargo legs went red on the first workspace member).
      printf '%s run' "$(_opd_pixi)"
      ;;
    auto)
      if [ -n "$(_opd_pixi)" ]; then
        printf '%s run' "$(_opd_pixi)"
      fi
      return 0
      ;;
    *)
      echo "toolchain: bad OPENDIADS_TOOLCHAIN=${OPENDIADS_TOOLCHAIN:-}" >&2
      return 2
      ;;
  esac
}

opd_cargo_available() {
  case "${OPENDIADS_TOOLCHAIN:-auto}" in
    pixi)   [ -n "$(_opd_pixi)" ] ;;
    native) command -v cargo >/dev/null 2>&1 ;;
    auto)   [ -n "$(_opd_pixi)" ] || command -v cargo >/dev/null 2>&1 ;;
    *)      return 1 ;;
  esac
}