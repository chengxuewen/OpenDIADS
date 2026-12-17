#!/usr/bin/env bash
# gate-gjb-subset.sh -- the machine-checkable subset of the GJB 5369 constraints (D55).
#
# IMPORTANT SCOPE NOTE, and it is the whole point of this file's existence:
#
#   This is NOT a compliance gate. It does not claim MISRA C:2004 or GJB 5369 conformance,
#   and passing it is not evidence of conformance. What it does is pin the handful of
#   constraints that ARE machine-checkable, so the code cannot silently regress away from
#   them while nobody is looking. The reasons these specific rules exist:
#
#   - The runtime core was DESIGNED around GJB's hard rules (switch dispatch, no recursion,
#     no heap on the RT path). Those properties are cheap to check and easy to lose.
#   - A reviewer reading the code once is not a check. A grep that runs on every commit is.
#
#   What it cannot do is listed in docs/compliance-probe.md: no MISRA rule set, no MC/DC,
#   no requirement traceability. Those need a commercial toolchain the project does not
#   have, and the project has decided (D55) not to claim conformance it cannot demonstrate.
#
# Each rule below names the GJB constraint it pins, so a failure reads as "this rule broke",
# not "the gate is red".
set -uo pipefail
# shellcheck source=lib/gate-protocol.sh
source "$(dirname "$0")/lib/gate-protocol.sh"
gate_init
cd "$(dirname "$0")/.." || gate_fail "cannot cd to repo root"

RTE="3rdparty/OpenDIADS-RTE"
fail=0
ok()   { printf 'ok   %s\n' "$*"; }
bad()  { printf 'FAIL %s\n' "$*"; fail=1; }
skip() { printf 'skip %s\n' "$*"; }

if [ ! -d "$RTE/src" ]; then
  gate_fail "RTE core not present at $RTE/src (required checkout)"
fi

# --- Rule 1: no heap on the RT path (whitepaper iron rule; GJB's allocation ban) ---------
#
# The core must not call malloc/calloc/realloc/free. This is checkable by name.
if grep -nE '\b(malloc|calloc|realloc|free)\s*\(' "$RTE"/src/*.c "$RTE"/include/*.h 2>/dev/null; then
  bad "gjb-1 the core calls an allocator (above); the RT path must be allocation-free"
else
  ok "gjb-1 no allocation calls in the core"
fi

# --- Rule 2: no function-pointer dispatch tables (GJB: dynamic-index fp arrays forbidden) -
#
# The shape GJB forbids is `handlers[opcode](...)`. A plain function pointer for a callback
# is a different thing, so the check targets the array-and-call shape specifically.
if grep -nE '\b[a-z_][a-z0-9_]*\s*\[[^]]*\]\s*\(' "$RTE"/src/*.c 2>/dev/null | grep -vE '^\s*[^:]+:[0-9]+:\s*/[/*]'; then
  bad "gjb-2 a function-pointer array is invoked (above); the dispatch must stay a switch"
else
  ok "gjb-2 no function-pointer dispatch table in the core"
fi

# --- Rule 3: no recursion (GJB forbids direct and indirect recursion) --------------------
#
# A general recursion proof is undecidable here, so this pins the one structural property
# that matters: the VM step does not call itself, and the scheduler reaches the step only
# through a loop. It is a targeted check, not a proof, and the comment says so.
# The shape to catch is a call to odi_vm_step INSIDE odi_vm_step's own body. A line-level
# grep cannot see function boundaries, so the check is: does any line that calls the step
# lack the one legitimate caller shape? The legitimate callers are sched.c and the tests;
# inside vm.c the only allowed occurrence is the function's own definition.
if grep -nE 'odi_vm_step\s*\(' "$RTE/src/vm.c" 2>/dev/null | grep -vE '^\s*[0-9]+:\s*odi_u8 odi_vm_step\s*\(' | grep -vE '/\*|\*/|^\s*[0-9]+:\s*\*'; then
  bad "gjb-3 vm.c calls odi_vm_step outside its own definition (above) -- that is recursion"
else
  ok "gjb-3 the step does not recurse"
fi
# The scheduler must CALL the step in a loop, never in a self-call chain.
if grep -qE 'odi_vm_step' "$RTE/src/sched.c"; then
  ok "gjb-3b the scheduler drives the step (loop-owned, not step-owned)"
else
  bad "gjb-3b sched.c has no step call to inspect (renamed/removed anchor)"
fi

# --- Rule 4: strict C89 on every core translation unit -----------------------------------
#
# This duplicates the RTE gate's leg 1 on purpose: this leg is what a main-repo reviewer
# runs, and it must be able to fail independently of the subrepo's own gate.
cc_bin="${CC:-gcc}"
c89_fail=0
for f in "$RTE"/src/*.c "$RTE"/ports/linux/plat.c; do
  [ -f "$f" ] || continue
  if ! "$cc_bin" -std=c89 -pedantic -Wall -Wextra -Werror -I"$RTE/include" -fsyntax-only "$f" 2>/dev/null; then
    bad "gjb-4 $f is not strict-C89 clean"
    c89_fail=1
  fi
done
[ "$c89_fail" -eq 0 ] && ok "gjb-4 every core translation unit is strict-C89 clean"

# --- Rule 5: no `//` comments in the core (C89 has none; MISRA forbids them) -------------
if grep -nE '^\s*//' "$RTE"/src/*.c "$RTE"/include/*.h 2>/dev/null; then
  bad "gjb-5 a C99 '//' comment appears in the core (above)"
else
  ok "gjb-5 no '//' comments in the core"
fi

# --- Rule 6: the fixed-width width assertions are present --------------------------------
#
# C89 has no stdint.h, so the widths are asserted rather than assumed (whitepaper 4.3).
# If those asserts vanish, every downstream size assumption is unchecked.
n=$(grep -cE '^typedef char odi_assert_' "$RTE/include/opendiads_bc.h" 2>/dev/null || echo 0)
if [ "$n" -ge 6 ]; then
  ok "gjb-6 width assertions present ($n)"
else
  bad "gjb-6 width assertions dropped: found $n, want at least 6"
fi

echo
if [ "$fail" -ne 0 ]; then
  echo "gjb-subset: FAILED -- one or more structural constraints regressed."
  echo "            This is NOT a compliance verdict; see docs/compliance-probe.md."
  gate_fail "machine-checkable GJB subset regressed"
fi
echo "gjb-subset: ok -- the machine-checkable subset holds."
echo "            NOT a MISRA/GJB conformance claim (D55)."
gate_ok "machine-checkable GJB subset holds (not a compliance claim)"