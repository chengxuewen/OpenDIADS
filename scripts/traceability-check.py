#!/usr/bin/env python3
"""traceability-check.py -- D226/D230 traceability ledger validator and renderer.

Standard-library only (D230). Validates docs/traceability/ledger.json against the
ruling ledger and repository paths, checks generated-view freshness, checks slice
task-card done claims, renders docs/traceability.md deterministically, and runs
C0 negative fixture cases via --self-test.

Usage:
  python3 scripts/traceability-check.py
  python3 scripts/traceability-check.py --write-view
  python3 scripts/traceability-check.py --self-test

Exit codes: 0 valid; 1 validation/self-test failure; 2 usage/missing file error.
"""

import argparse
import copy
import json
import re
import subprocess
import sys
from pathlib import Path

STATUSES = {"ruled-not-built", "deferred", "implemented", "verified", "superseded"}
DONE_STATUSES = {"implemented", "verified"}
DEFECT_STATUSES = {"open", "closed"}
D_ID_RE = re.compile(r"^D[1-9][0-9]*$")
SLICE_ID_RE = re.compile(r"^slice:[A-Za-z0-9-]+$")
DECISION_RE = re.compile(r"(?m)^## (D[1-9][0-9]*): (.*)$")
TASK_RE = re.compile(r"(?m)^### Task ([A-Za-z0-9-]+)\.\d+:")

RULING_KEYS = {
    "id", "title", "status", "layer", "impl", "tests", "evidence", "docs",
    "unlock", "superseded_by", "supersedes", "amends",
}
SLICE_KEYS = {
    "id", "owner", "reviewer", "deps", "rulings", "status", "impl", "tests",
    "evidence", "docs", "rollback", "unlock", "superseded_by",
}
TOP_KEYS = {"schema_version", "rulings", "slices", "defects"}
TEST_KEYS = {"path", "name", "command"}
DEFECT_KEYS = {"id", "summary", "ruling", "status", "evidence"}


class ValidationError(Exception):
    pass


def fail(errors, msg):
    errors.append(msg)


def load_json(path):
    try:
        return json.loads(Path(path).read_text(encoding="utf-8"))
    except FileNotFoundError:
        raise ValidationError("missing file: %s" % path)
    except json.JSONDecodeError as exc:
        raise ValidationError("invalid JSON in %s: %s" % (path, exc))


def path_exists(root, rel):
    if not isinstance(rel, str) or not rel:
        return False
    p = Path(rel)
    if p.is_absolute() or ".." in p.parts:
        return False
    return (Path(root) / p).exists()


def check_path_list(errors, root, owner, label, values):
    if not isinstance(values, list):
        fail(errors, "%s: %s must be a list" % (owner, label))
        return []
    out = []
    for v in values:
        if not isinstance(v, str) or not v:
            fail(errors, "%s: %s entry must be a non-empty string" % (owner, label))
            continue
        if not path_exists(root, v):
            fail(errors, "%s: fake/missing %s path: %s" % (owner, label, v))
        out.append(v)
    return out


def check_tests(errors, root, owner, tests, status):
    if not isinstance(tests, list):
        fail(errors, "%s: tests must be a list" % owner)
        return
    valid_path_count = 0
    for i, t in enumerate(tests):
        if not isinstance(t, dict):
            fail(errors, "%s: tests[%d] must be an object" % (owner, i))
            continue
        unknown = set(t) - TEST_KEYS
        if unknown:
            fail(errors, "%s: tests[%d] has unknown keys: %s" % (owner, i, sorted(unknown)))
        cmd = t.get("command")
        if not isinstance(cmd, str) or not cmd.strip():
            fail(errors, "%s: tests[%d] lacks non-empty command/gate" % (owner, i))
        if "path" in t and t["path"] is not None:
            if not isinstance(t["path"], str) or not path_exists(root, t["path"]):
                fail(errors, "%s: tests[%d] fake/missing path: %s" % (owner, i, t.get("path")))
            elif isinstance(cmd, str) and cmd.strip():
                valid_path_count += 1
        if "name" in t and t["name"] is not None and not isinstance(t["name"], str):
            fail(errors, "%s: tests[%d] name must be a string" % (owner, i))
    if status in DONE_STATUSES:
        if not tests:
            fail(errors, "%s: status=%s requires non-empty tests" % (owner, status))
        elif valid_path_count == 0:
            fail(errors, "%s: status=%s requires a tests entry with existing path and command" % (owner, status))


