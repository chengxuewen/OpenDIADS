#!/usr/bin/env bash
# check.sh -- local gate registry. `--list` is the single leg census (CONSTRAINTS.md mirrors it).
#
# D235 strict tri-state protocol:
#   - every leg reports exactly one ok/skip/fail through scripts/lib/gate-protocol.sh;
#   - check.sh reads only the structured result file, never infers ok from exit 0 alone;
#   - missing/malformed results, exit-code mismatches, unknown legs, zero-test legs and
#     renamed/missing anchors are fail;
#   - a skip is allowed only for a named optional environment precondition with reason+fix;
#   - strict mode (--strict or CI=1) turns a skip on a required leg into fail;
#   - the optional-leg whitelist below is the only whitelist (reason|owner|unlock).
#
# Usage:
#   bash scripts/check.sh                 # full local run (visible skips counted, never ok)
#   bash scripts/check.sh --strict        # full strict run (CI equivalence)
#   bash scripts/check.sh <leg>...        # partial local run (same leg definitions)
#   bash scripts/check.sh --list          # leg census
# Environment:
#   OPENDIADS_GATE_REPORT_DIR=<dir>       # write results.tsv, summary.txt and per-leg logs
#   OPENDIADS_COMMIT_RANGE=<A..B>         # commit-shape range (CI); default checks HEAD
#   OPENDIADS_GATE_VERBOSE=1              # also print child logs for passing legs
set -uo pipefail
cd "$(dirname "$0")/.." || exit 2

# shellcheck source=/dev/null
source scripts/toolchain.sh
# shellcheck source=/dev/null
source scripts/lib/gate-protocol.sh
# shellcheck source=/dev/null
source scripts/lib/gate-runner.sh

LEGS=(
  gate-i18n
  i18n-selftest
  skill-lint
  gate-agents
  gate-mcp
  numbering
  entry
  manifest
  license
  deps
  gjb-subset
  rte-version
  provenance
  memory-digest
  ruling-evidence
  traceability
  contract-sync
  verification-baseline
  scheduling-contract
  doc-recon
  cargo-check
  cargo-test
  cargo-lint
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
  p1-exit
  p2-1-crosscheck
  p2-exit
  plant
  p2-2-idempotence
  p2-5-formats
  p2-4-vendor
  commit-shape
  gate-selftest
)

# Optional-leg whitelist (D235): leg|reason|owner|unlock.
# Optional legs are never required; their skips are recorded in local and strict
# summaries/artifacts and never count as ok. Environment-dependent checks without a
# tracked input in a clean clone belong here until their owning slice closes them.
OPTIONAL_LEGS=(
  "provenance|donor reference tree .refinfo is gitignored and absent in a clean clone|maintainer|E0-13 tracked clean-clone provenance manifest"
)

usage() {
  cat <<'EOF'
usage: bash scripts/check.sh [--strict] [--list] [leg...]

  --strict   require the full registry; a skip on a required leg is fail
             (also forced when CI=1/true)
  --list     print the single leg census
  leg...     partial local run of named legs (same definitions as full run)

env:
  OPENDIADS_GATE_REPORT_DIR=<dir>   write results.tsv, summary.txt, per-leg logs
  OPENDIADS_COMMIT_RANGE=<A..B>     commit-shape range checked instead of HEAD
  OPENDIADS_GATE_VERBOSE=1          show child logs for passing legs too
EOF
}

