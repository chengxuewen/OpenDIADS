#!/usr/bin/env bash
# gate-scheduling-contract.sh -- P1-3/D254-D257 N0/M0 scheduling contract freeze gate.
# Wraps scripts/scheduling-contract-check.py (stdlib): runs C0 fixtures then validates
# v2 contract, deployment-config-v1, project-yaml-v1, architecture, PLAN and ledger rows.
set -uo pipefail
# shellcheck source=lib/gate-protocol.sh
source "$(dirname "$0")/lib/gate-protocol.sh"
gate_init
cd "$(dirname "$0")/.." || gate_fail "cannot cd to repo root"

for f in scripts/scheduling-contract-check.py \
         docs/contracts/opendiads-bc-v2.md \
         docs/contracts/deployment-config-v1.md \
         docs/contracts/project-yaml-v1.md \
         docs/contracts/runtime-limits-v1.md \
         docs/architecture.md \
         docs/plans/v2-runtime/PLAN.md \
         docs/traceability/ledger.json \
         tests/gates/fixtures/scheduling-contract/cases.json \
         tests/gates/fixtures/scheduling-contract/README.md; do
  if [ ! -f "$f" ]; then
    gate_fail "required scheduling-contract file missing: $f"
  fi
done

if ! command -v python3 >/dev/null 2>&1; then
  gate_fail "python3 missing (stdlib helper required)"
fi

out="$(python3 scripts/scheduling-contract-check.py --self-test 2>&1)"
rc=$?
echo "$out"
if [ "$rc" -ne 0 ]; then
  gate_fail "scheduling-contract self-test failed (exit $rc)"
fi

out="$(python3 scripts/scheduling-contract-check.py 2>&1)"
rc=$?
echo "$out"
if [ "$rc" -ne 0 ]; then
  gate_fail "scheduling contract consistency check failed (exit $rc)"
fi

gate_ok "D254-D257 N0/M0 profile/native/error/matrix/schema anchors consistent; C0 fixtures passed"
