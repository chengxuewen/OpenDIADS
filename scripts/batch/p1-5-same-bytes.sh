#!/usr/bin/env bash
# p1-5-same-bytes.sh -- the P1-5 acceptance (D54).
#
# Compiles the g001 ST source with `opendiads-st` and compares the produced image against
# the checked-in golden, byte for byte. The comparison is the whole point: a semantically
# correct compiler with a different instruction order fails here, which is what the
# lowering page exists to prevent.
#
# Sabotage that reddens this: rename the source variable, change the constant, or alter the
# hoist timing in lower.rs.
set -uo pipefail
cd "$(dirname "$0")/../.." || exit 2

# shellcheck source=/dev/null
source scripts/toolchain.sh
CARGO_CMD=()
_prefix="$(opd_cargo_prefix)" && [ -n "$_prefix" ] && CARGO_CMD=($_prefix)

GOLDEN="3rdparty/OpenDIADS-RTE/tests/golden/g001_if_while.hex"
if [ ! -f "$GOLDEN" ]; then
  echo "p1-5: golden absent at $GOLDEN"
  exit 2
fi

# The test does the comparison itself (it can print the first differing byte, which a shell
# diff cannot). This wrapper exists so the gate leg has one stable entry point.
if "${CARGO_CMD[@]}" test -p opendiads-st --test codegen \
     g001_source_compiles_to_the_checked_in_bytes -- --exact >/dev/null 2>&1; then
  exit 0
fi
echo "p1-5: the ST source no longer compiles to the checked-in g001 bytes"
echo "      run: cargo test -p opendiads-st --test codegen -- --nocapture"
exit 1