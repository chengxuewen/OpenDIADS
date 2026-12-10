#!/usr/bin/env bash
# gate-deps.sh -- the dependency licence boundary (D16).
#
# The `license` leg proves OUR four surfaces agree. This leg proves the DEPENDENCY graph
# stays inside the allow-list in deny.toml, which turns "GPL is incompatible with our
# Apache-2.0" into a machine check rather than a sentence in NOTICE.
#
# Three states, and the third is the honest one:
#   1. cargo-deny present, graph clean      -> ok
#   2. cargo-deny present, a licence denies -> FAIL (the whole point)
#   3. cargo-deny absent                    -> LOUD skip, never a silent green
#
# cargo-deny is not installed on this host (measured), so state 3 is what runs today. The
# leg exists now anyway because D16 says the config and the leg land with the first real
# dependency graph, and P1-2 created one (bindgen + cc).
set -uo pipefail
cd "$(dirname "$0")/.." || exit 2

if [ ! -f deny.toml ]; then
  echo "FAIL deps: deny.toml is missing, so the boundary is unenforced (D16)"
  exit 1
fi

if [ ! -f Cargo.lock ]; then
  echo "skip deps (no Cargo.lock: nothing to audit)"
  exit 0
fi

# Tool resolution: an explicit binary first, then PATH, then the pixi env.
DENY=""
if [ -n "${CARGO_DENY:-}" ] && [ -x "$CARGO_DENY" ]; then
  DENY="$CARGO_DENY"
elif command -v cargo-deny > /dev/null 2>&1; then
  DENY="cargo-deny"
elif [ -x "$HOME/.cargo/bin/cargo-deny" ]; then
  DENY="$HOME/.cargo/bin/cargo-deny"
fi

if [ -z "$DENY" ]; then
  echo "skip deps (cargo-deny absent; deny.toml is armed but unfired)"
  echo "      fix: cargo install cargo-deny --version 0.16   then re-run"
  exit 0
fi

# --manifest-path is a GLOBAL argument: it must precede the subcommand, or cargo-deny
# rejects it as an unknown check flag (measured).
if "$DENY" --manifest-path Cargo.toml check licenses bans > /tmp/deps-deny.log 2>&1; then
  echo "ok deps (licence allow-list holds over $(grep -c '^\[\[package\]\]' Cargo.lock) packages)"
  exit 0
fi

echo "FAIL deps: a dependency is outside deny.toml's allow-list"
tail -20 /tmp/deps-deny.log
exit 1