def check_doc_refs(errors, root, owner, docs):
    if not isinstance(docs, list) or not docs:
        fail(errors, "%s: docs must be a non-empty list (owed/decision/plan pointer)" % owner)
        return
    check_path_list(errors, root, owner, "doc", docs)


def check_evidence(errors, owner, evidence, status, require_done):
    if evidence is not None and not isinstance(evidence, str):
        fail(errors, "%s: evidence must be a string" % owner)
        return
    need = status == "verified" or (require_done and status in DONE_STATUSES)
    if need and not (isinstance(evidence, str) and evidence.strip()):
        fail(errors, "%s: status=%s requires non-empty evidence" % (owner, status))


def check_links(errors, owner, row, ruling_ids):
    for key in ("supersedes", "amends"):
        if key not in row:
            continue
        vals = row[key]
        if not isinstance(vals, list):
            fail(errors, "%s: %s must be a list" % (owner, key))
            continue
        for target in vals:
            if not isinstance(target, str) or target not in ruling_ids:
                fail(errors, "%s: %s references unknown ruling %s" % (owner, key, target))
    sb = row.get("superseded_by")
    if sb is not None:
        if not isinstance(sb, str) or sb not in ruling_ids or sb == row.get("id"):
            fail(errors, "%s: superseded_by does not resolve to another ruling: %s" % (owner, sb))


def validate_decisions(path):
    try:
        text = Path(path).read_text(encoding="utf-8")
    except FileNotFoundError:
        raise ValidationError("missing decisions ledger: %s" % path)
    return {m.group(1): m.group(2) for m in DECISION_RE.finditer(text)}


