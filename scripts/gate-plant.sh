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
cd "$(dirname "$0")/.." || exit 2

# shellcheck source=/dev/null
source scripts/toolchain.sh
CARGO_CMD=()
_prefix="$(opd_cargo_prefix)" && [ -n "$_prefix" ] && CARGO_CMD=($_prefix)

have() { [ -d "crates/$1" ] && [ -f "crates/$1/Cargo.toml" ]; }
if ! have opendiads-sim; then
  echo "skip plant (crates/opendiads-sim is not landed)"
  exit 0
fi

fail=0

run_suite() {
  local label="$1"; shift
  local out
  if out=$("${CARGO_CMD[@]}" cargo test "$@" 2>&1); then
    local n
    n=$(printf '%s\n' "$out" | grep -oE '[0-9]+ passed' | awk '{s+=$1} END {print s+0}')
    echo "ok   plant $label: ${n} tests passed"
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

exit "$fail"