#!/usr/bin/env bash
# gen-bindings.sh -- generate the raw FFI bindings OUTSIDE the build, so the idempotence
# of the generation can be checked as a gate leg (D54's acceptance, D56's hardening pass).
#
# Why this exists separately from build.rs: a build script writes to OUT_DIR and cargo
# decides when to re-run it, so "two consecutive generations are byte-identical" is not
# observable from a build. This script runs bindgen twice with the same pinned flags and
# compares the outputs directly.
#
# The flags here MUST match `crates/opendiads-rte-sys/build.rs`, or this check would
# validate a generator the build never uses. `--formatter=none` is mandatory: with rustfmt
# on PATH the output is ~6972 bytes, without it ~5165, so leaving the formatter implicit
# makes the byte count environment-dependent (measured).
#
# Usage: gen-bindings.sh [--check]   (--check compares; no flag just prints the first run)
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 2

ROOT="$(pwd)"
RTE="3rdparty/OpenDIADS-RTE/include"
WRAPPER="crates/opendiads-rte-sys/wrapper.h"
OUT1="$(mktemp)"
OUT2="$(mktemp)"
trap 'rm -f "$OUT1" "$OUT2"' EXIT

fail() { printf 'gen-bindings: %s\n' "$*" >&2; exit 1; }

[ -f "$RTE/opendiads_bc.h" ] || fail "the RTE header is absent at $RTE/opendiads_bc.h"
[ -f "$RTE/opendiads_ring.h" ] || fail "the ring header is absent at $RTE/opendiads_ring.h"

# Resolution order matters: PATH first (the caller chose it), then ~/.cargo/bin (where
# cargo install puts the tool, and which is NOT on the pixi PATH -- PIT-5's sibling).
# Putting the fallback first would silently shadow a newer bindgen the caller provided,
# which is how this was found: a 0.73 on PATH was ignored for a 0.69 in ~/.cargo/bin.
if command -v bindgen > /dev/null 2>&1; then
  BINDGEN="bindgen"
elif [ -x "$HOME/.cargo/bin/bindgen" ]; then
  BINDGEN="$HOME/.cargo/bin/bindgen"
else
  echo "skip gen-bindings (bindgen-cli is not installed)"
  echo "      fix: cargo install bindgen-cli --version ^0.73"
  exit 0
fi

# libclang comes from the pixi ffi-spike environment; build.rs discovers it the same way.
if [ -z "${LIBCLANG_PATH:-}" ]; then
  for env_dir in ffi-spike default; do
    lib="$PWD/.pixi/envs/$env_dir/lib"
    if [ -f "$lib/libclang.so" ] || [ -f "$lib/libclang-cpp.so" ]; then
      export LIBCLANG_PATH="$lib"
      break
    fi
  done
fi
[ -n "${LIBCLANG_PATH:-}" ] || fail "no libclang found; run: pixi run -e ffi-spike bash $0"

# The version floor: 0.69 emits `extern "C" {}`, which edition 2024 rejects outright.
ver="$("$BINDGEN" --version 2>/dev/null | awk '{print $2}')"
[ -n "$ver" ] || fail "bindgen did not report a version"
if [ "$(printf '%s\n%s\n' "0.73.2" "$ver" | sort -V | head -1)" != "0.73.2" ]; then
  fail "bindgen $ver is below 0.73.2; edition 2024 needs the unsafe-extern form"
fi

gen() {
  # One header argument: the wrapper includes both, matching build.rs's two-header input
  # semantically (the CLI takes a single path, the API allows `.header()` twice).
  "$BINDGEN" "$WRAPPER" \
    --allowlist-type 'odi_.*' \
    --allowlist-var 'ODI_BC_.*' \
    --allowlist-var 'ODI_RING_.*' \
    --allowlist-function 'odi_.*' \
    --formatter=none \
    -- -std=c89 -I "$ROOT/$RTE"
}

gen > "$OUT1" 2>/dev/null || fail "the first generation failed"

if [ "${1:-}" = "--check" ]; then
  gen > "$OUT2" 2>/dev/null || fail "the second generation failed"
  if cmp -s "$OUT1" "$OUT2"; then
    # A vacuous pass is the failure mode to avoid: an empty or missing file would compare
    # equal to itself. Assert content, not just equality.
    bytes=$(wc -c < "$OUT1")
    # --formatter=none puts every constant on ONE line, so counting lines would report 1
    # regardless of the real number. Count OCCURRENCES, which is formatter-independent.
    ops=$(grep -oE 'ODI_BC_OP_[A-Z]+' "$OUT1" | sort -u | wc -l)
    [ "$bytes" -gt 4000 ] || fail "generated output is only $bytes bytes; that is not the header"
    [ "$ops" -eq 7 ] || fail "generated output has $ops opcode constants, want 7"

    # The formatter pin must be REAL, not incidental. With rustfmt available the formatted
    # and unformatted outputs differ; if they are identical here, either the pin is missing
    # or rustfmt is not installed, and the acceptance would pass on a machine where the
    # bytes are environment-dependent. Prove the pin does something when it can.
    if command -v rustfmt > /dev/null 2>&1; then
      "$BINDGEN" "$WRAPPER" \
        --allowlist-type 'odi_.*' --allowlist-var 'ODI_BC_.*' --allowlist-var 'ODI_RING_.*' \
        --allowlist-function 'odi_.*' \
        -- -std=c89 -I "$ROOT/$RTE" > "$OUT2" 2>/dev/null || fail "the formatted generation failed"
      if cmp -s "$OUT1" "$OUT2"; then
        fail "--formatter=none appears to have no effect; rustfmt is on PATH but the output is identical"
      fi
      printf 'ok gen-bindings: idempotent at bindgen %s (%s bytes, %s opcodes)\n' "$ver" "$bytes" "$ops"
    else
      printf 'ok gen-bindings: idempotent at bindgen %s (%s bytes, %s opcodes); formatter pin unproven (no rustfmt)\n' "$ver" "$bytes" "$ops"
    fi

    # D59: the committed binding must equal a fresh generation, minus the banner this
    # repository prepends (the generator does not emit it). Comparing against the committed
    # file is what makes "the binding is current" a checkable fact.
    COMMITTED="crates/opendiads-rte-sys/src/bindings.rs"
    if [ -f "$COMMITTED" ]; then
      # Strip the banner block (everything up to and including the first "*/").
      sed '1,/^ \*\/$/d' "$COMMITTED" > "$OUT2"
      if cmp -s "$OUT1" "$OUT2"; then
        echo "ok gen-bindings: the committed binding is current"
        exit 0
      fi
      echo "FAIL gen-bindings: the committed binding is STALE; run scripts/batch/gen-bindings.sh and commit" >&2
      diff -u "$OUT2" "$OUT1" | head -15 >&2
      exit 1
    fi
    exit 0
  fi
  diff -u "$OUT1" "$OUT2" | head -20 >&2
  fail "two consecutive generations differ"
fi

cat "$OUT1"