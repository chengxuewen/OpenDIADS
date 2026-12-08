# OpenDIADS — Architecture Decision Records

> Format: `## D{N}: Title` — decision + date + reason + impact.
> Numbering is permanent; never delete a decision, supersede it instead (append-only).
> Loaded on demand (not mounted in `instructions[]`).

## D1: Agent governance port — ruling set (2026-12-08)

**Status**: accepted (maintainer-ratified, one-at-a-time adjudication R0–R6).

**Context**: OpenDIADS is a new repository, refactor-rebuild of the `.refinfo/weftik`
and `.refinfo/AUDESYS` industrial-control-runtime line (Rust core 24-crate workspace:
IEC 61131-3 / G-code compilers, HAL, Runtime Engine, Simulator, CNC; Studio IDE in
TypeScript/React/Monaco/Theia). It starts empty and needs a proven agent-governance
layer before product work. The layer is ported *mechanism-only* from three read-only
donors under `.refinfo/` (`ms_rtc`, `MediaServo`, `ModuKit`); donor product content
is never imported.

**Rulings** (N-table in `docs/plans/agent-governance-port/PLAN.md` §3; adjudication
ledger §9):

- **N1** `.agents/` is the single source; all host layers generated, never hand-edited.
- **N2** Use ModuKit's modular generator (`agent_common` + `agents-cli` dispatcher +
  `agent-links` / `skills-links` / `mcp-links`), not a monolithic `cli.py`.
- **N3** Full-object MCP rewrite + `opencode_extra_mcp` allowlist (prevents orphan servers).
- **N4** 14 language packs on disk; mount `common` + `rust` + `typescript` + `web`
  (per R1); other 10 on disk, mounted on a named trigger.
- **N5** 15 common rules.
- **N6** Five always-on constraints verbatim as the always-on core.
- **N7** Append-only memory (supersede, not delete) + the archive exception; memory set
  = status / conventions / decisions / pitfalls / backlog / history-archive.
- **N8** Tool-routing division matrix + lock-in convention; registered in `instructions[]`.
- **N9** Curated skill core only; never bulk-copy the donor skill trees.
- **N10** Roles derived by artifact surface; a role = one acceptance command nobody else signs.
- **N11** Teams are orchestration intents over existing roles, not host files.
- **N12** `check.sh --list` is the single gate-leg census; CI mirrors the same local gate.
- **N13** Shell-triad (`entry`/`docs-convention`/`release`) + `release-captain` discipline;
  submodule pin/pointer machinery — ACTIVATED by R3 (OpenDIADS is a parent multi-submodule shell).
- **N13a** Each runtime submodule is a gitlink; the parent pins an exact commit; the gitlink is
  the single version authority (no `branch=` field, no floating refs; bumps are standalone
  `chore(deps): bump <sub> <old>..<new>` gitlink-only commits).
- **N15** REJECT: donor product content, the `cxw@` commit-identity guard, monolithic `cli.py`,
  donor-number literals, and `.refinfo/**` as project content.

**Ratified parameters** (adjudication R0–R6):

- **R0 Language policy (C1)**: all artifacts English; only agent interaction (chat) may be Chinese.
- **R1 Stack**: Rust-core industrial-control runtime + TS/React Studio IDE.
- **R2 Toolchain**: pixi + cargo primary; native + npm fallback (pixi-unavailable / container build).
- **R3 Layout**: parent multi-submodule shell; HMI & modukit-style submodules land as gitlinks.
- **R4 Skills**: curated P1 core = 12 process-backbone skills; P2 adds on demand.
- **R5 Roles**: 8 roles at P2 — agent-infra, code-reviewer, evidence-critic, build-ci,
  release-captain, rust-core, studio-frontend, deploy-ops.
- **R6**: this ruling set ratified and minted as D1.

**Reason**: The donors converge on the same five-layer governance contract; porting the
mechanism (not the content) gives OpenDIADS a gate-backed, single-source agent layer that
matches its Rust+TS stack and parent-shell layout without importing product baggage.

**Impact**: All future agent-infra work cites D1. Product-bound items (first submodule,
env manifest) remain P3 triggers. Execution of the P1/P2/P3 queue in the plan still
requires explicit per-batch approval. Rollback of the whole port = remove `.agents/`,
`scripts/agents/`, `.opencode/`, generated hubs, and the plan directory.

