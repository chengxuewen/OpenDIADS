#!/usr/bin/env python3
"""Unified agent-config CLI: one entry for every generated host layer.

Subcommands: sync | check | status (read-only).
Exit codes: 0 clean, 1 findings (check), 2 guard (a write into the canonical tree).

Single source: <repo>/.agents  (rules, skills, memorys, mcp.json).
Targets: <repo>/.agents/agents/targets.json.

Reused by both delegates; this CLI never reimplements their logic.
"""

import os
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
AGENT_LINKS = os.path.join(ROOT, "scripts", "agents", "mcp-links.py")
SKILLS_LINKS = os.path.join(ROOT, "scripts", "agents", "skills-links.py")

SUBCOMMANDS = ("sync", "check", "status")


def _run(script, command):
    if not os.path.exists(script):
        print("== %s: FAIL missing required delegate script ==" % os.path.basename(script))
        return 1
    return subprocess.run([sys.executable, script, command], cwd=ROOT).returncode


def main(argv):
    if len(argv) < 2 or argv[1] in ("-h", "--help"):
        print(__doc__.strip())
        return 0
    command = argv[1]
    if command not in SUBCOMMANDS:
        print(__doc__.strip())
        return 0
    rc = 0
    for script in (AGENT_LINKS, SKILLS_LINKS):
        rc = max(rc, _run(script, command))
    return rc


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))