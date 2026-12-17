#!/usr/bin/env bash
# gate-p1-exit.sh -- the P1 exit predicate (D54), as the three commands the roadmap names.
#
# The roadmap's exit is: an engineer compiles ST from project.yaml, runs it on the simulator,
# and deploys the same bytecode to one Linux controller. Two of the three are gate-able; the
# deploy leg needs hardware and stays human-in-the-loop (P1-8b), which this script reports
# as a labelled MANUAL line rather than pretending either way.
#
# What this asserts, in order:
#   1. `opendiads build` succeeds and writes the artifact the manifest names.
#   2. That artifact is BYTE-IDENTICAL to the C-side golden. This is the strongest available
#      statement: the Rust toolchain and the hand-written assembler agree on the same ST.
#   3. `opendiads run` loads it and reports the expected final signal.
#
# Sabotage that reddens this: change any lowering rule, or break the manifest validator.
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

PROJECT="examples/g001/project.yaml"
ARTIFACT="examples/g001/build/g001_if_while.hex"
GOLDEN="3rdparty/OpenDIADS-RTE/tests/golden/g001_if_while.hex"

if [ ! -f "$PROJECT" ]; then
  gate_fail "the g001 fixture project is absent at $PROJECT"
fi

fail=0

# Step 1: build.
if out=$("${CARGO_CMD[@]}" cargo run -q -p opendiads-cli -- build --project "$PROJECT" 2>&1); then
  echo "ok   p1-exit build: $out"
else
  echo "FAIL p1-exit build: $out"
  gate_fail "P1 exit build failed"
fi

# Step 2: the artifact exists where the manifest says it does.
if [ ! -f "$ARTIFACT" ]; then
  echo "FAIL p1-exit the build did not produce $ARTIFACT"
  gate_fail "build artifact missing"
fi
echo "ok   p1-exit artifact present ($(wc -l < "$ARTIFACT") lines)"

# Step 3: byte identity with the C golden. This is the whole point of the predicate.
if [ -f "$GOLDEN" ]; then
  if diff -q "$ARTIFACT" "$GOLDEN" > /dev/null; then
    echo "ok   p1-exit artifact is byte-identical to the C-side golden"
  else
    echo "FAIL p1-exit artifact differs from the golden:"
    diff -u "$GOLDEN" "$ARTIFACT" | head -12
    fail=1
  fi
else
  echo "FAIL p1-exit golden corpus absent at $GOLDEN"
  fail=1
fi

# Step 4: run it and assert the final signal.
if out=$("${CARGO_CMD[@]}" cargo run -q -p opendiads-cli -- run --project "$PROJECT" 2>&1); then
  # g001 drains its counter to zero, so S[0] must be 0.
  case "$out" in
    "signals: [0, "*)
      echo "ok   p1-exit run: $out"
      ;;
    *)
      echo "FAIL p1-exit run reported an unexpected state: $out"
      fail=1
      ;;
  esac
else
  echo "FAIL p1-exit run: $out"
  fail=1
fi

# Step 5: the deploy leg, honestly labelled. It needs a controller and a ruled transport;
# neither exists, so this line is a MANUAL marker, never a pass and never a red.
echo "MANUAL p1-exit deploy: needs one Linux controller + a ruled transport (P1-8b)"
echo "       the ports/linux shim is gate-green; the leg itself is human-in-the-loop"

if [ "$fail" -eq 0 ]; then
  gate_ok "P1 exit predicate"
else
  gate_fail "P1 exit predicate failed"
fi