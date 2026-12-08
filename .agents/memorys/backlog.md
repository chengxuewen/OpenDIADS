# OpenDIADS — Agent-System Backlog

> On-demand. Agent-system track only (governance: opencode config / skills / MCP / rules / memory).
> Product (Rust crates) is a SEPARATE track; do not mix in here. Standing ruling: `.agents/rules/**`
> is an asset — slim via `instructions[]` mount/unmount ONLY, never delete directories.

## Done (anchor, so future sessions do not re-propose)

- [x] Agent-governance port plan written: `docs/plans/agent-governance-port/PLAN.md` (N-table + §9 R0–R11).
- [x] D1 minted in `.agents/memorys/decisions.md` (N1–N13a + addenda A/B/C).
- [x] P1 batch 1: `.agents/mcp.json`, `mcp.local.json.example`, `agents/targets.json`, memory seeds.
- [x] P1 batch 2: generator (`scripts/agents/`: agent_common, agents-cli, mcp-links, skills-links,
      gate-mcp, mcp-launch.sh, mcp-serve.mjs, mcp-servers.json); `opencode.json` instructions[] +
      generated mcp{}; 15 common rules + rust pack (6 files); `.agents/AGENTS.md` hub.
- [x] P1 batch 3: shell-triad, `3rdparty/` dir, `check.sh --list` + 7 legs, `.github` CI mirror,
      gate-i18n/check-commit-shape/check-numbering, hooks, root hubs (README/AGENTS/CONSTRAINTS/
      SKILL), `.gitignore`/`.gitattributes`. Full gate green; MCP + commit-shape negatives observed.
- [x] P2 core: 12 curated skills + TRIGGERS + stricter skill-lint (name/description/ownership);
      9 roles (agent-infra, code-reviewer, evidence-critic, build-ci, release-captain, rust-core,
      toolchain-compiler; studio-frontend + deploy-ops DEFERRED) + agent-lint folded into gate-agents;
      3 teams (agent-infrastructure, delivery-review, routing). Gate green ok=6.
- [x] S1 entry scripts: `opendiads.sh` (static-first dispatch, no task table), `bootstrap.sh`
      (idempotent, native-degrading), `scripts/agents/mcp_cli.py` (status/pins; setup/sync/index deferred),
      `scripts/pixi.sh` (optional activation), `scripts/check-entry.sh` gate leg. Exit contract proven
      (-h->0, no-args->2, forward-no-pixi->127). Gate green ok=7.
- [x] P3 (no submodules, per user): workspace manifests `Cargo.toml` + `pixi.toml`
      (declarative single sources, version 0.1.0); `scripts/agents/check-manifest.py`
      gate leg (real drift + per-crate-version negatives observed red); `mcp_cli.py` setup/sync/index
      unblocked with honest native-degrade (SKIP exit 3 when npm/codegraph absent). Gate green ok=8.
      Submodule wiring + pin gate SKIPPED by user instruction.

## Pending

| # | Item | Action | Status |
|---|---|---|---|
| A | P1 batch 2 | generator (`scripts/agents/`), `opencode.json` instructions[], common rules, first gates | pending |
| B | P1 batch 3 | shell-triad, `3rdparty/` dir, `check.sh --list` + legs, CI mirror, docs index | pending |
| C | P2 | curated 12 skills + TRIGGERS + skill-lint; 8 roles + teams; tool-routing lock; hooks | pending |
| D | P3 | first `3rdparty/*` submodule + pin gate; env manifest (pixi+cargo, native+npm fallback) | pending |
| E | RTE repo track | MISRA/JGB licensing probe (R8); C89 skeleton | deferred (separate repo) |