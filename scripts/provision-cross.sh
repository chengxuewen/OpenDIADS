#!/usr/bin/env bash
# provision-cross.sh -- install the two tools the steel target needs (D68, D73).
#
# WHAT IT PROVIDES
#   1. the ARM cross compiler, from the Ubuntu archive:
#        gcc-arm-none-eabi  15:9-2019-q4-0ubuntu1  (+ binutils, newlib, libstdc++ = 5 packages,
#        about 271 MB to download and 340 MB installed). This one IS installed system-wide,
#        because a compiler must be on PATH to be usable.
#   2. Renode, the Cortex-M simulator, as its PORTABLE archive (D73): unpacked under
#        .pixi-cache/renode/ (git-ignored), never installed. It carries its own .NET runtime,
#        so it needs nothing from the host. About 69 MB packed, 204 MB unpacked.
#
# WHY THE ARCHIVE AND NOT THE .deb (D73)
#   the eventual IDE kit must run the simulator with no install step, and the portable archive is
#   the only form that allows that. It is MIT-licensed (Antmicro) and ships its own licences.
#
# OFFLINE: the archive's stm32f103 platform description fetches an SVD file from the network on
#   every start. This script fetches it once and rewrites the local copy of the platform to point
#   at the file beside it, so a provisioned machine runs offline (measured: no fetch after that).
#
# WHAT IT NEEDS
#   an administrator password for the compiler half only; the Renode half needs none. Every step
#   is idempotent: a second run reports and does nothing.
#
# Usage: bash scripts/provision-cross.sh [--check-only]

set -uo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.." || exit 2

RENODE_VERSION="1.17.1"
RENODE_TGZ="renode-${RENODE_VERSION}.linux-portable.tar.gz"
RENODE_URL="https://github.com/renode/renode/releases/download/v${RENODE_VERSION}/${RENODE_TGZ}"
RENODE_SVD_URL="https://dl.antmicro.com/projects/renode/svd/STM32F103.svd.gz"
RENODE_DIR=".pixi-cache/renode"
RENODE_UNPACKED="${RENODE_DIR}/renode_${RENODE_VERSION}-portable"
RENODE_BIN="${RENODE_UNPACKED}/renode"
ARM_PACKAGES=(gcc-arm-none-eabi binutils-arm-none-eabi libnewlib-arm-none-eabi)

check_only=0
[ "${1:-}" = "--check-only" ] && check_only=1

say() { printf '%s\n' "$*"; }
have() { command -v "$1" >/dev/null 2>&1; }

say "== provision-cross: the ARM compiler and Renode (D68, D73)"
say ""

arm_state="missing"
have arm-none-eabi-gcc && arm_state="$(arm-none-eabi-gcc -dumpversion 2>/dev/null || echo present)"
renode_state="missing"
[ -x "$RENODE_BIN" ] && renode_state="$("$RENODE_BIN" --version 2>/dev/null | head -1)"

say "arm-none-eabi-gcc : ${arm_state}"
say "renode            : ${renode_state}  (portable, at ${RENODE_BIN})"

if [ "$check_only" -eq 1 ]; then
  say ""
  say "check-only: nothing installed. Expected after a real run:"
  say "  arm-none-eabi-gcc <version>   system-wide, from ${ARM_PACKAGES[*]}"
  say "  Renode ${RENODE_VERSION}             unpacked at ${RENODE_DIR}/ (no install)"
  exit 0
fi

if [ "$arm_state" != "missing" ] && [ "$renode_state" != "missing" ]; then
  say ""
  say "cross tools ready: arm-none-eabi-gcc ${arm_state}, renode portable ${RENODE_VERSION}"
  exit 0
fi

