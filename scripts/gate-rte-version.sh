#!/usr/bin/env bash
# gate-rte-version.sh -- the RTE repo's version coherence (D60).
#
# TWO DIFFERENT PACES, which is the whole point of this file:
#
#   project(opendiads_rte VERSION x.y.z)   the DEVELOPMENT version, moves as code moves
#   git tag vX.Y.Z                         the RELEASE identity, a snapshot
#
# They are NOT required to be equal day to day. A release tag is cut from a commit whose
# VERSION happens to match; the next commit may bump VERSION while the old tag stays where
# it is. So the check fires only when the tag and VERSION disagree AT THE TAG, which is the
# one moment they must agree.
#
# States:
#   no tags at all          -> ok (nothing has been released; nothing to compare)
#   HEAD is exactly at a tag -> tag and VERSION must match, or FAIL
#   HEAD is past a tag       -> ok (development has moved on; that is expected)
#
# Sabotage that reddens this: tag a commit whose VERSION differs from the tag name.
set -uo pipefail
# shellcheck source=lib/gate-protocol.sh
source "$(dirname "$0")/lib/gate-protocol.sh"
gate_init
cd "$(dirname "$0")/../3rdparty/OpenDIADS-RTE" || gate_fail "RTE submodule absent"

VERSION_LINE="$(grep -m1 -oE 'project\(opendiads_rte VERSION [0-9]+\.[0-9]+\.[0-9]+' CMakeLists.txt || true)"
if [ -z "$VERSION_LINE" ]; then
  echo "FAIL rte-version: CMakeLists.txt has no project(... VERSION x.y.z)"
  gate_fail "CMakeLists.txt has no project VERSION"
fi
VERSION="${VERSION_LINE##* VERSION }"

# Which tag, if any, points at HEAD exactly?
AT_TAG="$(git tag --points-at HEAD 2>/dev/null | head -1)"

if [ -z "$AT_TAG" ]; then
  TAGS="$(git tag 2>/dev/null | wc -l)"
  if [ "$TAGS" -eq 0 ]; then
    echo "ok rte-version: VERSION ${VERSION}, no release tags yet (nothing to compare)"
    gate_ok "VERSION ${VERSION}, no release tags yet"
  else
    echo "ok rte-version: VERSION ${VERSION}, HEAD is past the last release tag"
    gate_ok "VERSION ${VERSION}, HEAD past last release tag"
  fi
fi

# A tag is an identity claim: it must agree with the VERSION it snapshots.
TAG_VERSION="${AT_TAG#v}"
if [ "$TAG_VERSION" = "$VERSION" ]; then
  echo "ok rte-version: release tag ${AT_TAG} matches VERSION ${VERSION}"
  gate_ok "release tag ${AT_TAG} matches VERSION ${VERSION}"
fi

echo "FAIL rte-version: tag ${AT_TAG} says ${TAG_VERSION} but CMakeLists says ${VERSION}"
echo "                  a release tag must snapshot a commit whose VERSION matches it"
gate_fail "tag ${AT_TAG} (${TAG_VERSION}) disagrees with VERSION ${VERSION}"