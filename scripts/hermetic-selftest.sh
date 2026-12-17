#!/usr/bin/env bash
# hermetic-selftest.sh -- C0 negative/positive proof for scripts/run-hermetic.sh (E0-7).
set -uo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT" || exit 2
ORIG_HOME="${HOME:-}"
ORIG_TMP="${TMPDIR:-}"
WORK="$(mktemp -d "${TMPDIR:-/tmp}/opendiads-hermetic-selftest.XXXXXX")" || exit 2
trap 'rm -rf "$WORK"' EXIT

fails=0
checks=0
pass() { checks=$((checks + 1)); }
fail() { checks=$((checks + 1)); fails=$((fails + 1)); echo "hermetic-selftest FAIL: $*"; }

probe='printf "%s\n%s\n" "$HOME" "$TMPDIR"; [ "$HOME" != "'"$ORIG_HOME"'" ] && [ "$HOME" != "$TMPDIR" ] && [ -d "$HOME" ] && [ -d "$TMPDIR" ] && touch "$HOME/p" "$TMPDIR/p" && [ "$SOURCE_DATE_EPOCH" = 1700000000 ] && [ "$OPENDIADS_TEST_CLOCK" = 1700000000 ] && [ "$TZ" = UTC ] && [ "$OPENDIADS_HERMETIC" = 1 ]'

# 1/2/3: isolation + fixed clock + cleanup after normal exit
out="$(bash scripts/run-hermetic.sh -- bash -c "$probe" 2>"$WORK/normal.err")"
rc=$?
if [ "$rc" -eq 0 ]; then pass; else fail "isolation probe failed rc=$rc: $(cat "$WORK/normal.err")"; fi
home="$(printf '%s\n' "$out" | sed -n '1p')"
tmp="$(printf '%s\n' "$out" | sed -n '2p')"
case "$home" in
  */opendiads-hermetic.*/home) pass ;;
  *) fail "HOME not replaced by unique sandbox: '$home'" ;;
esac
case "$tmp" in
  */opendiads-hermetic.*/tmp) pass ;;
  *) fail "TMPDIR not replaced by unique sandbox: '$tmp'" ;;
esac
if [ "$home" != "$ORIG_HOME" ] && [ "$tmp" != "$ORIG_TMP" ]; then pass; else fail "caller HOME/TMPDIR leaked"; fi
if [ -n "$home" ] && [ ! -e "$home" ] && [ ! -e "$tmp" ]; then pass; else fail "sandbox not cleaned after normal exit"; fi

# 4: cleanup after panic (nonzero exit)
out="$(bash scripts/run-hermetic.sh -- bash -c 'printf "%s\n" "$HOME"; exit 7' 2>"$WORK/panic.err")"
rc=$?
home="$(printf '%s\n' "$out" | sed -n '1p')"
if [ "$rc" -eq 7 ]; then pass; else fail "panic exit code not propagated: rc=$rc"; fi
if [ -n "$home" ] && [ ! -e "$home" ]; then pass; else fail "sandbox not cleaned after panic exit"; fi

# 5: cleanup after timeout (timeout -k fallback)
out="$(OPENDIADS_HERMETIC_TIMEOUT=1 bash scripts/run-hermetic.sh -- bash -c 'printf "%s\n" "$HOME"; sleep 5' 2>"$WORK/timeout.err")"
rc=$?
home="$(printf '%s\n' "$out" | sed -n '1p')"
if [ "$rc" -eq 124 ] || [ "$rc" -eq 137 ]; then pass; else fail "timeout not enforced: rc=$rc"; fi
if [ -n "$home" ] && [ ! -e "$home" ]; then pass; else fail "sandbox not cleaned after timeout"; fi

# 6: network syscall leak detected (negative proof)
out="$(bash scripts/run-hermetic.sh -- python3 -c 'import socket; s=socket.socket(); s.settimeout(0.1); s.connect(("127.0.0.1", 9))' 2>&1)"
rc=$?
if [ "$rc" -eq 97 ]; then pass; else fail "network leak not rejected: rc=$rc out=$out"; fi
case "$out" in
  *"FAIL hermetic: network syscall detected"*) pass ;;
  *) fail "network leak message missing: $out" ;;
esac

if [ "$fails" -ne 0 ]; then
  echo "hermetic-selftest: FAIL ($fails of $checks probes failed)"
  exit 1
fi
echo "ok hermetic-selftest: $checks probes passed (HOME/TMPDIR isolation, clock, cleanup/normal+panic+timeout, network leak red)"
exit 0