crates_exist() { [ -d crates ] && ls crates/*/Cargo.toml >/dev/null 2>&1; }

leg_run_cmd() {  # leg_run_cmd <description> <command...>
  local desc="$1"; shift
  local out rc
  out="$("$@" 2>&1)"
  rc=$?
  [ -n "$out" ] && printf '%s\n' "$out"
  if [ "$rc" -eq 0 ]; then
    gate_ok "$desc"
  else
    gate_fail "$desc failed (exit $rc)"
  fi
}

leg_gate_i18n()     { bash scripts/gate-i18n.sh; }
leg_i18n_selftest() { bash scripts/gate-i18n.sh --self-test; }
leg_skill_lint()    { leg_run_cmd "skills activation check" python3 scripts/agents/skills-links.py check; }

leg_gate_agents() {
  local out rc
  out="$({
    python3 scripts/agents/agents-cli.py check \
      && python3 scripts/agents/agent-lint.py \
      && python3 scripts/agents/test_agents.py
  } 2>&1)"
  rc=$?
  [ -n "$out" ] && printf '%s\n' "$out"
  if [ "$rc" -eq 0 ]; then
    gate_ok "agent layer checks"
  else
    gate_fail "agent layer checks failed (exit $rc)"
  fi
}

leg_gate_mcp()      { leg_run_cmd "MCP server/rule lock" python3 scripts/agents/gate-mcp.py; }
leg_numbering()     { bash scripts/check-numbering.sh; }
leg_entry()         { bash scripts/check-entry.sh; }
leg_manifest()      { leg_run_cmd "manifest discipline" python3 scripts/agents/check-manifest.py; }
leg_license()       { bash scripts/gate-license.sh; }
leg_deps()          { bash scripts/gate-deps.sh; }
leg_gjb_subset()    { bash scripts/gate-gjb-subset.sh; }
leg_rte_version()   { bash scripts/gate-rte-version.sh; }
leg_provenance()    { bash scripts/gate-provenance.sh; }
leg_memory_digest() { bash scripts/gate-memory-digest.sh; }
leg_ruling_evidence() { bash scripts/gate-ruling-evidence.sh; }
leg_traceability()  { bash scripts/gate-traceability.sh; }
leg_contract_sync() { bash scripts/gate-contract-sync.sh; }
leg_verification_baseline() { bash scripts/gate-verification-baseline.sh; }
leg_scheduling_contract() { bash scripts/gate-scheduling-contract.sh; }
leg_doc_recon()     { bash scripts/gate-doc-recon.sh; }

_leg_cargo() {  # _leg_cargo <leg> <cargo-args...>
  local label="$1"; shift
  local sub="$1"
  if ! crates_exist; then
    gate_skip "$label: no crates workspace members" "land crates/<name>/Cargo.toml members"
  fi
  if [ "${OPENDIADS_TOOLCHAIN:-auto}" = "pixi" ] && ! opd_cargo_available; then
    gate_fail "$label: OPENDIADS_TOOLCHAIN=pixi but pixi absent"
  fi
  if ! opd_cargo_available; then
    gate_skip "$label: cargo toolchain absent" "run ./bootstrap.sh or install cargo"
  fi
  local prefix
  prefix="$(opd_cargo_prefix)" || gate_fail "$label: toolchain resolution failed"
  local -a c=()
  [ -n "$prefix" ] && c=($prefix)
  local log="$GR_WORKDIR/${label}.cargo.log"
  "${c[@]}" cargo "$@" >"$log" 2>&1
  local rc=$?
  [ -s "$log" ] && cat "$log"
  if [ "$rc" -ne 0 ]; then
    gate_fail "$label: cargo $* failed (exit $rc)"
  fi
  if [ "$sub" = "test" ]; then
    local n
    n="$(gate_test_count "$log")"
    if [ "${n:-0}" -le 0 ]; then
      gate_fail "$label: cargo test collected zero tests"
    fi
  fi
  gate_ok "$label"
}

leg_cargo_check() { _leg_cargo cargo-check check --workspace; }
leg_cargo_test()  { _leg_cargo cargo-test test --workspace; }
leg_cargo_lint()  { _leg_cargo cargo-lint clippy --workspace --all-targets -- -D warnings; }

leg_commit_shape() {
  local range="${OPENDIADS_COMMIT_RANGE:-}" commits=() c
  if [ -n "$range" ]; then
    mapfile -t commits < <(git rev-list "$range" 2>/dev/null)
    if [ "${#commits[@]}" -le 0 ]; then
      gate_fail "commit range '$range' resolved to no commits"
    fi
    for c in "${commits[@]}"; do
      if ! git log -1 --format=%B "$c" | bash scripts/check-commit-shape.sh >/dev/null 2>&1; then
        gate_fail "commit $c violates commit shape (C3)"
      fi
    done
    gate_ok "commit-shape: ${#commits[@]} commits checked"
  else
    if ! git log -1 --format=%B | bash scripts/check-commit-shape.sh >/dev/null 2>&1; then
      gate_fail "HEAD commit violates commit shape (C3)"
    fi
    gate_ok "commit-shape: HEAD checked"
  fi
}

leg_gate_selftest() { bash scripts/gate-selftest.sh; }

run_leg() {
  local leg="$1"
  case "$leg" in
    gate-i18n) leg_gate_i18n ;;
    i18n-selftest) leg_i18n_selftest ;;
    skill-lint) leg_skill_lint ;;
    gate-agents) leg_gate_agents ;;
    gate-mcp) leg_gate_mcp ;;
    numbering) leg_numbering ;;
    entry) leg_entry ;;
    manifest) leg_manifest ;;
    license) leg_license ;;
    deps) leg_deps ;;
    gjb-subset) leg_gjb_subset ;;
    rte-version) leg_rte_version ;;
    provenance) leg_provenance ;;
    memory-digest) leg_memory_digest ;;
    ruling-evidence) leg_ruling_evidence ;;
    traceability) leg_traceability ;;
    contract-sync) leg_contract_sync ;;
    verification-baseline) leg_verification_baseline ;;
    scheduling-contract) leg_scheduling_contract ;;
    doc-recon) leg_doc_recon ;;
    cargo-check) leg_cargo_check ;;
    cargo-test) leg_cargo_test ;;
    cargo-lint) leg_cargo_lint ;;
    p1-exit) bash scripts/gate-p1-exit.sh ;;
    p2-exit) bash scripts/gate-p2-exit.sh ;;
    plant) bash scripts/gate-plant.sh ;;
    p1-*) bash scripts/gate-p1-batches.sh "$leg" ;;
    p2-*) bash scripts/gate-p1-batches.sh "$leg" ;;
    commit-shape) leg_commit_shape ;;
    gate-selftest) leg_gate_selftest ;;
    *) gate_fail "unknown leg '$leg'" ;;
  esac
}

run_current_leg() { run_leg "$GATE_LEG"; }

optional_leg_meta() {
  local leg="$1" e
  for e in "${OPTIONAL_LEGS[@]}"; do
    if [ "${e%%|*}" = "$leg" ]; then
      printf '%s' "${e#*|}"
      return 0
    fi
  done
  return 1
}

strict=0
list_mode=0
legs=()
for arg in "$@"; do
  case "$arg" in
    --list) list_mode=1 ;;
    --strict) strict=1 ;;
    -h|--help) usage; exit 0 ;;
    --*) echo "check.sh: unknown option '$arg'" >&2; exit 2 ;;
    *) legs+=("$arg") ;;
  esac
done
case "${CI:-0}" in
  1|true|TRUE|yes) strict=1 ;;
esac

if [ "$list_mode" = "1" ]; then
  if [ "${#legs[@]}" -ne 0 ]; then
    echo "check.sh: --list takes no leg arguments" >&2
    exit 2
  fi
  printf '%s\n' "${LEGS[@]}"
  exit 0
fi

if [ "$strict" = "1" ] && [ "${#legs[@]}" -gt 0 ]; then
  echo "check.sh: --strict requires the full registry (no subset); run legs individually without --strict" >&2
  exit 2
fi
if [ "${#legs[@]}" -eq 0 ]; then
  legs=("${LEGS[@]}")
fi

WORKDIR="$(mktemp -d "${TMPDIR:-/tmp}/opendiads-check.XXXXXX")" || exit 2
trap 'rm -rf "$WORKDIR"' EXIT
REPORT_DIR="${OPENDIADS_GATE_REPORT_DIR:-}"
if [ -n "$REPORT_DIR" ]; then
  mkdir -p "$REPORT_DIR" || { echo "check.sh: cannot create report dir $REPORT_DIR" >&2; exit 2; }
  RESULTS_FILE="$REPORT_DIR/results.tsv"
else
  RESULTS_FILE="$WORKDIR/results.tsv"
fi
gate_runner_init "$strict" "$RESULTS_FILE" "$WORKDIR" "$REPORT_DIR"

for leg in "${legs[@]}"; do
  if meta="$(optional_leg_meta "$leg")"; then
    req=optional
  else
    req=required
    meta=""
  fi
  gate_runner_run_leg "$leg" "$req" "$meta" run_current_leg
done

if [ -n "$REPORT_DIR" ]; then
  gate_runner_summary | tee "$REPORT_DIR/summary.txt"
  rc=${PIPESTATUS[0]}
else
  gate_runner_summary
  rc=$?
fi
exit "$rc"
