#!/usr/bin/env bash
# gate-license.sh -- the four license surfaces must agree.
#
# Checks:
#   1. LICENSE exists and is the Apache License 2.0 text.
#   2. Cargo.toml declares the same SPDX id.
#   3. README.md carries a License section pointing at LICENSE.
#   4. NOTICE exists and names the same license.
#
# Rationale (C0): the README already pointed at LICENSE once with no file behind it.
# Consistency without a check is a mood.
set -uo pipefail
# shellcheck source=lib/gate-protocol.sh
source "$(dirname "$0")/lib/gate-protocol.sh"
gate_init
cd "$(dirname "$0")/.." || gate_fail "cannot cd to repo root"

fail=0
ok()   { printf 'ok %s\n' "$*"; }
bad()  { printf 'FAIL %s\n' "$*"; fail=1; }

# 1. LICENSE present and is Apache-2.0
if [ ! -f LICENSE ]; then
  bad "LICENSE file missing"
elif ! grep -q 'Apache License' LICENSE || ! grep -q 'Version 2.0' LICENSE; then
  bad "LICENSE is not the Apache-2.0 text"
else
  ok "LICENSE is Apache-2.0 text"
fi

# 2. Cargo.toml declares the same id
cargo_lic="$(grep -E '^license[[:space:]]*=' Cargo.toml | head -1 | sed -E 's/.*"(.*)".*/\1/')"
if [ "$cargo_lic" = "Apache-2.0" ]; then
  ok "Cargo.toml license = Apache-2.0"
else
  bad "Cargo.toml license is '${cargo_lic:-<missing>}', expected Apache-2.0"
fi

# 3. README has a License section referencing LICENSE
if ! grep -qE '^##+ License' README.md; then
  bad "README.md has no License section"
elif ! grep -q 'LICENSE' README.md; then
  bad "README.md License section does not reference LICENSE"
else
  ok "README.md License section references LICENSE"
fi

# 4. NOTICE present and names the license
if [ ! -f NOTICE ]; then
  bad "NOTICE file missing"
elif ! grep -q 'Apache License, Version 2.0' NOTICE; then
  bad "NOTICE does not name Apache-2.0"
else
  ok "NOTICE names Apache-2.0"
fi

if [ "$fail" -eq 0 ]; then
  printf 'gate-license: PASS\n'
  gate_ok "four license surfaces agree"
fi
printf 'gate-license: FAIL\n'
gate_fail "license surface mismatch"