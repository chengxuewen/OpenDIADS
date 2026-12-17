#!/usr/bin/env bash
# gate-traceability.sh -- D226/D230 ruling/slice traceability gate.
# Wraps scripts/traceability-check.py (stdlib only), runs the C0 negative fixtures first,
# then validates the canonical ledger and generated-view freshness. Fails closed on a
# missing ledger/helper/view/tool or malformed ledger output.
set -uo pipefail
# shellcheck source=lib/gate-protocol.sh
source "$(dirname "$0")/lib/gate-protocol.sh"
gate_init
cd "$(dirname "$0")/.." || gate_fail "cannot cd to repo root"

for f in scripts/traceability-check.py docs/traceability/ledger.json \
         docs/traceability/README.md docs/traceability.md; do
  if [ ! -f "$f" ]; then
    gate_fail "required traceability file missing: $f"
  fi
done

if ! command -v python3 >/dev/null 2>&1; then
  gate_fail "python3 missing (stdlib helper required)"
fi

out="$(python3 scripts/traceability-check.py --self-test 2>&1)"
rc=$?
echo "$out"
if [ "$rc" -ne 0 ]; then
  gate_fail "traceability self-test failed (exit $rc)"
fi

out="$(python3 scripts/traceability-check.py 2>&1)"
rc=$?
echo "$out"
if [ "$rc" -ne 0 ]; then
  gate_fail "ledger validation or view freshness failed (exit $rc)"
fi

gate_ok "ledger validated, view current, C0 self-tests passed"
