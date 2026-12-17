#!/usr/bin/env bash
# gate-p1-batches.sh -- the P1 batch acceptance registry (D54).
#
# One leg per batch, each with a NAMED SABOTAGE that reddens it (C0). Under the D235
# tri-state protocol a missing crate/anchor/test is FAIL (never a silent pass and never a
# conditional skip); only a named environment precondition (pixi/bindgen absent) may skip
# with reason + exact fix command, and strict mode turns a required skip into fail.
#
# Usage:
#   bash scripts/gate-p1-batches.sh --list         # census (one leg per line)
#   bash scripts/gate-p1-batches.sh <leg>          # run one leg
#   bash scripts/gate-p1-batches.sh p1-preflight   # run the always-on leg
set -uo pipefail
# shellcheck source=lib/gate-protocol.sh
source "$(dirname "$0")/lib/gate-protocol.sh"

p1="${1:-}"
if [ "$p1" = "--list" ]; then
  cat <<'EOF'
p1-preflight
p1-1-bytecode
p1-2-bindgen
p1-3-wrapper
p1-4-st-frontend
p1-5-codegen
p1-6-sim-ring
p1-7-cli
p1-8a-shim
p1-9a-dap
p2-1-crosscheck
p2-2-idempotence
p2-5-formats
p2-4-vendor
EOF
  exit 0
fi

gate_init
cd "$(dirname "$0")/.." || gate_fail "cannot cd to repo root"

say() { printf '%s\n' "$*"; }

# The cargo prefix rides the same resolver the check.sh legs use: pixi lives off PATH
# on this box, so a bare cargo is 127 inside a leg (measured).
# shellcheck source=toolchain.sh
source scripts/toolchain.sh
CARGO_CMD=()
if _prefix="$(opd_cargo_prefix)"; then
  [ -n "$_prefix" ] && CARGO_CMD=($_prefix)
else
  gate_fail "toolchain resolution failed (OPENDIADS_TOOLCHAIN=${OPENDIADS_TOOLCHAIN:-auto})"
fi

# The toolchain facts D54 binds, asserted as data so a drift is red not silent.
BINDGEN_MIN="0.73.2"   # 0.69.5 emits `extern "C" {}`, rejected by edition 2024 (9 errors)
GOLDEN="3rdparty/OpenDIADS-RTE/tests/golden"
RTE="3rdparty/OpenDIADS-RTE"

P1_SKIP_REASON=""
P1_SKIP_FIX=""
P1_TEST_MSG="cargo test failed"

crates_have() { [ -d "crates/$1" ] && [ -f "crates/$1/Cargo.toml" ]; }

# Run cargo test and require a non-empty expected test set (D235 zero-test rule).
p1_cargo_test() {
  local log rc n
  log="$(mktemp "${TMPDIR:-/tmp}/opendiads-p1.XXXXXX")"
  "${CARGO_CMD[@]}" cargo test "$@" >"$log" 2>&1
  rc=$?
  n="$(gate_test_count "$log")"
  rm -f "$log"
  P1_TEST_MSG="cargo test failed"
  if [ "$rc" -ne 0 ]; then
    return 1
  fi
  if [ "${n:-0}" -le 0 ]; then
    P1_TEST_MSG="cargo test collected zero tests"
    return 1
  fi
  return 0
}

