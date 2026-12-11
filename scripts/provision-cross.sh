#!/usr/bin/env bash
# provision-cross.sh -- install the two tools the steel target needs (D68).
#
# WHAT IT INSTALLS
#   1. the ARM cross compiler, from the Ubuntu archive:
#        gcc-arm-none-eabi  15:9-2019-q4-0ubuntu1  (+ binutils, newlib, libstdc++ = 5 packages,
#        about 271 MB to download and 340 MB installed)
#   2. Renode, the Cortex-M simulator, from its official release page: renode_<ver>_amd64.deb
#
# WHY THIS SCRIPT AND NOT A COMMITTED TOOLCHAIN (D68)
#   the repository is about 14 MB and the two tools are about 310 MB, and what enters git
#   history never leaves it. The recipe is versioned; the tools are not.
#
# WHAT IT NEEDS
#   an administrator password, so it is run by a human, not by an agent. Every step is
#   idempotent: a second run reports each tool as already present and does nothing.
#
# KNOWN UNVERIFIED FACT
#   Renode's .deb dependencies were not verified when this script was written. If the install
#   reports a missing dependency, `sudo apt-get -f install` resolves it from the archive; the
#   script says so rather than pretending the step cannot fail.
#
# Usage: bash scripts/provision-cross.sh [--check-only]

set -uo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.." || exit 2

RENODE_VERSION="1.17.1"
RENODE_DEB="renode_${RENODE_VERSION}_amd64.deb"
RENODE_URL="https://github.com/renode/renode/releases/download/v${RENODE_VERSION}/${RENODE_DEB}"
ARM_PACKAGES=(gcc-arm-none-eabi binutils-arm-none-eabi libnewlib-arm-none-eabi)

check_only=0
[ "${1:-}" = "--check-only" ] && check_only=1

say() { printf '%s\n' "$*"; }
have() { command -v "$1" >/dev/null 2>&1; }

say "== provision-cross: the ARM compiler and Renode (D68)"
say ""

# --- what is already here --------------------------------------------------
arm_state="missing"
renode_state="missing"
have arm-none-eabi-gcc && arm_state="$(arm-none-eabi-gcc -dumpversion 2>/dev/null || echo present)"
have renode && renode_state="present"

say "arm-none-eabi-gcc : ${arm_state}"
say "renode            : ${renode_state}"

if [ "$check_only" -eq 1 ]; then
  say ""
  say "check-only: nothing installed. Expected after a real run:"
  say "  arm-none-eabi-gcc <version>   from ${ARM_PACKAGES[*]}"
  say "  renode ${RENODE_VERSION}             from ${RENODE_URL}"
  exit 0
fi

if [ "$arm_state" != "missing" ] && [ "$renode_state" != "missing" ]; then
  say ""
  say "cross tools ready: arm-none-eabi-gcc ${arm_state}, renode ${RENODE_VERSION}"
  exit 0
fi

# --- the compiler ----------------------------------------------------------
if [ "$arm_state" = "missing" ]; then
  say ""
  say "== installing the ARM compiler (${ARM_PACKAGES[*]})"
  say "   about 271 MB to download; this needs your password"
  if ! sudo apt-get install -y "${ARM_PACKAGES[@]}"; then
    say "FAIL the compiler did not install. The archive is the source; check your network and"
    say "     re-run. Nothing else in this script has run yet."
    exit 1
  fi
  if ! have arm-none-eabi-gcc; then
    say "FAIL apt reported success but arm-none-eabi-gcc is still not on PATH"
    exit 1
  fi
  say "ok   arm-none-eabi-gcc $(arm-none-eabi-gcc -dumpversion 2>/dev/null)"
else
  say "skip the compiler (already present: ${arm_state})"
fi

# --- renode ---------------------------------------------------------------
if [ "$renode_state" = "missing" ]; then
  say ""
  say "== installing Renode ${RENODE_VERSION}"
  tmp="$(mktemp -d)"
  trap 'rm -rf "$tmp"' EXIT
  say "   downloading ${RENODE_DEB}"
  if ! curl -fsSL -o "${tmp}/${RENODE_DEB}" "${RENODE_URL}"; then
    say "FAIL the download failed. The release page is ${RENODE_URL%/*}; a network that blocks"
    say "     github.com will fail here and nowhere else."
    exit 1
  fi
  # A package manager installs into system directories, so this step cannot be skipped: a
  # downloaded .deb on disk is not a usable simulator.
  if ! sudo dpkg -i "${tmp}/${RENODE_DEB}"; then
    say "     dpkg reported a dependency problem. Renode's dependencies were not verified when"
    say "     this script was written. Resolving them from the archive:"
    if ! sudo apt-get -f install -y; then
      say "FAIL the dependencies did not resolve; the archive cannot supply them on this host."
      exit 1
    fi
  fi
  if ! have renode; then
    say "FAIL the package installed but the 'renode' command is not on PATH"
    exit 1
  fi
  say "ok   renode installed"
else
  say "skip Renode (already present)"
fi

say ""
say "cross tools ready: arm-none-eabi-gcc $(arm-none-eabi-gcc -dumpversion 2>/dev/null), renode ${RENODE_VERSION}"
say "next: bash scripts/gate-steel.sh   (skips visibly until these tools exist)"