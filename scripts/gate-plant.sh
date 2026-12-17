#!/usr/bin/env bash
# gate-plant.sh -- the plant batch's acceptance (D64, D65, D66, D69, D72).
#
# Two directions, because either alone would pass on a broken feature:
#   the LIBRARY: the clock, the three models, the session, and the pass boundary D71 added
#   the BINARY : a project with a sim.yaml runs a session; one without behaves as before
#
# Sabotage that reddens this: build the plant but never run it, drop the pass boundary, or
# let a zero clock step through. Each was observed red before this leg was trusted (C0).
set -uo pipefail
# shellcheck source=lib/gate-protocol.sh
source "$(dirname "$0")/lib/gate-protocol.sh"
gate_init
cd "$(dirname "$0")/.." || gate_fail "cannot cd to repo root"

# shellcheck source=/dev/null
source scripts/toolchain.sh
CARGO_CMD=()
if _prefix="$(opd_cargo_prefix)"; then
  [ -n "$_prefix" ] && CARGO_CMD=($_prefix)
else
  gate_fail "toolchain resolution failed"
fi

have() { [ -d "crates/$1" ] && [ -f "crates/$1/Cargo.toml" ]; }
if ! have opendiads-sim; then
  gate_fail "crates/opendiads-sim is not landed"
fi

fail=0

run_suite() {
  local label="$1"; shift
  local out log n
  if out=$("${CARGO_CMD[@]}" cargo test "$@" 2>&1); then
    log="$(mktemp "${TMPDIR:-/tmp}/opendiads-plant.XXXXXX")"
    printf '%s\n' "$out" > "$log"
    n="$(gate_test_count "$log")"
    rm -f "$log"
    if [ "${n:-0}" -le 0 ]; then
      echo "FAIL plant $label: cargo test collected zero tests"
      fail=1
    else
      echo "ok   plant $label: ${n} tests passed"
    fi
  else
    echo "FAIL plant $label:"
    printf '%s\n' "$out" | grep -E 'FAILED|panicked|^error' | head -8
    fail=1
  fi
}

# The library: the clock, the models, the session and the boundary.
run_suite "sim" -p opendiads-sim
# The configuration reader and the verb, both through their own test files.
run_suite "simconf" -p opendiads-cli --test simconf
run_suite "run" -p opendiads-cli --test run_sim

if [ "$fail" -eq 0 ]; then
  gate_ok "plant batch"
else
  gate_fail "plant batch failed"
fi