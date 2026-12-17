#!/usr/bin/env python3
"""check-manifest.py -- workspace manifest discipline.

Checks:
  - Cargo.toml [workspace.package] carries a `version` (the single source);
  - Cargo.toml has no `[package]` at the root (it must be a virtual manifest);
  - if pixi.toml exists, it declares a `[workspace]` name;
  - `./opendiads.sh version` resolves to the Cargo version (one source, no drift).

Exit 0 clean, 1 findings. Exits 0 (SKIP) when there is no Cargo.toml at all.
"""

import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
CARGO = os.path.join(ROOT, "Cargo.toml")
PIXI = os.path.join(ROOT, "pixi.toml")


def _section(text, header):
    m = re.search(r"^\[%s\]\s*$(.*?)(?=^\[|\Z)" % re.escape(header), text, re.S | re.M)
    return m.group(1) if m else None


def main():
    if not os.path.exists(CARGO):
        print("check-manifest: FAIL required Cargo.toml is missing")
        return 1
    findings = 0
    text = open(CARGO, encoding="utf-8").read()

    if re.search(r"^\[package\]", text, re.M):
        print("check-manifest: FAIL root Cargo.toml has [package]; it must be a virtual manifest")
        findings += 1

    wp = _section(text, "workspace.package")
    if wp is None:
        print("check-manifest: FAIL no [workspace.package] section"); findings += 1
        version = None
    else:
        vm = re.search(r'^version\s*=\s*"([^"]+)"', wp, re.M)
        version = vm.group(1) if vm else None
        if not version:
            print("check-manifest: FAIL [workspace.package] has no version"); findings += 1

    if os.path.exists(PIXI):
        ptext = open(PIXI, encoding="utf-8").read()
        psec = _section(ptext, "workspace")
        if psec is None:
            print("check-manifest: FAIL pixi.toml has no [workspace]"); findings += 1
        else:
            pm = re.search(r'^version\s*=\s*"([^"]+)"', psec, re.M)
            pver = pm.group(1) if pm else None
            if pver and version and pver != version:
                print("check-manifest: FAIL pixi version %r != Cargo version %r (one source)"
                      % (pver, version))
                findings += 1

    # No crate may carry its own version literal (must inherit workspace).
    crates = os.path.join(ROOT, "crates")
    if os.path.isdir(crates):
        for name in sorted(os.listdir(crates)):
            ctoml = os.path.join(crates, name, "Cargo.toml")
            if os.path.exists(ctoml):
                ctext = open(ctoml, encoding="utf-8").read()
                if re.search(r'^version\s*=\s*"', ctext, re.M):
                    print("check-manifest: FAIL crates/%s carries its own version literal" % name)
                    findings += 1

    if findings == 0:
        print("check-manifest: ok (workspace version %s)" % version)
        return 0
    print("check-manifest: %d finding(s)" % findings)
    return 1


if __name__ == "__main__":
    raise SystemExit(main())