#!/usr/bin/env python3
"""verification-baseline-check.py -- E0-7/D238/D247 verification baseline gate.

Standard-library checker:
- validates docs/security/threat-model.md required sections/assets/trust boundaries/
  attacker capabilities/STRIDE+ICS-OT catalogue/ruling resolution/lifecycle/certification;
- validates docs/plans/v2-runtime/VERIFICATION.md tier commands, pinned tool versions,
  coverage baseline/ratchet, hermetic/determinism/fuzz/TSan/nightly anchors;
- checks hermetic runner, hermetic self-test, nightly script/workflow and tool-matrix pins;
- runs C0 negative mutations from tests/gates/fixtures/verification-baseline/cases.json.

Usage:
  python3 scripts/verification-baseline-check.py [--root REPO]
  python3 scripts/verification-baseline-check.py --self-test
"""

import argparse
import json
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

FILES = {
    "threat_model": "docs/security/threat-model.md",
    "verification": "docs/plans/v2-runtime/VERIFICATION.md",
    "hermetic_runner": "scripts/run-hermetic.sh",
    "hermetic_selftest": "scripts/hermetic-selftest.sh",
    "nightly_script": "scripts/run-nightly-heavy.sh",
    "nightly_workflow": ".github/workflows/nightly.yml",
    "tool_matrix": "scripts/tool-matrix.env",
    "decisions": ".agents/memorys/decisions.md",
    "docs_readme": "docs/README.md",
    "architecture": "docs/architecture.md",
}

THREAT_HEADINGS = [
    "# OpenDIADS threat model",
    "## 1. Scope and version",
    "## 2. Assets",
    "## 3. Trust boundaries and data flows",
    "## 4. Attacker capabilities and trust assumptions",
    "## 5. Threat catalogue",
    "## 6. Existing-control mapping and gap disposition summary",
    "## 7. Out of scope and assumptions",
    "## 8. Lifecycle and review triggers",
    "## 9. Certification posture",
]

THREAT_ASSET_ANCHORS = [
    "safety outputs", "process safety", "program/image integrity",
    "force/stop/debug authority", "boot token", "audit integrity",
    "configuration/deployment manifests", "diagnostic", "process data",
    "supply-chain artifacts",
]

THREAT_BOUNDARY_ANCHORS = [
    "project/config/sim files", ".hex/v2 images and manifests", "local CLI/DAP clients",
    "host/runtime/RTE", "IPC/WebSocket/Prometheus/Panel", "boot/update/storage chain",
    "hardware safety supervisor", "diagnostics/export/logs",
    "tool downloads", "dependencies",
]

THREAT_CAPABILITY_ANCHORS = [
    "local unprivileged user", "malicious/corrupt image", "untrusted project checkout",
    "unauthenticated local/network client", "tampered update/tool download",
    "same-host/bus attacker",
]

THREAT_LIFECYCLE_ANCHORS = [
    "architecture or trust-boundary change",
    "new network/IPC/panel/metrics interface",
    "new debug/force/stop/update/boot/storage/key/supply-chain surface",
    "phase gate or pre-release", "security incident", "change checklist",
]

THREAT_CERTIFICATION_ANCHORS = [
    "IEC 62443", "IEC 61508", "ISO 13849", "deferred", "does not establish",
]

CATALOGUE_CLASSES = [
    "spoofing", "tampering", "repudiation", "information disclosure",
    "denial of service", "elevation of privilege", "safety", "availability",
    "physical", "supply chain",
]

VERIFICATION_HEADINGS = [
    "## 1. Authority and tool pinning",
    "## 2. Pinned tool and version matrix",
    "## 3. Tier commands, skip/fail behavior and sabotage proof",
    "## 4. Hermetic runner contract",
    "## 5. Deterministic and fault-injection harness contract",
    "## 6. Coverage baseline and ratchet policy",
    "## 7. Fuzz-smoke and property harness conventions",
    "## 8. TSan/helgrind decision",
    "## 9. Nightly/T4 job skeleton",
    "## 10. Evidence, rollback and owed work",
]

