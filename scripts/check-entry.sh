#!/usr/bin/env bash
# check-entry.sh -- the entry front door contract (opendiads.sh).
# Verifies the exit-code + toolchain-mode contract so it cannot silently drift:
#   -h                                 -> 0
#   no args                            -> 2
#   version                            -> 0
#   OPENDIADS_TOOLCHAIN=native <bad>   -> 127 (bad command on system PATH)
#   OPENDIADS_TOOLCHAIN=bogus          -> 2
#   OPENDIADS_TOOLCHAIN=pixi  (no pixi)-> 127
set -uo pipefail
# shellcheck source=lib/gate-protocol.sh
source "$(dirname "$0")/lib/gate-protocol.sh"
gate_init
cd "$(dirname "$0")/.." || gate_fail "cannot cd to repo root"
rc=0

chk() {  # chk <label> <expected> <actual>
  if [ "$2" = "$3" ]; then echo "check-entry: ok $1 (=$3)"; else echo "check-entry: FAIL $1 expected=$2 actual=$3"; rc=1; fi
}

./opendiads.sh -h >/dev/null 2>&1; chk "-h" 0 $?
./opendiads.sh  >/dev/null 2>&1; chk "no-args" 2 $?
./opendiads.sh version >/dev/null 2>&1; chk "version" 0 $?

# bad-mode guard is toolchain-independent
OPENDIADS_TOOLCHAIN=bogus ./opendiads.sh true >/dev/null 2>&1; chk "bad-mode" 2 $?

# forced native runs the argv directly: an absent command is a shell 127
OPENDIADS_TOOLCHAIN=native ./opendiads.sh __opendiads_no_such_cmd__ >/dev/null 2>&1; chk "native-forward-127" 127 $?

# forced pixi without pixi must refuse (127), not silently fall back.
# Run with a stripped PATH/HOME so the check executes even when pixi is installed.
presence_tmp="$(mktemp -d "${TMPDIR:-/tmp}/opendiads-entry.XXXXXX")"
ln -s "$(command -v dirname)" "$presence_tmp/dirname"
env PATH="$presence_tmp" HOME="$presence_tmp/nohome" OPENDIADS_TOOLCHAIN=pixi \
  "$BASH" ./opendiads.sh true >/dev/null 2>&1
chk "pixi-required-127" 127 $?
rm -rf "$presence_tmp"

if [ "$rc" -eq 0 ]; then
  gate_ok "entry contract"
else
  gate_fail "entry contract failed"
fi