def validate_ledger(ledger, root, decisions_path, plan_path):
    errors = []
    if not isinstance(ledger, dict):
        raise ValidationError("ledger root must be a JSON object")
    unknown_top = set(ledger) - TOP_KEYS
    if unknown_top:
        fail(errors, "ledger has unknown top-level keys: %s" % sorted(unknown_top))
    if ledger.get("schema_version") != 1:
        fail(errors, "schema_version must be 1")
    rulings = ledger.get("rulings")
    slices = ledger.get("slices")
    defects = ledger.get("defects")
    if not isinstance(rulings, list):
        fail(errors, "rulings must be a list")
        rulings = []
    if not isinstance(slices, list):
        fail(errors, "slices must be a list")
        slices = []
    if not isinstance(defects, list):
        fail(errors, "defects must be a list")
        defects = []

    decision_titles = validate_decisions(decisions_path)
    ruling_ids = set()
    prev_num = 0
    for i, row in enumerate(rulings):
        if not isinstance(row, dict):
            fail(errors, "rulings[%d] must be an object" % i)
            continue
        unknown = set(row) - RULING_KEYS
        if unknown:
            fail(errors, "rulings[%d] has unknown keys: %s" % (i, sorted(unknown)))
        rid = row.get("id")
        if not isinstance(rid, str) or not D_ID_RE.match(rid):
            fail(errors, "rulings[%d] invalid id: %r" % (i, rid))
            continue
        num = int(rid[1:])
        if rid in ruling_ids:
            fail(errors, "duplicate ruling row: %s" % rid)
        if num <= prev_num:
            fail(errors, "rulings not ordered by numeric ruling ID at %s" % rid)
        prev_num = max(prev_num, num)
        ruling_ids.add(rid)
    ruling_ids = set()
    for row in rulings:
        if isinstance(row, dict) and isinstance(row.get("id"), str):
            ruling_ids.add(row["id"])

    # one-to-one D <-> row mapping and title drift check
    for (rid, title) in decision_titles.items():
        if rid not in ruling_ids:
            fail(errors, "missing ledger row for %s" % rid)
    for row in rulings:
        if not isinstance(row, dict):
            continue
        rid = row.get("id")
        if rid not in decision_titles:
            fail(errors, "orphan ledger ruling row: %s" % rid)

    for row in rulings:
        if not isinstance(row, dict):
            continue
        rid = row.get("id", "<invalid>")
        if rid in decision_titles:
            if row.get("title") != decision_titles[rid]:
                fail(errors, "%s: title drift against decisions.md" % rid)
        status = row.get("status")
        if status not in STATUSES:
            fail(errors, "%s: unknown status %r" % (rid, status))
            status = None
        if not isinstance(row.get("title"), str) or not row.get("title", "").strip():
            fail(errors, "%s: missing title" % rid)
        if not isinstance(row.get("layer"), str) or not row.get("layer", "").strip():
            fail(errors, "%s: missing layer" % rid)
        impl = check_path_list(errors, root, rid, "impl", row.get("impl", []))
        if status in DONE_STATUSES and not impl:
            fail(errors, "%s: status=%s requires non-empty existing impl paths" % (rid, status))
        check_tests(errors, root, rid, row.get("tests", []), status)
        check_evidence(errors, rid, row.get("evidence"), status, require_done=False)
        check_doc_refs(errors, root, rid, row.get("docs", []))
        unlock = row.get("unlock")
        if status == "deferred":
            if not isinstance(unlock, str) or not unlock.strip():
                fail(errors, "%s: deferred requires non-empty unlock condition" % rid)
        elif unlock not in (None, ""):
            fail(errors, "%s: unlock is only valid for deferred rows" % rid)
        sb = row.get("superseded_by")
        if status == "superseded":
            if not isinstance(sb, str) or not sb:
                fail(errors, "%s: superseded requires superseded_by successor" % rid)
        elif sb not in (None, ""):
            fail(errors, "%s: superseded_by is only valid for superseded rows" % rid)
        check_links(errors, rid, row, ruling_ids)

    # defects
    defect_ids = set()
    for i, d in enumerate(defects):
        if not isinstance(d, dict):
            fail(errors, "defects[%d] must be an object" % i)
            continue
        unknown = set(d) - DEFECT_KEYS
        if unknown:
            fail(errors, "defects[%d] has unknown keys: %s" % (i, sorted(unknown)))
        did = d.get("id")
        if not isinstance(did, str) or not did or did in defect_ids:
            fail(errors, "defects[%d] invalid/duplicate id: %r" % (i, did))
        else:
            defect_ids.add(did)
        if not isinstance(d.get("summary"), str) or not d.get("summary", "").strip():
            fail(errors, "defects[%d] missing summary" % i)
        if d.get("ruling") not in ruling_ids:
            fail(errors, "defects[%d] ruling does not resolve: %r" % (i, d.get("ruling")))
        if d.get("status") not in DEFECT_STATUSES:
            fail(errors, "defects[%d] unknown status: %r" % (i, d.get("status")))
        if not isinstance(d.get("evidence"), str) or not path_exists(root, d.get("evidence")):
            fail(errors, "defects[%d] evidence path missing: %r" % (i, d.get("evidence")))

    # slices
    slice_ids = set()
    for i, s in enumerate(slices):
        if not isinstance(s, dict):
            fail(errors, "slices[%d] must be an object" % i)
            continue
        sid = s.get("id")
        if not isinstance(sid, str) or not SLICE_ID_RE.match(sid):
            fail(errors, "slices[%d] invalid id: %r" % (i, sid))
            continue
        if sid in slice_ids:
            fail(errors, "duplicate slice row: %s" % sid)
        slice_ids.add(sid)
    for s in slices:
        if not isinstance(s, dict):
            continue
        sid = s.get("id", "<invalid>")
        unknown = set(s) - SLICE_KEYS
        if unknown:
            fail(errors, "%s: unknown keys: %s" % (sid, sorted(unknown)))
        for key in ("owner", "reviewer", "rollback"):
            if not isinstance(s.get(key), str) or not s.get(key, "").strip():
                fail(errors, "%s: missing %s" % (sid, key))
        deps = s.get("deps", [])
        if not isinstance(deps, list):
            fail(errors, "%s: deps must be a list" % sid)
            deps = []
        for dep in deps:
            if not isinstance(dep, str) or not dep.startswith("slice:") or dep not in slice_ids or dep == sid:
                fail(errors, "%s: unresolved/self slice dep: %r" % (sid, dep))
        row_rulings = s.get("rulings", [])
        if not isinstance(row_rulings, list) or not row_rulings:
            fail(errors, "%s: slice row requires non-empty rulings list" % sid)
            row_rulings = []
        for rid in row_rulings:
            if not isinstance(rid, str) or rid not in ruling_ids:
                fail(errors, "%s: slice row references unknown ruling: %r" % (sid, rid))
        status = s.get("status")
        if status not in STATUSES:
            fail(errors, "%s: unknown status %r" % (sid, status))
        impl = check_path_list(errors, root, sid, "impl", s.get("impl", []))
        if status in DONE_STATUSES and not impl:
            fail(errors, "%s: status=%s requires non-empty existing impl paths" % (sid, status))
        check_tests(errors, root, sid, s.get("tests", []), status)
        check_evidence(errors, sid, s.get("evidence"), status, require_done=True)
        check_doc_refs(errors, root, sid, s.get("docs", []))
        unlock = s.get("unlock")
        if status == "deferred":
            if not isinstance(unlock, str) or not unlock.strip():
                fail(errors, "%s: deferred slice requires non-empty unlock" % sid)
        elif unlock not in (None, ""):
            fail(errors, "%s: slice unlock is only valid for deferred" % sid)
        sb = s.get("superseded_by")
        if status == "superseded":
            if not isinstance(sb, str) or sb not in slice_ids or sb == sid:
                fail(errors, "%s: superseded slice requires valid superseded_by" % sid)
        elif sb not in (None, ""):
            fail(errors, "%s: slice superseded_by only valid for superseded" % sid)

    # contradictory task-card done claims (docs/plans -> ledger)
    try:
        plan_text = Path(plan_path).read_text(encoding="utf-8")
    except FileNotFoundError:
        fail(errors, "missing plan file for done-claim check: %s" % plan_path)
        plan_text = ""
    slice_by_id = {s.get("id"): s for s in slices if isinstance(s, dict)}
    task_starts = list(TASK_RE.finditer(plan_text))
    for idx, m in enumerate(task_starts):
        sid = "slice:" + m.group(1)
        end = task_starts[idx + 1].start() if idx + 1 < len(task_starts) else len(plan_text)
        block = plan_text[m.start():end]
        # stop at the next top-level section too
        nxt = re.search(r"(?m)^## ", block)
        if nxt:
            block = block[:nxt.start()]
        claim = re.search(r"(?im)^\*\*Status:\*\*\s*(implemented|verified)\b", block)
        if not claim:
            continue
        row = slice_by_id.get(sid)
        if not row or row.get("status") not in DONE_STATUSES:
            got = row.get("status") if row else "missing slice row"
            fail(errors, "contradictory done claim: task card %s claims %s but ledger slice row is %s"
                 % (sid, claim.group(1).lower(), got))

    return errors