VERIFICATION_ANCHORS = [
    "bash scripts/run-hermetic.sh --",
    "-fsanitize=address,undefined -fno-sanitize-recover=all -fno-omit-frame-pointer -O1 -g",
    'pixi run cargo test --workspace > "$RUN_DIR/opendiads-test.txt" 2>&1',
    "pixi run cargo clippy --workspace --all-targets -- -D warnings",
    "pixi run cargo +nightly miri test -p <crate> <test>",
    "pixi run cargo test --target i686-unknown-linux-gnu -p <crate>",
    "cargo llvm-cov --workspace --json",
    "gcov", "cargo mutants", "run-nightly-heavy.sh", "sha256", "pixi.lock",
    "rustc 1.100.1 / cargo 1.100.1", "3.12.16", "gcc 9.4.0 / gcov 9.4.0",
    "CMake | 4.5.1", "strace | 5.5", "pixi | 0.78.0",
    "70.65% (195/276", "vm.c` 73.63% of 182 lines", "sched.c` 50.00% of 34 lines",
    "hal.c` 0.00% of 14 lines", "ring.c` 95.65% of 46 lines",
    "ratchet", "must not decrease", "TSan", "helgrind", "documented exclusion",
    "single-threaded", "P1-2 host threads", "fuzz_smoke", "cargo-fuzz", "seed",
    "corpus", "regression case", "no panic/OOM", "cargo-mutants", "cargo-llvm-cov",
    "cppcheck", "clang-tidy", "fails visibly", "G3-3", "never skip",
    "observed red", "then green", "hermetic-selftest", "skip on required leg = FAIL",
]

HERMETIC_RUNNER_ANCHORS = [
    "mktemp -d", "trap 'cleanup' EXIT", "export HOME=", "export TMPDIR=",
    "SOURCE_DATE_EPOCH=1700000000", "OPENDIADS_TEST_CLOCK=1700000000",
    "strace -f -qq -e trace=network", "timeout -k 5", 'rm -rf "$sandbox"',
    "network syscall detected", "exit 97",
]

HERMETIC_SELFTEST_ANCHORS = [
    "HOME/TMPDIR isolation", "clock", "cleanup", "panic", "timeout", "network leak",
]

NIGHTLY_SCRIPT_ANCHORS = [
    "FAIL nightly-heavy: missing required tool", "--check-tools",
    "VERIFY_CARGO_MUTANTS_VERSION", "cargo llvm-cov", "cargo mutants",
    "run-hermetic.sh", "trap 'rm -rf", "never",
]

NIGHTLY_WORKFLOW_ANCHORS = [
    "schedule:", "workflow_dispatch:", "provision-ci-pixi.sh",
    "pixi install --frozen", "bash scripts/run-nightly-heavy.sh", "fails visibly",
]

DECISION_RE = re.compile(r"(?m)^## (D[1-9][0-9]*):")
DREF_RE = re.compile(r"\bD[1-9][0-9]*\b")


def fail(errors, msg):
    errors.append(msg)


def normalize(text):
    return re.sub(r"\s+", " ", text).strip()


