#!/usr/bin/env bash
# gate-i18n.sh -- C1 gate: artifacts English; only marked functional CJK literals allowed.
# Chat is exempt (not a file). Red/green proven: plant CJK -> red; remove -> green.
# `--self-test` plants a violation in a scratch tree and asserts red, then a marked line green.
set -uo pipefail
# shellcheck source=lib/gate-protocol.sh
source "$(dirname "$0")/lib/gate-protocol.sh"
gate_init
cd "$(dirname "$0")/.." || gate_fail "cannot cd to repo root"

# Scan these trees; skip vendor/build/ref.
ROOTS=(AGENTS.md README.md CONSTRAINTS.md SKILL.md docs .agents .opencode scripts)
# Per-line exemption markers (functional CJK only).
MARKERS='c1:allow:trigger|c1:allow:vocab'

scan() {
  local root="$1"
  [ -e "$root" ] || return 0
  grep -rInP --exclude-dir=node_modules --exclude-dir=.pixi --exclude-dir=__pycache__ \
    --exclude-dir=.git --exclude-dir=.codegraph --exclude-dir=.npm-prefix --exclude-dir=target \
    --exclude-dir=.refinfo \
    '[\x{3000}-\x{303F}\x{3400}-\x{4DBF}\x{4E00}-\x{9FFF}\x{FF00}-\x{FFEF}]' "$root" 2>/dev/null \
    | grep -vE "$MARKERS" || true
}

if [ "${1:-}" = "--self-test" ]; then
  tmp="$(mktemp -d)"; trap 'rm -rf "$tmp"' EXIT
  printf '# x\n这是一行中文注释\n' > "$tmp/red.md"  # c1:allow:trigger (self-test fixture)
  if [ -n "$(scan "$tmp")" ]; then echo "gate-i18n self-test: red planted -> RED ok"; else
    echo "gate-i18n self-test FAILED: planted CJK not caught"; gate_fail "self-test: planted CJK not caught"; fi
  printf '# x\n这是一行 <!-- c1:allow:trigger -->\n' > "$tmp/green.md"
  if [ -z "$(scan "$tmp/green.md")" ]; then echo "gate-i18n self-test: marked line -> GREEN ok"; else
    echo "gate-i18n self-test FAILED: marked line not exempt"; gate_fail "self-test: marked line not exempt"; fi
  gate_ok "self-test: red caught, marked line exempt"
fi

hits="$(for r in "${ROOTS[@]}"; do scan "$r"; done)"
if [ -n "$hits" ]; then
  echo "$hits"
  echo "gate-i18n: FAIL -- unmarked CJK above (C1). Mark functional literals or translate."
  gate_fail "unmarked CJK found (C1)"
fi
gate_ok "no unmarked CJK"