def cell(value):
    if isinstance(value, list):
        value = ", ".join(str(v) for v in value) if value else "-"
    if value is None or value == "":
        value = "-"
    return str(value).replace("|", "\\|").replace("\n", " ").strip()


def test_cell(tests):
    if not tests:
        return "-"
    parts = []
    for t in tests:
        bits = [t.get("name") or "", t.get("path") or "", t.get("command") or ""]
        parts.append(" :: ".join(b for b in bits if b))
    return "<br>".join(parts)


def render_view(ledger):
    rulings = ledger.get("rulings", [])
    slices = ledger.get("slices", [])
    defects = ledger.get("defects", [])
    lines = []
    lines.append("# OpenDIADS Traceability Matrix")
    lines.append("")
    lines.append("> GENERATED from `docs/traceability/ledger.json` by "
                 "`scripts/traceability-check.py --write-view`; do not hand-edit (C4/D230).")
    lines.append("")
    lines.append("## Summary")
    lines.append("")
    lines.append("| Entity | Total | Status counts |")
    lines.append("|---|---|---|")
    for label, rows in (("Rulings", rulings), ("Slices", slices)):
        counts = {}
        for r in rows:
            counts[r.get("status", "?")] = counts.get(r.get("status", "?"), 0) + 1
        summary = ", ".join("%s=%d" % (k, counts[k]) for k in sorted(counts)) or "-"
        lines.append("| %s | %d | %s |" % (label, len(rows), summary))
    open_defects = [d for d in defects if d.get("status") == "open"]
    lines.append("| Defects | %d | open=%d |" % (len(defects), len(open_defects)))
    lines.append("")
    lines.append("## Deferred rulings")
    lines.append("")
    lines.append("| Ruling | Unlock condition |")
    lines.append("|---|---|")
    any_def = False
    for r in rulings:
        if r.get("status") == "deferred":
            any_def = True
            lines.append("| %s | %s |" % (cell(r.get("id")), cell(r.get("unlock"))))
    if not any_def:
        lines.append("| - | - |")
    lines.append("")
    lines.append("## Open defects")
    lines.append("")
    lines.append("| Defect | Ruling | Summary | Evidence |")
    lines.append("|---|---|---|---|")
    if open_defects:
        for d in open_defects:
            lines.append("| %s | %s | %s | %s |" % (
                cell(d.get("id")), cell(d.get("ruling")), cell(d.get("summary")), cell(d.get("evidence"))))
    else:
        lines.append("| - | - | - | - |")
    lines.append("")
    lines.append("## Ruling traceability matrix")
    lines.append("")
    lines.append("| Ruling | Status | Layer | Impl | Tests | Evidence | Docs | Unlock/Successor/Links |")
    lines.append("|---|---|---|---|---|---|---|---|")
    for r in rulings:
        extra = []
        if r.get("unlock"):
            extra.append("unlock: %s" % r.get("unlock"))
        if r.get("superseded_by"):
            extra.append("superseded_by: %s" % r.get("superseded_by"))
        if r.get("supersedes"):
            extra.append("supersedes: %s" % ", ".join(r.get("supersedes")))
        if r.get("amends"):
            extra.append("amends: %s" % ", ".join(r.get("amends")))
        lines.append("| %s | %s | %s | %s | %s | %s | %s | %s |" % (
            cell(r.get("id")), cell(r.get("status")), cell(r.get("layer")),
            cell(r.get("impl")), test_cell(r.get("tests", [])),
            cell(r.get("evidence")), cell(r.get("docs")),
            cell("; ".join(extra))))
    lines.append("")
    lines.append("## Slice traceability matrix")
    lines.append("")
    lines.append("| Slice | Status | Owner | Reviewer | Deps | Rulings | Impl | Tests | Evidence | Docs | Rollback | Unlock |")
    lines.append("|---|---|---|---|---|---|---|---|---|---|---|---|")
    for s in slices:
        lines.append("| %s | %s | %s | %s | %s | %s | %s | %s | %s | %s | %s | %s |" % (
            cell(s.get("id")), cell(s.get("status")), cell(s.get("owner")),
            cell(s.get("reviewer")), cell(s.get("deps")), cell(s.get("rulings")),
            cell(s.get("impl")), test_cell(s.get("tests", [])), cell(s.get("evidence")),
            cell(s.get("docs")), cell(s.get("rollback")), cell(s.get("unlock"))))
    lines.append("")
    return "\n".join(lines)


