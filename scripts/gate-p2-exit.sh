#!/usr/bin/env bash
# gate-p2-exit.sh -- the P2 exit predicate (D56), as one runnable command.
#
# The roadmap's exit is: "bidirectional golden frames pass; the same `.hex` produces
# identical output from two independent implementations". Both halves are asserted here,
# because a predicate nobody executes is how the P1 exit block ended up carrying three
# defects that only a real run revealed.
#
#   Direction C -> Rust : the assembler's bytes decode in Rust, re-encode byte-identically
#                         (including the header-on-one-line shape), and reach the same state
#                         as the C side.
#   Direction Rust -> C : an image BUILT BY the Rust toolchain loads in the C library and
#                         reaches the state its source implies -- the path an SDK user takes.
#
# The second direction is the one a golden-only suite would miss: if it broke, every
# checked-in golden would still pass.
#
# Sabotage that reddens this: change an opcode constant, or alter the encoder's line shape.
set -uo pipefail
cd "$(dirname "$0")/.." || exit 2

# shellcheck source=/dev/null
source scripts/toolchain.sh
CARGO_CMD=()
_prefix="$(opd_cargo_prefix)" && [ -n "$_prefix" ] && CARGO_CMD=($_prefix)

GOLDEN_DIR="3rdparty/OpenDIADS-RTE/tests/golden"
if [ ! -d "$GOLDEN_DIR" ]; then
  echo "skip p2-exit (the golden corpus is absent: the RTE submodule is not checked out)"
  exit 0
fi

if [ ! -f "crates/opendiads-sim/Cargo.toml" ]; then
  echo "skip p2-exit (crates/opendiads-sim is not landed)"
  exit 0
fi

fail=0

# The two-direction test set carries both clauses.
if out=$("${CARGO_CMD[@]}" cargo test -p opendiads-sim --test p2_exit 2>&1); then
  n=$(printf '%s\n' "$out" | grep -cE '^test .* \.\.\. ok' || true)
  echo "ok   p2-exit bidirectional frames: ${n} assertions passed"
else
  echo "FAIL p2-exit the bidirectional frames test failed:"
  printf '%s\n' "$out" | grep -E 'FAILED|panicked|differ|must' | head -10
  fail=1
fi

# The lockstep comparison is the other clause ("the same .hex, two implementations").
if out=$("${CARGO_CMD[@]}" cargo test -p opendiads-sim --test cross_check 2>&1); then
  n=$(printf '%s\n' "$out" | grep -cE '^test .* \.\.\. ok' || true)
  echo "ok   p2-exit lockstep agreement: ${n} comparisons passed"
else
  echo "FAIL p2-exit the lockstep comparison failed:"
  printf '%s\n' "$out" | grep -E 'FAILED|panicked|differs|diverge' | head -10
  fail=1
fi

exit "$fail"