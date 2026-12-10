#!/usr/bin/env bash
# gate-doc-recon.sh -- T-1 discipline leg: module docs must not carry stale copies of
# contract-normative values. Red/green proven: "five load rules" planted -> red; fixed -> green.
set -uo pipefail
cd "$(dirname "$0")/.." || exit 2
fail=0
check() {  # check <pattern> <file-glob> <why>
  local pat="$1" glob="$2" why="$3"
  local hits
  hits=$(grep -rInE "$pat" $glob 2>/dev/null | grep -v "docs/contracts/" || true)
  if [ -n "$hits" ]; then
    echo "gate-doc-recon: STALE COPY -- $why"
    echo "$hits" | head -5
    fail=1
  fi
}
# the known-rot census (grown per finding; each entry = one observed rot class)
check "five load rules|load rules 1-5|rule 1-5\)" "docs/modules/" "contract SS6 has had SIX load rules since D33"
check "6 IEC (61131-3 )?compilers|Six IEC" "docs/ .agents/ AGENTS.md" "IEC 61131-3 defines FIVE languages; 5 IEC + G-code = six frontends"
check "needs hardware or QEMU" "docs/" "D39 ruled QEMU out; Renode is the CI path"
check "D1-D2[0-9]\)" "docs/modules/" "ledger is at D47; stale range"
check "ports/<plat>/plat.c.*T-9" "docs/modules/" "T9/T10 are the golden tests; ports come from D24"
if [ "$fail" = 0 ]; then echo "gate-doc-recon: PASS -- no stale normative copies"; fi
exit $fail
