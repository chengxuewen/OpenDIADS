#!/usr/bin/env bash
# gate-contract-sync.sh -- D229 contract-sole authority sync gate (E0-6).
# Wraps scripts/contract-sync-check.py (stdlib only): runs C0 fixture mutations first,
# then validates v1 contract <-> header/vendor/bindings projections and Phase 1 v2
# section anchors/extension rule. Fails closed on missing files/tool or checker errors.
set -uo pipefail
# shellcheck source=lib/gate-protocol.sh
source "$(dirname "$0")/lib/gate-protocol.sh"
gate_init
cd "$(dirname "$0")/.." || gate_fail "cannot cd to repo root"

for f in scripts/contract-sync-check.py docs/contracts/opendiads-bc.md \
         docs/contracts/opendiads-bc-v2.md \
         3rdparty/OpenDIADS-RTE/include/opendiads_bc.h \
         crates/opendiads-rte-sys/c89/include/opendiads_bc.h \
         crates/opendiads-rte-sys/src/bindings.rs \
          docs/contracts/runtime-limits-v1.md \
          tests/fixtures/input-limits/cases.json \
          tests/fixtures/input-limits/README.md \
          tests/gates/fixtures/contract-sync/cases.json; do
  if [ ! -f "$f" ]; then
    gate_fail "required contract-sync file missing: $f"
  fi
done

if ! command -v python3 >/dev/null 2>&1; then
  gate_fail "python3 missing (stdlib helper required)"
fi

out="$(python3 scripts/contract-sync-check.py --self-test 2>&1)"
rc=$?
echo "$out"
if [ "$rc" -ne 0 ]; then
  gate_fail "contract-sync self-test failed (exit $rc)"
fi

out="$(python3 scripts/contract-sync-check.py 2>&1)"
rc=$?
echo "$out"
if [ "$rc" -ne 0 ]; then
  gate_fail "contract/projection sync failed (exit $rc)"
fi

gate_ok "v1 projections synced, v2 phase-1 anchors + runtime-limits/corpus validated, C0 fixtures passed"