# --- the compiler (system-wide, because a compiler must be on PATH) ---------
if [ "$arm_state" = "missing" ]; then
  say ""
  say "== installing the ARM compiler (${ARM_PACKAGES[*]})"
  say "   about 271 MB to download; this needs your password"
  if ! sudo apt-get install -y "${ARM_PACKAGES[@]}"; then
    say "FAIL the compiler did not install. The archive is the source; check your network and"
    say "     re-run. Nothing else in this script has run yet."
    exit 1
  fi
  have arm-none-eabi-gcc || { say "FAIL apt succeeded but arm-none-eabi-gcc is not on PATH"; exit 1; }
  say "ok   arm-none-eabi-gcc $(arm-none-eabi-gcc -dumpversion 2>/dev/null)"
else
  say "skip the compiler (already present: ${arm_state})"
fi

# --- Renode, portable (D73) ------------------------------------------------
if [ ! -x "$RENODE_BIN" ]; then
  say ""
  say "== unpacking Renode ${RENODE_VERSION} (portable; no install, no sudo)"
  mkdir -p "$RENODE_DIR"
  tgz="$(mktemp)"
  trap 'rm -f "$tgz"' EXIT
  say "   downloading ${RENODE_TGZ} (about 69 MB)"
  if ! curl -fsSL -o "$tgz" "$RENODE_URL"; then
    say "FAIL the download failed. The release page is ${RENODE_URL%/*}; a network that blocks"
    say "     github.com fails here and nowhere else."
    exit 1
  fi
  tar xzf "$tgz" -C "$RENODE_DIR" || { say "FAIL the archive did not unpack"; exit 1; }
  [ -x "$RENODE_BIN" ] || { say "FAIL the archive did not contain ${RENODE_BIN}"; exit 1; }
  say "ok   $("$RENODE_BIN" --version 2>/dev/null | head -1)"
else
  say "skip Renode (already unpacked)"
fi

# --- make the platform description work offline ----------------------------
# The shipped stm32f103.repl fetches its SVD from dl.antmicro.com on every start, with no cache.
# A kit that only works online defeats the point of shipping it (D73 item 4), so the SVD is
# stored beside the platform and the local copy of the .repl points at it.
repl_dir="${RENODE_UNPACKED}/platforms"
repl="${repl_dir}/cpus/stm32f103.repl"
svd="${repl_dir}/svd/STM32F103.svd"
if [ -f "$repl" ]; then
  if [ ! -f "$svd" ]; then
    say ""
    say "== fetching the STM32F103 SVD once, so the platform works offline"
    mkdir -p "${repl_dir}/svd"
    svd_gz="$(mktemp)"
    if curl -fsSL -o "$svd_gz" "$RENODE_SVD_URL" && gunzip -c "$svd_gz" > "$svd"; then
      say "ok   $(wc -c < "$svd") bytes of SVD stored at ${svd}"
    else
      say "WARN could not fetch the SVD; the platform will download it on each start, so this"
      say "     machine needs the network to boot stm32f103. Everything else works."
      rm -f "$svd"
    fi
    rm -f "$svd_gz"
  fi
  if [ -f "$svd" ] && grep -q 'ApplySVD @https://dl.antmicro.com' "$repl"; then
    # Relative to the .repl file, which is platforms/cpus/, so ../svd/ is the sibling directory.
    sed -i 's#ApplySVD @https://dl\.antmicro\.com/projects/renode/svd/STM32F103\.svd\.gz#ApplySVD @../svd/STM32F103.svd#' "$repl"
    if grep -q 'ApplySVD @../svd/STM32F103.svd' "$repl"; then
      say "ok   the local platform now reads the SVD from ../svd/ (no network)"
    else
      say "WARN the platform description was not rewritten; it will fetch the SVD each start."
    fi
  fi
fi

say ""
say "cross tools ready: arm-none-eabi-gcc $(arm-none-eabi-gcc -dumpversion 2>/dev/null)"
say "                   renode portable $("$RENODE_BIN" --version 2>/dev/null | head -1) at ${RENODE_BIN}"
say "next: bash scripts/gate-steel.sh   (skips visibly until these tools exist)"