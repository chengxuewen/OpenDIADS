#!/usr/bin/env bash
# gate-provenance.sh -- the ported-module ledger and the tree must agree.
#
# Scope: the per-file port ledger covers donor files under <domain>/*.md. The donor
# root README.md is an index, not a design file, and is not a port target.
#
# Checks (bidirectional, so neither side can drift silently):
#   1. every donor design file has a ported counterpart listed in the ledger;
#   2. every ledger row names a ported file that exists on disk;
#   3. every ledger row names a donor source that still exists.
#
# Rationale (C0): NOTICE claimed a port existed while nothing proved which donor file
# each page came from. A ledger without a check is the same as no ledger.
set -uo pipefail
# shellcheck source=lib/gate-protocol.sh
source "$(dirname "$0")/lib/gate-protocol.sh"
gate_init
cd "$(dirname "$0")/.." || gate_fail "cannot cd to repo root"

ledger="docs/modules/PROVENANCE.md"
donor=".refinfo/weftik/docs/modules"

if [ ! -f "$ledger" ]; then
  printf 'FAIL %s missing\n' "$ledger"
  gate_fail "provenance ledger missing"
fi
if [ ! -d "$donor" ]; then
  gate_skip "donor tree .refinfo absent (gitignored, not in clean clone)" "maintainer restores .refinfo donor checkout; tracked clean-clone manifest lands in E0-13"
fi

fail=0
bad() { printf 'FAIL %s\n' "$*"; fail=1; }

# Only the rows inside the ledger section count; the "ours, not ported" table is excluded.
rows="$(sed -n '/^## Ledger/,/^## /p' "$ledger" | grep -oE '^\| `[^`]+` \|' | sed -E 's/^\| `([^`]+)` \|/\1/')"

# donor design files -> must be listed and ported
while IFS= read -r f; do
  rel="${f#"$donor"/}"
  printf '%s\n' "$rows" | grep -qxF "$rel" || bad "donor file not in ledger: $rel"
  [ -f "docs/modules/$rel" ] || bad "ported file missing on disk: docs/modules/$rel"
done < <(find "$donor" -mindepth 2 -name '*.md' | sort)

# ledger rows -> both sides must exist
n=0
while IFS= read -r rel; do
  [ -z "$rel" ] && continue
  n=$((n + 1))
  [ -f "docs/modules/$rel" ] || bad "ledger names a ported file that does not exist: $rel"
  [ -f "$donor/$rel" ] || bad "ledger names a donor source that does not exist: $rel"
done <<< "$rows"

if [ "$fail" -eq 0 ]; then
  printf 'ok provenance (%d ledger rows, all resolve)\n' "$n"
  printf 'gate-provenance: PASS\n'
  gate_ok "$n ledger rows resolve"
fi
printf 'gate-provenance: FAIL\n'
gate_fail "provenance ledger drift"