**Addendum A (R7, 2026-12-08): positioning sourced from whitepaper.** The maintainer directed
the positioning to `.refinfo/OpenDIADS-whitepaper.md`: OpenDIADS = **Open Distributed Industrial
Automation Development System** <!-- c1:allow:trigger --> (开源分布式工业自动化开发系统); tagline "One program. Simulator and
steel." This repo (the main repo) = Rust toolchain + host extensions; the C89 runtime core is the
**independent** `OpenDIADS-RTE` repo (GJB 5369 + MISRA C:2004, CMake — out of scope here).

**Addendum B (R7-Δ, 2026-12-08): whitepaper reconciliation.** The whitepaper supersedes several
pre-reading structural assumptions; adopted as authority:
- Δ1 mount narrows to `common` + `rust` (Studio IDE frozen, D119; ts/web stay on disk).
- Δ2 gitlink/pin machinery applies only where a real gitlink exists; **ModuKit = cargo git
  dependency, not a submodule**; RTE = independent repo.
- Δ3 in-repo Rust crates dominate (8 compilers, dap, agent, runtime-client, amw-zenoh, modbus,
  hart); add a `toolchain-compiler` surface; `studio-frontend` and `deploy-ops` deferred.
- Δ4 this repo = pixi + cargo; the RTE repo = CMake (separate track).
Open items carried (whitepaper §11): MISRA/GJB static-analysis licensing (if unlicensable the
C-compliance gate is empty → protocol-bridge fallback); ModuKit-on-crates.io migration (12
downloads, low risk); OmniLet/MediaServo integration form undecided.

**Addendum C (R8/R9/R10, 2026-12-08):**
- **R8** C89 compliance: probe MISRA C:2004 / GJB 5369 commercial static-analysis licensing first;
  if licensable → C89 full route; if not → **protocol-bridge fallback** (MCU acquires/reports only,
  no full control program on MCU, loses one minimal VM).
- **R9** crates.io collision: publish `opendiads-*`; keep the old `weftik` crate, point its README at
  the new name (12 downloads = no real external users).
- **R10** Family integration: **all** family projects (ModuKit, OmniLet-HMI, MediaServo, RTE-lineage)
  are sub-repos under **`3rdparty/` as submodules**; **not integrated now**, wired **manually** by the
  maintainer. Real gitlinks exist → N13a pin machinery applies to each `3rdparty/*` submodule.

**Addendum D (S1, 2026-12-08): entry-script form.** Two thin entry points, no task table:
- **`opendiads.sh`** — static-first dispatch: `-h`/`version`/`init`/`agents`/`mcp`/`check`/`ci` are
  handled **before** pixi resolution (R2 native fallback); everything else forwards verbatim to
  `pixi run`. Deliberately no command table (task names are single-source in `pixi.toml`).
  Exit contract: `-h`→0, no-args→2, forwarded-without-pixi→127.
- **`bootstrap.sh`** — independent, idempotent process (never sourced); pixi install when present,
  else native mode (never blocks); installs git hooks; advisory `agents sync`.
- **`scripts/agents/mcp_cli.py`** — read-only `status`/`pins` now; `setup`/`sync`/`index` DEFERRED to P3.
- **`scripts/pixi.sh`** — optional interactive activation (source-only), no-op when pixi/manifest absent.
- **Skipped** (named, not to be re-proposed): ms_rtc cache/brand injection, compose face,
  `doctor`/`disk-usage`/`clean` heavy verbs; `mcp setup/sync/index` until P3.

**Addendum E (P3, 2026-12-08): workspace manifests, no submodules.** Per the maintainer
("P3 but do not wire `3rdparty/*` submodules"):
- **`Cargo.toml`** virtual manifest + **`pixi.toml`** environment manifest are landed as declarative
  single sources (version `0.1.0`); native cargo/node is the first-class fallback.
- **`scripts/agents/check-manifest.py`** added as the `manifest` gate leg: fails on pixi-vs-Cargo
  version drift and on any per-crate version literal (both proven red, then green).
- **`mcp_cli.py` setup/sync/index unblocked**: implemented with honest native-degrade (a missing
  npm/codegraph is a visible SKIP, exit 3 -- not a silent pass, not a fake "deferred").
- **SKIPPED by instruction**: `3rdparty/*` submodule wiring and the submodule pin-consistency gate.

