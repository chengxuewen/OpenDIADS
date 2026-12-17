#!/usr/bin/env bash
# run-hermetic.sh -- E0-7/D247 hermetic test runner.
#
# Usage: bash scripts/run-hermetic.sh -- <command...>
#
# Unique sandbox HOME/temp/XDG dirs, fixed test clock, network-syscall audit via
# strace, timeout with kill fallback, and cleanup on every exit/panic/signal path.
# Missing strace/timeout fails closed (never silently runs without hermetic guards).
# Exit: child exit code; 97 if a network syscall was detected; 124 timeout;
# 125 missing runner dependency; 2 usage.
set -uo pipefail

if [ "${1:-}" != "--" ] || [ "$#" -lt 2 ]; then
  echo "usage: bash scripts/run-hermetic.sh -- <command...>" >&2
  exit 2
fi
shift
command=("$@")

if ! command -v strace >/dev/null 2>&1; then
  echo "FAIL hermetic: strace missing; install strace (Linux hermetic backend)" >&2
  exit 125
fi
if ! command -v timeout >/dev/null 2>&1; then
  echo "FAIL hermetic: timeout (GNU coreutils) missing" >&2
  exit 125
fi

sandbox="$(mktemp -d "${TMPDIR:-/tmp}/opendiads-hermetic.XXXXXX")" || {
  echo "FAIL hermetic: cannot create sandbox" >&2
  exit 125
}
cleanup() { rm -rf "$sandbox"; }
trap 'cleanup' EXIT
trap 'cleanup; exit 130' INT
trap 'cleanup; exit 143' TERM

mkdir -p "$sandbox/home" "$sandbox/tmp" "$sandbox/cache" "$sandbox/config" \
  "$sandbox/data" "$sandbox/state" || {
  echo "FAIL hermetic: cannot create sandbox dirs" >&2
  exit 125
}

export HOME="$sandbox/home"
export TMPDIR="$sandbox/tmp"
export TMP="$sandbox/tmp"
export TEMP="$sandbox/tmp"
export XDG_CACHE_HOME="$sandbox/cache"
export XDG_CONFIG_HOME="$sandbox/config"
export XDG_DATA_HOME="$sandbox/data"
export XDG_STATE_HOME="$sandbox/state"
export TZ=UTC
export LC_ALL=C.UTF-8
export LANG=C.UTF-8
export SOURCE_DATE_EPOCH=1700000000
export OPENDIADS_TEST_CLOCK=1700000000
export OPENDIADS_HERMETIC=1
export http_proxy="http://127.0.0.1:9"
export https_proxy="http://127.0.0.1:9"
export HTTP_PROXY="$http_proxy"
export HTTPS_PROXY="$http_proxy"
export ALL_PROXY="$http_proxy"
export all_proxy="$http_proxy"
export no_proxy=""
export NO_PROXY=""

timeout_sec="${OPENDIADS_HERMETIC_TIMEOUT:-300}"
trace="$sandbox/net.strace"

timeout -k 5 "$timeout_sec" strace -f -qq -e trace=network -o "$trace" -- "${command[@]}"
rc=$?

if [ -f "$trace" ] && grep -Eq '(^|[[:space:]])(socket|connect|bind|listen|accept4?|sendto|recvfrom|sendmsg|recvmsg|setsockopt|getsockopt|getsockname|getpeername)\(' "$trace"; then
  echo "FAIL hermetic: network syscall detected (see syscall log below)" >&2
  grep -E '(socket|connect|bind|listen|accept4?|sendto|recvfrom|sendmsg|recvmsg|setsockopt|getsockopt|getsockname|getpeername)\(' "$trace" | head -5 >&2
  exit 97
fi

exit "$rc"
