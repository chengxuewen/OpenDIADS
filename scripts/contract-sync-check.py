#!/usr/bin/env python3
"""contract-sync-check.py -- D229 contract-sole authority sync gate (E0-6).

Standard-library checker:
- extracts v1 contract constants/layout and checks header, vendored header and
  generated bindings projections agree (mutating either side fails);
- checks the Phase 1 v2 normative sections exist with accepted-ruling anchors,
  extension rule and no forbidden placeholder tokens;
- runs C0 negative mutations from tests/gates/fixtures/contract-sync/cases.json.

Usage:
  python3 scripts/contract-sync-check.py [--root REPO]
  python3 scripts/contract-sync-check.py --self-test

Exit codes: 0 valid; 1 validation/self-test failure; 2 usage.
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
    "v1_contract": "docs/contracts/opendiads-bc.md",
    "v2_contract": "docs/contracts/opendiads-bc-v2.md",
    "header": "3rdparty/OpenDIADS-RTE/include/opendiads_bc.h",
    "vendor_header": "crates/opendiads-rte-sys/c89/include/opendiads_bc.h",
    "bindings": "crates/opendiads-rte-sys/src/bindings.rs",
    "decisions": ".agents/memorys/decisions.md",
    "runtime_limits": "docs/contracts/runtime-limits-v1.md",
    "input_limits_cases": "tests/fixtures/input-limits/cases.json",
    "input_limits_readme": "tests/fixtures/input-limits/README.md",
}

MACRO_RE = re.compile(r"^#define\s+(ODI_BC_[A-Z0-9_]+)\s+(0x[0-9A-Fa-f]+|[0-9]+)[uU]?", re.M)
BINDING_RE = re.compile(
    r"pub const (ODI_BC_[A-Z0-9_]+)\s*:\s*u32\s*=\s*(0x[0-9A-Fa-f]+|[0-9]+)")
DECISION_RE = re.compile(r"(?m)^## (D[1-9][0-9]*):")

V2_SECTIONS = [
    ("ABI/context exact-pair contract",
     ["### ABI/context exact-pair contract (D157/D171/D176/D198/D200)"],
     [
         "`u32 struct_size` at offset 0 followed by `u32 abi_version` at offset 4",
         "exact `(abi_version, struct_size)` compatibility table",
         "read-only execution-state view",
         "`odi_runtime *runtime` pointer",
         "P1-1 D171 layout table",
     ]),
    ("Control block and accessor API contract",
     ["### Control block and accessor API contract (D145/D177/D178/D190)"],
     [
         "`odi_u64 tick`",
         "8 x u32 atomic words",
         "256 forced values",
         "no heap, callbacks or varargs",
         "D143/D173/D215",
         "accessor/mutator API",
     ]),
    ("Image header, image_sum, load and error contract",
     ["### Image header, image_sum, load and error contract (D158/D159/D184/D187/D202)"],
     [
         "`image_sum`",
         "offset basis 2166136261 and prime 16777619",
         "`const_off u32`, `const_len u32`, `const_count u32`",
         "`const_count <= 65536`",
         "65535 instructions = 262140 code bytes",
         "`ODI_BC_ERR_LOAD_SIZE` at 0x8A",
         "32-bit unsigned extended code",
         "low 8 bits are the compatibility projection",
         "`idx16` little-endian immediate",
         "0xC0-0xCF",
         "0xD0-0xD9",
     ]),
    ("Typed/constant subset contract",
     ["### Typed/constant subset contract (D160/D161/D174/D175/D184)"],
     [
         "BOOL, INT, DINT, REAL, TIME",
         "two adjacent 4-byte slots",
         "`T#5s` = 5000",
         "range -2^31..2^31-1 ms",
         "two `odi_u32` fields `lo` then `hi`",
         "8 bytes, 4-byte alignment",
         "not atomicity",
         "immutable at runtime",
     ]),
    ("Runtime caps and bus-manifest load-parameter contracts",
     ["### Runtime caps and bus-manifest load-parameter contracts (D192/D193/D155/D163)"],
     [
         "`odi_runtime_caps`",
         "`max_tasks`",
         "`max_signal_slots` (<= 256)",
         "`deployment.yaml`/`platform.yaml`",
         "slot/direction table",
         "absent/empty table (count 0)",
         "host validator",
     ]),
    ("Minimal ring v2 record/kind subset",
     ["### Minimal ring v2 record/kind subset (D186/D225)"],
     [
         "exactly 32 bytes, little-endian, 4-byte aligned",
         "bytes 0-3 `seq_lo` u32",
         "4-7 `seq_hi` u32",
         "8-11 `tick_lo` u32",
         "12-15 `tick_hi` u32",
         "16-17 `task_id` u16",
         "18 `kind` u8",
         "20 `status` u8",
         "21 `version` u8 = 0x02",
         "22-23 `record_size` u16 little-endian = 32",
         "24-27 `payload_a` u32",
         "28-31 `payload_b` u32",
         "PASS_BEGIN 0x01, PASS_END 0x02, FAULT 0x03, BUS 0x04",
         "D225 kind registry",
     ]),
]

INPUT_ERROR_CATEGORIES = {
    "ODI_INPUT_ERR_PATH_CONFINEMENT",
    "ODI_INPUT_ERR_SCHEMA",
    "ODI_INPUT_ERR_LIMIT",
    "ODI_INPUT_ERR_OVERFLOW",
    "ODI_INPUT_ERR_ENCODING",
    "ODI_INPUT_ERR_FRAME",
    "ODI_INPUT_ERR_IMAGE",
    "ODI_INPUT_ERR_CLI",
}

RUNTIME_LIMIT_ANCHORS = [
    "## 1. Trust classification",
    "## 2. Numbered resource limits",
    "## 3. Canonical path and file-confinement policy",
    "## 4. Strict allowlist schemas and parsers",
    "## 5. Fail-closed error categories, exit codes and side-effect order",
    "## 6. Shared fixture corpus contract",
    "checked **before** any allocation",
    "Resolve-then-confine",
    "No TOCTOU re-open",
    "Windows drive/UNC/device",
    "Limits are checked **before** any allocation",
]

INPUT_FIXTURE_SURFACES = {
    "cli", "project", "sim", "platform", "deployment", "manifest", "image",
    "hex", "st", "dap", "yaml", "json", "csv", "network", "loader",
}

INPUT_SURFACES = {
    "cli", "project", "sim", "platform", "deployment", "manifest", "image",
    "hex", "st", "dap", "yaml", "json", "csv", "network", "loader",
}

INPUT_SETUP_OPS = {"dir", "file", "symlink", "hardlink", "reparse_marker"}

EXTENSION_RULE_ANCHORS = [
    "Contract extension rule (D229): this file is the sole v2 normative authority",
    "never a second hand-written authority",
    "Later slices extend these sections only by landing accepted-ruling normative text here first",
]


def fail(errors, msg):
    errors.append(msg)


def normalize(text):
    return re.sub(r"\s+", " ", text).strip()


def strip_blockquote(text):
    lines = []
    for line in text.splitlines():
        lines.append(re.sub(r"^>\s?", "", line))
    return "\n".join(lines)


def parse_macros(text):
    out = {}
    for name, val in MACRO_RE.findall(text):
        out[name] = int(val, 0)
    return out


def parse_bindings(text):
    out = {}
    for name, val in BINDING_RE.findall(text):
        out[name] = int(val, 0)
    return out


def extract_ctx_fields(text, rust):
    if rust:
        m = re.search(r"pub struct odi_vm_ctx\s*\{(.*?)\}", text, re.S)
        if not m:
            return None
        return re.findall(r"pub\s+(\w+)\s*:", m.group(1))
    m = re.search(r"(?s)typedef\s+struct\s+odi_vm_ctx\s*\{(.*?)\}\s*odi_vm_ctx;", text)
    if not m:
        return None
    body = re.sub(r"/\*.*?\*/", " ", m.group(1), flags=re.S)
    body = re.sub(r"//[^\n]*", " ", body)
    return re.findall(
        r"^\s*(?:const\s+)?[A-Za-z_]\w*\s*\*?\s*(\w+)\s*(?:\[[^\]]*\])?\s*;",
        body, re.M)


def parse_v1_contract(text):
    """Extract contract-declared v1 values as the authority side."""
    facts = {
        "opcodes": {},
        "errors": {},
        "layout": {},
        "fnv_basis": None,
        "fnv_prime": None,
        "insn_len": None,
        "ari": {},
    }
    for line in text.splitlines():
        m = re.match(
            r"^\|\s*(0x[0-9A-Fa-f]{2})\s*\|\s*`[A-Z]+`\s*\|\s*`(ODI_BC_OP_[A-Z0-9_]+)`\s*\|",
            line)
        if m:
            facts["opcodes"][m.group(2)] = int(m.group(1), 16)
        m = re.match(
            r"^\|\s*0x([0-9A-Fa-f]{2})\s*\|\s*`(ODI_BC_ERR_[A-Z0-9_]+)`"
            r"(?:\s*\(legacy alias `(ODI_BC_ERR_[A-Z0-9_]+)`\))?\s*\|", line)
        if m:
            val = int(m.group(1), 16)
            facts["errors"][m.group(2)] = val
            if m.group(3):
                facts["errors"][m.group(3)] = val
        m = re.match(
            r"^\|\s*0x([0-9A-Fa-f]{2})-0x([0-9A-Fa-f]{2})\s*\|\s*"
            r"`ODI_BC_ERR_LOAD_MAGIC`\s*/\s*`_VER`\s*/\s*`_RES`", line)
        if m:
            start = int(m.group(1), 16)
            facts["errors"]["ODI_BC_ERR_LOAD_MAGIC"] = start
            facts["errors"]["ODI_BC_ERR_LOAD_VER"] = start + 1
            facts["errors"]["ODI_BC_ERR_LOAD_RES"] = start + 2
        m = re.match(
            r"^\s*(\d+)\s+(\S+)\s+(magic|version|reserved|code_len|code_sum|code)\b(.*)$",
            line)
        if m and m.group(3) not in facts["layout"]:
            facts["layout"][m.group(3)] = {"offset": int(m.group(1)), "rest": m.group(4)}
    m = re.search(r"offset basis `?(\d+)`?", text)
    if m:
        facts["fnv_basis"] = int(m.group(1))
    m = re.search(r"prime `?(\d+)`?", text)
    if m:
        facts["fnv_prime"] = int(m.group(1))
    m = re.search(r"Every instruction is exactly (\d+) bytes", text)
    if m:
        facts["insn_len"] = int(m.group(1))
    m = re.search(r"sub\s+0=ADD\s+1=SUB\s+2=MUL\s+3=DIV", text)
    if m:
        facts["ari"] = {
            "ODI_BC_ARI_ADD": 0, "ODI_BC_ARI_SUB": 1,
            "ODI_BC_ARI_MUL": 2, "ODI_BC_ARI_DIV": 3,
        }
    return facts



def parse_runtime_limits(text):
    limits = {}
    errors = set()
    lines = text.splitlines()
    for line in lines:
        s = line.strip()
        if s.startswith("| LIM-"):
            cells = [c.strip() for c in s.strip("|").split("|")]
            if len(cells) >= 6 and re.match(r"^LIM-\d{3}$", cells[0]):
                if cells[0] in limits:
                    errors.add("duplicate limit id %s" % cells[0])
                limits[cells[0]] = {
                    "area": cells[1], "limit": cells[2], "max": cells[3],
                    "enforcement": cells[4], "error": cells[5],
                }
        elif s.startswith("| `ODI_INPUT_ERR_"):
            cells = [c.strip() for c in s.strip("|").split("|")]
            if len(cells) >= 4:
                m = re.match(r"^`(ODI_INPUT_ERR_[A-Z_]+)`$", cells[0])
                if m:
                    errors.add("category:" + m.group(1))
    return limits, errors


def validate_input_limits(root, texts, errors):
    root = Path(root)
    doc = texts["runtime_limits"]
    plain = strip_blockquote(doc)
    norm = normalize(plain)
    for anchor in RUNTIME_LIMIT_ANCHORS:
        if normalize(anchor) not in norm:
            fail(errors, "runtime-limits missing anchor: %s" % anchor)
    limits, raw = parse_runtime_limits(doc)
    for e in sorted(x for x in raw if x.startswith("duplicate")):
        fail(errors, "runtime-limits %s" % e)
    cat_rows = {x.split(":", 1)[1] for x in raw if x.startswith("category:")}
    if cat_rows != INPUT_ERROR_CATEGORIES:
        fail(errors, "runtime-limits error categories mismatch: missing=%s extra=%s"
             % (sorted(INPUT_ERROR_CATEGORIES - cat_rows), sorted(cat_rows - INPUT_ERROR_CATEGORIES)))
    expected_ids = ["LIM-%03d" % i for i in range(1, len(limits) + 1)]
    if not limits:
        fail(errors, "runtime-limits table has no LIM-### rows")
    elif sorted(limits) != expected_ids:
        fail(errors, "runtime-limits limit IDs must be contiguous from LIM-001: got %s"
             % sorted(limits))
    for lid, row in limits.items():
        if not row["max"] or not row["enforcement"]:
            fail(errors, "runtime-limits %s missing max/enforcement" % lid)
        if not (row["error"].startswith("`ODI_INPUT_ERR_") or row["error"].startswith("`ODI_BC_ERR_")):
            fail(errors, "runtime-limits %s error cell does not name a category" % lid)
    # fixture corpus
    try:
        cases_doc = json.loads(texts["input_limits_cases"])
    except Exception as exc:
        fail(errors, "runtime-limits fixture JSON invalid: %s" % exc)
        return
    if cases_doc.get("schema_version") != 1:
        fail(errors, "runtime-limits fixture schema_version must be 1")
    if cases_doc.get("policy") != "runtime-limits-v1":
        fail(errors, "runtime-limits fixture policy must be runtime-limits-v1")
    cases = cases_doc.get("cases")
    if not isinstance(cases, list) or not cases:
        fail(errors, "runtime-limits fixture cases must be a non-empty list")
        return
    required_tags = cases_doc.get("required_tags")
    if not isinstance(required_tags, list) or not required_tags:
        fail(errors, "runtime-limits fixture required_tags must be a non-empty list")
        required_tags = []
    seen_ids = set()
    seen_tags = set()
    used_limits = set()
    used_categories = set()
    for i, c in enumerate(cases):
        if not isinstance(c, dict):
            fail(errors, "runtime-limits fixture case %d must be an object" % i)
            continue
        cid = c.get("id")
        if not isinstance(cid, str) or not re.match(r"^[a-z0-9]+(?:-[a-z0-9]+)*$", cid):
            fail(errors, "runtime-limits fixture case %d invalid id %r" % (i, cid))
            cid = str(cid)
        elif cid in seen_ids:
            fail(errors, "runtime-limits fixture duplicate case id %s" % cid)
        seen_ids.add(cid)
        tags = c.get("tags")
        if not isinstance(tags, list) or not tags:
            fail(errors, "runtime-limits fixture case %s tags required" % cid)
            tags = []
        for tag in tags:
            if tag not in required_tags:
                fail(errors, "runtime-limits fixture case %s unknown tag %s" % (cid, tag))
            seen_tags.add(tag)
        surface = c.get("surface")
        if surface not in INPUT_SURFACES:
            fail(errors, "runtime-limits fixture case %s unknown surface %r" % (cid, surface))
        setup = c.get("setup", [])
        if not isinstance(setup, list):
            fail(errors, "runtime-limits fixture case %s setup must be a list" % cid)
            setup = []
        for op in setup:
            if not isinstance(op, dict) or op.get("op") not in INPUT_SETUP_OPS:
                fail(errors, "runtime-limits fixture case %s invalid setup op" % cid)
                continue
            sp = op.get("path", "")
            if (not isinstance(sp, str) or not sp or sp.startswith("/") or ".." in sp.split("/")
                    or "\\" in sp):
                fail(errors, "runtime-limits fixture case %s setup path must stay workspace-relative" % cid)
        inp = c.get("input")
        if not isinstance(inp, dict) or not inp:
            fail(errors, "runtime-limits fixture case %s input must be a non-empty object" % cid)
        exp = c.get("expected")
        if not isinstance(exp, dict):
            fail(errors, "runtime-limits fixture case %s expected object required" % cid)
            exp = {}
        if exp.get("outcome") != "reject":
            fail(errors, "runtime-limits fixture case %s expected.outcome must be reject" % cid)
        e = exp.get("error")
        if e not in INPUT_ERROR_CATEGORIES:
            fail(errors, "runtime-limits fixture case %s unknown error category %r" % (cid, e))
        else:
            used_categories.add(e)
        if "exit_code" not in exp or exp.get("exit_code") not in (1, 2, 3, None):
            fail(errors, "runtime-limits fixture case %s expected.exit_code invalid/missing" % cid)
        if e == "ODI_INPUT_ERR_FRAME" and exp.get("exit_code") is not None:
            fail(errors, "runtime-limits fixture case %s frame error must not carry a CLI exit code" % cid)
        abi = exp.get("abi_error")
        if abi is not None:
            if not isinstance(abi, str) or not re.match(r"^ODI_BC_ERR_[A-Z0-9_]+$", abi):
                fail(errors, "runtime-limits fixture case %s invalid abi_error" % cid)
            elif abi == "ODI_BC_ERR_LOAD_SIZE" and e != "ODI_INPUT_ERR_IMAGE":
                fail(errors, "runtime-limits fixture case %s LOAD_SIZE must map to ODI_INPUT_ERR_IMAGE" % cid)
        lims = c.get("limit_ids")
        if not isinstance(lims, list):
            fail(errors, "runtime-limits fixture case %s limit_ids must be a list" % cid)
            lims = []
        for lid in lims:
            if lid not in limits:
                fail(errors, "runtime-limits fixture unknown limit ID %s in %s" % (lid, cid))
            else:
                used_limits.add(lid)
        if not isinstance(c.get("rationale"), str) or not c.get("rationale").strip():
            fail(errors, "runtime-limits fixture case %s rationale required" % cid)
    for tag in required_tags:
        if tag not in seen_tags:
            fail(errors, "runtime-limits fixture required tag missing: %s" % tag)
    missing_limits = sorted(set(limits) - used_limits)
    if missing_limits:
        fail(errors, "runtime-limits table limits unreferenced by fixture corpus: %s" % missing_limits)
    missing_cats = sorted(INPUT_ERROR_CATEGORIES - used_categories)
    if missing_cats:
        fail(errors, "runtime-limits error categories unreferenced by fixture corpus: %s" % missing_cats)
    if not (root / "tests/fixtures/input-limits/README.md").is_file():
        fail(errors, "runtime-limits fixture README missing")
    if not (root / "tests/fixtures/input-limits/README.md").read_text(encoding="utf-8").strip():
        fail(errors, "runtime-limits fixture README empty")


def validate(root):
    root = Path(root)
    errors = []
    texts = {}
    for key, rel in FILES.items():
        p = root / rel
        if not p.is_file():
            raise FileNotFoundError("required file missing: %s" % rel)
        texts[key] = p.read_text(encoding="utf-8")

    header = parse_macros(texts["header"])
    vendor = parse_macros(texts["vendor_header"])
    bindings = parse_bindings(texts["bindings"])

    # 1. header <-> vendored header projection
    hset, vset = set(header), set(vendor)
    if hset != vset:
        fail(errors, "header/vendor macro set mismatch: header-only=%s vendor-only=%s"
             % (sorted(hset - vset), sorted(vset - hset)))
    for name in sorted(hset & vset):
        if header[name] != vendor[name]:
            fail(errors, "header/vendor value mismatch for %s: header=%d vendor=%d"
                 % (name, header[name], vendor[name]))
    # 2. header <-> generated bindings projection
    bset = set(bindings)
    if hset != bset:
        fail(errors, "header/bindings constant set mismatch: header-only=%s bindings-only=%s"
             % (sorted(hset - bset), sorted(bset - hset)))
    for name in sorted(hset & bset):
        if header[name] != bindings[name]:
            fail(errors, "header/bindings constant mismatch for %s: header=%d bindings=%d"
                 % (name, header[name], bindings[name]))
    if not hset:
        fail(errors, "header defines no ODI_BC_* constants")

    # 3. ctx struct field parity header <-> bindings and frozen assertion anchor
    hf = extract_ctx_fields(texts["header"], rust=False)
    bf = extract_ctx_fields(texts["bindings"], rust=True)
    if hf is None or bf is None:
        fail(errors, "cannot extract odi_vm_ctx struct from header/bindings")
    elif hf != bf:
        fail(errors, "ctx field order mismatch header/bindings: header=%s bindings=%s" % (hf, bf))
    if '"Size of odi_vm_ctx"' not in texts["bindings"]:
        fail(errors, "bindings missing odi_vm_ctx size assertion")

    # 4. v1 contract authority <-> header/bindings/vendor projections
    v1 = parse_v1_contract(texts["v1_contract"])
    header_ops = {k: v for k, v in header.items() if k.startswith("ODI_BC_OP_")}
    c_ops = v1["opcodes"]
    for name in sorted(set(header_ops) | set(c_ops)):
        if name not in c_ops:
            fail(errors, "contract missing opcode row for %s" % name)
        elif name not in header_ops:
            fail(errors, "header missing opcode constant %s (contract declares 0x%02X)"
                 % (name, c_ops[name]))
        elif c_ops[name] != header_ops[name]:
            fail(errors, "contract/header mismatch for %s: contract=0x%02X header=0x%02X"
                 % (name, c_ops[name], header_ops[name]))
    header_errs = {k: v for k, v in header.items() if k.startswith("ODI_BC_ERR_")}
    c_errs = v1["errors"]
    for name in sorted(set(header_errs) | set(c_errs)):
        if name in header_errs and name not in c_errs:
            fail(errors, "contract missing error row for %s" % name)
        elif name in header_errs and name in c_errs and header_errs[name] != c_errs[name]:
            fail(errors, "contract/header mismatch for %s: contract=0x%02X header=0x%02X"
                 % (name, c_errs[name], header_errs[name]))
        elif name not in header_errs and name in c_errs:
            # v2/pre-P1-1 contract-declared constants are pending header projection;
            # only a named pending set is allowed, others fail.
            if name not in {"ODI_BC_ERR_LOAD_SIZE", "ODI_BC_ERR_INSN_BOUND", "ODI_BC_ERR_REAL_RANGE"}:
                fail(errors, "header missing contract-declared error constant %s" % name)
    if c_errs.get("ODI_BC_ERR_LOAD_SIZE") != 0x8A:
        fail(errors, "contract ODI_BC_ERR_LOAD_SIZE must be 0x8A")
    for name in ("ODI_BC_ERR_LOAD_SIZE", "ODI_BC_ERR_INSN_BOUND", "ODI_BC_ERR_WATCHDOG"):
        if name not in c_errs:
            fail(errors, "contract missing error identifier %s" % name)
    if "65535 instructions" not in texts["v1_contract"] or "262140 code bytes" not in texts["v1_contract"]:
        fail(errors, "contract missing D159 code cap (65535 instructions / 262140 code bytes)")

    layout = v1["layout"]
    expected_offsets = {
        "magic": header.get("ODI_BC_MAGIC0"),
        "version": header.get("ODI_BC_VERSION"),
        "reserved": header.get("ODI_BC_OFF_RESERVED"),
        "code_len": header.get("ODI_BC_OFF_CODE_LEN"),
        "code_sum": header.get("ODI_BC_OFF_CODE_SUM"),
        "code": header.get("ODI_BC_OFF_CODE"),
    }
    expected_field_offsets = {
        "magic": 0, "version": header.get("ODI_BC_OFF_VERSION"),
        "reserved": 3, "code_len": 4, "code_sum": 8, "code": 12,
    }
    for field, off in expected_field_offsets.items():
        if field not in layout:
            fail(errors, "contract missing v1 header layout field %s" % field)
        elif layout[field]["offset"] != off:
            fail(errors, "contract/header mismatch for header offset %s: contract=%s header=%s"
                 % (field, layout[field]["offset"], off))
    if "magic" in layout:
        rest = layout["magic"]["rest"].lower()
        ok = ("0x%02x" % header.get("ODI_BC_MAGIC0", -1)) in rest and \
             ("0x%02x" % header.get("ODI_BC_MAGIC1", -1)) in rest
        if not ok:
            fail(errors, "contract/header mismatch for header magic bytes")
    if "version" in layout:
        if ("0x%02x" % header.get("ODI_BC_VERSION", -1)) not in layout["version"]["rest"].lower():
            fail(errors, "contract/header mismatch for header version")
    if layout.get("code", {}).get("offset") != header.get("ODI_BC_HDR_LEN"):
        fail(errors, "contract/header mismatch for ODI_BC_HDR_LEN")
    if v1["fnv_basis"] != header.get("ODI_BC_FNV_BASIS"):
        fail(errors, "contract/header mismatch for ODI_BC_FNV_BASIS: contract=%s header=%s"
             % (v1["fnv_basis"], header.get("ODI_BC_FNV_BASIS")))
    if v1["fnv_prime"] != header.get("ODI_BC_FNV_PRIME"):
        fail(errors, "contract/header mismatch for ODI_BC_FNV_PRIME: contract=%s header=%s"
             % (v1["fnv_prime"], header.get("ODI_BC_FNV_PRIME")))
    if v1["insn_len"] != header.get("ODI_BC_INSN_LEN"):
        fail(errors, "contract/header mismatch for ODI_BC_INSN_LEN: contract=%s header=%s"
             % (v1["insn_len"], header.get("ODI_BC_INSN_LEN")))
    if not v1["ari"]:
        fail(errors, "contract missing ARI selector mapping 0=ADD 1=SUB 2=MUL 3=DIV")
    else:
        for name, val in v1["ari"].items():
            if header.get(name) != val:
                fail(errors, "contract/header mismatch for %s" % name)

    # 5. v2 Phase 1 sections, anchors, extension rule, placeholders, ruling resolution
    v2_plain = strip_blockquote(texts["v2_contract"])
    v2_lines = v2_plain.splitlines()
    decisions = set(DECISION_RE.findall(texts["decisions"]))
    headings = {}
    for i, line in enumerate(v2_lines):
        if line.strip().startswith("### "):
            headings[line.strip()] = i
    for title, heading_list, anchors in V2_SECTIONS:
        for heading in heading_list:
            if heading not in headings:
                fail(errors, "missing required v2 section: %s" % title)
                continue
            start = headings[heading]
            end = len(v2_lines)
            for j in range(start + 1, len(v2_lines)):
                if v2_lines[j].strip().startswith("### ") or v2_lines[j].strip().startswith("## "):
                    end = j
                    break
            sec = normalize("\n".join(v2_lines[start:end]))
            for anchor in anchors:
                if normalize(anchor) not in sec:
                    fail(errors, "v2 anchor missing in %s: %s" % (title, anchor))
            for did in re.findall(r"D\d+", heading):
                if did not in decisions:
                    fail(errors, "v2 section ruling does not resolve in decisions.md: %s" % did)
    v2_norm = normalize(v2_plain)
    for anchor in EXTENSION_RULE_ANCHORS:
        if normalize(anchor) not in v2_norm:
            fail(errors, "extension rule missing: %s" % anchor)
    phase1_at = v2_norm.find("Phase 1 v2 contract sections (E0-6")
    if phase1_at < 0:
        fail(errors, "missing Phase 1 v2 contract sections block")
    else:
        phase1 = v2_norm[phase1_at:]
        m = re.search(r"\b(TODO|TBD|FIXME)\b", phase1)
        if m:
            fail(errors, "forbidden placeholder token in phase-1 v2 contract section: %s" % m.group(1))
    validate_input_limits(root, texts, errors)
    return errors


def self_test(root):
    root = Path(root)
    cases_path = root / "tests/gates/fixtures/contract-sync/cases.json"
    if not cases_path.is_file():
        print("contract-sync-check self-test FAIL: missing fixture %s" % cases_path)
        return 1
    cases = json.loads(cases_path.read_text(encoding="utf-8")).get("cases", [])
    tmp = Path(tempfile.mkdtemp(prefix="opendiads-contract-sync-"))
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
            find = case["find"]
            if original.count(find) != 1:
                failures += 1
                print("selftest FAIL %s: fixture anchor not unique (%d) in %s"
                      % (case.get("name"), original.count(find), rel))
                continue
            target.write_text(original.replace(find, case["replace"], 1), encoding="utf-8")
            r = run_check()
            target.write_text(original, encoding="utf-8")
            if r.returncode == 0:
                failures += 1
                print("selftest FAIL %s: mutation was not rejected" % case.get("name"))
            elif case.get("expect", "") not in (r.stdout + r.stderr):
                failures += 1
                print("selftest FAIL %s: expected %r in %r"
                      % (case.get("name"), case.get("expect"), (r.stdout + r.stderr).strip()))
    finally:
        shutil.rmtree(tmp, ignore_errors=True)
    if failures:
        print("contract-sync-check self-test FAIL: %d of %d checks failed" % (failures, checks))
        return 1
    print("contract-sync-check self-test: ok (%d negative/positive checks)" % checks)
    return 0


def main(argv):
    ap = argparse.ArgumentParser(description="D229 contract-sync gate checker")
    ap.add_argument("--root", default=str(Path(__file__).resolve().parent.parent))
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args(argv)
    root = Path(args.root).resolve()
    if args.self_test:
        return self_test(root)
    try:
        errors = validate(root)
    except FileNotFoundError as exc:
        print("contract-sync-check: FAIL %s" % exc)
        return 1
    if errors:
        for e in errors:
            print("contract-sync-check: FAIL %s" % e)
        return 1
    print("contract-sync-check: ok (v1 projections synced; v2 phase-1 sections anchored; extension rule present)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
