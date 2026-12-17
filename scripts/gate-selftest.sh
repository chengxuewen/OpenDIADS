#!/usr/bin/env bash
# gate-selftest.sh -- C0 negative self-tests for the D235 gate protocol (E0-3).
#
# Plants each failure the protocol must catch and asserts the parent runner fails
# closed: required skip under strict, local skip counted not ok, optional whitelist
# skip recorded, missing/malformed/duplicate result, skip without fix, exit-code
# mismatch, child stdout forgery, zero-test leg, non-empty test leg, missing
# script, unknown leg, strict subset refusal, registry census sanity, report
# artifact generation, and the real partial-run path.
#
# Red/green proof: every negative was observed red while implementing the
# protocol (see the E0-3 task card evidence); this script re-proves them on
# every gate run.
set -uo pipefail
SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
# shellcheck source=lib/gate-protocol.sh
source "$SCRIPT_DIR/lib/gate-protocol.sh"
# shellcheck source=lib/gate-runner.sh
source "$SCRIPT_DIR/lib/gate-runner.sh"
gate_init
cd "$SCRIPT_DIR/.." || gate_fail "cannot cd to repo root"

FIXTURE_TMP="$(mktemp -d "${TMPDIR:-/tmp}/opendiads-gate-selftest.XXXXXX")"
# gate_init owns the EXIT trap; clean the fixture dir explicitly at every exit path.
cleanup() { rm -rf "$FIXTURE_TMP"; }
trap 'cleanup; gate_on_exit $?' EXIT

FAILS=0
CHECKS=0
LAST_OUT=""
LAST_RC=0
SUM_OUT=""
SUM_RC=0

pass() { CHECKS=$((CHECKS + 1)); }
fail_case() { CHECKS=$((CHECKS + 1)); FAILS=$((FAILS + 1)); printf 'selftest FAIL: %s\n' "$*"; }

run_case() {  # run_case <name> <strict 0|1> <func> <required|optional>
  local name="$1" strict="$2" func="$3" req="$4" work="$FIXTURE_TMP/case-$1"
  rm -rf "$work"
  mkdir -p "$work"
  gate_runner_init "$strict" "$work/results.tsv" "$work" ""
  gate_runner_run_leg "$name" "$req" "fixture-meta" "$func" > "$work/out" 2>&1
  LAST_RC=$?
  LAST_OUT="$(cat "$work/out")"
  gate_runner_summary > "$work/summary" 2>&1
  SUM_RC=$?
  SUM_OUT="$(cat "$work/summary")"
}

expect_contains() {  # expect_contains <label> <haystack> <needle>
  case "$2" in
    *"$3"*) pass ;;
    *) fail_case "$1: missing '"$3"' in output" ;;
  esac
}

expect_not_contains() {
  case "$2" in
    *"$3"*) fail_case "$1: unexpected '"$3"' in output" ;;
    *) pass ;;
  esac
}

# --- fixture legs -----------------------------------------------------------
fixture_skip_required() { gate_init; gate_skip "planted required-leg skip" "fix: run true"; }
fixture_skip_optional() { gate_init; gate_skip "planted optional-leg skip" "fix: run true"; }
fixture_ok()            { gate_init; gate_ok "fixture ok"; }
fixture_silent()        { :; }
fixture_malformed()     { printf 'ok everything\n' > "$OPENDIADS_GATE_RESULT"; exit 0; }
fixture_duplicate()     { printf 'status=ok\nstatus=ok\n' > "$OPENDIADS_GATE_RESULT"; exit 0; }
fixture_skip_no_fix()   { gate_init; gate_skip "planted skip without fix"; }
fixture_exit_mismatch() { printf 'status=ok\n' > "$OPENDIADS_GATE_RESULT"; exit 1; }
fixture_forge()         { printf 'status=ok\nok other-leg\n'; exit 0; }
fixture_zero_tests() {
  gate_init
  local log="$FIXTURE_TMP/zero.log"
  printf 'test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n' > "$log"
  if gate_require_tests "$log"; then gate_ok "zero-test fixture"; else gate_fail "zero-test leg collected zero tests"; fi
}
fixture_positive_tests() {
  gate_init
  local log="$FIXTURE_TMP/positive.log"
  printf 'test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s\n' > "$log"
  if gate_require_tests "$log"; then gate_ok "positive-test fixture"; else gate_fail "positive tests were rejected"; fi
}
fixture_missing_script() { gate_init; bash scripts/definitely-missing-gate-script.sh; }