def validate(root):
    root = Path(root)
    errors = []
    texts = {}
    for key, rel in FILES.items():
        p = root / rel
        if not p.is_file():
            raise FileNotFoundError("required file missing: %s" % rel)
        texts[key] = p.read_text(encoding="utf-8")

    decisions = set(DECISION_RE.findall(texts["decisions"]))

    # threat model
    tm = texts["threat_model"]
    tm_norm = normalize(tm).lower()
    for h in THREAT_HEADINGS:
        if h not in tm:
            fail(errors, "threat-model missing heading: %s" % h)
    for group, anchors in (
        ("asset", THREAT_ASSET_ANCHORS),
        ("trust boundary", THREAT_BOUNDARY_ANCHORS),
        ("attacker capability", THREAT_CAPABILITY_ANCHORS),
        ("lifecycle trigger", THREAT_LIFECYCLE_ANCHORS),
        ("certification posture", THREAT_CERTIFICATION_ANCHORS),
    ):
        for a in anchors:
            if normalize(a).lower() not in tm_norm:
                fail(errors, "threat-model missing %s anchor: %s" % (group, a))
    rows = []
    seen = set()
    for line in tm.splitlines():
        s = line.strip()
        if not s.startswith("| TM-"):
            continue
        cells = [c.strip() for c in s.strip("|").split("|")]
        if len(cells) < 9:
            fail(errors, "threat-model malformed catalogue row: %s" % s[:80])
            continue
        tid = cells[0]
        if not re.match(r"^\|?\s*TM-\d{3}$", "|" + tid) and not re.match(r"^TM-\d{3}$", tid):
            fail(errors, "threat-model invalid threat id %r" % tid)
        if tid in seen:
            fail(errors, "threat-model duplicate threat id %s" % tid)
        seen.add(tid)
        cat, scenario, boundary, controls, gaps, residual, owner, disp = cells[1:9]
        if not any(k in cat.lower() for k in CATALOGUE_CLASSES):
            fail(errors, "threat-model %s missing STRIDE/ICS-OT category" % tid)
        if not scenario or not boundary:
            fail(errors, "threat-model %s missing scenario or boundary" % tid)
        drefs = DREF_RE.findall(controls)
        if not drefs:
            fail(errors, "threat-model %s missing control/ruling reference" % tid)
        for d in drefs:
            if d not in decisions:
                fail(errors, "threat-model %s cites unknown ruling %s" % (tid, d))
        if not gaps:
            fail(errors, "threat-model %s missing known gap cell" % tid)
        if not any(x in residual for x in ("Low", "Medium", "High", "Critical")):
            fail(errors, "threat-model %s residual risk not rated" % tid)
        if not owner or not disp:
            fail(errors, "threat-model %s missing owner or disposition" % tid)
        rows.append(" ".join(cells))
    if len(rows) < 15:
        fail(errors, "threat-model catalogue has fewer than 15 threat rows (%d)" % len(rows))
    catalogue = " ".join(rows).lower()
    for cls in CATALOGUE_CLASSES:
        if cls not in catalogue:
            fail(errors, "threat-model catalogue missing class coverage: %s" % cls)
    for d in DREF_RE.findall(tm):
        if d not in decisions:
            fail(errors, "threat-model cites unknown ruling %s" % d)

    # verification baseline
    ver = texts["verification"]
    ver_norm = normalize(ver)
    for h in VERIFICATION_HEADINGS:
        if h not in ver:
            fail(errors, "verification missing heading: %s" % h)
    for a in VERIFICATION_ANCHORS:
        if normalize(a) not in ver_norm:
            fail(errors, "verification missing anchor: %s" % a)
    if re.search(r"\b(TODO|TBD|FIXME)\b", ver):
        fail(errors, "verification contains forbidden placeholder token")

    # tool-matrix pins
    tm_env = texts["tool_matrix"]
    matrix = {}
    for line in tm_env.splitlines():
        s = line.strip()
        if not s or s.startswith("#") or "=" not in s:
            continue
        k, v = s.split("=", 1)
        matrix[k.strip()] = v.strip()
    for key in ("PIXI_VERSION", "PIXI_SHA256", "ACTION_CHECKOUT_SHA",
                "ACTION_UPLOAD_ARTIFACT_SHA", "VERIFY_CARGO_LLVM_COV_VERSION",
                "VERIFY_CARGO_FUZZ_VERSION", "VERIFY_CARGO_MUTANTS_VERSION",
                "VERIFY_CPPCHECK_VERSION", "VERIFY_CLANG_TIDY_VERSION",
                "VERIFY_STRACE_VERSION"):
        if not matrix.get(key):
            fail(errors, "tool-matrix missing %s" % key)
    sha = matrix.get("PIXI_SHA256", "")
    if not re.match(r"^[0-9a-f]{64}$", sha):
        fail(errors, "tool-matrix missing PIXI_SHA256 (64 lowercase hex)")
    for key in ("ACTION_CHECKOUT_SHA", "ACTION_UPLOAD_ARTIFACT_SHA"):
        if matrix.get(key) and not re.match(r"^[0-9a-f]{40}$", matrix[key]):
            fail(errors, "tool-matrix %s is not a 40-char commit SHA" % key)
    for key, val in matrix.items():
        if key.startswith("VERIFY_") and key.endswith("_VERSION"):
            if val not in ver:
                fail(errors, "verification does not pin %s=%s from tool-matrix" % (key, val))

    # hermetic runner + self-test
    for a in HERMETIC_RUNNER_ANCHORS:
        if a not in texts["hermetic_runner"]:
            fail(errors, "hermetic runner missing safety anchor: %s" % a)
    for a in HERMETIC_SELFTEST_ANCHORS:
        if a not in texts["hermetic_selftest"]:
            fail(errors, "hermetic selftest missing probe anchor: %s" % a)

    # nightly skeleton
    for a in NIGHTLY_SCRIPT_ANCHORS:
        if a not in texts["nightly_script"]:
            fail(errors, "nightly script missing anchor: %s" % a)
    nw = texts["nightly_workflow"]
    for a in NIGHTLY_WORKFLOW_ANCHORS:
        if a not in nw:
            fail(errors, "nightly workflow missing anchor: %s" % a)
    for key in ("ACTION_CHECKOUT_SHA", "ACTION_UPLOAD_ARTIFACT_SHA"):
        if matrix.get(key) and matrix[key] not in nw:
            fail(errors, "nightly workflow not pinned to %s from tool-matrix" % key)

    # docs links
    if "security/threat-model.md" not in texts["docs_readme"]:
        fail(errors, "docs index missing threat-model link")
    if "plans/v2-runtime/VERIFICATION.md" not in texts["docs_readme"]:
        fail(errors, "docs index missing VERIFICATION link")
    if "security/threat-model.md" not in texts["architecture"]:
        fail(errors, "architecture doc map missing threat-model link")
    if "plans/v2-runtime/VERIFICATION.md" not in texts["architecture"]:
        fail(errors, "architecture doc map missing VERIFICATION link")
    return errors


