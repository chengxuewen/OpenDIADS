#!/usr/bin/env bash
# check.sh -- local gate registry. `--list` is the single leg census (CONSTRAINTS.md mirrors it).
# Every leg is skippable when its target is absent (a SKIP is visible and counted, never silently green).
# CI at the trigger runs THIS SAME script -- zero drift between local and CI.
set -uo pipefail
cd "$(dirname "$0")/.." || exit 2

ok_n=0; skip_n=0; fail_n=0
note() {
  printf '%s\n' "$*"
  case "$1" in
    ok*)   ok_n=$((ok_n + 1)) ;;
    skip*) skip_n=$((skip_n + 1)) ;;
    FAIL*) fail_n=$((fail_n + 1)) ;;
  esac
}

if [ "${1:-}" = "--list" ]; then
  cat <<'EOF'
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
EOF
  exit 0
fi

# shellcheck source=/dev/null
source scripts/toolchain.sh
crates_exist() { [ -d crates ] && ls crates/*/Cargo.toml >/dev/null 2>&1; }
note_cargo_skip() { note "skip $1 (no crates / members empty, or cargo absent in native mode)"; }

leg_gate_i18n()   { bash scripts/gate-i18n.sh && note "ok gate-i18n" || note "FAIL gate-i18n"; }
leg_i18n_selftest() { bash scripts/gate-i18n.sh --self-test && note "ok i18n-selftest" || note "FAIL i18n-selftest"; }
leg_skill_lint()  { if [ -d .agents/skills ]; then python3 scripts/agents/skills-links.py check && note "ok skill-lint" || note "FAIL skill-lint"; else note "skip skill-lint (no skills)"; fi; }
leg_gate_agents() { python3 scripts/agents/agents-cli.py check && python3 scripts/agents/agent-lint.py && python3 scripts/agents/test_agents.py && note "ok gate-agents" || note "FAIL gate-agents"; }
leg_gate_mcp()    { python3 scripts/agents/gate-mcp.py && note "ok gate-mcp" || note "FAIL gate-mcp"; }
leg_numbering()   { bash scripts/check-numbering.sh && note "ok numbering" || note "FAIL numbering"; }
leg_entry()       { bash scripts/check-entry.sh && note "ok entry" || note "FAIL entry"; }
leg_manifest()    { python3 scripts/agents/check-manifest.py && note "ok manifest" || note "FAIL manifest"; }

_leg_cargo() {  # _leg_cargo <label> <cargo-args...>
  local label="$1"; shift
  if ! crates_exist; then note_cargo_skip "$label"; return 0; fi
  # mode=pixi with pixi absent is a REFUSAL (reproducibility lock), not a skip
  if [ "${OPENDIADS_TOOLCHAIN:-auto}" = "pixi" ] && ! opd_cargo_available; then
    note "FAIL $label (OPENDIADS_TOOLCHAIN=pixi but pixi absent)"; return 0
  fi
  if ! opd_cargo_available; then note_cargo_skip "$label"; return 0; fi
  local prefix; prefix="$(opd_cargo_prefix)" || { note "FAIL $label (toolchain)"; return 0; }
  # shellcheck disable=SC2086
  $prefix cargo "$@" && note "ok $label" || note "FAIL $label"
}
leg_cargo_check() { _leg_cargo cargo-check check --workspace; }
leg_cargo_test()  { _leg_cargo cargo-test test --workspace; }
leg_cargo_lint()  { _leg_cargo cargo-lint clippy --workspace --all-targets -- -D warnings; }

run_leg() {
  case "$1" in
    gate-i18n) leg_gate_i18n ;;
    i18n-selftest) leg_i18n_selftest ;;
    skill-lint) leg_skill_lint ;;
    gate-agents) leg_gate_agents ;;
    gate-mcp) leg_gate_mcp ;;
    numbering) leg_numbering ;;
    entry) leg_entry ;;
    manifest) leg_manifest ;;
    license) bash scripts/gate-license.sh && note "ok license" || note "FAIL license" ;;
    deps) bash scripts/gate-deps.sh && note "ok deps" || note "FAIL deps" ;;
    gjb-subset) bash scripts/gate-gjb-subset.sh > /tmp/gjb.log 2>&1 && note "ok gjb-subset" || { tail -6 /tmp/gjb.log; note "FAIL gjb-subset"; } ;;
    rte-version) bash scripts/gate-rte-version.sh && note "ok rte-version" || note "FAIL rte-version" ;;
    provenance) bash scripts/gate-provenance.sh && note "ok provenance" || note "FAIL provenance" ;;
    memory-digest) bash scripts/gate-memory-digest.sh && note "ok memory-digest" || note "FAIL memory-digest" ;;
    ruling-evidence) bash scripts/gate-ruling-evidence.sh && note "ok ruling-evidence" || note "FAIL ruling-evidence" ;;
    doc-recon) bash scripts/gate-doc-recon.sh && note "ok doc-recon" || note "FAIL doc-recon" ;;
    p1-preflight) bash scripts/gate-p1-batches.sh p1-preflight && note "ok p1-preflight" || note "FAIL p1-preflight" ;;
    p1-exit) bash scripts/gate-p1-exit.sh && note "ok p1-exit" || note "FAIL p1-exit" ;;
    p2-exit) bash scripts/gate-p2-exit.sh && note "ok p2-exit" || note "FAIL p2-exit" ;;
    plant) bash scripts/gate-plant.sh && note "ok plant" || note "FAIL plant" ;;
    p2-*) bash scripts/gate-p1-batches.sh "$1" && note "ok $1" || note "FAIL $1" ;;
    p1-*) bash scripts/gate-p1-batches.sh "$1" && note "ok $1" || note "FAIL $1" ;;
    cargo-check) leg_cargo_check ;;
    cargo-test) leg_cargo_test ;;
    cargo-lint) leg_cargo_lint ;;
    commit-shape) if [ "${CI:-0}" = "1" ]; then note "skip commit-shape (CI)"; else note "skip commit-shape (use git hook)"; fi ;;
    *) note "skip unknown leg $1" ;;
  esac
}

if [ "$#" -gt 0 ]; then legs=("$@"); else mapfile -t legs < <(bash scripts/check.sh --list); fi
for l in "${legs[@]}"; do run_leg "$l"; done

echo "----"
echo "check.sh: ok=$ok_n skip=$skip_n fail=$fail_n"
[ "$fail_n" -eq 0 ] && exit 0 || exit 1
