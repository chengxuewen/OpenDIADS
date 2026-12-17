#!/usr/bin/env python3
"""scheduling-contract-check.py -- P1-3 N0/M0 scheduling contract consistency gate.

Standard-library checker for D254-D257 contract-text consistency:
- v2 contract profile model/4a/4b/4c deferral/native-block admission/error IDs 0xD0-0xD9/
  profile-by-profile lifecycle-debug-safety-native-block matrix;
- deployment-config-v1 schema owner/minimal fields/strict validation/error table;
- project-yaml-v1 cross-reference, architecture scheduling section and PLAN/ledger rows;
- rejects forbidden claims (4c accepted, unbounded U admitted, parallel schema accepted,
  implicit profile fallback/default accepted).

Usage:
  python3 scripts/scheduling-contract-check.py [--root REPO]
  python3 scripts/scheduling-contract-check.py --self-test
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
    "v2_contract": "docs/contracts/opendiads-bc-v2.md",
    "deploy_config": "docs/contracts/deployment-config-v1.md",
    "project_yaml": "docs/contracts/project-yaml-v1.md",
    "architecture": "docs/architecture.md",
    "plan": "docs/plans/v2-runtime/PLAN.md",
    "decisions": ".agents/memorys/decisions.md",
    "ledger": "docs/traceability/ledger.json",
}

ERROR_MAP = [
    ("0xD0", "ODI_BC_ERR_PROFILE_MISSING"),
    ("0xD1", "ODI_BC_ERR_PROFILE_UNSUPPORTED"),
    ("0xD2", "ODI_BC_ERR_PROFILE_MISMATCH"),
    ("0xD3", "ODI_BC_ERR_PROFILE_CONFIG_INVALID"),
    ("0xD4", "ODI_BC_ERR_PROFILE_WARM_UPDATE"),
    ("0xD5", "ODI_BC_ERR_NATIVE_BLOCK_DECL_MISSING"),
    ("0xD6", "ODI_BC_ERR_NATIVE_BLOCK_METADATA_INVALID"),
    ("0xD7", "ODI_BC_ERR_NATIVE_BLOCK_BOUND_VIOLATION"),
    ("0xD8", "ODI_BC_ERR_NATIVE_BLOCK_CHECKPOINT_MISSED"),
    ("0xD9", "ODI_BC_ERR_NATIVE_BLOCK_NOT_ADMITTED"),
]

V2_HEADINGS = [
    "## Execution profiles, scheduling and native-block admission (D254-D257, N0/M0 contract freeze; normative; header/bindings/layout/gates/tests owed)",
    "### Execution profile model (D254)",
    "### Profile validation and error identifiers (D254/D257 N0 freeze)",
    "### Native-block admission (D256)",
    "### Profile-by-profile lifecycle, debug, safety and native-block matrix (N0)",
    "### N0/M0 status and owed work",
]

V2_ANCHORS = [
    "Every VM declares exactly one profile at deployment/load: `U` or `P` (D254). No default",
    "no implicit switch, no silent fallback between profiles",
    "Profile `U` is the semantic mainline",
    "Profile `P` explicitly preserves D135",
    "4a one dedicated pinned OS thread per VM/core and 4b",
    "4c worker-pool leases with per-VM/core leases are explicitly deferred (D255)",
    "no implementation, ordering or claim before an explicit new ruling",
    "Unbounded or non-checkpointed native blocks never",
    "enter U hard-RT admission.",
    "trusted build/port metadata",
    "D196/D203 response-time analysis (20% margin)",
    "No silent U->P fallback or watchdog-only hard-RT mode.",
    "no parallel",
    "scheduling YAML schema exists (D257)",
    "scripts/gate-scheduling-contract.sh",
    "LIM-001..LIM-039",
]

MATRIX_CONCERNS = [
    "Pause/breakpoint/single-step",
    "Fault/stop/cause arbitration",
    "Stop/join/readback",
    "Task state STUCK/STARVED",
    "Debug views/snapshots",
    "Late tick/events/equal-priority order",
    "Native block handling",
    "Warm update/rollback",
    "Tick/coordinator/ownership",
    "Configuration/manifest validation",
]

DEPLOY_HEADINGS = [
    "# Platform and deployment configuration v1",
    "## 1. Files, version and allowlist rules",
    "## 2. `platform.yaml`",
    "## 3. `deployment.yaml`",
    "## 4. Profile/config/native-block error identifiers (N0 freeze)",
    "## 5. Profile validation order and trust boundary",
    "## 6. N0/M0 status and owed work",
]

DEPLOY_ANCHORS = [
    "existing planned",
    "`platform.yaml` / `deployment.yaml` schema owner",
    "not a parallel scheduling/deployment schema",
    "Every file requires `schema_version: 1`",
    "`vm_instances[].profile` is mandatory; no default profile and no implicit U<->P fallback.",
    "`worker_pool` is **not** accepted in v1",
    "one VM instance owner per VM/core, 4a",
    "shared cooperative host thread",
    "affinity_cpus` is non-empty, unique and within",
    "carries the per-VM profile declaration",
    "signed D204 manifest binds the exact image hash",
    "Warm update/rollback preserves the same VM profile",
    "centralized numbered limits table",
    "LIM-001..LIM-039",
    "scripts/gate-scheduling-contract.sh",
    "0xDA-0xEF | reserved",
]

ARCH_ANCHORS = [
    "#### Execution profiles and deployment composition (D254-D257",
    "contracts/opendiads-bc-v2.md",
    "contracts/deployment-config-v1.md",
    "D254 adopts U mainline + P explicit",
    "D255 adopts multi-VM 4a/4b and defers 4c",
    "D256 requires",
    "D257 assigns",
    "0xD0-0xD9",
    "N0/M0=P1-3 gate",
    "scripts/gate-scheduling-contract.sh",
]

PROJECT_ANCHORS = [
    "Deployment/platform scheduling configuration is not part of `project.yaml`",
    "deployment-config-v1.md",
    "D257",
    "no parallel scheduling YAML schema is introduced",
]

FORBIDDEN_PATTERNS = [
    (re.compile(r"\b4c\b[^.]{0,100}\b(?:accepted|admitted|in scope|implemented|enabled)\b", re.I),
     "scheduling contract forbids 4c accepted/in-scope claim (D255 deferred)"),
    (re.compile(r"parallel\s+(?:scheduling|deployment)[^.]{0,80}\b(?:schema|yaml)\b[^.]{0,50}\b(?:allowed|accepted|permitted|introduced)\b", re.I),
     "scheduling contract forbids parallel scheduling schema claim (D257)"),
    (re.compile(r"(?:default|implicit)[^.]{0,60}\b(?:profile|fallback)\b[^.]{0,60}\b(?:allowed|accepted|permitted|optional)\b", re.I),
     "scheduling contract forbids implicit profile fallback/default (D254)"),
    (re.compile(r"unbounded[^.]{0,100}(?<!not )\b(?:admitted|allowed|accepted)\b[^.]{0,80}\bU\b", re.I),
     "scheduling contract forbids unbounded U native-block admission (D256)"),
]

DECISION_RE = re.compile(r"(?m)^## (D[1-9][0-9]*):")
DREF_RE = re.compile(r"\bD[1-9][0-9]*\b")
ERROR_ROW_RE = re.compile(
    r"^>?\s*\|\s*(0xD[0-9])\s*\|\s*`?(ODI_BC_ERR_[A-Z0-9_]+)`?\s*\|", re.M)


def fail(errors, msg):
    errors.append(msg)


def normalize(text):
    return re.sub(r"\s+", " ", text).strip()


def strip_blockquote(text):
    return "\n".join(re.sub(r"^>\s?", "", line) for line in text.splitlines())


def parse_error_table(text):
    out = {}
    dup = set()
    for low, ident in ERROR_ROW_RE.findall(text):
        if low in out and out[low] != ident:
            dup.add(low)
        out[low] = ident
    return out, dup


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
    for d in ("D254", "D255", "D256", "D257"):
        if d not in decisions:
            fail(errors, "decisions.md missing ruling %s" % d)

    v2 = texts["v2_contract"]
    v2_plain = strip_blockquote(v2)
    v2_norm = normalize(v2_plain)
    for h in V2_HEADINGS:
        if h not in v2:
            fail(errors, "v2 contract missing heading: %s" % h)
    for a in V2_ANCHORS:
        if normalize(a) not in v2_norm:
            fail(errors, "v2 contract missing anchor: %s" % a)

    v2_errors, v2_dup = parse_error_table(v2)
    expected = dict(ERROR_MAP)
    if v2_dup:
        fail(errors, "v2 contract duplicate error rows: %s" % sorted(v2_dup))
    if v2_errors != expected:
        missing = sorted(set(expected) - set(v2_errors))
        extra = sorted(set(v2_errors) - set(expected))
        wrong = sorted(k for k in set(expected) & set(v2_errors)
                       if expected[k] != v2_errors[k])
        fail(errors, "v2 contract error mapping mismatch: missing=%s extra=%s wrong=%s"
             % (missing, extra, wrong))
    if "0xD0-0xEF" not in v2 or "0xDA-0xEF" not in v2:
        fail(errors, "v2 contract missing D158 zone reservation (0xD0-0xEF / 0xDA-0xEF)")

    # profile matrix rows
    concerns = {}
    for line in v2.splitlines():
        s = line.strip()
        if s.startswith("> |") and not s.startswith("> | Concern") and not s.startswith("> |---"):
            cells = [c.strip() for c in s[1:].strip().strip("|").split("|")]
            if len(cells) >= 4 and cells[0] in MATRIX_CONCERNS:
                concerns[cells[0]] = cells[1:4]
    for c in MATRIX_CONCERNS:
        if c not in concerns:
            fail(errors, "scheduling matrix missing concern: %s" % c)
        elif any(not cell for cell in concerns[c]):
            fail(errors, "scheduling matrix empty profile cell for concern: %s" % c)

    # forbidden claims across v2 + deploy config
    combined = normalize(strip_blockquote(v2) + "\n" + strip_blockquote(texts["deploy_config"]))
    for rx, msg in FORBIDDEN_PATTERNS:
        if rx.search(combined):
            fail(errors, msg + " (pattern %s)" % rx.pattern[:60])

    dep = texts["deploy_config"]
    dep_norm = normalize(dep)
    for h in DEPLOY_HEADINGS:
        if h not in dep:
            fail(errors, "deployment-config missing heading: %s" % h)
    for a in DEPLOY_ANCHORS:
        if normalize(a) not in dep_norm:
            fail(errors, "deployment-config missing anchor: %s" % a)
    dep_errors, dep_dup = parse_error_table(dep)
    if dep_dup:
        fail(errors, "deployment-config duplicate error rows: %s" % sorted(dep_dup))
    if dep_errors != expected:
        fail(errors, "deployment-config error mapping mismatch: got=%s expected=%s"
             % (sorted(dep_errors.items()), ERROR_MAP))
    if "worker_pool" not in dep or "reject" not in dep:
        fail(errors, "deployment-config missing worker_pool rejection")

    # project yaml cross-reference
    proj_norm = normalize(texts["project_yaml"])
    for a in PROJECT_ANCHORS:
        if normalize(a) not in proj_norm:
            fail(errors, "project-yaml missing D257 cross-reference anchor: %s" % a)

    # architecture scheduling/profile section
    arch_norm = normalize(texts["architecture"])
    for a in ARCH_ANCHORS:
        if normalize(a) not in arch_norm:
            fail(errors, "architecture missing scheduling/profile anchor: %s" % a)

    # PLAN P1-3 card + gate command
    plan = texts["plan"]
    if "### P1-3: N0/M0 scheduling contract freeze gate (D254-D257)" not in plan:
        fail(errors, "PLAN missing P1-3 section")
    if "scripts/gate-scheduling-contract.sh" not in plan:
        fail(errors, "PLAN missing scheduling-contract gate reference")
    if "P1-3" not in plan or "D230:P1-3" not in plan:
        fail(errors, "PLAN missing D230:P1-3 ledger linkage")

    # every D ref in v2/deploy/arch must resolve (no invented ruling IDs)
    for label, text in (("v2 contract", v2), ("deployment-config", dep),
                        ("architecture", texts["architecture"])):
        for d in sorted(set(DREF_RE.findall(text))):
            if d == "D101":
                continue  # explicitly never minted (documented in decisions/architecture)
            if d not in decisions:
                fail(errors, "%s cites unknown ruling %s" % (label, d))

    # ledger slice row P1-3 exists with required dependency/rulings
    try:
        ledger = json.loads(texts["ledger"])
    except Exception as exc:
        fail(errors, "ledger JSON invalid: %s" % exc)
        ledger = {}
    rows = [s for s in ledger.get("slices", []) if isinstance(s, dict)
            and s.get("id") == "slice:P1-3"]
    if len(rows) != 1:
        fail(errors, "ledger missing unique slice:P1-3 row")
    else:
        row = rows[0]
        for r in ("D254", "D255", "D256", "D257"):
            if r not in row.get("rulings", []):
                fail(errors, "slice:P1-3 missing ruling %s" % r)
        for depid in ("slice:E0-2", "slice:E0-3", "slice:E0-6", "slice:E0-7", "slice:E0-10"):
            if depid not in row.get("deps", []):
                fail(errors, "slice:P1-3 missing dep %s" % depid)
    return errors


def self_test(root):
    root = Path(root)
    cases_path = root / "tests/gates/fixtures/scheduling-contract/cases.json"
    if not cases_path.is_file():
        print("scheduling-contract-check self-test FAIL: missing fixture %s" % cases_path)
        return 1
    cases = json.loads(cases_path.read_text(encoding="utf-8")).get("cases", [])
    tmp = Path(tempfile.mkdtemp(prefix="opendiads-scheduling-contract-"))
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
        print("scheduling-contract-check self-test FAIL: %d of %d checks failed"
              % (failures, checks))
        return 1
    print("scheduling-contract-check self-test: ok (%d negative/positive checks)" % checks)
    return 0


def main(argv):
    ap = argparse.ArgumentParser(description="P1-3 N0/M0 scheduling contract gate checker")
    ap.add_argument("--root", default=str(Path(__file__).resolve().parent.parent))
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args(argv)
    root = Path(args.root).resolve()
    if args.self_test:
        return self_test(root)
    try:
        errors = validate(root)
    except FileNotFoundError as exc:
        print("scheduling-contract-check: FAIL %s" % exc)
        return 1
    if errors:
        for e in errors:
            print("scheduling-contract-check: FAIL %s" % e)
        return 1
    print("scheduling-contract-check: ok (D254-D257 N0/M0 profile/native/error/matrix/schema anchors consistent)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