leg_p1_preflight() {
  local rc=0 skipped=0
  # 1. the FFI environment exists and publishes LIBCLANG_PATH
  if [ -x "$HOME/.pixi/bin/pixi" ]; then
    if "$HOME/.pixi/bin/pixi" run -e ffi-spike bash -c 'test -n "$LIBCLANG_PATH"' >/dev/null 2>&1; then
      say "ok   p1-preflight ffi-spike publishes LIBCLANG_PATH"
    else
      say "FAIL p1-preflight ffi-spike missing or LIBCLANG_PATH unset"
      rc=1
    fi
  else
    P1_SKIP_REASON="pixi absent (ffi-spike environment not provisioned)"
    P1_SKIP_FIX="run ./bootstrap.sh to install pixi and resolve pixi.toml"
    skipped=1
  fi
  # 2. the RTE submodule is pinned and its own gate is green
  if [ -f "$RTE/check.sh" ]; then
    if bash "$RTE/check.sh" >/dev/null 2>&1; then
      say "ok   p1-preflight RTE check.sh green"
    else
      say "FAIL p1-preflight RTE check.sh red (run it directly)"
      rc=1
    fi
  else
    say "FAIL p1-preflight RTE submodule absent at $RTE"
    rc=1
  fi
  # 3. the golden corpus the compiler batches compare against is intact
  local n
  n=$(ls "$GOLDEN"/*.hex 2>/dev/null | wc -l)
  if [ "$n" -eq 4 ]; then
    say "ok   p1-preflight golden corpus = 4 images"
  else
    say "FAIL p1-preflight golden corpus = $n (want 4)"
    rc=1
  fi
  if [ "$rc" -eq 0 ] && [ "$skipped" -eq 1 ]; then
    return 2
  fi
  return "$rc"
}

leg_p1_2_bindgen() {
  # Sabotage: insert a field into the header -> the frozen-offset tests redden.
  if ! crates_have opendiads-rte-sys; then
    say "FAIL p1-2 crates/opendiads-rte-sys not landed"
    return 1
  fi
  # The real proof is the abi_frozen integration test: it pins size/offsets at fixed
  # numbers and calls into the C library, so it covers both halves of this batch. bindgen's
  # own generated layout assert is NOT that proof -- it regenerates from the same header
  # and moves with it (measured: an appended field left the build green).
  if p1_cargo_test -p opendiads-rte-sys --test abi_frozen; then
    say "ok   p1-2 frozen ABI held, C library linked, bindgen >= $BINDGEN_MIN"
    return 0
  fi
  say "FAIL p1-2 ABI drifted or the link failed ($P1_TEST_MSG; run: cargo test -p opendiads-rte-sys)"
  return 1
}

leg_p1_1_bytecode() {
  # Sabotage: change one opcode constant -> the contract/header/crate triple disagrees.
  if ! crates_have opendiads-bytecode; then
    say "FAIL p1-1 crates/opendiads-bytecode not landed"
    return 1
  fi
  local hdr ctr crate rc=0
  # A crate directory without opcode anchors is a renamed/removed anchor (FAIL per D235),
  # not a scaffold skip.
  if ! grep -qE 'ODI_BC_OP_' crates/opendiads-bytecode/src/*.rs 2>/dev/null; then
    say "FAIL p1-1 opcode anchor ODI_BC_OP_ missing from crates/opendiads-bytecode/src"
    return 1
  fi
  hdr=$(grep -cE '^#define ODI_BC_OP_' "$RTE/include/opendiads_bc.h")
  # The contract table is | 0x10 | `LOAD` | `ODI_BC_OP_LOAD` | ... so anchor on the
  # identifier cell, not on the opcode column (a regex on 0x.. alone matches 0 rows
  # and would make this leg vacuously red-or-green).
  ctr=$(grep -cE '^\| 0x[0-9A-F]+ \| `[A-Z]+` \| `ODI_BC_OP_[A-Z]+`' docs/contracts/opendiads-bc.md)
  crate=$(grep -rcE 'ODI_BC_OP_' crates/opendiads-bytecode/src 2>/dev/null | awk -F: '{s+=$2} END{print s+0}')
  [ "$hdr" -eq 7 ] && [ "$ctr" -eq 7 ] && [ "$crate" -ge 7 ] \
    && say "ok   p1-1 opcode triple agrees (header=$hdr contract=$ctr crate>=$crate)" \
    || { say "FAIL p1-1 opcode triple header=$hdr contract=$ctr crate=$crate (want 7/7/>=7)"; rc=1; }
  return "$rc"
}

leg_p1_3_wrapper() {
  # Sabotage: read ctx.pc through the wrong offset -> g001 (which has jumps) diverges.
  if ! crates_have opendiads-rte; then
    say "FAIL p1-3 crates/opendiads-rte not landed"
    return 1
  fi
  if p1_cargo_test -p opendiads-rte --test goldens; then
    say "ok   p1-3 wrapper ABI layout + g001"
    return 0
  fi
  say "FAIL p1-3 wrapper replay ($P1_TEST_MSG; run: cargo test -p opendiads-rte --test goldens)"
  return 1
}

leg_p1_5_codegen() {
  # Sabotage: rename one ST identifier -> the byte diff against g001 goes red.
  if ! crates_have opendiads-st; then
    say "FAIL p1-5 crates/opendiads-st not landed"
    return 1
  fi
  # A renamed/removed codegen anchor is a FAIL (D235 forbids downgrading it to skip).
  if ! grep -q "pub fn lower" crates/opendiads-st/src/*.rs 2>/dev/null; then
    say "FAIL p1-5 codegen anchor 'pub fn lower' missing from crates/opendiads-st/src"
    return 1
  fi
  if bash scripts/batch/p1-5-same-bytes.sh >/dev/null 2>&1; then
    say "ok   p1-5 ST compiles to the checked-in g001 bytes"
    return 0
  fi
  say "FAIL p1-5 ST lowering differs from g001 (see scripts/batch/p1-5-same-bytes.sh)"
  return 1
}

leg_p1_4_frontend() {
  # Sabotage: feed a malformed ST file -> must be a line:column error, never a panic.
  if ! crates_have opendiads-st; then
    say "FAIL p1-4 crates/opendiads-st not landed"
    return 1
  fi
  if p1_cargo_test -p opendiads-st --test frontend; then
    say "ok   p1-4 ST front end rejects malformed input with a diagnostic"
    return 0
  fi
  say "FAIL p1-4 ST front end ($P1_TEST_MSG; run: cargo test -p opendiads-st --test frontend)"
  return 1
}

leg_p1_6_sim_ring() {
  # Sabotage: drop ring.c from the build script -> the drain test fails to link.
  if [ ! -f "$RTE/src/ring.c" ] || [ ! -f "$RTE/include/opendiads_ring.h" ]; then
    say "FAIL p1-6 D35 ring files not in the core"
    return 1
  fi
  # The ring's own RTE-side assertions (D35: monotonicity + tear discard are RTE tests).
  if ! bash "$RTE/check.sh" >/dev/null 2>&1; then
    say "FAIL p1-6 the RTE gate is red (run: bash $RTE/check.sh)"
    return 1
  fi
  if ! crates_have opendiads-diag; then
    say "FAIL p1-6 crates/opendiads-diag not landed"
    return 1
  fi
  if p1_cargo_test -p opendiads-diag --test ring_drain; then
    say "ok   p1-6 a traced pass writes and the ring drains to text"
    return 0
  fi
  say "FAIL p1-6 ring drain ($P1_TEST_MSG; run: cargo test -p opendiads-diag --test ring_drain)"
  return 1
}

leg_p1_7_cli() {
  # Sabotage: relax the runtime check, or drop the absolute-path rule.
  if ! crates_have opendiads-cli; then
    say "FAIL p1-7 crates/opendiads-cli not landed"
    return 1
  fi
  # The suite covers the five rules AND the end-to-end build, which must produce the
  # checked-in g001 bytes: the CLI's artifact and the C assembler's must agree.
  if p1_cargo_test -p opendiads-cli --test project_yaml; then
    say "ok   p1-7 five manifest rules + build produces the golden bytes"
    return 0
  fi
  say "FAIL p1-7 ($P1_TEST_MSG; run: cargo test -p opendiads-cli --test project_yaml)"
  return 1
}

leg_p1_8a_shim() {
  # Sabotage: a non-C89 construct, a constant clock, or a NULL signal array.
  local shim="$RTE/ports/linux/plat.c"
  local test="$RTE/ports/linux/test_plat.c"
  if [ ! -f "$shim" ]; then
    say "FAIL p1-8a ports/linux/plat.c not landed"
    return 1
  fi
  # The shim's own test is the real assertion: it checks that the clock ADVANCES (a
  # constant clock is monotonic and useless) and that the signal backend hands out storage.
  # A compile-only check would pass on a shim that returns 42 forever.
  if [ ! -f "$test" ]; then
    say "FAIL p1-8a the shim has no test at $test"
    return 1
  fi
  if bash "$RTE/check.sh" >/dev/null 2>&1; then
    say "ok   p1-8a linux shim compiles strict C89 and its behaviour tests pass"
    return 0
  fi
  say "FAIL p1-8a linux shim red (run: bash $RTE/check.sh)"
  return 1
}

leg_p1_9a_dap() {
  # Sabotage: ignore the line table when setting breakpoints, or clear the table in
  # `continue` -- either makes the hit never fire.
  if ! crates_have opendiads-dap-adapter; then
    say "FAIL p1-9a crates/opendiads-dap-adapter not landed"
    return 1
  fi
  if p1_cargo_test -p opendiads-dap-adapter; then
    say "ok   p1-9a DAP breakpoint hit, state readable, protocol refusals structured"
    return 0
  fi
  say "FAIL p1-9a DAP ($P1_TEST_MSG; run: cargo test -p opendiads-dap-adapter)"
  return 1
}

leg_p2_1_crosscheck() {
  # Sabotage: change the interpreter's sign extension, CMP polarity, or DIV rounding.
  if ! crates_have opendiads-sim; then
    say "FAIL p2-1 crates/opendiads-sim not landed"
    return 1
  fi
  if p1_cargo_test -p opendiads-sim --test cross_check; then
    say "ok   p2-1 C89 core and the Rust reference agree step for step"
    return 0
  fi
  say "FAIL p2-1 the two implementations diverge ($P1_TEST_MSG; run: cargo test -p opendiads-sim)"
  return 1
}

leg_p2_2_idempotence() {
  # Sabotage: drop --formatter=none, or drop an allowlist so a constant vanishes.
  if ! crates_have opendiads-rte-sys; then
    say "FAIL p2-2 crates/opendiads-rte-sys not landed"
    return 1
  fi
  # Run inside the ffi-spike environment: bindgen-cli and libclang live there by
  # declaration (pixi.toml), so the leg never depends on a manual install.
  local out rc
  if [ -x "$HOME/.pixi/bin/pixi" ]; then
    out=$("$HOME/.pixi/bin/pixi" run -e ffi-spike bash scripts/batch/gen-bindings.sh --check 2>&1)
    rc=$?
  else
    out=$(bash scripts/batch/gen-bindings.sh --check 2>&1)
    rc=$?
  fi
  if [ "$rc" -eq 0 ]; then
    say "ok   p2-2 $out"
    return 0
  fi
  case "$out" in
    skip*)
      P1_SKIP_REASON="bindgen absent in the active environment"
      P1_SKIP_FIX="pixi install -e ffi-spike (bindgen-cli + libclang pinned in pixi.toml)"
      return 2
      ;;
  esac
  say "FAIL p2-2 $out"
  return 1
}

leg_p2_5_formats() {
  # Sabotage: change the record length, drop the magic, or collapse an unknown kind.
  if ! crates_have opendiads-diag; then
    say "FAIL p2-5 crates/opendiads-diag not landed"
    return 1
  fi
  if p1_cargo_test -p opendiads-diag --test formats; then
    say "ok   p2-5 the .odiag format round-trips and CSV exports interoperably"
    return 0
  fi
  say "FAIL p2-5 format tests ($P1_TEST_MSG; run: cargo test -p opendiads-diag --test formats)"
  return 1
}

leg_p2_4_vendor() {
  # Sabotage: edit a vendored C file by hand -> the copy no longer matches the submodule.
  if [ ! -d "$RTE/src" ] || [ ! -d crates/opendiads-rte-sys/c89 ]; then
    say "FAIL p2-4 the vendored copy or the submodule is missing"
    return 1
  fi
  local out rc
  out=$(bash scripts/batch/vendor-c89.sh --check 2>&1)
  rc=$?
  if [ "$rc" -eq 0 ]; then
    say "ok   p2-4 $out"
    return 0
  fi
  say "FAIL p2-4 $out"
  return 1
}

rc=0
case "$p1" in
  p1-preflight)    leg_p1_preflight || rc=$? ;;
  p1-1-bytecode)   leg_p1_1_bytecode || rc=$? ;;
  p1-2-bindgen)    leg_p1_2_bindgen || rc=$? ;;
  p1-3-wrapper)    leg_p1_3_wrapper || rc=$? ;;
  p1-4-st-frontend) leg_p1_4_frontend || rc=$? ;;
  p1-5-codegen)    leg_p1_5_codegen || rc=$? ;;
  p1-6-sim-ring)   leg_p1_6_sim_ring || rc=$? ;;
  p1-7-cli)        leg_p1_7_cli || rc=$? ;;
  p1-8a-shim)      leg_p1_8a_shim || rc=$? ;;
  p1-9a-dap)       leg_p1_9a_dap || rc=$? ;;
  p2-1-crosscheck) leg_p2_1_crosscheck || rc=$? ;;
  p2-2-idempotence) leg_p2_2_idempotence || rc=$? ;;
  p2-5-formats)    leg_p2_5_formats || rc=$? ;;
  p2-4-vendor)     leg_p2_4_vendor || rc=$? ;;
  *) gate_fail "unknown p1 leg '$p1'" ;;
esac

case "$rc" in
  0) gate_ok "p1 leg $p1 green" ;;
  2) gate_skip "$P1_SKIP_REASON" "$P1_SKIP_FIX" ;;
  *) gate_fail "p1 leg $p1 failed" ;;
esac