**Addendum F (S2, 2026-12-08): toolchain switch = auto+loud + one override var.** No config file.
`opendiads.sh` forwarded branch honors `OPENDIADS_TOOLCHAIN=pixi|native|auto`:
- `pixi` -> require pixi (missing = 127); the lock for CI/gates.
- `native` -> run the argv directly on the system toolchain (container / bare machine).
- unset/`auto` -> pixi if present, else native **with a loud stderr warning** (a silent toolchain
  switch would make gates unfalsifiable). Bad mode -> exit 2.
The `entry` gate leg asserts the whole mode contract (bad-mode=2, native-forward=127,
pixi-required=127), each proven red then green. No `.agents/config` surface was added (YAGNI).

**Addendum G (S3, 2026-12-08): cargo gate legs + toolchain resolver.**
- `scripts/toolchain.sh` resolves the cargo/node crossing for the gates (`opd_cargo_prefix` /
  `opd_cargo_available`), honoring `OPENDIADS_TOOLCHAIN`.
- `check.sh` gains three legs: `cargo-check`, `cargo-test`, `cargo-lint`. They **skip visibly** when
  no crates exist (`members = []`) or no toolchain is present (native + no cargo) -- a SKIP is
  counted, never a silent green. With `OPENDIADS_TOOLCHAIN=pixi` and pixi absent, the leg **fails**
  (reproducibility lock), proven red; auto+no-cargo skips, proven. Today all three skip (no crates).
- Native fallback: `OPENDIADS_TOOLCHAIN=native` runs `cargo` from PATH directly (container/bare).

**Addendum H (S4, 2026-12-08): mcp setup — toolchain-aware + project-local.**
`mcp_cli.py` rewritten after a live `mcp setup` exposed three defects:
- **npm blind to pixi**: it only checked the system PATH, so in the pixi lane (npm inside
  `.pixi/envs/*/bin`) it would always SKIP. Fix: `_npm()` prefers a project pixi-env npm, then PATH.
- **global install**: it used `npm install -g`, polluting the user's global space. Fix: a
  project-local prefix `scripts/agents/.npm-prefix` (gitignored), bins at `<prefix>/bin`.
- **missing import**: `subprocess` was used but never imported (would `NameError` on a real install).
Both fixes proven live with a fake pixi-env npm: status resolves it; `setup` argv shows
`--prefix <local>` (never `-g`). A missing toolchain remains a visible SKIP (exit 3).

**Addendum I (S5, 2026-12-08): toolchain provisioning closed the loop.**
The recurring `mcp setup` SKIP was a missing provisioning path, not a bug in the SKIP:
- **`scripts/pixi-init.sh`** ported (mechanism only, no host cargo-mirror policy): locate-or-install
  pixi via an auditable download (`curl -o file` then execute, never `curl|sh`), pinned version
  assert, `pixi install` with lock-drift recovery, smoke.
- **`bootstrap.sh`** now calls it when pixi is absent (opt-out `OPENDIADS_BOOTSTRAP_INSTALL_PIXI=0`).
  Live run installed **pixi 0.78.0** and resolved the env.
- **`pixi.toml`** fixed for pixi 0.78 schema (`[environments]` needs `features`).
- **`mcp_cli.py`**: npm shebang `#!/usr/bin/env node` fails when node is only in the pixi env; fixed
  by prepending npm's+node's dir to PATH for every npm/bin invocation (`_npm_run`, `_bin_env`);
  `status`/`index` now resolve the local `node_modules/.bin`; `index` does `init` first when needed.
- **`mcp-launch.sh`**: prepends the local `.npm-prefix/node_modules/.bin` so installed servers launch.
- **`gate-i18n`**: fixed a real false-positive -- third-party `node_modules` CJK was being scanned;
  scan now excludes deps/build dirs (`node_modules`, `.pixi`, `.npm-prefix`, `.codegraph`, ...).
Live result: `mcp setup` exit 0 (real install), `mcp index` exit 0 (124 nodes / 222 edges),
`mcp-launch local-codegraph` exit 0, full gate green ok=8.

**Addendum J (S6, 2026-12-08): idempotent mcp setup.** `setup`/`sync` now compare the pinned
`pkg@version` against a local install-state (`.npm-prefix/install-state.json`) AND the live bin, and
skip a server that is already correct; `--force` reinstalls. Proven: second run 1.5s -> 0.024s (skip);
bumping the registry pin re-installs only the drifted server; restoring it re-installs the pin.
State lives under the already-gitignored `.npm-prefix/`.
**Addendum K (S7, 2026-12-08): MCP end-to-end -- serena made real.** A host test surfaced
`local-serena` failing with `unknown environment 'serena'`; the other two (codegraph,
playwright) already handshake correctly (an earlier python probe that reported them dead was
itself buggy -- here-doc initialize shows real `serverInfo`). Fixes:
- `pixi.toml`: project deps moved to `[feature.base.dependencies]` so the isolated `serena`
  env (python 3.13 + serena-agent==2.1.0) does not collide with the 3.12 project stack;
  added `serena` env + `mcp-serena` task.