def run_cli(args):
    root = Path(args.root).resolve()
    ledger_path = Path(args.ledger) if args.ledger else root / "docs/traceability/ledger.json"
    decisions_path = Path(args.decisions) if args.decisions else root / ".agents/memorys/decisions.md"
    plan_path = Path(args.plan) if args.plan else root / "docs/plans/v2-runtime/PLAN.md"
    view_path = Path(args.view) if args.view else root / "docs/traceability.md"
    try:
        ledger = load_json(ledger_path)
        errors = validate_ledger(ledger, root, decisions_path, plan_path)
        expected = render_view(ledger)
        if args.write_view:
            view_path.parent.mkdir(parents=True, exist_ok=True)
            view_path.write_text(expected, encoding="utf-8")
        elif not args.no_view_check:
            try:
                actual = view_path.read_text(encoding="utf-8")
            except FileNotFoundError:
                errors.append("generated view missing: %s (run --write-view)" % view_path)
            else:
                if actual != expected:
                    errors.append("generated view drift: %s differs from rendered ledger" % view_path)
    except ValidationError as exc:
        print("traceability-check: FAIL %s" % exc)
        return 1
    if errors:
        for e in errors:
            print("traceability-check: FAIL %s" % e)
        return 1
    print("traceability-check: ok (%d rulings, %d slices, %d defects; view %s)" % (
        len(ledger.get("rulings", [])), len(ledger.get("slices", [])),
        len(ledger.get("defects", [])),
        "written" if args.write_view else ("skipped" if args.no_view_check else "current")))
    return 0


