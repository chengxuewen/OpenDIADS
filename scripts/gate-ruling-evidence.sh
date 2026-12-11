#!/usr/bin/env bash
# gate-ruling-evidence.sh -- a claim in the ledger names its evidence (C5).
#
# WHAT IT CHECKS
#   In every entry of .agents/memorys/decisions.md numbered APPLIES_FROM or later, a sentence
#   that says something is covered, tested or proven names the test or the command that does it.
#
#   It does NOT judge whether a claim is true. It refuses the shape that failed on 2026-12-11:
#   a ruling said a test covered the watchdog, and no test asserted anything.
#
# WHY AN ENTRY-NUMBER FLOOR
#   Entries written before the convention are not rewritten (the ledger is append-only). The
#   floor is the first entry minted after C5. Raise nothing else: the floor is the rule.
#
# SELF-TEST FIRST
#   Every run first plants a coverage claim with no test named in a scratch ledger and asserts
#   that the scan reddens on it, then stays green once a test is named. A check that cannot
#   fail is not a check (C0).
#
# Usage: bash scripts/gate-ruling-evidence.sh
set -uo pipefail
cd "$(dirname "$0")/.." || exit 2

LEDGER=".agents/memorys/decisions.md"
APPLIES_FROM=91
# A sentence that makes a coverage claim ...
CLAIM='covered by|stays covered|remains covered|is tested|are tested|tested by|verified by|proven by|is checked by|are checked by'
# ... must also carry one of these: a backticked name, a test command, or a script path.
NAMED='`[^`]+`|cargo test|--test |scripts/'

# scan <ledger> <floor>: prints every offending sentence, one per line.
scan() {
  awk -v from="$2" -v claim="$CLAIM" -v named="$NAMED" '
    /^## D[0-9]+:/ {
      n = $2; sub(/^D/, "", n); sub(/:$/, "", n)
      on = (n + 0 >= from + 0)
      next
    }
    on { text = text " " $0 }
    END {
      count = split(text, s, /[.!?] /)
      for (i = 1; i <= count; i++) {
        if (s[i] ~ claim && s[i] !~ named) print s[i]
      }
    }' "$1"
}

self_test() {
  local tmp bad good
  tmp="$(mktemp)"
  # EXIT fires after self_test's locals are gone, so the trap must tolerate an
  # unset tmp (set -u would otherwise report "tmp: unbound variable").
  trap 'rm -f "${tmp:-}"' EXIT

  printf '## D%s: self-test\nThe watchdog stays covered by the tests that supply time.\n' \
    "$APPLIES_FROM" > "$tmp"
  bad="$(scan "$tmp" "$APPLIES_FROM")"
  if [ -z "$bad" ]; then
    echo "gate-ruling-evidence self-test FAILED: a coverage claim with no named test was not caught"
    return 1
  fi

  printf '## D%s: self-test\nThe bound is covered by `tests/sched_watchdog.rs`.\n' \
    "$APPLIES_FROM" > "$tmp"
  good="$(scan "$tmp" "$APPLIES_FROM")"
  if [ -n "$good" ]; then
    echo "gate-ruling-evidence self-test FAILED: a named test was still flagged: $good"
    return 1
  fi
  echo "ok   ruling-evidence self-test: an unnamed claim is caught, a named one passes"
}

if [ ! -f "$LEDGER" ]; then
  echo "skip ruling-evidence (no ledger at $LEDGER)"
  exit 0
fi

self_test || exit 1

out="$(scan "$LEDGER" "$APPLIES_FROM")"
if [ -n "$out" ]; then
  echo "FAIL ruling-evidence: a claim names no test or command (name it, or call it an assumption):"
  printf '%s\n' "$out" | head -5
  exit 1
fi
echo "ok   ruling-evidence: every coverage claim from D${APPLIES_FROM} on names its test"
exit 0