- `scripts/agents/serena-launch.sh` added; `--context claude-code` (opencode is not a valid
  serena context).
- `mcp-launch.sh`: resolve+export pixi dir to PATH so pixi-kind servers spawn.
- `mcp_cli.py` rewritten cleanly: status/pins/setup/sync/index; npm AND pixi (serena) both
  handled; idempotent per pin; status shows serena `installed`.
Verified (initialize handshake): codegraph, Playwright, Serena all respond; `serena` env
installed; full gate green ok=8. websearch stays a disabled remote (correct).

**Addendum L (S8, 2026-12-08): opencode MCP flat-shape `enabled` key.** A host error
("websearch Version negotiation probes failed: ECONNRESET") traced to TWO facts:
- **Schema**: the opencode config is a FLAT `mcp: { <name>: {...} }` shape, which uses
  `enabled` (McpLocalConfig/McpRemoteConfig: "Enable or disable the MCP server on startup").
  The newer `mcp.servers` shape uses `disabled`. We had mixed keys: local servers were
  written `disabled:false` (an unknown key in this shape -- passing only by luck of default
  enable) and websearch `disabled:true` (also not the gate). Corrected the generator
  (`mcp-links.py _to_opencode`: local `enabled:true`) and the allowlist (websearch
  `enabled:false`). Proven: flipped allowlist to `enabled:true` -> render true -> restored -> false.
- **Endpoint**: `https://websearch.opencode.ai` is also unreachable from this host (curl
  SSL reset). So even correctly disabled, a host that mis-reads the key retries and gets
  ECONNRESET. With the key fixed, websearch is properly off and never probed.
Result: `opencode.json` mcp{} uniform (`enabled` on all 4); full gate green ok=8.

**Addendum M (S9, 2026-12-08): skill port completed (12 -> 29).** The maintainer flagged that the
skill set was incomplete vs the donors (.refinfo). Empirical gap: 12 present, 54 in the donor
union, 41 missing. Adjudicated (R12): port the generic-engineering A set (14) + Rust B set (3) =
**17 new skills**, re-scoped to OpenDIADS (mechanism only, ASCII, hand-offs), each with a
TRIGGERS.md owning row. Explicitly NOT ported with reasons:
- `ecosystem-scan` (deprecated alias of repo-audit), `review-hardcode` (merged into
  security-hardening), `lsp-code-analysis` (absorbed by the tool-routing rule) -- duplicates
  we already cover.
- `browser-testing`, `ui-ux-review`, `ui-conformance`, `design-system`, `design-library`,
  `weaknet-testing`, `book-to-skill` -- no GUI/media/book surface in this repo (Studio IDE frozen D119).
- `openspec-*` (5) -- an SDD change-management suite; adopt all-or-none, deferred to a future ruling.
- `test-harness` (needs SDD specs), `branch-isolation-and-closeout` (needs a worktree flow),
  `constraint-driven-development`, `planning-and-task-breakdown`, `subagent-orchestration`,
  `ai-slop-cleanup`, `ast-grep-rewrites` -- C tier, deferred (edge needs adjudication).
Result: 29 skills, skill-lint 0 findings, AGENTS.md + SKILL.md registries regenerated from disk,
full gate green ok=8. TypeScript/web rule packs remain on disk but unmounted (correct for R7-delta).

**Addendum N (2026-12-08): repo-audit + adjudication A1.** Full repo-audit (baseline 0 commits,
gate ok=8) produced a 10-finding ledger: HIGH = F5 (0 commits) + F3 (no generator tests);
MEDIUM = F1/F2 dead refs; PASS = skills/roles/teams/MCP/naming.
- **A1 ruled = option C**: defer the commit; first fix F1/F2 dead refs and land F3 generator
  tests, then one final commit. Rationale: commit the layer clean rather than freezing a known-debt
  state.
- **F1 fixed**: `backlog.md:10` `.agents/memories/` -> `.agents/memorys/`.
- **F2 = false positive (audit self-correction)**: PLAN:40's `scripts/mcp-launch.sh` describes
  the ms_rtc donor row, not this repo (ms_rtc has exactly that path) -- left as-is. `pitfalls.md:18`
  citing `.agents/memories/` is the intentional PIT-2 symptom -- left as-is.