def self_test(root):
    fixture = Path(root) / "tests/gates/fixtures/traceability"
    if not fixture.is_dir():
        print("traceability-check self-test FAIL: fixture dir missing: %s" % fixture)
        return 1
    base = fixture / "base.json"
    cases = [
        ("missing-row.json", "missing ledger row"),
        ("orphan-id.json", "orphan ledger ruling row"),
        ("duplicate-row.json", "duplicate ruling row"),
        ("unknown-status.json", "unknown status"),
        ("fake-impl.json", "fake/missing impl path"),
        ("fake-test.json", "fake/missing path"),
        ("implemented-without-test.json", "requires non-empty tests"),
        ("verified-without-evidence.json", "requires non-empty evidence"),
        ("deferred-without-unlock.json", "deferred requires non-empty unlock"),
        ("superseded-without-successor.json", "superseded requires superseded_by"),
        ("slice-row-without-ruling.json", "unknown ruling"),
    ]
    failures = 0
    checks = 0

    def run(args_list):
        return subprocess.run(
            [sys.executable, str(Path(__file__).resolve())] + args_list,
            cwd=str(root), text=True, capture_output=True)

    common = ["--root", str(fixture), "--decisions", str(fixture / "decisions.md"),
              "--plan", str(fixture / "plan.md"), "--no-view-check"]
    # positive baseline
    checks += 1
    r = run(["--root", str(fixture), "--ledger", str(base),
             "--decisions", str(fixture / "decisions.md"),
             "--plan", str(fixture / "plan.md"), "--no-view-check"])
    if r.returncode != 0:
        failures += 1
        print("selftest FAIL baseline: %s" % (r.stdout + r.stderr).strip())
    # negative fixtures
    for name, needle in cases:
        checks += 1
        r = run(["--root", str(fixture), "--ledger", str(fixture / "negative" / name),
                 "--decisions", str(fixture / "decisions.md"),
                 "--plan", str(fixture / "plan.md"), "--no-view-check"])
        if r.returncode == 0:
            failures += 1
            print("selftest FAIL %s: expected failure, got pass" % name)
        elif needle not in r.stdout:
            failures += 1
            print("selftest FAIL %s: expected %r in %r" % (name, needle, r.stdout.strip()))
    # contradictory done claim
    checks += 1
    r = run(["--root", str(fixture), "--ledger", str(base),
             "--decisions", str(fixture / "decisions.md"),
             "--plan", str(fixture / "plan_contradictory.md"), "--no-view-check"])
    if r.returncode == 0 or "contradictory done claim" not in r.stdout:
        failures += 1
        print("selftest FAIL contradictory done claim: %r" % r.stdout.strip())
    # generated view: write, validate, tamper => drift; deterministic render
    tmp_view = fixture / ".selftest-view.md"
    try:
        checks += 1
        r = run(["--root", str(fixture), "--ledger", str(base),
                 "--decisions", str(fixture / "decisions.md"),
                 "--plan", str(fixture / "plan.md"), "--view", str(tmp_view), "--write-view"])
        if r.returncode != 0:
            failures += 1
            print("selftest FAIL view write: %s" % (r.stdout + r.stderr).strip())
        first = tmp_view.read_text(encoding="utf-8") if tmp_view.exists() else ""
        r = run(["--root", str(fixture), "--ledger", str(base),
                 "--decisions", str(fixture / "decisions.md"),
                 "--plan", str(fixture / "plan.md"), "--view", str(tmp_view)])
        if r.returncode != 0:
            failures += 1
            print("selftest FAIL view fresh: %s" % (r.stdout + r.stderr).strip())
        checks += 1
        tmp_view.write_text(first + "tampered\n", encoding="utf-8")
        r = run(["--root", str(fixture), "--ledger", str(base),
                 "--decisions", str(fixture / "decisions.md"),
                 "--plan", str(fixture / "plan.md"), "--view", str(tmp_view)])
        if r.returncode == 0 or "generated view drift" not in r.stdout:
            failures += 1
            print("selftest FAIL view drift: %r" % r.stdout.strip())
        checks += 1
        r = run(["--root", str(fixture), "--ledger", str(base),
                 "--decisions", str(fixture / "decisions.md"),
                 "--plan", str(fixture / "plan.md"), "--view", str(tmp_view), "--write-view"])
        second = tmp_view.read_text(encoding="utf-8") if tmp_view.exists() else ""
        if r.returncode != 0 or first != second:
            failures += 1
            print("selftest FAIL deterministic render")
    finally:
        if tmp_view.exists():
            tmp_view.unlink()
    if failures:
        print("traceability-check self-test FAIL: %d of %d checks failed" % (failures, checks))
        return 1
    print("traceability-check self-test: ok (%d negative/positive checks)" % checks)
    return 0


def main(argv):
    ap = argparse.ArgumentParser(description="D230 traceability ledger checker/renderer")
    ap.add_argument("--root", default=str(Path(__file__).resolve().parent.parent))
    ap.add_argument("--ledger")
    ap.add_argument("--decisions")
    ap.add_argument("--plan")
    ap.add_argument("--view")
    ap.add_argument("--no-view-check", action="store_true")
    ap.add_argument("--write-view", action="store_true")
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args(argv)
    root = Path(args.root).resolve()
    if args.self_test:
        return self_test(root)
    return run_cli(args)


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
