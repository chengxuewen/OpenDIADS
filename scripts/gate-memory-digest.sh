#!/usr/bin/env bash
# gate-memory-digest.sh — AGENTS.md memory digest must track the memorys it mirrors.
#
# The digest region is hand-maintained (targets.json: hand_maintained_hubs), so nothing
# regenerates it. This leg turns drift red: the newest D{n} in the digest must equal the
# newest D{n} in .agents/memorys/decisions.md.
#
# Red observed: digest said D1 while decisions.md held D22 (doc-audit 2026-12-09).

set -u
# shellcheck source=lib/gate-protocol.sh
source "$(dirname "$0")/lib/gate-protocol.sh"
gate_init

repo_root="$(cd "$(dirname "$0")/.." && pwd)"
agents_md="$repo_root/AGENTS.md"
decisions="$repo_root/.agents/memorys/decisions.md"

if [ ! -f "$agents_md" ] || [ ! -f "$decisions" ]; then
    echo "gate-memory-digest: AGENTS.md or decisions.md missing" >&2
    gate_fail "AGENTS.md or decisions.md missing"
fi

last_ledger="$(grep -oE '^## D[0-9]+' "$decisions" | tail -1 | grep -oE '[0-9]+')"
digest_last="$(sed -n '/BEGIN:agents-memory/,/END:agents-memory/p' "$agents_md" \
    | grep -oE '^- D[0-9]+' | head -1 | grep -oE '[0-9]+')"

if [ -z "$last_ledger" ]; then
    echo "gate-memory-digest: no D entries found in decisions.md" >&2
    gate_fail "no D entries found in decisions.md"
fi
if [ -z "$digest_last" ]; then
    echo "gate-memory-digest: no D entry in AGENTS.md digest region" >&2
    gate_fail "no D entry in AGENTS.md digest region"
fi

if [ "$digest_last" != "$last_ledger" ]; then
    echo "gate-memory-digest: digest at D${digest_last} but ledger at D${last_ledger} — update the digest region" >&2
    gate_fail "digest D${digest_last} != ledger D${last_ledger}"
fi

echo "gate-memory-digest: ok (digest D${digest_last} = ledger D${last_ledger})"
gate_ok "digest D${digest_last} = ledger D${last_ledger}"
