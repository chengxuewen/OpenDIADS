#!/usr/bin/env bash
# provision-cross.sh -- obtain the tools the steel target needs (D68, D73, D74).
#
# The work lives in scripts/tools/tools.py: one declarative table, four verbs, mirror overrides
# and a download cache. This file is only the shell entry point a user is told to run, kept so
# the instruction in bootstrap.sh and the plan does not change.
#
# What it obtains:
#   arm-gcc   the ARM compiler, unpacked (no install, no password)
#   renode    the Cortex-M simulator, portable archive (no install), made offline-capable
#
# Usage: bash scripts/provision-cross.sh [--check-only] [--list]
set -uo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.." || exit 2

python_bin="python3"
if ! command -v "$python_bin" >/dev/null 2>&1; then
  echo "FAIL python3 is required (it is already a dependency: pixi.toml declares python 3.12)"
  exit 1
fi

case "${1:-}" in
  --list)
    exec "$python_bin" scripts/tools/tools.py list
    ;;
  --check-only)
    echo "== provision-cross: what is declared and what is present (nothing is fetched)"
    "$python_bin" scripts/tools/tools.py list
    echo ""
    echo "A real run would fetch and unpack every row marked 'missing'."
    exit 0
    ;;
esac

rc=0
for tool in arm-gcc renode; do
  echo "== $tool"
  if ! "$python_bin" scripts/tools/tools.py install "$tool"; then
    rc=1
  fi
done

echo ""
if [ "$rc" -ne 0 ]; then
  echo "FAIL one or more tools did not install; the messages above name which and why"
  exit 1
fi
echo "cross tools ready:"
"$python_bin" scripts/tools/tools.py list
echo ""
echo "next: bash scripts/gate-steel.sh   (skips visibly until these tools exist)"
exit 0