- **F3 open (next item)**: 8 generator/gate scripts have no unit tests; ModuKit donor ships
  `test_agents_cli.py` / `test_agent_config.py` to port.

**Addendum O (2026-12-08): A2 = option M -- generator behavior tests (F3 closed).**
- New `scripts/agents/test_agents.py` (stdlib unittest, zero deps) covers the four
  silent-regression surfaces: drift cycle (hand-edit -> check red -> sync -> green),
  idempotence (2nd sync writes nothing), guard (`guard_canonical` true inside .agents/,
  false outside), MCP full-object rewrite (ghost server -> red -> sync drops -> green,
  websearch stays disabled). Isolation: copies scripts/agents + .agents + .opencode into a
  temp root and runs the real CLIs there; seed sync mimics a fresh checkout.
- **Negative proof**: sabotaging `mcp-links.py` sync-rewrite makes 2 tests FAIL; restore ->
  green. The tests bite.
- Folded into the `gate-agents` leg (no new census leg, N12); 4 tests pass; full gate ok=8.
- Not taken: full donor `test_agents_cli.py`/`test_agent_config.py` port (option F) -- our
  own behavior is now locked; donor full-port deferred to a future need.

## D2: RTE Phase 1 — architecture rulings (2026-12-08)

**Status**: accepted (maintainer-ratified, one-at-a-time adjudication F-1..T-5).

**Context**: product positioning discussion over the whitepaper and the `.refinfo/weftik` /
`.refinfo/AUDESYS` donors ended the open question "what is P0?". The donors are strong at
soft-PLC and CNC, paper-thin at 61499 / zenoh / fleet. The whitepaper wants a C89 core that
the donors do not have. These rulings fix the first product slice. Full ledger and task
graph: `docs/plans/rte-phase1/PLAN.md`; contract spec: `docs/contracts/opendiads-bc.md`.

**Rulings (compressed; the plan file carries the full table)**

| Id | Ruling | Consequence |
|---|---|---|
| F-3 | C + priority | Low-level runtime and toolchain first; 61499/zenoh/fleet deferred to P2/P3; vision and present state kept on separate pages. |
| F-1 | B | Start from the C89 RTE, not the Rust runtime. |
| F-2 | A | Donor Rust code not ported in; Phase 2 cross-check runs against the donor repo in place, this repo stores expected output only. |
| F-4 | C | Product entry is `project.yaml` single file + `includes` hook; no new format invented. |
| F-5 | B | LSP is not built in Phase 1; Phase 2 adds the thinnest layer (ST single-language hover/goto/diag). |
| F-6 | absorbed by F-3 | 61499 / zenoh / fleet depth has no independent ruling; deferred with F-3. |
| S-1 | manual | Submodule wiring is maintainer-owed; the agent never runs `submodule add`/push. |
| R-1..R-10 | B/C/B/A/A/A/C/C/A/B | Golden by assembler; three-part gate; if/while first golden; C89 assembler inside RTE; contract pins cross-platform, STM32 runs VM only; single `opendiads_bc.h`; switch + sectioned helpers; minimal `types.h`; minimal standalone CMake; completion line includes sched + hal + two goldens. |
| R-11 | B | Light compliance probe (cppcheck + gcov) recording what they cannot prove. |
| T-1..T-5 | B/C/A/B/B | Rust side binds the header (no hand-written mirror); three binding layers with a no-file-scope-mutable-state invariant; Markdown spec before any second header; spec scoped to R-10 only; land docs plus this entry before any code. |

**Why B for F-1** (the load-bearing one): the whitepaper's own section 9 Phase 1 is the C89
feasibility decision point, and the rust side has no bytecode to emit until the contract
exists. Starting C89-first forces the contract to be defined before an implementation can
define it.

**Rejected**: F-1=A (Rust-first) would defer the C89 commitment indefinitely and let the
Rust implementation invent the contract -- whitepaper section 5's stated failure mode.
T-1=A/C rejected because a hand-written Rust mirror is exactly the double-write the
maintainer forbade; T-2=A/B rejected because neither leaves room for in-process
multi-instance embedding once a distributed simulation host appears.

**Open**: `odi_vm_ctx` layout (register file inline vs caller array) settles when the
header is transcribed; MISRA/GJB licensing remains High risk (whitepaper section 4.5).
