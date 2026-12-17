#!/usr/bin/env bash
# provision-ci-pixi.sh -- install the pinned pixi binary for CI with sha256 verification.
# Pins come from scripts/tool-matrix.env (D235/E0-3); the environments themselves are
# installed from pixi.lock with `pixi install --frozen` so package hashes stay locked.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
# shellcheck source=tool-matrix.env
source "$root/scripts/tool-matrix.env"

tmp="$(mktemp -d "${TMPDIR:-/tmp}/opendiads-pixi-provision.XXXXXX")"
trap 'rm -rf "$tmp"' EXIT

curl -fsSL -o "$tmp/pixi.tar.gz" "$PIXI_URL"
printf '%s  %s\n' "$PIXI_SHA256" "$tmp/pixi.tar.gz" | sha256sum -c -
tar -xzf "$tmp/pixi.tar.gz" -C "$tmp"
test -x "$tmp/pixi"
mkdir -p "$HOME/.pixi/bin"
install -m 0755 "$tmp/pixi" "$HOME/.pixi/bin/pixi"

version="$("$HOME/.pixi/bin/pixi" --version)"
case "$version" in
  *"$PIXI_VERSION"*) ;;
  *)
    echo "provision-ci-pixi: FAIL version mismatch: got '$version', want $PIXI_VERSION" >&2
    exit 1
    ;;
esac
echo "provision-ci-pixi: ok (pixi $PIXI_VERSION, sha256 verified)"