def self_test(root):
    root = Path(root)
    cases_path = root / "tests/gates/fixtures/verification-baseline/cases.json"
    if not cases_path.is_file():
        print("verification-baseline-check self-test FAIL: missing fixture %s" % cases_path)
        return 1
    cases = json.loads(cases_path.read_text(encoding="utf-8")).get("cases", [])
    tmp = Path(tempfile.mkdtemp(prefix="opendiads-verification-baseline-"))
    failures = 0
    checks = 0
    try:
        for rel in FILES.values():
            src = root / rel
            dst = tmp / rel
            dst.parent.mkdir(parents=True, exist_ok=True)
            shutil.copy2(src, dst)

        def run_check():
            return subprocess.run(
                [sys.executable, str(Path(__file__).resolve()), "--root", str(tmp)],
                text=True, capture_output=True)

        checks += 1
        r = run_check()
        if r.returncode != 0:
            failures += 1
            print("selftest FAIL baseline: %s" % (r.stdout + r.stderr).strip())

        for case in cases:
            checks += 1
            key = case["file"]
            if key not in FILES:
                failures += 1
                print("selftest FAIL %s: unknown file key %s" % (case.get("name"), key))
                continue
            rel = FILES[key]
            target = tmp / rel
            original = (root / rel).read_text(encoding="utf-8")
            if original.count(case["find"]) != 1:
                failures += 1
                print("selftest FAIL %s: fixture anchor not unique (%d)"
                      % (case.get("name"), original.count(case["find"])))
                continue
            target.write_text(original.replace(case["find"], case["replace"], 1), encoding="utf-8")
            r = run_check()
            target.write_text(original, encoding="utf-8")
            out = r.stdout + r.stderr
            if r.returncode == 0:
                failures += 1
                print("selftest FAIL %s: mutation was not rejected" % case.get("name"))
            elif case.get("expect", "") not in out:
                failures += 1
                print("selftest FAIL %s: expected %r in %r"
                      % (case.get("name"), case.get("expect"), out.strip()))
    finally:
        shutil.rmtree(tmp, ignore_errors=True)
    if failures:
        print("verification-baseline-check self-test FAIL: %d of %d checks failed"
              % (failures, checks))
        return 1
    print("verification-baseline-check self-test: ok (%d negative/positive checks)" % checks)
    return 0


def main(argv):
    ap = argparse.ArgumentParser(description="E0-7 verification baseline gate checker")
    ap.add_argument("--root", default=str(Path(__file__).resolve().parent.parent))
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args(argv)
    root = Path(args.root).resolve()
    if args.self_test:
        return self_test(root)
    try:
        errors = validate(root)
    except FileNotFoundError as exc:
        print("verification-baseline-check: FAIL %s" % exc)
        return 1
    if errors:
        for e in errors:
            print("verification-baseline-check: FAIL %s" % e)
        return 1
    print("verification-baseline-check: ok (threat model, verification baseline, hermetic/nightly/tool pins valid)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