# 1. strict required skip -> fail
run_case c1-strict-skip 1 fixture_skip_required required
[ "$LAST_RC" -ne 0 ] && [ "$GR_FAIL" -eq 1 ] && [ "$GR_SKIP" -eq 0 ] && pass \
  || fail_case "strict required skip was not converted to fail"
[ "$SUM_RC" -ne 0 ] && pass || fail_case "strict summary was green with required skip"
expect_contains "strict skip reason" "$LAST_OUT" "required leg skipped in strict mode"

# 2. local required skip -> counted separately, never ok
run_case c2-local-skip 0 fixture_skip_required required
[ "$LAST_RC" -eq 0 ] && [ "$GR_SKIP" -eq 1 ] && [ "$GR_OK" -eq 0 ] && pass \
  || fail_case "local required skip was not counted as skip"
expect_contains "local skip line" "$LAST_OUT" "[skip] c2-local-skip"
expect_not_contains "local skip not ok" "$LAST_OUT" "[ok] c2-local-skip"
expect_contains "local skip list" "$SUM_OUT" "c2-local-skip [required]"

# 3. strict optional skip -> allowed and recorded
run_case c3-optional-skip 1 fixture_skip_optional optional
[ "$LAST_RC" -eq 0 ] && [ "$GR_OPT_SKIP" -eq 1 ] && [ "$GR_FAIL" -eq 0 ] && [ "$SUM_RC" -eq 0 ] && pass \
  || fail_case "whitelisted optional skip should be allowed in strict mode"
expect_contains "optional skip line" "$LAST_OUT" "[skip] c3-optional-skip (optional)"
expect_contains "optional skip recorded" "$SUM_OUT" "optional_skip=1"
expect_contains "optional metadata recorded" "$SUM_OUT" "fixture-meta"

# 4. missing result (silent exit 0) -> fail
run_case c4-silent 1 fixture_silent required
[ "$GR_FAIL" -eq 1 ] && pass || fail_case "silent leg exit 0 without result was accepted"
expect_contains "missing result reason" "$LAST_OUT" "missing result file"

# 5. malformed result line -> fail
run_case c5-malformed 1 fixture_malformed required
[ "$GR_FAIL" -eq 1 ] && pass || fail_case "malformed result was accepted"
expect_contains "malformed reason" "$LAST_OUT" "malformed result line"

# 6. duplicate result key -> fail
run_case c6-duplicate 1 fixture_duplicate required
[ "$GR_FAIL" -eq 1 ] && pass || fail_case "duplicate result key was accepted"
expect_contains "duplicate reason" "$LAST_OUT" "duplicate result key"

# 7. skip without fix -> fail
run_case c7-skip-no-fix 1 fixture_skip_no_fix required
[ "$GR_FAIL" -eq 1 ] && pass || fail_case "skip without fix command was accepted"
expect_contains "skip-no-fix reason" "$LAST_OUT" "skip without fix command"

# 8. exit-code mismatch -> fail
run_case c8-exit-mismatch 1 fixture_exit_mismatch required
[ "$GR_FAIL" -eq 1 ] && pass || fail_case "exit-code/status mismatch was accepted"
expect_contains "mismatch reason" "$LAST_OUT" "status=ok but exit code 1"

# 9. child stdout cannot forge status
run_case c9-forge 1 fixture_forge required
[ "$GR_FAIL" -eq 1 ] && pass || fail_case "child stdout without structured result was accepted"
expect_not_contains "forged status line ignored" "$LAST_OUT" "[ok] other-leg"
expect_contains "child output sanitized" "$LAST_OUT" "  | ok other-leg"

