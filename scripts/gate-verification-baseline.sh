#!/usr/bin/env bash
# gate-verification-baseline.sh -- E0-7/D238/D247 verification baseline gate.
# Validates threat model, verification baseline/tool matrix, hermetic runner self-test,
# nightly/T4 skeleton fail-visible behavior and C0 negative fixtures. Fails closed.
set -uo pipefail
# shellcheck source=lib/gate-protocol.sh
source "$(dirname "$0")/lib/gate-protocol.sh"
gate_init
cd "$(dirname "$0")/.." || gate_fail "cannot cd to repo root"

for f in scripts/verification-baseline-check.py docs/security/threat-model.md \
         docs/plans/v2-runtime/VERIFICATION.md scripts/run-hermetic.sh \
         scripts/hermetic-selftest.sh scripts/run-nightly-heavy.sh \
         .github/workflows/nightly.yml scripts/tool-matrix.env \
         tests/gates/fixtures/verification-baseline/cases.json \
         tests/gates/fixtures/verification-baseline/README.md; do
  if [ ! -f "$f" ]; then
    gate_fail "required verification-baseline file missing: $f"
  fi
done

if ! command -v python3 >/dev/null 2>&1; then
  gate_fail "python3 missing (stdlib helper required)"
fi

for s in scripts/run-hermetic.sh scripts/hermetic-selftest.sh scripts/run-nightly-heavy.sh; do
  if ! bash -n "$s"; then
    gate_fail "shell syntax error in $s"
  fi
done

out="$(python3 scripts/verification-baseline-check.py --self-test 2>&1)"
rc=$?
echo "$out"
if [ "$rc" -ne 0 ]; then
  gate_fail "verification-baseline self-test failed (exit $rc)"
fi

out="$(python3 scripts/verification-baseline-check.py 2>&1)"
rc=$?
echo "$out"
if [ "$rc" -ne 0 ]; then
  gate_fail "verification-baseline validation failed (exit $rc)"
fi

out="$(bash scripts/hermetic-selftest.sh 2>&1)"
rc=$?
echo "$out"
if [ "$rc" -ne 0 ]; then
  gate_fail "hermetic runner self-test failed (exit $rc)"
fi

# Nightly/T4 skeleton must either pass provisioning check or fail visibly by name.
out="$(bash scripts/run-nightly-heavy.sh --check-tools 2>&1)"
rc=$?
if [ "$rc" -eq 0 ]; then
  case "$out" in
    *"ok nightly-heavy: all required T4 tools present and version-pinned"*) ;;
    *) gate_fail "nightly tool check exited 0 without positive provisioning message" ;;
  esac
  echo "$out"
else
  case "$out" in
    *"FAIL nightly-heavy: missing required tool"*|*"FAIL nightly-heavy: version mismatch"*) ;;
    *) gate_fail "unprovisioned nightly tools did not fail visibly: $out" ;;
  esac
  echo "nightly-heavy provisioning check: visible failure verified (rc=$rc)"
fi

gate_ok "threat model, verification baseline, hermetic self-test and nightly skeleton valid"
