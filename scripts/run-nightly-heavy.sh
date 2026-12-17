#!/usr/bin/env bash
# run-nightly-heavy.sh -- E0-7/D247 nightly/T4 heavy-tier job skeleton.
#
# Required tools are pinned in scripts/tool-matrix.env and provisioned in pinned
# environments before a job may claim pass. A missing tool or version mismatch fails
# visibly and never counts as skip/ok. G3-3 owns full campaign execution; this skeleton
# provides the fail-closed provisioning check and bounded entrypoint.
#
# Usage:
#   bash scripts/run-nightly-heavy.sh --check-tools   # provisioning predicate
#   bash scripts/run-nightly-heavy.sh                 # heavy-tier skeleton run
set -uo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT" || exit 2

# shellcheck source=tool-matrix.env
source scripts/tool-matrix.env

missing=0
mismatch=0

check_tool() {  # check_tool <command> <expected-version> <label>
  local cmd="$1" want="$2" label="$3" out=""
  if ! command -v "$cmd" >/dev/null 2>&1; then
    echo "FAIL nightly-heavy: missing required tool: $label (required $want; provision pinned tool before T4)"
    missing=1
    return 0
  fi
  out="$("$cmd" --version 2>&1 | head -1)"
  case "$out" in
    *"$want"*) ;;
    *)
      echo "FAIL nightly-heavy: version mismatch for $label: got '$out', required $want"
      mismatch=1
      ;;
  esac
}

check_tools() {
  missing=0
  mismatch=0
  check_tool cargo-llvm-cov "${VERIFY_CARGO_LLVM_COV_VERSION:-0.6.16}" cargo-llvm-cov
  check_tool cargo-fuzz "${VERIFY_CARGO_FUZZ_VERSION:-0.13.1}" cargo-fuzz
  check_tool cargo-mutants "${VERIFY_CARGO_MUTANTS_VERSION:-25.3.1}" cargo-mutants
  check_tool cppcheck "${VERIFY_CPPCHECK_VERSION:-2.16.0}" cppcheck
  check_tool clang-tidy "${VERIFY_CLANG_TIDY_VERSION:-18.1.8}" clang-tidy
  if [ "$missing" -ne 0 ] || [ "$mismatch" -ne 0 ]; then
    return 1
  fi
  return 0
}

if [ "${1:-}" = "--check-tools" ]; then
  if check_tools; then
    echo "ok nightly-heavy: all required T4 tools present and version-pinned"
    exit 0
  fi
  exit 1
fi

if ! check_tools; then
  echo "FAIL nightly-heavy: required T4 tools are not provisioned; refusing to skip as ok"
  exit 1
fi

RUN_DIR="$(mktemp -d "${TMPDIR:-/tmp}/opendiads-nightly.XXXXXX")" || exit 1
trap 'rm -rf "$RUN_DIR"' EXIT
export RUN_DIR

# Bounded heavy-tier skeleton (G3-3 owns extended campaigns/soak/HIL/platform matrix);
# every step uses the pinned tools checked above and runs hermetically where applicable.
bash scripts/run-hermetic.sh -- pixi run cargo llvm-cov --workspace --json \
  --output-path "$RUN_DIR/coverage.json" || exit 1
bash scripts/run-hermetic.sh -- cargo mutants --workspace --timeout 300 \
  --output "$RUN_DIR/mutants" || exit 1
bash scripts/run-hermetic.sh -- pixi run cargo test --workspace > "$RUN_DIR/opendiads-test.txt" 2>&1 || exit 1
bash scripts/run-hermetic.sh -- cppcheck --error-exitcode=1 --std=c89 \
  3rdparty/OpenDIADS-RTE/src 3rdparty/OpenDIADS-RTE/include || exit 1
echo "ok nightly-heavy: T4 skeleton completed (extended campaigns owned by G3-3)"
exit 0
