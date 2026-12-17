#!/usr/bin/env bash
# gate-deps.sh -- the dependency licence boundary (D16).
#
# The `license` leg proves OUR four surfaces agree. This leg proves the DEPENDENCY graph
# stays inside the allow-list in deny.toml, which turns "GPL is incompatible with our
# Apache-2.0" into a machine check rather than a sentence in NOTICE.
#
# States (D235 tri-state protocol):
#   ok    -- cargo-deny ran and the graph is inside deny.toml's allow-list
#   fail  -- deny.toml/Cargo.lock missing, a licence is denied, or the tool errored
#   skip  -- cargo-deny absent from the active toolchain (named environment precondition
#            with an exact fix command; never a silent green; strict mode fails required skip)
#
# cargo-deny is pinned in pixi.toml/pixi.lock (default environment) so the primary pixi lane
# and CI both provision it; the native fallback still resolves a system or explicit binary.
set -uo pipefail
# shellcheck source=lib/gate-protocol.sh
source "$(dirname "$0")/lib/gate-protocol.sh"
gate_init
cd "$(dirname "$0")/.." || gate_fail "cannot cd to repo root"

# shellcheck source=toolchain.sh
source scripts/toolchain.sh

if [ ! -f deny.toml ]; then
  echo "FAIL deps: deny.toml is missing, so the boundary is unenforced (D16)"
  gate_fail "deny.toml missing"
fi

if [ ! -f Cargo.lock ]; then
  echo "FAIL deps: Cargo.lock is missing (required workspace lockfile)"
  gate_fail "Cargo.lock missing"
fi

# Tool resolution: explicit binary, PATH, ~/.cargo/bin, then the pinned pixi env.
DENY_CMD=()
if [ -n "${CARGO_DENY:-}" ] && [ -x "$CARGO_DENY" ]; then
  DENY_CMD=("$CARGO_DENY")
elif command -v cargo-deny >/dev/null 2>&1; then
  DENY_CMD=(cargo-deny)
elif [ -x "$HOME/.cargo/bin/cargo-deny" ]; then
  DENY_CMD=("$HOME/.cargo/bin/cargo-deny")
elif [ "${OPENDIADS_TOOLCHAIN:-auto}" != "native" ] && [ -n "$(_opd_pixi)" ]; then
  DENY_CMD=("$(_opd_pixi)" run cargo-deny)
fi

if [ "${#DENY_CMD[@]}" -eq 0 ]; then
  gate_skip "cargo-deny absent; deny.toml is armed but unfired" \
    "pixi install -e default (cargo-deny pinned in pixi.toml) or install cargo-deny and re-run"
fi

log="$(mktemp "${TMPDIR:-/tmp}/opendiads-deps.XXXXXX")"
if "${DENY_CMD[@]}" --manifest-path Cargo.toml check licenses bans > "$log" 2>&1; then
  n="$(grep -c '^\[\[package\]\]' Cargo.lock)"
  rm -f "$log"
  gate_ok "licence allow-list holds over ${n} packages"
fi

echo "FAIL deps: a dependency is outside deny.toml's allow-list or cargo-deny errored"
tail -20 "$log"
rm -f "$log"
gate_fail "dependency licence boundary failed"
