#!/usr/bin/env python3
"""Behavior tests for the agent generator layer (scripts/agents).

Covers the four silent-regression surfaces a repo-audit flagged (F3):
  1. drift cycle: hand-edit a generated file -> check red -> sync repairs -> green
  2. idempotence: a second sync writes nothing (check stays green, no changes)
  3. guard: refusing to write is impossible to force from normal use, proven via
     guard_canonical() returning True inside .agents/ and False outside
  4. MCP full-object rewrite: an injected ghost server -> check red -> sync removes -> green

Isolation: the generator derives ROOT from __file__, so each test builds a temp root
with copies of scripts/agents + .agents + .opencode and runs the real CLIs there.
No production code is modified. Runs under stdlib unittest, zero deps.
"""

import json
import os
import shutil
import subprocess
import sys
import tempfile
import unittest

REPO = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
SRC_AGENTS = os.path.join(REPO, "scripts", "agents")


def _copy_tree(src, dst):
    if os.path.isdir(dst):
        shutil.rmtree(dst)
    shutil.copytree(src, dst, dirs_exist_ok=True,
                    ignore=shutil.ignore_patterns("__pycache__", ".npm-prefix"))


class GeneratorTest(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.mkdtemp(prefix="opendiads-gen-")
        os.makedirs(os.path.join(self.tmp, "scripts"))
        _copy_tree(SRC_AGENTS, os.path.join(self.tmp, "scripts", "agents"))
        _copy_tree(os.path.join(REPO, ".agents"), os.path.join(self.tmp, ".agents"))
        _copy_tree(os.path.join(REPO, ".opencode"), os.path.join(self.tmp, ".opencode"))
        # .mcp.json is generated + gitignored, so a fresh copy lacks it. Exactly like a
        # real checkout: run one sync to materialise generated layers before asserting.
        self._cli("sync")

    def tearDown(self):
        shutil.rmtree(self.tmp, ignore_errors=True)

    def _cli(self, *args):
        return subprocess.run(
            [sys.executable, os.path.join(self.tmp, "scripts", "agents", "agents-cli.py"), *args],
            cwd=self.tmp, capture_output=True, text=True)

    def _opencode(self):
        return os.path.join(self.tmp, ".opencode", "opencode.json")

    # 1. drift cycle -------------------------------------------------------
    def test_drift_then_sync_repairs(self):
        # baseline: green on the copied tree
        self.assertEqual(self._cli("check").returncode, 0, "baseline must be clean")
        # hand-edit a generated field -> drift
        with open(self._opencode()) as fh:
            doc = json.load(fh)
        doc["mcp"]["ghost-drift"] = {"type": "local", "enabled": True, "command": ["true"]}
        with open(self._opencode(), "w") as fh:
            json.dump(doc, fh, indent=2)
        self.assertEqual(self._cli("check").returncode, 1, "drift must be red")
        # sync repairs
        self.assertEqual(self._cli("sync").returncode, 0)
        self.assertEqual(self._cli("check").returncode, 0, "sync must repair to green")
        with open(self._opencode()) as fh:
            self.assertNotIn("ghost-drift", json.load(fh)["mcp"])

    # 2. idempotence -------------------------------------------------------
    def test_sync_is_idempotent(self):
        self._cli("sync")
        with open(self._opencode()) as fh:
            before = fh.read()
        self._cli("sync")  # second run
        with open(self._opencode()) as fh:
            after = fh.read()
        self.assertEqual(before, after, "second sync must not change the file")
        self.assertEqual(self._cli("check").returncode, 0)

    # 3. guard -------------------------------------------------------------
    def test_guard_flags_canonical_tree(self):
        sys.path.insert(0, os.path.join(self.tmp, "scripts", "agents"))
        try:
            import agent_common as ac
        finally:
            sys.path.pop(0)
        self.assertTrue(ac.guard_canonical(os.path.join(self.tmp, ".agents", "mcp.json")),
                        "a write inside .agents/ must be guarded")
        self.assertTrue(ac.guard_canonical(os.path.join(self.tmp, ".agents")),
                        "the canonical root itself is guarded")
        self.assertFalse(ac.guard_canonical(os.path.join(self.tmp, ".opencode", "opencode.json")),
                         "a host layer is not canonical")

    # 4. MCP full-object rewrite ------------------------------------------
    def test_ghost_server_removed_by_rewrite(self):
        self.assertEqual(self._cli("check").returncode, 0)
        with open(self._opencode()) as fh:
            doc = json.load(fh)
        doc["mcp"]["ghost-server"] = {"type": "local", "enabled": True, "command": ["true"]}
        with open(self._opencode(), "w") as fh:
            json.dump(doc, fh, indent=2)
        self.assertEqual(self._cli("check").returncode, 1, "ghost server must be red")
        self._cli("sync")
        with open(self._opencode()) as fh:
            mcp = json.load(fh)["mcp"]
        self.assertNotIn("ghost-server", mcp, "full rewrite must drop the ghost")
        self.assertEqual(self._cli("check").returncode, 0)
        # websearch allowlist survives, disabled
        self.assertEqual(mcp.get("websearch", {}).get("enabled"), False)

    # 5. strict frontmatter (PIT-11) --------------------------------------
    # A strict YAML reader (the host) drops a skill whose double-quoted value carries an
    # invalid escape; the lenient regex used to pass it, so the gate was green while the
    # host silently skipped the skill.
    def test_invalid_escape_in_frontmatter_is_red(self):
        skill = os.path.join(self.tmp, ".agents", "skills", "skill-router", "SKILL.md")
        with open(skill, encoding="utf-8") as fh:
            original = fh.read()
        # A backslash before an ordinary letter is an invalid YAML double-quoted escape --
        # the shape that shipped in PIT-11 (a Windows-style separator inside a trigger phrase).
        # Escapes like \b or \n are valid, so the letter must be one YAML does not define.
        broken = original.replace('description: "', 'description: "a \\q path ', 1)
        self.assertNotEqual(broken, original, "fixture must have changed the file")
        with open(skill, "w", encoding="utf-8") as fh:
            fh.write(broken)
        out = self._cli("check")
        self.assertEqual(out.returncode, 1, "invalid escape must be red:\n" + out.stdout)
        self.assertIn("invalid escape", out.stdout)
        with open(skill, "w", encoding="utf-8") as fh:
            fh.write(original)
        self.assertEqual(self._cli("check").returncode, 0, "restored tree must be green")


if __name__ == "__main__":
    unittest.main(verbosity=2)