# 10. zero-test leg -> fail; positive test set -> pass
run_case c10-zero-tests 1 fixture_zero_tests required
[ "$GR_FAIL" -eq 1 ] && pass || fail_case "zero-test leg was accepted"
expect_contains "zero-test reason" "$LAST_OUT" "zero tests"
run_case c11-positive-tests 1 fixture_positive_tests required
[ "$GR_OK" -eq 1 ] && [ "$GR_FAIL" -eq 0 ] && pass || fail_case "positive-test leg was rejected"
printf 'test result: ok. 0 passed; 0 failed;\n' > "$FIXTURE_TMP/zero-only.log"
[ "$(gate_test_count "$FIXTURE_TMP/zero-only.log")" = "0" ] && pass || fail_case "gate_test_count did not report 0"
gate_require_tests "$FIXTURE_TMP/zero-only.log" && fail_case "gate_require_tests accepted zero tests" || pass

# 12. missing script -> fail
run_case c12-missing-script 1 fixture_missing_script required
[ "$GR_FAIL" -eq 1 ] && pass || fail_case "missing script leg was accepted"
expect_contains "missing script reason" "$LAST_OUT" "exited without explicit gate result"

# 13. unknown leg fails in the CLI and in gate-p1-batches
out="$(env -u OPENDIADS_GATE_RESULT -u GATE_LEG -u CI -u OPENDIADS_GATE_REPORT_DIR bash scripts/check.sh no-such-leg 2>&1)"
rc=$?
[ "$rc" -ne 0 ] && pass || fail_case "unknown check.sh leg exited 0"
expect_contains "unknown check.sh leg message" "$out" "[FAIL] no-such-leg"
expect_contains "unknown leg reason" "$out" "unknown leg"
out="$(env -u OPENDIADS_GATE_RESULT -u GATE_LEG -u CI -u OPENDIADS_GATE_REPORT_DIR bash scripts/gate-p1-batches.sh p9-nope 2>&1)"
rc=$?
[ "$rc" -ne 0 ] && pass || fail_case "unknown p1 leg exited 0"
expect_contains "unknown p1 leg message" "$out" "unknown p1 leg"

# 14. strict mode refuses a subset (missing required legs cannot be masked)
out="$(env -u OPENDIADS_GATE_RESULT -u GATE_LEG -u CI -u OPENDIADS_GATE_REPORT_DIR bash scripts/check.sh --strict gate-i18n 2>&1)"
rc=$?
[ "$rc" -ne 0 ] && pass || fail_case "strict subset was allowed"
expect_contains "strict subset refusal" "$out" "requires the full registry"

# 15. census sanity: expected legs present, no duplicates
list_out="$(env -u OPENDIADS_GATE_RESULT -u GATE_LEG -u CI -u OPENDIADS_GATE_REPORT_DIR bash scripts/check.sh --list 2>&1)"
for required_leg in gate-i18n deps provenance cargo-test commit-shape gate-selftest traceability contract-sync verification-baseline scheduling-contract; do
  printf '%s\n' "$list_out" | grep -qx "$required_leg" && pass || fail_case "census missing $required_leg"
done
[ -z "$(printf '%s\n' "$list_out" | sort | uniq -d)" ] && pass || fail_case "census has duplicate legs"

# 16. real partial local run writes report artifacts (results.tsv + summary + logs)
report="$FIXTURE_TMP/report"
out="$(env -u OPENDIADS_GATE_RESULT -u GATE_LEG -u CI -u OPENDIADS_GATE_REPORT_DIR OPENDIADS_GATE_REPORT_DIR="$report" \
  bash scripts/check.sh gate-i18n numbering 2>&1)"
rc=$?
[ "$rc" -eq 0 ] && pass || fail_case "partial local run failed (rc=$rc)"
expect_contains "partial run reports ok" "$out" "[ok] gate-i18n"
expect_contains "partial run reports numbering" "$out" "[ok] numbering"
[ -f "$report/results.tsv" ] && [ -f "$report/summary.txt" ] && [ -f "$report/gate-i18n.log" ] && pass \
  || fail_case "report artifacts missing"
[ "$(grep -c '^\(gate-i18n\|numbering\)	ok	required	' "$report/results.tsv")" = "2" ] && pass \
  || fail_case "results.tsv does not record two ok required legs"
expect_contains "report summary has counts" "$(cat "$report/summary.txt")" "ok=2"

# 17. renamed/removed anchors and missing required crates are FAIL, never skip
anchor_repo="$FIXTURE_TMP/anchor-repo"
mkdir -p "$anchor_repo/scripts/lib" "$anchor_repo/crates/opendiads-st/src" \
  "$anchor_repo/crates/opendiads-bytecode/src"
cp scripts/lib/gate-protocol.sh "$anchor_repo/scripts/lib/gate-protocol.sh"
cp scripts/toolchain.sh "$anchor_repo/scripts/toolchain.sh"
cp scripts/gate-p1-batches.sh "$anchor_repo/scripts/gate-p1-batches.sh"
printf '[package]\nname = "fixture-st"\n' > "$anchor_repo/crates/opendiads-st/Cargo.toml"
: > "$anchor_repo/crates/opendiads-st/src/lib.rs"
printf '[package]\nname = "fixture-bc"\n' > "$anchor_repo/crates/opendiads-bytecode/Cargo.toml"
: > "$anchor_repo/crates/opendiads-bytecode/src/lib.rs"
out="$(env -u OPENDIADS_GATE_RESULT -u GATE_LEG -u CI -u OPENDIADS_GATE_REPORT_DIR bash "$anchor_repo/scripts/gate-p1-batches.sh" p1-5-codegen 2>&1)"
rc=$?
[ "$rc" -ne 0 ] && pass || fail_case "renamed p1-5 anchor was not a failure"
expect_contains "renamed p1-5 anchor reason" "$out" "codegen anchor"
out="$(env -u OPENDIADS_GATE_RESULT -u GATE_LEG -u CI -u OPENDIADS_GATE_REPORT_DIR bash "$anchor_repo/scripts/gate-p1-batches.sh" p1-1-bytecode 2>&1)"
rc=$?
[ "$rc" -ne 0 ] && pass || fail_case "renamed p1-1 anchor was not a failure"
expect_contains "renamed p1-1 anchor reason" "$out" "opcode anchor"
out="$(env -u OPENDIADS_GATE_RESULT -u GATE_LEG -u CI -u OPENDIADS_GATE_REPORT_DIR bash "$anchor_repo/scripts/gate-p1-batches.sh" p1-2-bindgen 2>&1)"
rc=$?
[ "$rc" -ne 0 ] && pass || fail_case "missing required crate was not a failure"
expect_contains "missing crate reason" "$out" "not landed"

# 18. CI supply-chain pins: workflow uses matrix SHAs and the strict single script,
# downloads pixi with sha256 verification, and never re-syncs generated layers before check
# shellcheck source=tool-matrix.env
source scripts/tool-matrix.env
case "$PIXI_SHA256" in
  *[!0-9a-f]*|"") fail_case "PIXI_SHA256 is not lowercase hex" ;;
  *)
    [ "${#PIXI_SHA256}" -eq 64 ] && pass || fail_case "PIXI_SHA256 is not 64 hex chars"
    ;;
esac
for sha in "$ACTION_CHECKOUT_SHA" "$ACTION_UPLOAD_ARTIFACT_SHA"; do
  [ "${#sha}" -eq 40 ] && pass || fail_case "action pin is not a 40-char commit SHA"
done
ci="$(cat .github/workflows/ci.yml)"
expect_contains "CI pins checkout SHA" "$ci" "actions/checkout@$ACTION_CHECKOUT_SHA"
expect_contains "CI pins artifact SHA" "$ci" "actions/upload-artifact@$ACTION_UPLOAD_ARTIFACT_SHA"
expect_contains "CI runs strict check.sh" "$ci" "bash scripts/check.sh --strict"
expect_not_contains "CI does not sync generated layers" "$ci" "agents-cli.py sync"
prov="$(cat scripts/provision-ci-pixi.sh)"
expect_contains "CI pixi download verified" "$prov" "sha256sum -c -"
bash -n scripts/provision-ci-pixi.sh && pass || fail_case "provision-ci-pixi.sh syntax error"

if [ "$FAILS" -ne 0 ]; then
  gate_fail "$FAILS of $CHECKS self-test checks failed"
fi
gate_ok "$CHECKS negative/positive checks passed"
