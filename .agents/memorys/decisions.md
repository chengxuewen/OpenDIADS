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

## D3: Runtime startup thread model — single-threaded first (2026-12-09)

**Status**: accepted (maintainer-ratified, one-at-a-time adjudication).

**Context**: L3 runtime open question L3-2, "single-threaded or thread-pool start?". This
settles the shape of `odi_vm_ctx` (one ctx per thread vs one global), which in turn fixes
how `bc.h` is transcribed — the first code deliverable of T3/T4. So it is the head of the
L3/T3/T4 chain.

**Ruling**: Single-threaded, correctness first. `odi_vm_ctx` is inline in the struct; no
lock, no concurrency burden. The thread pool is deferred to L4/L5 when real parallelism is
needed.

**Why A**: R-10 explicitly asks only for a cycle-scheduler *skeleton*; the scheduler is not
concurrent at this point. Running the bytecode single-threaded first gets a green baseline.
The rework cost is bounded by the contract (byte format unchanged, only the ctx layout
moves).

**Rejected**: B (thread pool from the start) — introduces lock and concurrency-correctness
burden immediately, while R-10 asks for only a skeleton.

**Impact**: `odi_vm_ctx` inline; `bc.h` transcribed with an inline register file; thread
pool deferred to L4/L5. Re-opens when the scheduler genuinely needs parallelism.

## D4: `odi_vm_ctx` register file layout — inline in the struct (2026-12-09)

**Status**: accepted (maintainer-ratified, one-at-a-time adjudication).

**Context**: L3 runtime open question L3-1, "register file inline in the struct or a pointer
to a caller-provided array?". D3 fixed single-threaded; this fixes the ctx layout, which
determines the `bc.h` transcription and the `sizeof` surface.

**Ruling**: Register file is inline in `odi_vm_ctx`, not a pointer to a caller array. One
malloc, no indirection.

**Why A**: D3 is single-threaded with no concurrency, so the inline struct is the simplest
correct form. The pointer-to-caller-array variant's reuse benefit only appears once multiple
VM instances coexist, which is Phase 2.

**Rejected**: B (pointer to caller array) — a second allocation and an indirection layer that
pays off only under multi-instance embedding, which is deferred.

**Impact**: `odi_vm_ctx` holds `reg[16]` by value; `sizeof(odi_vm_ctx)` is fixed; `bc.h`
declares it inline. Re-opens if multi-instance embedding lands in Phase 2.

## D5: Runtime capability table — static declaration (2026-12-09)

**Status**: accepted (maintainer-ratified, one-at-a-time adjudication).

**Context**: L3 runtime open question L3-3, "capability table as static declaration or as
runtime-injected startup parameters?". This is what L5 extensions bind to.

**Ruling**: Static declaration. The capability table is a compile-time table in the runtime;
L5 extensions read it.

**Why A**: The extension set (modbus, hart, zenoh, agent) is a fixed known list. A static
table compiles, is checkable, and needs no startup negotiation. Runtime injection's
flexibility only pays off when capabilities must be pluggable at run time — a Phase 3+
concern.

**Rejected**: B (runtime-injected) — adds a startup parameter protocol and runtime validation
for flexibility the current extension set does not need.

**Impact**: `bc.h`/runtime carries a static capability list; L5 reads it. Re-opens if the
capability set becomes run-time-discovered.

## D6: L4b — acquire-and-report, not a full program (2026-12-09)

**Status**: accepted (maintainer-ratified, one-at-a-time adjudication).

**Context**: L4 deploy open question L4-1, "does L4b run full control programs or
acquire-and-report only?". This decides whether L4b exists as a runtime tier or as a
protocol bridge.

**Ruling**: L4b is acquire-and-report only. It is a **protocol bridge to a peer runtime**,
not a runtime tier.

**Why A**: L4b's role is the MCU minimal system. Running full programs is L4a (Linux/edge).
Acquire-and-report keeps L4b's shape small.

**Rejected**: B (full program) — the CA burden (memory management, scheduling) is not
justified for the minimal system.

**Impact**: L4b shape is a protocol bridge; L4a owns full execution. Re-opens if the MCU
must run real programs.

## D7: L4a packaging form — single process + config file (2026-12-09)

**Status**: accepted (maintainer-ratified, one-at-a-time adjudication).

**Context**: L4 deploy open question L4-2, "packaging form for L4a — process layout, init
system, config file shape?".

**Ruling**: Single process, config file carried alongside. Multi-process isolation is
deferred until it is actually needed.

**Why A**: P1 target is only "runs end to end". Single process is the simplest correct form;
the config file keeps the deployment self-describing without an init system.

**Rejected**: B (independent process + env injection) — startup protocol is complex and
the single-process form already suffices for the current gate.

**Impact**: `deploy/` carries a single-process launch + a config file. Re-opens when
multi-process deployment is needed.

## D8: L4 degradation list — generated from the L3 capability table (2026-12-09)

**Status**: accepted (maintainer-ratified, one-at-a-time adjudication).

**Context**: L4 deploy open question L4-3, "who maintains the reduced-form
capability-degradation list — hand-written or generated?".

**Ruling**: Generated from the L3 capability table (D5). Never hand-written.

**Why A**: D5 made the capability table a static single source. A hand-written degradation
list would be a second copy that drifts — exactly the double-write T-1 forbids.

**Rejected**: B (hand-written) — zero tooling, but a guaranteed drift source against the
static table.

**Impact**: `deploy/` gets a small generator that reads the static capability list. No
hand-maintained degradation list.

## D9: L1 graphical languages (LD/FBD/SFC) deferred to Phase 2 (2026-12-09)

**Status**: accepted (maintainer-ratified, one-at-a-time adjudication).

**Context**: L1 toolchain open question L1-1, "how do the graphical models (LD/FBD/SFC)
lower to a bytecode meant for straight-line + branch flow?". The Phase-1 contract has 7
opcodes and expresses ST (assignment, four arithmetic, compare, if, while) directly.

**Ruling**: Phase 1 builds **ST only**. LD/FBD/SFC are deferred to Phase 2.

**Why A**: R-10's completion line asks only for the if/while and signal goldens, and the
graphical languages were already deferred with the CNC/graphical track. Deferring keeps the
7-opcode contract intact and lets P0 start immediately.

**Rejected**: B (lower all three to IL first) — a "graphical -> IL -> bytecode" path is the
right long-term shape, but designing IL now means inventing architecture for a phase that
has not started. C (add SFC step/transition opcodes) — breaks the ruled 8-opcode budget and
stops P0.

**Impact**: L1 Phase-1 scope is ST only. The graphical lowering strategy (leaning B:
graphical -> IL -> bc) is a Phase-2 design task when those compilers start.

## D10: Diagnostic error-code numbering — phase-based segments (2026-12-09)

**Status**: accepted (maintainer-ratified, one-at-a-time adjudication).

**Context**: L1 toolchain open question L1-2, "diagnostic error-code numbering scheme?".

**Ruling**: Error codes are numbered `1xxx` (compile) / `2xxx` (link) / `3xxx` (runtime-ish
phases), by phase, with a stable sub-range per phase.

**Why A**: The roadmap already slices work by phase; error-code segments follow the same
slice. Same input -> same code.

**Rejected**: B (single global sequence) — simpler, but the phase a code belongs to is not
recoverable from the number.

**Impact**: The first compiler emits codes in this scheme. Diagnostic codes are stable and
greppable per phase.

## D11: `--emit-ast` deferred (2026-12-09)

**Status**: accepted (maintainer-ratified, one-at-a-time adjudication).

**Context**: L1 toolchain open question L1-4, "does `--emit-ast` exist for debugging?".

**Ruling**: No `--emit-ast` in Phase 1. The compiler stays minimal; diagnostics are located
by line number only.

**Why A**: Phase 1 needs only to locate the failure to a line. `--emit-ast` is not a
deliverable requirement, and adding it now expands the maintenance surface.

**Rejected**: B (ship it in Phase 1) — debugging convenience, but extra surface before
there is a consumer.

**Impact**: `toolchain/` ships no AST dumper. Re-opens when a debug consumer actually
appears.

## D12: One crate per source language (2026-12-09)

**Status**: accepted (maintainer-ratified, one-at-a-time adjudication).

**Context**: L1 toolchain open question L1-3, "one crate per language, or one crate with
language backends?".

**Ruling**: One crate per source language (`opendiads-st`, `opendiads-il`, `opendiads-ld`,
...), each emitting L2 bytecode.

**Why A**: The donor's 24-crate workspace proves the shape: each compiler is independent.
Aligning with that beats saving a few crates.

**Rejected**: B (single crate with backends) — fewer crates, but one crate grows large and
violates the small-file convention.

**Impact**: `crates/` gets one crate per compiler. Shared lowering helpers, if any, live in
a small common crate.

## D13: Extension discovery — compile-time registration (2026-12-09)

**Status**: accepted (maintainer-ratified, one-at-a-time adjudication).

**Context**: L5 host open question L5-2, "extension discovery: compile-time registration or
runtime loading?".

**Ruling**: Compile-time registration. Each extension links in; the runtime's static
capability table (D5) lists what is present.

**Why A**: The extension set is fixed and the capability table is static (D5), so
compile-time registration is structurally the same choice. Runtime loading would turn a
settled set back into a dynamic-loading problem with an ABI surface.

**Rejected**: B (runtime `dlopen`-style loading) — no rebuild to add an extension, but adds
an ABI and a cross-toolchain loading burden the fixed set does not need.

**Impact**: `host/` extensions register at link time; the capability table reflects the
compile-time set.

## D14: Agent relationship — control-plane supervisor (2026-12-09)

**Status**: accepted (maintainer-ratified, one-at-a-time adjudication).

**Context**: L5 host open question L5-3, "agent: control-plane supervisor or a peer
process?". The donor calls it a supervisor.

**Ruling**: The agent is a control-plane supervisor over the runtime. Runtime is the data
plane; agent owns lifecycle, configuration, health.

**Why A**: The donor validates the supervisor shape, and the split (control plane vs data
plane) keeps responsibilities clean.

**Rejected**: B (peer process) — simpler, but loses lifecycle ownership and contradicts the
donor's proven shape.

**Impact**: `host/agent` is a supervisor over the runtime; it talks to the runtime through
the same capability boundary, never by reaching into internals.

## D15: D9 premise corrected — IL lowering already exists in the donor (2026-12-09)

**Status**: accepted (append-only correction; supersedes D9's *premise*, not its ruling).

**Supersedes**: D9 ("L1 graphical languages (LD/FBD/SFC) deferred to Phase 2"), specifically
the stated premise that graphical-language lowering "has to be designed later".

**Context**: D9 was ruled before the compiler domain was read. Reading
`.refinfo/weftik/docs/modules/compiler/compiler-pipeline-design.md` shows the donor already
ships the lowering: `LD/FBD/SFC -> IL text -> il-compiler -> HalProgram`. IL
(Instruction List) is the lineariser. The design D9 assumed did not exist is in fact built.

**What still holds from D9**: Phase 1 ships **ST only**. That stands — it follows from
R-10 (if/while + signal goldens) and the 7-opcode budget, not from "lowering is undesigned".

**What changes**: the open question is no longer "how do we design graphical lowering" but
**"does the Phase-1 contract grow to accept the IL subset (needs S/R set-reset semantics),
or does Phase 1 ship ST-only and IL waits for a contract bump?"** That is a fresh
adjudication item, not a deferred design task.

**Why this is a correction, not a reversal**: D9's *action* (ST-only in Phase 1) is
unchanged. Only its *justification* was wrong; the real reason to defer LD/FBD/SFC is the
contract's opcode budget, not the absence of a lowering design. Recorded here so the wrong
premise never gets cited again.

**Evidence**: `docs/modules/toolchain/compiler-pipeline.md` §1-§3 (the donor's two lowering
paths and the concrete LD -> IL mapping table); `docs/modules/toolchain/hal-ir-analysis.md`
§3 (16-register / flag-on-compare model match).
**Erratum (2026-12-09, doc-audit)**: both paths drifted when the donor tree was ported as
`docs/modules/compiler/` — use `compiler/compiler-pipeline-design.md` (§ lowering paths,
LD -> IL table) and `compiler/hal-ir-design.md` (§1.3/§2.4: 16-register file, flags_zero,
JumpIf/JumpIfNot). Content verified present in the new files

**Impact**: L1 stays ST-only for Phase 1. A new adjudication item, "IL subset vs ST-only",
enters the L1 ledger. No code, contract, or gate change.

## D16: Dependency-license gate deferred until the first crate lands (2026-12-09)

**Status**: accepted (maintainer-ratified, one-at-a-time adjudication, item A3 = B).

**Context**: `.refinfo/ModuKit` carries a `deny.toml` allow-list plus a `cargo-deny` gate
leg that turns "GPL is incompatible with our Apache-2.0" from a NOTICE sentence into an
executable check. OpenDIADS states the GPL boundary in NOTICE but has no machine
enforcement. The workspace is still empty (`members = []`), so a cargo-deny leg today
would only ever print skip.

**Ruling**: Add `deny.toml` + a `cargo-deny` gate leg in the same change that lands the
first crate with a real dependency graph. Do not register the leg while the workspace is
empty.

**Why B**: C0 requires a check to be observed red once before it is trusted. With no
crates, cargo-deny can never go red, so the leg would be an unfired check - exactly the
"minted unfired" anti-pattern ModuKit's own deny.toml warns against.

**Rejected**: A (add now) - green-or-skip with nothing to audit. C (config only, no leg) -
a half-wired config drifts from any gate that would read it.

**Impact**: NOTICE stays the human statement of the boundary until the first crate. The
first dependency-adding change must also add `deny.toml` (ModuKit's allow-list shape:
MIT, Apache-2.0, ISC, Unicode-3.0, BSD-3-Clause, 0BSD; GPL-family absent) and the leg.

## D17: L4b narrowed — MCU executes programs; no online management, network, or hot update (2026-12-09)
**Status**: accepted (maintainer-ratified, one-at-a-time adjudication). **Supersedes** D6.
**Context**: D6 ruled L4b "acquire-and-report only ... a protocol bridge to a peer runtime".
That reading makes an STM32 target exist only as a sensor pump and contradicts the whitepaper
platform matrix (`.refinfo/OpenDIADS-whitepaper.md:279`, class B = "VM + cycle scheduler +
minimal HAL; no 61499, no network"), which assumes the MCU runs programs.
**Ruling**: L4b **executes** programs on the C89 VM (cycle scheduler + minimal HAL). What L4b
does **not** get: the 61499 management model (dynamic type registration, deploy/undeploy,
online reconfiguration), a network transport, and hot update. Those are class A.
**Why A**: "Small" was meant to mean "no management plane, no network", not "no execution".
Removing execution removes the reason for the target to exist, and drops one half of
"one program, simulator and steel".
**Rejected**: B (keep D6 verbatim) — minimal MCU code, but the target becomes a dumb acquirer.
C (tier by RAM class: M0/M3 acquire, M7 execute) — most faithful to the whitepaper A/B split,
but it doubles the product line and both gates; deferred, not rejected.
**Impact**: `deploy/` L4b is a runtime tier again, with a capability subset. MCU memory budget
(machine-model, VM + per-instance ctx) must be measured on hardware, not estimated.

## D18: Standard FB library — VM native instructions, contract v2 (2026-12-09)
**Status**: accepted (maintainer-ratified, one-at-a-time adjudication; performance-first).
**Context**: Item S2-1. TON/TOF/CTU/R_TRIG/SR-class standard FBs need persistent state and
run every scan cycle. Bytecode-library form costs ~19% of the scan budget on class B
(STM32F103) at 100 instances; the donor's own instruction set carries timers/counters/
bistables/edges as native ops (hal-ir-analysis.md §3, "donor is further ahead").
**Erratum (2026-12-09, doc-audit)**: `hal-ir-analysis.md` no longer exists; the donor's
native-op evidence is `docs/modules/compiler/hal-ir-design.md` §2.4 (instruction set:
timers/counters/bistables/edges present as native ops). Content verified.
**Ruling**: Standard FBs are implemented as **VM native instructions** in `vm.c`'s existing
`switch` (R-7 shape preserved: one dispatch, no function-pointer arrays). Time enters as a
`ctx->now` timestamp written once per cycle by the scheduler — zero syscalls inside the VM.
Per-instance state stays in signal slots / the register file (the D3/D4 ctx model,
per-instance; erratum 2026-12-09: this line originally said "D16-vm-ctx", a dangling id
from a parallel session's D16 collision — the ctx model is D3/D4, and the register file
layout it relies on is re-ruled by D23; no second C-struct state world).
**Consequences**:
- R-1's <= 8 opcode budget is re-ruled for contract v2: target set ~12–14 (add CALL/RET +
  TIMER(sub TON/TOF) + COUNTER(CTU/CTD) + EDGE(R/F_TRIG)); still far below the donor's 34 —
  buy by capability, do not mirror the donor set.
- Phase-1 (7-opcode, v1) scope is unchanged: v1 stays the P0 deliverable; the opcode growth
  rides the same v2 ticket as S1 (CALL/RET + typed bindings).
- Escape rule: any block later proven hot on hardware gets its own native op; nothing is
  promoted to native without a measured number.
**Why C (VM native ops) over B (C library beside the VM)**: B builds a second state model +
second dispatch path and splits the unified per-instance-ctx model — the worst architecture
debt of the three options.
**Why C over A (bytecode library)**: performance-first ruling; A's cost on class B
(~19%/100 instances) is real, and the donor already validated the native-op shape.
**Impact**: `vm.c` grows one helper section per new op; golden count grows linearly with the
op set. R-1/R-2 ledger rows in rte-phase1/PLAN.md amended; a v2 opcode-budget gate number
is set when S1 lands.

## D19: Contract v2 manifest — the narrow ticket, six items (2026-12-09)
**Status**: accepted (maintainer-ratified, one-at-a-time adjudication).
**Context**: Item S1-1. D18 already pinned TIMER/COUNTER/EDGE native ops to the v2 ticket
(alongside S1's CALL/RET), so "what is in v2" must be frozen before the v2 spec is written,
or the ticket becomes an open-ended "one more thing" sink. v1 (7 opcodes, two goldens) is
untouched by this decision.
**Ruling**: Contract v2 carries exactly six items:
1. `CALL`/`RET` + fixed-depth stack frame (FUN calls, S1)
2. `TIMER` native op, sub-codes TON/TOF (D18)
3. `COUNTER` native op, sub-codes CTU/CTD (D18)
4. `EDGE` native op, sub-codes R_TRIG/F_TRIG (D18)
5. Typed binding declarations, REAL via banked registers, no runtime type checking (S1)
6. Constant table (literal dedup, donor hal-ir-analysis §5)
   [erratum 2026-12-09: the file is now `compiler/hal-ir-design.md` §2.3 Constants table
   + §"the constant may be referenced by multiple LoadConst"; verified]
Nothing else rides this ticket. IL-semantics items (S/R coils, JMPC) are NOT in v2; they
belong to the separate, still-open L1 adjudication "IL subset vs ST-only" (D15) and would
arrive — if ruled in — as a v3 bump.
**Why A over B**: every item in A has a landed ruling behind it (S1/D18). B smuggles
un-ruled items (S/R, JMPC) into a ruled ticket — adjudication by version-ticket, which this
repo's discipline forbids.
**Why A over C**: C directly contradicts D18 (TIMER-class ops ride the same ticket as S1),
and pays two version migrations where one suffices.
**Impact**: v2 opcode budget lands at ~12–14; the precise opcode numbering table is a
spec-writing task, not part of this ruling. The v2 spec inherits the six-item manifest as
its table of contents.

## D20: IL subset rides contract v3 — the graphical-language carrier version (2026-12-09)
**Status**: accepted (maintainer-ratified, one-at-a-time adjudication).
**Supersedes**: the open "fresh adjudication" stance left by D15 (IL subset vs ST-only).
**Context**: Item S1-2. D19 barred S/R and JMPC from the v2 ticket, leaving them two slots:
a v3 bump or never. LD/FBD/SFC lowering is the consumer needing those semantics; the donor
already built and validated the path `graphical -> IL text -> bytecode`
(compiler-pipeline.md §1-§3, D15's own evidence).
**Ruling**: The IL subset (S/R set-reset coil semantics, JMPC, accompanying IL mnemonics
needed by graphical lowering) lands as **contract v3**, the graphical-language carrier
version. IL is strictly an **internal IR**: never user-facing, never claimed as a supported
language — IEC 61131-3 Ed.4 (2025) removed IL from the standard.
**Rejected**: B (ST-only forever; graphical languages lower to hand-written ST) — invents a
"graphical -> ST" path nobody validated, to avoid a version bump; parallel LD branches
become unreadable nested ifs. C (defer until the graphical compiler starts) — deferral
leaves S3 with no settled contract target.
**Why A**: the donor path is proven; copying it is cheaper than inventing a lowering; the
"internal IR only" framing sidesteps the Ed.4 removal.
**Impact**: v3 = the graphical-language ticket; the precise opcode increment list is a
v3-spec task, not part of this ruling. S3 (LD/FBD/SFC compilers) now has a settled contract
target: v3. Merging v2+v3 into one ticket was NOT ruled and stays open as a stated option.

## D21: 61499 object-model tables live inside the contract image (2026-12-09)
**Status**: accepted (maintainer-ratified, one-at-a-time adjudication).
**Context**: Item T1-1. With v2 (D19) and v3 (D20) fixing the "code + instructions" side,
the first 61499-side ruling is where the object-model tables (FB type / instance / event
connection / data connection / ECC / resource) live: in the image, or in host-side
configuration beside it.
**Ruling**: The contract image grows from "one code segment" to "tables + N code segments".
The 61499 object-model tables are part of the image; the loader validates them with the
code in one atomic pass. Deployment unit = one image; a validation failure rejects the whole
image, never a partial load.
**Why A over B**: this repo's backbone is the frozen byte contract plus bidirectional
golden parity (whitepaper §5, four requirements). Host-side tables would leave the single
largest new content surface outside that backbone, split deployment into two artifacts with
no atomicity owner, and drop 61499 structure from cross-implementation golden coverage.
**Rejected**: B (host-config tables) — keeps the contract thin but forfeits atomic deploy,
single-path validation, and golden coverage of the 61499 structure.
**Impact**: The contract doc grows a normative "image sections" definition: section table,
FB type table, instance table, event/data connection tables, ECC table, resource table —
byte layouts are a spec-writing task (likely alongside v3), not part of this ruling.
Loader rules grow from 5 to ~8 (cross-references validated: instance->type exists, event
ports in range, ECC targets exist). Exact section ordering/offset scheme stays open until
the spec is written.

## D22: Event queue ordering key — (priority, insertion order) (2026-12-09)
**Status**: accepted (maintainer-ratified, one-at-a-time adjudication).
**Context**: Item T2-1. With the object tables ruled into the image (D21), the first
execution-side ruling is the event-queue ordering key. It decides whether deterministic
replay is real: same program + same input sequence must produce the same event sequence on
every platform. `architecture.md:44` already names a "priority queue" — that line had no
ruling behind it; this supplies one.
**Ruling**: The per-resource event queue is ordered by (priority, insertion order):
higher priority dequeues first; within one priority, strict FIFO by insertion sequence.
The pair is a **total order** — deterministic replay holds by construction. Preemption
(interrupting a run-to-completion chain mid-flight) is explicitly **not** part of this
ruling; that is a separate scheduler question if it ever arises.
**Why A over B**: IEC 61499 permits event priorities (FORTE's External Event Handler runs
high/medium/low tiers, `docs/reference/4diac.md` §3.1). Pure FIFO makes an emergency-stop
event wait behind a slow chain tail — a real field failure mode, and once fixed with "two
queues", you have rebuilt A anyway.
**Rejected**: B (pure FIFO) — minimal machinery, but low-priority long chains can starve
urgent events, and urgency then leaks into ad-hoc queue splits.
**Impact**: queue entry = {priority field, insertion counter}; the priority tier count
(2 or 3) is a spec-writing detail, not this ruling. Deterministic-replay proof joins the
61499 golden ticket: same input sequence -> same event sequence, asserted byte-exactly.
`architecture.md:44` now has a ruling behind it.

## D23: `odi_vm_ctx` register file — pointer to a caller-provided array, re-ruled (2026-12-09)
**Status**: accepted (maintainer-ratified, one-at-a-time adjudication). **Supersedes** D4's
inline ruling (not its single-threaded premise — that is D3 and stands).
**Provenance note**: this ruling was given by the maintainer in the 2026-12-09 architecture
session (item L3-1, ruling A) but was lost from the ledger when a parallel donor-port
session minted a different D16 (dependency-license gate) and overwrote the doc syncs.
Re-minted here as D23 because D16's number is permanently taken; the mislabelled
"D16" references in machine-model.md and D18's body point here.
**Context**: 61499 requires each FB instance to hold its own VM state; D18 keeps standard-FB
per-instance state in signal slots. The inline register file fits exactly one VM instance.
**Ruling**: The register file is a **pointer to a caller-provided array**, not inline in the
struct. `odi_vm_ctx` holds `odi_reg *reg` (plus pc/flags/signal/code/code_len); the caller
provides the 16-entry register block. Multiple VM instances coexist per process.
**Why A**: a single allocation site per instance, and the only form 61499 can use. Changing
at transcription time costs one edit; changing after `bc.h` + FFI + goldens lands costs
a second transcription pass downstream.
**Rejected**: B (keep inline per D4 verbatim) — fits one instance only, and would silently
reverse the maintainer's explicit ruling. C (record as PIT only) — leaves the CRITICAL
doc contradiction in the transcription-facing design doc.
**Impact**: `machine-model.md` §2, `runtime/README.md` rulings table, `architecture.md` Open
section, `product-roadmap/PLAN.md` §9 row 1, `rte-phase1/PLAN.md` open-risk, and D18's
"D16-vm-ctx unified model" phrase all update to cite D23. `bc.h` (T3) transcribes a reg
pointer, not an inline array.

## D24: Cross-platform runtime — freestanding C89 core + compile-time platform shim + host personas (2026-12-09)
**Status**: accepted (maintainer-ratified, adjudication R1 = A). Extends D17's two-tier
ruling to the full platform matrix.
**Context**: the donor runtime stack (hal/ 19 docs, hal-ir Rust IR engine) is Linux/desktop
only; no MCU, Windows, or macOS surface anywhere in the donor corpus. The project brief
requires the same runtime across MCU bare-metal, FreeRTOS, Linux, Windows, and macOS.
**Ruling**: three layers.
1. **Core** (`src/vm.c`, `sched.c`, `hal.c`): strict freestanding C89 — no OS call, no
   libc file I/O, no malloc. All state behind `odi_vm_ctx` (T-2, D23). Compiles as-is on
   all five platforms.
2. **Platform shim** (`ports/<plat>/plat.c`, one per platform: bare-metal, freertos,
   linux, win32, macos): compile-time-selected, supplies 4-6 functions (init, clock/tick,
   signal-backend hooks). Never a function-pointer table (GJB switch discipline extends
   to platform services). Port = include shim, never a core fork (donor "port = include
   shim" lesson, qpc.md section 4; same shape as QP/C's 16 port dirs).
3. **Host persona** = a host program linking the core: desktop simulator (Rust host via
   FFI, D23 register-pointer enables N virtual PLCs in one process), edge management
   plane (Rust L5 extensions), bare-metal main loop (no management plane, D17).
Windows/macOS enter the architecture officially as simulator host personas, same core.
Cross-platform equivalence is proven by cross-target goldens (R-5): same `.hex` must
produce identical output on every tier.
**Rejected**: dual runtime (donor Rust stack on desktop) — kills "one program", the whole
point of the split; `#ifdef` forking the core — the porting lesson explicitly forbids it.
**Corroboration**: QP/C (in-repo first-hand, qpc.md): frozen umbrella header + 16 port
shims + switch dispatch + RTC kernel — the closest C precedent in the corpus. Lua
(lua_State multi-instance), SQLite (VFS), FatFs, zlib, FreeRTOS (portable/), libuv — the
surviving community shape is uniformly "OS-free core + thin per-platform shim + host
shell"; no surviving project runs dual runtimes or #ifdef-forks its core. (Community
items other than QP/C are from model knowledge, not re-verified online this session.)
**Impact**: architecture.md gains a platform-matrix section; runtime/source-layout.md
lists the shim files; donor hal/compiler stacks are scoped as reference for the Linux
persona only. M6 (Windows/Mac absent from architecture docs) closed by this ruling.
**Evidence note (2026-12-14, appended by the doc audit; the text above is unchanged)**: the
sentence "Cross-platform equivalence is proven by cross-target goldens (R-5)" named a plan item,
not a test, and on the date of this entry no cross-target test existed. The evidence today is
`scripts/gate-p2-exit.sh` (C and Rust reach the same signal state from one image; observed green
2026-12-14, 7 comparisons) and `ports/arm-cm/none/gnu/run_steel.sh` in the sub-repo (the same image
on a Cortex-M3 under Renode; observed green 2026-12-14 for g003). Both postdate this entry: the
claim was a requirement when written and is a result now.


## D25: 61499 ECC execution — compiled into the instruction stream, host routes events (2026-12-09)
**Status**: accepted (maintainer-ratified, adjudication M5 = A).
**Context**: D21 put the 61499 object-model tables in the image; D22 fixed event-queue
total order. The un-ruled piece was where ECC (the per-FB state machine: states,
transitions, actions) *executes*: inside the C89 core, in the host scheduler, or as
per-event VM runs (M3's RTC shape).
**Ruling**: ECC is a compile target, not a core mechanism.
1. The compiler lowers each FB's ECC into the plain instruction stream: state
   transitions = compare + conditional jump (v1's CMP/JZ/JMP are already exactly this);
   action bodies = sequential instruction sequences; FB-instance state = signal slots
   (the D18/TIMER precedent).
2. The host scheduler routes events using the D21 connection tables: an event arriving
   at an FB instance becomes "enter the instruction stream at the target state's entry
   label", then the VM runs one pass to HALT (M3 single-pass + host outer loop). The
   event router is host-layer code; the C89 core never grows ECC machinery.
3. MCU tier runs 61499 the same way: same instruction stream, bare-metal minimal event
   router — compatible with D17's no-management-plane boundary (routing is execution,
   not management).
**Why A over B/C**: B (ECC interpreter inside sched.c) turns the skeleton into a second
interpreter, balloons the GJB review surface, and conflicts with R-10's
skeleton-first ruling; the full 61499 management plane on MCU contradicts D17. C (host-side
ECC in Rust) leaves the MCU tier with no ECC executor at all and makes cross-platform
equivalence un-golden-able (two implementations of the semantics). A adds zero core
mechanisms and reuses the frozen v1 opcodes as the ECC carrier.
**Rejected corollary**: "all 61499 semantics live in the C89 core" is explicitly NOT a
property of this architecture — the router lives host-side by design.
**Impact**: ECC-to-instruction-stream lowering is the headline v2/v3 compiler engineering
item; deterministic replay (D22) covers it (same input sequence -> same event sequence ->
same byte-exact outputs). Community note: 4diac FORTE chose the opposite (runtime ECC
interpreter) and carries the heavier runtime for it — the compile-side route fits the
light-core direction (community items are model knowledge, not re-verified online).

## D26: v1 arithmetic semantics — wrap baseline, DIV-zero fault, trunc-toward-zero; policy layer reserved for v2 (2026-12-09)
**Status**: accepted (maintainer-ratified, adjudication R2 = A). Patches the v1 contract's
normative gap without touching opcode table or encoding; existing goldens unaffected
(no overflow / negative-division cases in g001/g002).
**Context**: the v1 contract ruled i32 registers and ARI(ADD/SUB/MUL/DIV) but never the
failure semantics. Three holes found: signed overflow is UB in C89 (cross-target golden
R-5 cannot reproduce); negative-division truncation direction is implementation-defined
in C89 (3.3.5; C99 fixed it to trunc-toward-zero — x86 vs ARM gcc may legally differ
today); DIV by zero is runtime-undefined (loader cannot pre-check).
**Ruling** (v1 baseline):
1. ADD/SUB/MUL: two's-complement wrap, defined bit-exact on every platform. C89
   implementation uses unsigned intermediate arithmetic (the standard UB-avoidance idiom).
2. DIV: truncation toward zero (the C99 rule; closes the C89 implementation-defined gap).
   INT_MIN / -1 wraps to INT_MIN (consistent with wrap semantics).
3. DIV by zero: defined fault — ctx error code ODI_BC_ERR_DIV_ZERO, VM enters halted.
**Policy layer is NOT in the v1 baseline and is not a global switch**: saturate /
checked-trap semantics arrive with v2 typed operations, encoded as ARI sub-selector
variants (0x10 checked / 0x20 saturate segments of the 256-value byte; 4/256 used today).
Precedents: overflow-check is per-application in CODESYS, saturation is per-datatype in
Simulink (domain-scoped, never global); LLVM IR encodes overflow policy per instruction
(nsw); Rust defines wrap in release and traps in debug. No mainstream project ships a
global saturate or global trap baseline — those are the un-trodden paths (B/C rejected).
**Why wrap for v1**: determinism is this architecture's first principle (R-5
cross-target golden, D22 deterministic replay, byte-exact goldens — all three stand on
it); wrap is the only zero-branch, bit-exact-deterministic option. Overflow signalling
is a v2 typed-op concern; interim mitigation is toolchain lint (static warnings), never
runtime branches.
**Impact**: contract §4 gains the arithmetic-semantics lines; machine-model.md syncs one
sentence; vm.c implementation note (unsigned intermediates); v2 issue register gains
"sub-op policy segments" + an overflow-wrap golden case. Community citations are model
knowledge except QP/C (in-repo first-hand); not re-verified online this session.

## D27: Time service — µs u32 core tick, wrap-safe compare, v1 watchdog; uptime is host-side u64 (2026-12-09)
**Status**: accepted (maintainer-ratified, adjudication R3 = A-prime). Ruled in the
pre-implementation window (RTE repo not yet wired, S-1): the last zero-cost moment to fix
the tick unit before the spec freezes into transcribed headers.
**Context**: D24's shim named plat_now/plat_tick but never ruled their semantics; D18's
TIMER opcodes need a defined time source for byte-exact cross-platform replay; the unit
is spec-level (it decides TIMER semantics reproducibility), so a later unit change means
a contract version change — the P3 CNC measurement/interpolation domain is a known
destination, making µs the supply-once choice.
**Ruling**:
1. **Core tick: µs, u32, monotonic, injected by the platform shim** (QP/C time-event
   pattern). Every platform shim must supply a µs monotonic clock (STM32 SysTick, Linux/
   Win/mac ns clocks — all stock). IEC millisecond-domain literals are compiler-converted
   (T#5s -> 5_000_000); zero runtime cost.
2. **Wrap-safe comparison is the algorithmic rule**: timer comparisons use
   `(i32)(now - start) >= dt` difference arithmetic — correct regardless of epoch
   wrap; correctness never bets on the 71-minute u32@µs window. The watchdog
   (seconds-scale) always fires long before epoch wrap matters.
3. **v1 watchdog**: single-pass timeout = halt + ctx error code ODI_BC_ERR_WATCHDOG.
   Watchdog is a simulator-and-steel shared need (a hung simulation is a real failure)
   and the commercial-PLC consensus fixture.
4. **Three kinds of time, three homes**: relative time (compare/timeout/timer) lives in
   the core as µs u32; absolute uptime (diagnostics, log timestamps, audit chain) is
   host-side u64@µs — native in Rust hosts, odi_u64 (two-u32 struct) where a C89 host
   needs it; wall-clock (human time) exists only in host personas (RTC/NTP) — the core
   never touches it.
**Rejected**: ms baseline + v2 unit extension — a known P3 destination makes the unit
upgrade a guaranteed contract-version change (paying re-work to save a compile-time
literal conversion); µs + u64 core epoch — soft-u64 comparisons cost 4-8x on MCUs
without 64-bit hardware, epoch over-supply (584,542 years vs minute-scale need).
**Community note**: FreeRTOS u32 tick + wrap-by-difference; Linux jiffies time_after
(u32) alongside ns ktime; Zephyr cycle/µs layering — u32 difference-compare is the RTOS
mainstay; µs units are the embedded high-precision convention. (Model knowledge except
QP/C in-repo; not re-verified online.)
**Impact**: contract gains the time-semantics note; source-layout sched.c gains the
watchdog line; D18 TIMER consumers get their reproducibility premise; P3 CNC gets µs
measurement resolution without a future unit re-ruling.

## D28: Signal concurrency discipline — one pass is one atomic observation window (2026-12-09)
**Status**: accepted (maintainer-ratified, adjudication R8 = A).
**Context**: the contract ruled "host-owned signal array" but never the concurrency
discipline. Three personas collide on it day one: the desktop simulator (UI thread
writes signals while the VM thread steps), the edge tier (L5 modbus writes during RT
scans), the MCU tier (ISR writes mid-main-loop). Undefined concurrency is UB in C and
breaks D22 deterministic replay (a mid-pass signal change makes same-input replay
non-reproducible).
**Ruling**: one pass is one atomic observation window. Host writes to the signal array
happen between passes (the host outer loop's load phase, M3); during a pass the array is
read-only to everyone but the VM, and the VM's own writes (SIG dir=1) publish at pass
end (copy-out by discipline). This is the scan-sampling semantics of a real PLC —
inputs are latched at the scan point; mid-scan knob turns land next pass. Concurrency
implementation is host-picked per persona: lock or double-buffer in the simulator,
double-buffer/barrier on the edge tier, ISR-marks-dirty-flag-then-main-loop-consumes
on bare metal. The core has zero mechanisms: no locks (freestanding, D24), no barriers
— the discipline is the spec line, not core code.
**Why A over B/C**: B (core mutex/barrier) breaks the freestanding core (an OS call,
D24 forbids), adds a GJB/deadlock review surface, has no mutex on bare metal, and the
lock-hold window is itself undefined semantics. C leaves simulator-day-one UB and the
D22 replay premise with a hole. A closes the replay premise in one spec line at zero
core mechanism — same shape as D26: patching the frozen surface's missing semantics,
not adding anything.
**Impact**: contract §4 gains the between-passes write discipline (atomic observation
window); machine-model §7 syncs; scan-barrier/config-barrier reference docs remain the
host-side implementation library (M2 deferred family). Deterministic replay now covers
the signal side; golden equivalence gains the premise it was silently assuming.

## D29: v2 opcode numbering — v1 frozen segment + version moat + 32-slot family segments (2026-12-09)
**Status**: accepted (maintainer-ratified, adjudication V1 = C with two amendments).
**Context**: v2 adds ~8-10 opcodes (D18/D19); numbering strategy decides
header/Rust-constant/golden alignment across three surfaces. Ruled now, ahead of the v2
design session, so that session fills slots instead of arguing numbering.
**Ruling**:
1. 0x01-0x07 stays the frozen v1 base segment — never renumbered (the golden byte
   streams and contract tables are consumers; frozen means frozen). Family annotation
   is added in the contract table (data-movement / arithmetic / control-flow /
   system), so family semantics are readable without moving numbers.
2. 0x08-0x0F is a permanent dead zone — the version moat: opcode high nibble 0x0
   identifies v1-era codes; 0x1+ identifies post-v2 codes. Loaders and debuggers can
   read the generation from the byte.
3. New families get 32-slot segments (maintainer amendment: doubled headroom):
   0x10-0x2F control flow (CALL/RET + stack frames), 0x30-0x4F timers, 0x50-0x6F
   counters/edges, 0x70-0x9F typed ops + constants (48 slots), 0xA0-0xCF un-zoned
   future (v3 IL carrier), 0xD0-0xEF escape-prefix candidate (sub-opcode prefix, wasm
   0xFC pattern — reserved in the map, never built until needed).
**Rejected**: A sequential continuation (0x08 upward) — reads as no family semantics
and forces a full renumber to segment later (the x86 lesson); B re-segmenting the v1
numbers — breaks frozen goldens and the freeze discipline (maintainer amendment
requested this; declined because the contract table, golden byte streams, and the
leg-3 grep ARE consumers — the freeze is the architecture's credibility anchor).
**Budget language changes**: R-1's "<= 8" is v1-only; v2+ budgets are per-segment
occupancy ("base 7/8, control-flow 2/32, timers 3/32..."). leg 3 counts by segment
regexes when v2 lands (same change that updates the budget numbers per the R-1 note).
**Community note**: Thumb-2 bit-field families, RISC-V pre-zoned opcode quadrants,
wasm segmented single-byte space with a 0xFC escape prefix, JVM topic-grouped table —
mature ISAs segment early with inter-family whitespace and never renumber; Lua's
per-version opcode reorders are the compatibility cautionary tale. (Model knowledge;
not re-verified online this session.)
**Impact**: contract §5 gains the numbering-strategy map; the v2 design session's
first agenda item becomes slot-filling; no current code surface changes (no
consumers yet beyond spec/golden — both frozen).

## D30: v1 opcodes renumbered by family segment (2026-12-09, supersedes D29's map)
**Status**: accepted (maintainer-ratified, overriding the freeze-argument on explicit
instruction). **Supersedes**: D29's "frozen v1 segment, never renumbered" clause (its
32-slot family-segment map is retained and extended).
**The correction**: D29 declined renumbering on the grounds that goldens are consumers
of the old numbers. That was overstated: the RTE repo is not wired (S-1), goldens do
not exist as artifacts yet — every current consumer is documentation (contract tables,
worked-example bytes, the leg-3 grep regex). With zero code/golden consumers and no
implementation ever shipped, the renumber cost is a pure docs sweep — and the
maintainer ruled the sunk cost irrelevant against a clean family-indexed map forever.
**Ruling**: all families, including the v1 seven, sit in their own 32-slot segments:
LOAD=0x10, SIG=0x11 (data movement 0x10-0x2F), ARI=0x30, CMP=0x31 (arithmetic
0x30-0x4F), JMP=0x50, JZ=0x51 (control flow 0x50-0x6F; v2 CALL/RET joins here),
HALT=0x70 (system 0x70-0x7F). `0x00-0x0F` is the permanent moat — reserved, never
used: high nibble `0x0` means reserved, every real opcode has high nibble `0x1`+.
v2+ segments unchanged from D29: timers 0x80-0x9F, counters/edges 0xA0-0xBF, typed
ops + constants 0xC0-0xDF, future/v3-IL 0xE0-0xEF, escape-prefix 0xF0-0xFF.
**Post-renumber discipline**: THIS map is now the freeze — first golden transcribed
against these numbers; from the moment S-1 wires and the first `.hex` is checked in,
this table is as unmovable as the old map was claimed to be. Numbers are
family-indexed and never move again.
**Impact**: contract §5/§6/§8 updated (tables, encoding rows, worked-example bytes);
reserved-line and leg-3 grep widened to the full-byte pattern (count remains 7 for v1,
one per occupied family slot); encoding.md pointer sentence de-numbered. The "8-opcode
budget" phrasing everywhere refers to the v1 SET SIZE (7), not a number range.

## D31: project.yaml v1 schema — the minimal five-field manifest, no platform dimension (2026-12-09)
**Status**: accepted (maintainer-ratified, adjudication V4 = A).
**Context**: the P1 exit requires "an engineer compiles ST from project.yaml", but the
fields were never ruled (F-4/D2 ruled only the shell: single file + includes hook). This
is the toolchain crate's first input; ruled now with the reference corpus in hand.
**Ruling**: five fields — `name` (IEC identifier, `/^[A-Za-z_][A-Za-z0-9_]*$/`,
consumer-side validated), `version` (semver), `opendiads_version` (toolchain constraint),
`target.runtime` (single value; the v1 domain has exactly one runtime id), `paths.*`
(four source dirs with the F-4 includes hook). NO platform field: the platform is a
property of the shim/deploy artifact, never of the source manifest — one program, one
image, five platforms is the D24 conclusion written into the file format. Evolution
path reserved: multi-profile needs (v2+, e.g. simulator-tier vs steel-tier resource
limits) add a `[profile]` section later (Cargo build-profile precedent), never a
platform field in the core.
**Why A over B/C**: B (platform-aware manifest) leaks the deployment dimension into
compile configuration — a platform-free image paired with platform-varying manifests
means one program described five times, breaking the tagline at the manifest layer,
and P1 has zero consumers for the platform matrix. C defers the toolchain's first
input to implementation week one. A matches the community shape: manifests describe
sources, not deployments (npm/pypi/IEC practice); target fields appear only where the
artifact varies with the target (Cargo triples, CODESYS devices) — ours does not.
The reference corpus's D114 ("Cargo model for IEC") and our F-4 independently arrived
at the same five-field shape; this ruling adds the D24 platform boundary to it.
**Impact**: compiler/README gains the schema row; the toolchain crate validates five
fields with five rules; contract untouched (yaml never enters the image).

## D32: Pass boundary semantics — entry restart, state retention, err latch (2026-12-10)
**Status**: accepted (maintainer-ratified, adjudication V8 = A).
**Context**: M3 ruled cyclicality is the host's outer loop (scan = one pass per tick), but the
pass boundary itself was never written down: when the outer loop calls the second pass,
pc sits at the last HALT, Z holds a stale CMP, `halted` is set, `err` may be latched —
which of these reset, which persist had no normative home. sched.c writes this loop in
week one after S-1; without a rule there is nothing to transcribe. This is the mirror
hole of D28 (D28 ruled in-pass atomicity, not inter-pass linkage).
**Ruling**: at the start of every pass the host resets `pc=0`, `Z=0`, `halted=0`. Registers
and the signal array persist across passes (re-initialisation is the program's own `LOAD`
prefix — the M3 convention made normative). `err` is a latch: once a fault (including the
D27 watchdog timeout) is written, the ctx executes no further pass; resuming execution
after a fault requires the host to re-load/re-arm the image — the cold-restart lifecycle
action, distinct from per-pass resets. Cross-pass register retention is golden-testable
(a multi-pass golden: run twice, assert registers survived and pc re-entered).
**Why A over B/C**: B (full re-init per pass, registers cleared) contradicts the M3 LOAD-prefix
convention, kills cross-pass accumulation patterns, and matches no community precedent —
no system full-clears per scan. C (persona's choice) forks behaviour across hosts on the
same .hex, breaking the one-program claim, and leaves nothing golden-testable (C0).
A is the IEC scan model verbatim: every scan re-executes from the program entry while
variables persist across scans (CODESYS/CODESYS-warm, wasm call-entry + persistent linear
memory, LinuxCNC servo thread + persistent HAL pins are the same shape).
**Impact**: contract §4 gains the pass-boundary paragraph; machine-model §2 and the
source-layout M3 note gain the reset table; golden-format gains the multi-pass witness
row (g003, with the first S-1 goldens); the watchdog linkage is now closed end-to-end
(timeout -> err latch -> host decision to reload).

## D33: Load integrity and the load API surface — checksum is a MUST, signal count is a parameter (2026-12-10)
**Status**: accepted (maintainer-ratified, adjudication V9 = A).
**Context**: two holes on the load boundary. (1) The header carries `code_sum` (FNV-1a 32,
contract SS3) but the SS6 loader MUST list (five rules) never says the loader verifies it --
a flipped byte would execute as-is. (2) Load rule 3 bounds-checks signal indices against
"signal count", but the image carries no signal table (D21/host-owned, SS4) -- the count
has no source. vm.c writes this function in week one after S-1; without a ruled signature
there is nothing to transcribe.
**Ruling**: the load boundary is six MUSTs. Rule 6: the loader recomputes FNV-1a 32 over the
code segment and REJECTS on mismatch (offset basis 2166136261, prime 16777619, per SS3).
The load API takes the count as a parameter:
`odi_vm_load(code, code_len, signal, signal_count)` -- the count comes from the host (V5:
the binding layer is where the number lives; deploy artifact says 64, the loader validates
SIG indices against 64). Watchdog budget and breakpoint table follow the same parameter
discipline (host-passed, never file-scope -- T-2). Load rejection leaves the ctx
un-entered into run state (the 0x81 zone's meaning, R5).
**Why A over B/C**: B (checksum optional per persona, count in a global) forks behaviour
across hosts on the same .hex and the global breaks D23 multi-instance. C (no checksum,
hardcoded 256) executes a corrupt image -- the worst field failure mode -- and kills the
V5 binding layer's declaration of its own signal count. Community rule: verify-then-execute
is universal (ELF/DWARF/PE loaders, wasm module validation before instantiation, PLC
project download CRC, OTA/IAP bootloader CRC gates).
**Impact**: contract SS6 gains rule 6 and the load API line; machine-model and source-layout
gain the signature; golden-format gains the bad-checksum negative row. Cost honestly stated:
one O(n) FNV-1a pass at load -- negligible at v1 image scale.

## D34: Debug protocol stack — DAP control plane (IDE tier), GDB-stub (MCU tier), observability ring as data plane (2026-12-10)
**Status**: accepted (maintainer-ratified, adjudication V10 = A).
**Context**: R4 ruled the core's four debug primitives (step, ctx read/write, pc-equality
breakpoint, pause flag) and parked the protocol at host-persona work, but the wire protocol
itself was never adjudicated. Candidates: DAP (VS Code/Theia standard), a bespoke JSON
protocol (the reference corpus's debug_* nine-command face), GDB RSP (embedded tradition).
The performance question dissolves at placement: a breakpoint is a pc comparison O(1) inside
the C89 core; the protocol process sleeps until a hit. The only real hazard is reading
variables mid-scan, which is a data-plane question, not a control-plane one.
**Ruling**: layered, per-tier wire protocols over the same four primitives -- the core stays
protocol-agnostic (primitives are C functions, not messages). IDE/desktop tier: DAP
(control plane) -- Theia's Debug API consumes DAP natively (the reference Studio's DAP
adapter over UDS is the in-repo precedent). MCU tier: GDB-stub over serial (the embedded
world's shape; cortex-debug wraps RSP into DAP anyway -- converging evidence). Data plane:
mid-scan variable reads go through the observability ring / host-side snapshot service,
NEVER through stop-read-resume -- DAP carries human-paced messages only (step, breakpoint
hits, pause/continue). DAP subset maps one-to-one: stepIn/next <-> step, scopes/variables
<-> ctx read, setVariable <-> ctx write, setBreakpoints <-> pc table (source line -> pc via
compiler debug info, the DWARF split), pause/continue <-> pause flag; stackTrace is a
constant one frame in v1. Watchpoints (DAP dataBreakpoint) wait for v2 typed ops -- the
protocol choice pre-pays both versions.
**Why A over B/C**: a bespoke JSON protocol forfeits the native Theia debug UI and eventually
needs a DAP facade anyway (two protocols built instead of one chosen); GDB RSP everywhere
gets no native Theia support and drags C-semantics onto a PLC variable model. The layered
shape is where the community converged: probe-rs speaks both DAP and RSP; cortex-debug is
RSP wrapped in DAP; wasm tooling picks per layer. The PLC world has no standard (CODESYS/TwinCAT
are proprietary) -- borrow the adjacent industry's standard answer.
**Impact**: source-layout R4 note gains the DAP<->primitive mapping table; the ring's role
as debug data plane is now ruled (control/data plane split); core and contract untouched.

## D35: Observability ring shape — single ring, single writer, sequence-numbered records, host-side snapshot (2026-12-10)
**Status**: accepted (maintainer-ratified, adjudication V11 = A).
**Context**: D34 ruled the ring is the debug data plane (mid-scan reads without stopping), but the
ring's own shape was never ruled. The reference corpus SS6.3 is the in-repo precedent: a
lock-free single-writer ring (Rust, UnsafeCell, RT-safe zero allocation) whose single consumer
is the Prometheus exporter -- de facto SPSC. The C89 core has no Vec, no atomics, no unsafe --
the shape must be re-expressed for C89.
**Ruling**: one ring, one writer. The C89 scan-loop side owns a fixed-size array of fixed-size
records, a wrap index, and a write count -- no locks, no atomics (C89), no heap on the RT path
(single-writer structure discipline replaces atomics; volatile hints keep the compiler from
eliding reads). Every record's first field is a monotonically increasing sequence number;
writers are O(1) unconditionally and never block on any reader. Readers live host-side (Rust
L5): snapshot into a caller-provided preallocated buffer, then discard any record whose
sequence shows a jump or discontinuity (the LTTng tear-discard rule). The D28 philosophy
extended: the writer owns the data, readers take snapshots.
**Why A over B/C**: per-consumer rings (B) multiply memory and write cost by consumer count and
reopen the D28 observation-window definition; a heap sidecar (C) puts malloc on the RT path
(whitepaper iron rule) and widens the GJB review surface. Community convergence: LTTng relay
channels and ETW are single-buffer multi-reader with snapshot reads; the per-reader ring is
the minority shape. Tear protection via sequence numbers is the LTTng-validated C89-friendly
translation of the Rust design's atomic guarantees.
**Impact**: observability-design SS6.3 gains the C89 translation note; the observability skill
gains the D35 reference line; ring tests are RTE-side (monotonicity + no-tear assertions),
not golden frames.

## D36: Debug mechanism face — fixed breakpoint table, flag-based polling, pass-boundary pause (2026-12-10)
**Status**: accepted (maintainer-ratified, adjudication V12 = A).
**Context**: R4 ruled the four primitives and D34 the wire protocols, but the in-core mechanism
was never ruled: how breakpoints are stored, what single-step maps to, what pause means, and
how the DAP side learns of a hit without callbacks (GJB 5369 forbids function pointers).
**Ruling**: breakpoints live in a fixed 8-slot u16 table inside `odi_vm_ctx` (host writes it,
step compares pc -- already the R4 shape; full table = explicit error, never silently ignored).
Single step IS `odi_vm_step` (one instruction); the run loop is host-side (call step until
pause/halt/fault). Pause is a ctx flag the host sets; a paused VM finishes the current pass
and stops at the pass boundary -- never mid-scan (tearing the D28 observation window is
forbidden). The DAP/host side learns of a breakpoint hit by polling the pause bit and pc at
human pace (~10Hz adapter loop) -- no callbacks, no blocking primitives, no function pointers.
The finite breakpoint count is the hardware-breakpoint norm (x86 debug registers: 4).
**Why A over B/C**: a hit-callback (B) is a direct GJB 5369 function-pointer violation with
heap on the RT path; INT3-style code patching (C) rewrites the code segment -- checksum
invalid (D33), flash may be read-only on MCUs, self-modifying code is a review hazard.
The VM world converges on flag+poll: JVM safepoints, Chrome inspector stepping, CODESYS
breakpoint-in-scan-cycle are the same shape; INT3 belongs to native-code debuggers.
**Impact**: source-layout R4 note gains the mechanism block (table capacity, pause semantics,
polling cadence); contract untouched (the debug face is not a frozen-surface item, SS9).

## D37: Variable monitoring and the IEC debug form — three-layer monitor face, host-side forcing, compiler symbol table as the single source (2026-12-10)
**Status**: accepted (maintainer-ratified, adjudication V13 = A).
**Context**: the IEC debug form was never ruled against our primitives. IEC 61131-3's debug
form (tooling-side, per IEC 61131-10): monitor mode (online reads at scan cadence without
stopping), forcing (pinning a variable to a value, overriding physical input), write
(online variable writes), breakpoints/single-step. IEC 61499's form: query services
(instance enumeration, parameter reads) and event counters as observability -- a read-shaped
protocol, not a breakpoint-shaped one. Every item maps onto an already-ruled mechanism.
**Ruling**: the monitor face is three layers, all host-side, core untouched. (1) Monitor
(IEC monitor mode): online reads ride the D35 ring + host snapshot service at scan cadence;
the compiler symbol table (variable -> register/signal, the DWARF split already ruled) is
the single source for variable access -- the IDE asks by name, the adapter translates to
index. (2) Forcing (IEC force): the host pins a signal to a value by writing the signal
array in the between-passes load phase (V5/D28 discipline) -- force wins over the physical
input, applied by the binding layer's load step; a per-signal force bit in the binding
layer is the same shape as the V5 binding itself. Force/write operations are audit-logged
(engineer accountability). (3) Breakpoints/single-step: D36's table mechanism, unchanged.
The 61499 query face (instance enumeration, event counters) is the v2 growth point --
D21's object tables plus D22-derived event counters; zero new design, the query face
grows out of already-ruled structures. v1 honest boundary: no in-program FORCE opcode
(forcing is a host discipline, never contract surface).
**Why A over B/C**: forcing in the core (B) breaks the monitoring-stays-host-side layering
and adds a FORCE opcode family to the frozen v1 face; monitor-only (C) amputates the
first-day tool (sensor troubleshooting) from the P1 exit's compile-run-debug triple.
Community shape: IEC 61131-10 defines exactly this form (online read/force/write);
CODESYS ships the full triple; 61499 standardises the query/counter face.
**Impact**: source-layout debug section gains the monitor-face block; observability skill
cross-referenced; audit face noted for force/write provenance; core and contract untouched.

## D38: Public C API face — one include header, ctx in bc.h, frozen layout with append-only ABI (2026-12-10)
**Status**: accepted (maintainer-ratified, adjudication V15 = A).
**Context**: two holes on the public API face. (1) `odi_vm_ctx`'s home header was never ruled:
machine-model SS2 lists the fields but no header owns the declaration -- types.h (T4: minimal
widths + odi_ts/odi_signal) and bc.h (T3: constants) both lack it, yet asm.c, vm.c, and the
FFI all include one header; wrong home = a three-side rewrite. (2) The ABI line was never
drawn: D34's ctx read/write primitives are direct field access, so the layout IS the ABI --
which fields are frozen, and what v2 additions do to it, was unwritten.
**Ruling**: the one-include-header rule wins: `opendiads_bc.h` (T3/R6/R7) owns the struct
declarations -- `odi_vm_ctx`, `odi_ts`, `odi_signal`, and the fixed-width set move there;
types.h dissolves into bc.h's minimal-width section (one header, no second include).
`odi_vm_ctx` is a frozen-layout struct: the field list (reg pointer, pc, flags/Z, err,
halted, breakpoint table, pause flag, signal pointer, code pointer, code_len, and the
D33 load parameters' homes) is the ABI the D34 primitives touch directly -- FFI reads
`ctx->pc` as an offset read. ABI evolution is append-only: new fields land at the tail
(v2 watchpoint table), never reordered or removed; any reorder or removal is a minted
decision plus a mirror-version bump. The compiler symbol table and debug info ride
beside, never inside, this struct.
**Why A over B/C**: putting the struct in types.h (B) breaks the single-header discipline
R6/R7 already ruled and leaves the FFI including two headers; making ctx opaque (C)
reverses D34's direct-field-access primitives into per-field getter/setter API bloat,
kills the MCU GDB-stub's read-ctx-as-memory property, and turns a snapshot memcpy into
per-field calls. Community convergence: QP/C's single umbrella header with public structs,
the Linux uapi append-only discipline, and sqlite3's documented struct fields are the
same shape; opaque handles belong to host-language-wrapper-first designs.
**Impact**: contract SS4 gains the ABI-line paragraph; source-layout SS2/SS3 rewritten (bc.h
owns structs; types.h content folded in); machine-model SS2 gains the home-header row.
asm.c, vm.c, and the FFI include exactly one header from the day they are written.

## D39: Simulator stack — native host persona (P1), Renode as the steel-tier CI backend (P2+), process models host-side (P2+); QEMU out of the mainline (2026-12-10)
**Status**: accepted (maintainer-ratified, adjudication V17 = A).
**Context**: the simulator question splits into two independent layers: instruction-level
emulation (QEMU/Renode-class) and PLC-level simulation (soft-PLC + process models). M4/D24
had already ruled the anchor: the simulator persona IS the same C89 core in a Rust host --
there is no firmware to boot (the .hex is our bytecode; the VM is portable C89), so the
QEMU question "which STM32 board do we boot" dissolves into "which persona do we host".
**Ruling**: three tiers. (1) P1 main face: the native host persona -- opendiads-sim runs
the same C89 core natively on Linux/macOS/Windows (the golden harness is its early form;
this alone satisfies the P1 exit). (2) P2+ steel-tier CI: Renode as a backend of
opendiads-sim -- the ports/<plat> shim builds (FreeRTOS/bare-metal/Linux personas, Renode
boots full Linux as verified) run under Renode in CI with no hardware: the R-5
cross-target goldens get automated. QEMU stays out of the mainline: Cortex-M board
support is a short fixed list (no F4/G4/H7), peripherals are weak where Renode is strong,
and we have no foreign firmware to run. (3) P2+ process models: host-side signal-level
math models (pump/conveyor/PID plant) injected into the signal array between passes --
consumers of the V5/V6 value plane; v1 tests control logic only, not plant physics.
Custom-PLC definition lands in already-ruled faces: architecture/resource/system tier =
a platform.yaml sibling of project.yaml (D31 family: cpu, memory, watchdog budget,
signal count -- profile-shaped), performance tier = Renode (rate-accurate) vs native
(faster-than-steel), peripherals = the V5 binding layer.
**Why A over B/C**: QEMU mainline (B) fails on the facts (missing STM32 boards, no
firmware of ours to boot); all-Renode (C) puts an external simulator dependency on the
P1 critical path where the native persona is already sufficient (and free -- the golden
harness IS its early form). Community convergence: CODESYS soft-PLC = same engine
different persona; Zephyr runs native_sim AND Renode side by side -- the same two-tier
split; Renode's repl/resc is the community-standard custom-platform definition.
**Impact**: architecture.md and roadmap gain the three-tier note; platform.yaml lands as
a backlog row (D31 sibling, custom-PLC architecture face); crates.md sim row annotated;
R-5 goldens acquire their CI automation path.

## D40: Configuration ergonomics — yaml single source of truth, UI as its projection editor, template library for out-of-box starts (2026-12-10)
**Status**: accepted (maintainer-ratified, adjudication V18 = A).
**Context**: text definitions (project.yaml, platform.yaml) are AI/CI/git-friendly but poor
for IDE-facing developers. The proposal on the table: presets/templates for out-of-box
starts and UI editing instead of hand-writing text. The one correction this ruling adds:
the UI must never become a second source of truth -- a UI-owned config store beside the
yaml files forks into two worlds that drift (the C4 lesson mirrored at the product face).
**Ruling**: single source, three faces. (1) Template layer: a templates/ library (an
STM32-PLC tier, a Linux-edge tier, a simulator-default tier...) -- the new-project wizard
copies a template into a runnable config; out-of-box is a copy, never a blank slate. The
zero-config tier is implicit: the P1 exit needs no platform.yaml at all (defaults live in
the personas; project.yaml's five fields are already minimal per D31). (2) Text layer:
project.yaml + platform.yaml are THE source (schema-validated); AI agents write them
directly, git diffs/reviews/CI checks ride the text. (3) UI layer: the Studio (Theia)
form editor reads a yaml, presents schema-generated forms (options = schema enums,
parameters = fields, docs = field descriptions), and writes the SAME yaml back. The
Theia bridge's file-level verbs (open_project/read_project_file/load_hmi_layout/
save_hmi_layout) are the existing groundwork. The form is generated from the schema,
never hand-laid-out -- a new field grows the form automatically.
**Why A over B/C**: a UI-owned store (B) creates dual sources that drift (C4's lesson);
pure-text-forever (C) waives the developer experience the Studio exists to provide.
Community convergence: STM32CubeMX (UI edits, .ioc text is the source), VS Code settings
(json + Settings UI on one file), PlatformIO (ini + form plugin), CODESYS device editors
(XML profile beneath) -- nobody lets the UI own the truth. **Impact**: studio README and
roadmap gain the projection note; backlog gains the template-library/form-editor row (P2
Studio batch); P1 stays CLI+text (the exit needs no UI).

## D41: RTE feature tiers — library-level trimming, persona service registry, platform.yaml tier declaration; no #ifdef in the core, no runtime dynamic loading (2026-12-10)
**Status**: accepted (maintainer-ratified, adjudication V19 = A).
**Context**: RTE must fit hardware from tens-of-KB MCUs (IO/PWM/485/PID tier) to
high-end (motion/interpolation/CAN/PROFINET/Ethernet). The mechanism question: trimming
features via what? The whitepaper already draws the shape: the 4.1 library-split table
(vm/fb/sched/map/hal/cnc/amw, each its own .a and header) plus "firmware teams link only
what they need; a small MCU does not link cnc", plus the A/B/C hardware classes.
**Ruling**: tiering is a LINKING decision plus a SERVICE-REGISTRY decision, never a
compile-time #ifdef in the core and never runtime dynamic loading. The VM core is always
full (8 opcodes, ~20 KB) -- what gets tiered is the world around it. (1) Library level:
the low tier links vm+sched+hal (the whitepaper's class B: VM + cycle scheduler + minimal
HAL); high tiers add cnc/amw/map/fb as needed. (2) Protocol level: CAN/PROFINET/Ethernet/
485 are L5 protocol crates/personas -- not linked = not present. (3) FB-service level: the
V6 service plane is a registry the persona declares (which service backends exist);
a program referencing an unregistered service is a load error (the D33 rejection shape).
The tier is DECLARED in platform.yaml (backlog L) and generates the CMake preset/link
list -- one text source, both the native persona (resource limits) and the build consume
it (the D40 single-source discipline applied to tiers). v2 note: opcode families are full
in the image; service backends are what gets tiered.
**Why A over B/C**: feature #ifdefs (B) are the Marlin lesson the CNC reference profile
carries (2000+ Configuration.h items, combinatorial explosion, a 2^n test matrix, GJB/
MISRA path explosion); runtime dlopen (C) does not exist on MCUs and violates the
no-heap/no-dynamic-linking iron rule. Community shapes: FreeRTOS trims by deleting source
files (library level), Zephyr's Kconfig is a compile-time config HEAD outside the core
sources (the declared-tier text face), LinuxCNC loads HAL components (independently
compiled units). The whitepaper's own table is the A shape natively.
**Impact**: architecture/source-layout gains the tiering note; backlog L row extended with
the tier face (library link list + service registry); v2 load-error semantics for
unregistered services noted in the V6 plane.

## D42: CNC G-code — the sixth frontend into the same pipeline; motion = the V6 service plane + the cnc library; never an interpreter in the RTE (2026-12-10)
**Status**: accepted (maintainer-ratified, adjudication V20 = A).
**Context**: how G-code enters the RTE. The facts: the contract v1 has no motion
semantics (8 opcodes, none motion); the whitepaper's library split already places CNC as
libopendiads_rte_cnc.a ("motion planner + axis group"), a high-tier link item (D41:
"a small MCU does not link cnc"); the CNC group is P3-deferred but the architecture face
should be pinned now.
**Ruling**: G-code is the sixth frontend (opendiads-gcode, D12 one-crate-per-language)
compiling into the same pipeline: bytecode + motion-FB service calls (CALL/RET already
reserved in the 0x50-0x6F segment, D30; the motion FB family joins the v2 backlog-H
list). The motion library is the V6 service plane's motion family: axis positions and
in-flight flags live in signal slots (value plane -- monitoring/binding/PID all free),
the interpolator and axis group live in the host backend (hard-real-time host thread at
10-20 kHz, outside the VM's pass cadence -- the D28 window bites naturally). Lookahead
is purely host-side. G-code lands with v2/P3 -- v1 has none (consistent with the P3
deferral). An interpreter inside the RTE (grbl-style, B) never happens: it would create
a second VM inside the runtime ("one program" broken) and forfeit the toolchain
infrastructure (diagnostics/goldens/DAP).
**Why A over B/C**: grbl/Marlin are single-purpose-machine shapes (interpreter and
interpolation fused, no PLC); LinuxCNC splits interpreter from motion core -- the
industry-consensus separation, and the reference design already compiles languages to IR
then motion calls (in-repo first-hand precedent). B duplicates the VM; C bypasses the
bytecode entirely (second execution model, goldens/DAP/diagnostics all forfeit).
**Impact**: cnc/architecture notes; backlog H gains the motion-FB family; the gcode
frontend was already in the crate map. v1 untouched.

## D43: Multi-language bridge — host-side registered function table, the external-function FB family; core zero participation; distribution = amw-zenoh signal bridge (2026-12-10)
**Status**: accepted (maintainer-ratified, adjudication V21 = A).
**Context**: future soft-PLC integration with C/C++/Python/JS/Lua/C# for UE-blueprint-
like graph logic and ROS-like distributed nodes (AI vision, perception, third-party
libraries). The C89 core can never host an interpreter (no heap, ~20 KB, GJB/MISRA face).
**Ruling**: the bridge shape is the third application of the TIMER precedent: an
external-function FB family (v2, CALL targets resolving into a host-registered function
table). State lives in signal slots; the service lives in the host process (Python/JS/
Lua/C# engines are interchangeable personas behind the same registered-function
protocol -- the D24 discipline applied to language engines). UE-blueprint graph logic =
the 61499 FB network editor (D21/D25 already the node-graph face, Studio-owned);
ROS-like distribution = amw-zenoh signal bridge (remote FB services as distributed
signals); AI vision/perception = a host process writing detection results into signal
slots (the V6 value plane consumed natively -- the program reads S[7] and reacts).
Honest boundary: external-function calls are slow-ring/event-ring only -- a µs-ms
host round-trip is forbidden inside the hard-real-time pass (the whitepaper's
hard-RT-tier discipline mirrored at the call level).
**Why A over B/C**: embedding an interpreter in the C89 core (B) violates the size/no-
heap iron rules outright; JIT-direct FFI (C) puts unprovable timing into the RT ring.
The registered-table shape is the four-way community convergence (ROS nodes, UE
blueprint's UFUNCTION registry, CODESYS external libraries, FORTE communication FBs) --
nobody puts the interpreter inside the real-time core.
**Impact**: backlog H gains the external-function family; architecture note; the
v2 CALL/RET face was already reserved (D30). v1 untouched.

## D44: Fusion integration architecture (remote cockpit class) — 61499 FB network + dual-plane zenoh bridge, registered-function engines, ring diag aggregation, deployment.yaml (2026-12-10)
**Status**: accepted (maintainer-ratified, adjudication V22 = A on all four items).
**Context**: the remote-cockpit scenario fuses IEC 61131-3/61499 logic (e-stop IO,
485, analog inputs), camera/WebRTC video streams, HMI, and Python/JS/Lua/C# nodes.
Four mechanism questions: cluster shape, communication, engine hosting, unified
diagnostics. The dora-rs profile (in-repo, 1035 lines) is the richest community
precedent; its own section 7 draws exactly this boundary: borrow the concepts, do not
import the dependency.
**Ruling** (four items, all A):
1. Cluster shape: two planes, no second orchestrator. In-application = the 61499 FB
   network (D21/D25 -- the node graph is native); cross-machine/cross-process = the
   amw-zenoh signal bridge (D43). No dora-style Coordinator/Daemon layer (Tokio
   async non-determinism conflicts with the hard-RT story; two new global components
   would be two new failure domains).
2. Communication: dual-plane by data class. Control signals (e-stop/pedals/wheel,
   i32 slots + FB events) ride the zenoh signal bridge; bulk media (video, perception
   tensors) ride the media plane (WebRTC / the MediaServo family project -- "real-time
   media" is its charter). Arrow IPC never enters the control bridge (an i32 slot
   does not need a columnar frame; the reverse would be over-engineering).
3. Engines: the D43 registered-function table stands (language engines as personas);
   node packaging = crates/processes. No OSGi-style dynamic bundle container (MCU
   reality, D41; version hell + GJB face). ModuKit (family plugin host) is the
   process-plugin shape reference.
4. Unified diagnostics: per-node production discipline stays local (the D35 ring per
   node -- writing never blocks); the unified face is a zenoh diagnostic topic that
   aggregates record streams (the dora logs-topic concept, borrowed). No global log
   lake (a central store is a new availability anti-pattern; RT nodes never write to
   it).
Plus: the deployment is declared in a deployment.yaml -- the third member of the yaml
family (project/platform/deployment: node topology + bridge endpoints + persona
declarations; the D40 single-source and projection disciplines apply wholesale).
E-stop safety chain: the physical e-stop is hard-wired (never through any bus --
factory iron rule); the soft e-stop rides the bridge as the highest-priority topic
(the D22 ordering key applies as-is).
**Why A across the board**: each item is the mechanical composition of already-ruled
faces (D21/D22/D25/D35/D41/D43, V5/V6); the dora profile's own assessment names the
concepts worth borrowing and the dependency not to import; AI-vision closure (camera ->
Python perception node -> detection results into signal slots -> ST reacts) chains
already-ruled faces end to end. **Impact**: architecture note; backlog H extended;
v1/P1 code remains zero (the architecture face is pinned now, the code is P3-class).
WebRTC/MediaServo integration is P3-class work alongside the CNC group.

## D45: Plugin hosting — layered reuse: RT zero-plugin stands; bridge protocol = the D43 function table (unreplaceable); host layer = scene-dependent (crate-direct or ModuKit as an optional persona) (2026-12-10)
**Status**: accepted (maintainer-ratified, adjudication V23 = A).
**Context**: does OpenDIADS depend on ModuKit (the family OSGi-style bundle host: in-process
cdylib + multi-process supervisor bundles, service registry, C-ABI-generated polyglot
bindings, script hosts Lua/QuickJS/WASM, multi-process UI composition, WebRTC) for its
plugin architecture, or build its own? The facts: the RT core is already ruled plugin-free
(D41 library tiers, D43 language engines as host personas); D44 ruled the fusion cluster
crate/process-shaped with no OSGi dynamic container.
**Ruling**: three layers, each with its own answer. (1) RT face: zero plugins, zero
dynamic loading -- already ruled, ModuKit irrelevant here. (2) Bridge protocol: the D43
registered-function table IS the protocol layer and never changes -- any host (ModuKit
included) sits behind it; a future container (celix, homegrown) replaces the host without
touching the protocol (the D24 persona discipline applied to plugin hosts). (3) Host
layer: scene-dependent. Simple scenes = crate-direct (each language engine wired by
mlua/napi/ctypes direct dependencies -- no container, YAGNI); cockpit-class scenes
(multi-process isolation + crash containment + multi-language bindings + script sandbox +
UI composition + WebRTC) = ModuKit as an OPTIONAL host persona, imported at P3-class
scene inception via the family-submodule discipline (R10 manual wiring, C2 gitlink pin).
The mainline (P1/P2) never links ModuKit; the family project's health never gates the
product line. ModuKit's own whitepaper positioning ("optional embed, not a do-it-all
engine") is the same philosophy. Honest boundary: ModuKit's platforms are linux-64/
win-64 -- macOS cockpit-class hosting needs its own evaluation (or the mac tier stays
simulator-only without cockpit UI composition).
**Why A over B/C**: full dependency (B) welds the family project's health, platform
coverage, and release cadence into the product mainline and forces containerization on
simple scenes; full self-build (C) rebuilds five hard problems (isolation, polyglot
binding generation, script sandbox, UI composition, WebRTC streaming) the family already
solved -- the reuse-first discipline exists to block exactly this.
**Impact**: architecture note; 3rdparty README row annotated (P3-class optional persona);
the D43/D44/D41 rulings untouched. P1/P2 code faces zero new dependency.

## D46: SDK face — dual-surface delivery: the C library (three CMake consumption modes) + the Rust crate family; VS Code/Theia extensions ride DAP/LSP standards; the version-alignment discipline (2026-12-10)
**Status**: accepted (maintainer-ratified, adjudication V24a = A).
**Context**: OpenDIADS will be consumed as an SDK by third-party projects (multi-node
development, joint debugging, 61499 online debugging, program push, remote start/stop,
VS Code debugging, polyglot calls) -- the ROS-shaped capability set without ROS ecosystem
membership. Nearly all faces are already-ruled composites: bc.h single header + bindgen
(T-1/T-2), the whitepaper 8.2 three CMake consumption modes (add_subdirectory /
find_package / FetchContent), the DAP debug stack (D34/D36/D37), deployment.yaml + the
zenoh bridge (D44), and the crate map's rte/sim/diag/runtime-client (V16).
**Ruling**: the SDK is dual-surface. The C surface: the RTE repo delivers as a CMake
library with the three native consumption modes (a firmware team find_package's it and
links). The Rust surface: the crate family ships on crates.io (semver discipline; the
nine-name allocation was ruled at R9 (D1 Addendum C)). The development surface: VS Code/Theia extensions
speak DAP/LSP standards -- VS Code's native debug protocol IS DAP, so SDK users connect
to the RTE debugger with zero extra protocol (the D34 bet pays out here). The joint-
debugging face: one deployment.yaml declares N nodes + bridge topology + per-node DAP
endpoints; runtime-client issues deploy/pause/resume/force (push/start-stop/force =
the D44 bridge + D37 monitor + D36 mechanism chained). Multi-language: one thin binding
layer per language (C and Rust native; Python/JS thin layers -- the zenoh delivery shape,
not a unified binding framework). The ONE new face this ruling adds: the version-alignment
discipline -- bc.h contract version x crate semver x image magic version align as a
rule (details land with the P2 release batch; the discipline is law now). **LANDED as D57**:
the three numbers evolve independently and the relationship is an executable declaration. SDK examples +
bindings are the main repo's first real C consumer -- the polyglot assembly layer lands
with them (V25/V26 note).
**Why A over A'/B/C**: full deferral (A') leaves the shape vacuum right where the
crates.io names must be allocated (D9) and gives SDK examples no reference; a ROS-style
distro (B) welds users into the ROS world (we interop with ROS2 over zenoh, we do not
join it) and double-stacks package managers against the ruled pixi track; a git-
submodule SDK (C) ships no version isolation (users ride HEAD). Community convergence:
zenoh's own delivery shape (crate + C/Python/JS layered bindings + standard protocol
interfaces) is the integrated-party shape; the whitepaper's three modes are the native
C-surface rule.
**Impact**: architecture + crates.md notes; backlog row for SDK examples + the version
matrix details (P2 release batch, same point as the assembly layer). P1/P2 mainline code
unchanged.

## D47: Adjudication-id registry for the 2026-12 sessions — M/R/V id table, collision resolution, and the two homeless normative values homed in the contract (2026-12-10)
**Status**: accepted (maintainer-ratified, expert-panel merge = A).
**Context**: the 4-lens expert panel found one systemic defect: the architecture-session item
ids (M1-M6, the debug/error-face R4/R5, the V-series) are cited as "ruled by" anchors in
the repo's own ruling pages but were never minted into any ledger, with a triple id
collision (governance-plan R4/R5 vs rte-phase1 R-4/R-5 vs session R4/R5). Separately, two
normative value sets have no contract home: the error-code zones live only in a design doc
(T-1 inverted: the copy exists, the authority does not), and the frozen ctx ABI field
list lives only in D38's body. Plus two facts in circulation are wrong: "6 IEC
compilers" (IEC 61131-3 defines five languages; the map is 5 IEC + G-code = 6 total) and
"five load rules" (contract §6 has had six since D33).
**Ruling**: three parts.
(1) The session-id registry: this entry is the canonical home for the 2026-12-09/10
architecture-session ids -- M1-M6 (module macro-adjudications), the session R4/R5
(debug/error faces -- referenced in prose as R4/R5, distinct from rte-phase1 R-4/R-5 and
governance-plan R4/R5), and the V-series (V1-V27 adjudications of this session, resolved
in this ledger's D-entries). Citation rule: bare M/R/V ids in own ruling pages are
provenance pointers to this entry; the DEEP anchor is the D-entry each resolved into.
(2) The error-code table enters the contract (§6, after the rules): 0x81-0x8F load
errors, one slot per §6 rule 1-6 (rule 6 = checksum mismatch, D33); 0xA1-0xAF runtime
faults: DIV_ZERO (D26), WATCHDOG (D27), unknown-opcode. Numeric note (honest): these
values sit numerically inside D30's v2 opcode segments -- the separation is C-type-level
(distinct enums, distinct operands), not numeric; the "never confusable" claim is
type-system-delivered.
(3) The ctx ABI field list enters the contract (§4 table rows): err, halted, the D36
breakpoint table, and the pause flag join the existing rows -- the frozen append-only
ABI's enumeration now lives where the contract owns every normative value.
**Why A**: the panel's HIGH findings were all one disease -- unminted ids and homeless
values; the registry + contract homing cures the class, mechanical fixes cure the
symptoms, and the doc-reconciliation gate leg vaccinates against recurrence (T-1's
failure mode caught live twice this session).
**Impact**: contract §4/§6 gain the tables; ~25 mechanical sites fixed; 23 ported files
gain provenance headers; check.sh gains the doc-reconciliation leg (red/green observed);
rte-plan gains the g003 and bad-checksum golden task rows.

## D48: Studio IDE form — Theia shell, staged disclosure, dual rendering; P1 zero-IDE holds (2026-12-10)
**Status**: accepted (maintainer-ratified, adjudication V30 = A).
**Context**: the IDE face needed its full ruling: stack (Theia vs VS Code extension vs
self-built), feature set (editing/LSP/debug/monitor/HMI/project tree), form (desktop vs
browser), scenario mapping. The facts: D119 froze the IDE route for CLI-first; the donor's
theia-architecture doc walks a napi-rs bridge to implementation depth (34 verbs, DAP over
UDS, dual rendering); gap-analysis shows the editing core already at commercial grade
while the engineering faces (project tree/online debug/export) are the real gaps.
**Ruling**: Theia shell + staged disclosure + dual rendering. Stack: Theia (Electron +
Browser dual modes) + React Flow (LD canvas, donor-validated) + GLSP (graphical editing,
in-family precedent); the napi-rs bridge shape from the reference is the bridge blueprint.
Feature staging: P2 = shell + ST text + thin LSP (F-5) + DAP debug (D34 mapping); P3 =
LD/FBD/SFC graphical editing (the donor's editing core carries over) + HMI designer
(OmniLet family) + monitor face (D37) + deployment projection (D40). Form: desktop +
browser dual (Theia native); the browser mode is the remote-cockpit UI carrier (D44
WebRTC video + HMI panels). P1 stays zero-IDE (CLI-first per D119 holds -- the IDE never
enters the critical path). The feature stack's seven layers (edit/semantic/debug/monitor/
project-tree/HMI/deploy panel) are each already ruled -- this ruling is their shell
homing, not a new design.
**Why A over B/C**: a pure VS Code extension cannot host the HMI/SCADA full-screen face
or the cockpit scenario, and would redo the napi-rs bridge depth the donor already walked;
a self-built shell rebuilds editor/debug-UI/plugin-system -- three heavy engineering
problems the family solved by choosing Theia. Domain-IDE convergence: CODESYS self-build
(full stack), 4diac = Eclipse shell + domain editors, Theia ecosystem = the standard
domain-IDE shell (Rodin/Gitpod/Arduino Pro).
**Impact**: studio README unfreezes with revival conditions (this ruling); backlog Studio
row updates; D119's CLI-first spirit preserved (P1 zero IDE code). Costs honestly: Electron
~300 MB desktop weight (browser mode mitigates), GLSP learning curve, all IDE code is P2+.

## D49: Process-simulation depth tiers — signal, motion, physical/visual; the physical tier's default carrier is the VisiaEngine family route (Rust+wgpu dual-end), Gazebo an optional external, the preset model library is data (2026-12-10)
**Status**: accepted (maintainer-ratified, adjudication V32 = A-double-prime after two
user-driven corrections).
**Context**: the cockpit/production-line simulation question extended D39's tier-3
(process models) into Gazebo-class territory: a model library (motors, lead screws,
electric cylinders, gantries, open-chain robot arms, conveyors), a simulated production
site, PLC/soft-PLC/edge co-simulation. The user challenged the first instinct twice,
both verified: Gazebo is not cross-platform (Windows experimental, headless-only, no
binaries -- web-verified) and is not trimmable for second development (ROS-ecosystem
welded). The user's third proposal is the family project VisiaEngine (.refinfo family,
continuously polished): Rust kernel + wgpu rendering with Vulkan/Metal/DX12/WebGPU
backends AND GL/WebGL2 fallback AND a delivered wasm binding (43-entry web example
wall), C ABI 49 entry points, 7.25 MB native startup, 199 SDD clauses green -- dual-end
coverage (desktop native high performance + browser via wasm) in one codebase.
**Ruling**: three depth tiers, each with its own tool (the D34 "protocol is clothes"
discipline, third application). (1) Signal tier (D39 tier-3, P2): host-side
transfer-function models injected into the signal array between passes -- the 80%
engineering case (PID tuning, interlock tests). (2) Motion tier (P3, rides D42's cnc
library): motor/screw/cylinder dynamics + multi-axis linkage as the interpolator's
simulacrum twin. (3) Physical/visual tier (P3+, on demand): the DEFAULT carrier is the
VisiaEngine family route -- Rust+wgpu dual-end (desktop native + browser wasm),
integrated as an opendiads-sim crate consumer via the family discipline (R10 gitlink,
mainline never keyed to family health -- the D45 pattern applied to the 3D base); the
preset model library (motors/screws/cylinders/gantries/arms/conveyors) is DATA not
engine: glTF assets + parameterized kinematics models bound to signal slots (yaml
definitions, the D40 single-source discipline; assets are AI-generatable and
format-portable -- glTF never locks the stack). Three.js is the browser-light fallback
for Studio-embedded panels if the wasm tier proves heavy at integration time (single
stack is the default; a second 3D stack is a re-ruling, not a drift). Gazebo is an
OPTIONAL external for deep robotics simulation (contact dynamics, offline
programming) -- connected through the same signal bridge (V5/V6 value plane) + zenoh
when that niche fires; never in the default dependency tree. Production-site
simulation (the full scene) = all three tiers composed under one deployment.yaml
declaration.
**Why A'' over A'/B**: Three.js single-stack (A') wins on ecosystem depth and AI
corpus richness but caps at the browser (no native desktop tier), drags a JS toolchain
into a Rust workspace, and forfeits the family polish dividend; Gazebo (B) is
platform-dead (the user's verified challenges) and ecosystem-welded. The dual-end
coverage + performance ceiling + family sovereignty + stack isomorphism (Rust/wgpu/pixi
identical to the main workspace) are four independent arguments for the family route;
the only hard Three.js argument (asset ecosystem) does not lock anything -- glTF
assets are stack-portable.
**Impact**: architecture note; backlog L/M rows note the carrier; crates.md sim row
annotated; P3+ timing unchanged (on-demand face).

## D50: Log analysis face — own format as the source of truth, MCAP as export interchange, self-built analysis UI, PlotJuggler/Foxglove Desktop optional externals; immune to the closed-source turn (2026-12-10)
**Status**: accepted (maintainer-ratified, adjudication V33 = A-prime after three user
corrections).
**Context**: the backlog-K unlock ("when a Foxglove-need consumer exists") fired with this
question. Three user corrections, all verified: (1) Foxglove went closed-source (2024-03,
the 2.0 turn -- the open-source edition discontinued; @foxglove/studio-base embedding
route is dead code), (2) our ring records are not MCAP-isomorphic (fixed-length seq
records vs schema-ified messages -- a conversion layer is mandatory), (3) MCU diag dumps
are neither DDS nor MCAP (bare-metal has no filesystem). The user's fork-the-last-open-
version amendment was evaluated and folded: the v1 codebase is a dead branch (no
upstream) whose panel components are deeply coupled to its internal abstractions --
whole-base fork is a maintenance debt exceeding the dividend; reference-corpus use plus
per-leaf-component extraction (if a specific panel proves expensive to self-build) is
the cost/risk-optimal cut.
**Ruling**: three layers. (1) The own format is the source of truth: the D35 ring dump
(its .odiag serialized form) is what the analysis face reads natively -- zero conversion,
fastest path, and the only form the MCU tier can produce anyway. (2) Export
interchange, not runtime: the diag crate converts ring dumps / serial streams to MCAP
(once a consumer wants Foxglove/PlotJuggler) and CSV -- MCAP is an EXIT, never the
runtime format; ecosystem compatibility without ecosystem dependency (the closed-source
turn cannot hurt us). (3) Analysis UI is self-built in the Studio: React + lightweight
libraries (uPlot-class charts, a self-built timeline/replay control, Web-standard video
decoding MSE/WebCodecs) -- the V31 "framework + AI-built domain layer" ruling's fourth
application; PLC-specific views (ladder-state timelines, signal-vs-scan overlays) are
ours alone anyway. PlotJuggler and Foxglove Desktop read exported MCAP as optional
externals. Video frames ride the D44 media plane into MCAP schema-ified messages on
export. Large-file streaming performance is designed into the converter (chunked lazy
reads) -- honest one-batch engineering at P2+.
**Why A'**: closing the closed-source risk (self-built UI + MCAP-as-export), the own
format as truth (MCU-native, faster, no dependency), and the AI-strong-zone argument
(chart components are patterned React code -- a fork of dead code is AI-negative
baggage). **Impact**: backlog K row updated (the container choice resolves to MCAP-as-
export with the own format as truth); diag crate's face widens (production drain +
consumer analysis/converter); crates.md note; P1 code unchanged.

## D51: Phase discipline — four gates unchanged, batches inside each gate (gate+batch two levels); P0-P5 batch map; per-batch acceptance commands (2026-12-10)
**Status**: accepted (maintainer-ratified, adjudication V36 = A).
**Context**: the session minted D24-D50 and several faces' natural phases strain the P2/P3
bags (Studio, sim tiers, log analysis, CNC, fusion all P2+/P3). The question: re-divide
into more gates, or keep four and layer.
**Ruling**: four gates stay (P0-P3 narrative is referenced in 40+ docs; re-dividing is a
repo-wide rewrite for bag-comfort only). Each gate gains a BATCH list -- a batch is a
small milestone with its own acceptance commands (C0 at batch granularity), and the
session-scheduling unit post-S-1. P0 batches (0-5): S-1 wiring; header transcription
(T3/T4 per the CURRENT spec incl. D26-D38 patches + D47 tables); VM/sched/hal (D32/D33/
D36 semantics); assembler + four goldens (g001/g002/g003 multi-pass + the checksum
negative); three-part gate + CMake; compliance probe page. P1 batches = the V27 DAG.
P2 batches pre-staged (five, each with minted ammunition): FFI three layers; LSP+SDK
face; Renode CI cross-target; log-analysis face; Studio shell. P3 batches split at
opening time (61499/CNC/fusion/physical-sim/compliance -- P3a/P3b ruled then, not now).
The backlog Phase column (V27) is the batch ledger's embryo -- batches upgrade those
rows into scheduled units, not a new document face.
**Why A over B/C**: six-gate re-division (B) buys only bag-comfort at a 40+-doc rewrite
cost and has no community precedent; no batching (C) leaves 27 minted rulings without
phase homes and half-finishes the V27 batch discipline. Gate+batch is the Zephyr-LTS/
ROS2-distro shape (release gates + feature lists inside).
**Impact**: roadmap §7 gains the batch sections; backlog rows stay as the batch
ledger; the P0 batch map is the first post-S-1 session's execution chart.

## D52: Plan-fabric repair — FFI phase homing, the P1 exit completion, the compiler-track P2 batch, the S-1 idle track, the compliance decision point, the ODI_BC_OP_ identifier home (2026-12-10)
**Status**: accepted (maintainer-ratified, 5-lens panel merge = A).
**Context**: the plan panel (correctness/risk/completeness/honesty/community) found the batch
table healthy but the fabric around it failing its own C0 standard: the FFI three layers
double-booked P1/P2 across four texts, the P0 leg-3 gate command red-as-written against the
current spec, the P1 exit unproducible from its own DAG, the compiler track D9 promised for
Phase 2 without a batch, three repo-role crates never scheduled, the version/release batch
never enumerated, and the S-1 single point carrying 100% of product code with its idle-time
cost never priced.
**Ruling** (six parts):
1. **FFI homing**: the T-2 three layers (opendiads-bytecode / rte-sys / rte) are P1 content --
the P1 exit cannot run the sim or the DAP adapter without them. The P2 texts (roadmap
P2 section, D51's P2 batch #1, rte-plan's deferred table) are corrected to read "P1
completes the layers; P2's first batch is their hardening + cross-check vs the
reference repo (F-2) + bindgen idempotence (D38 acceptance)".
2. **P1 exit completion**: the DAG gains the missing nodes -- a CLI crate
(`opendiads-cli`, the build/run/deploy verbs' host; name rides the crate map's next
update), the ports/linux shim node (D24 -- the Linux controller deploy needs it), and
the deploy leg is honestly marked HUMAN-IN-THE-LOOP (hardware availability is an
assumption; the exit block's placeholder verb becomes `opendiads deploy` with the
hardware-provisioning caveat written beside it). The sim's exit-block wording drops the
"golden-harness form" stale phrase (the P1-exit form is the sim host crates).
3. **Compiler track P2 batch**: D9's Phase-2 promise gets its batch -- the P2 batch list
gains "compiler track (LD/FBD/SFC via IL linearisation + the IL crate's P1-membership
recorded: ST lowers through IL, D15)" as a sixth pre-staged batch.
4. **S-1 idle track opened**: while S-1 pends, unblocked work IS licensed -- the ST
compiler's header-free front end (lexer/parser/AST/type-check), the project.yaml
validator (D31 five rules -- needs no header), CLI scaffolding, and a spec-derived
stub-header track for opendiads-bytecode/bindgen that is diffed against the real header at
wiring time in one command (the T-3 anti-mirror ruling stays intact: the stub is a
transcription artifact, never a second normative source). The idle cost the risk lens
priced is now priced in the plan.
5. **Compliance decision point**: the licence-or-abandon adjudication gets a home --
the P2 OPENING batch carries it (not P3: the split P3a/P3b depends on its answer; the
consequence analysis of the abandon branch is written then).
6. **Identifier home**: the contract's opcode table gains the C identifier form --
`ODI_BC_OP_LOAD`, `ODI_BC_OP_SIG`, ... (7 rows, matching the ODI_BC_ERR_* pattern
already homed) -- so the gate greps and the header transcription both have their anchor;
leg-3's regex is rescoped to the opcode table section (the D47 error rows are no longer
miscounted).
**Why A**: every blocking finding (FFI double-booking, the red command, the unproducible
exit) is a pre-S-1 fix; the idle track converts the single point's dead time into the
only capacity available during the block.
**Naming amendment (V38, 2026-12-10)**: the constants crate is renamed
`opendiads-bc` -> `opendiads-bytecode` -- zero code consumers (the pre-land window D30
named), pure-documentation sweep, done in the same change. The C header (`opendiads_bc.h`)
and the identifier family (`ODI_BC_*`) are frozen internals and stay; the crate is the
one name facing crates.io, and it self-documents there (bytecode is searchable, bc is not).
**Impact**: contract opcode table gains the identifier column; roadmap DAG/batch tables
gain the nodes above; rte-plan leg-3 rescoped; risk table gains the AI-builder row;
~20 mechanical sites; the P2 batch list becomes six.

## D53: RTE subrepo first push — six-file minimal compliance skeleton, permissive license, push != wiring two actions, ports scaffold (2026-12-10)
**Status**: accepted (maintainer-ratified, adjudication V40 = A+A1).
**Context**: what the S-1 first push actually carries was never ruled (the RTE remote has
zero refs). The reference is qpc (in-repo first-hand: GPL-3.0-or-commercial dual license,
16-port layer, umbrella-header family, per-platform examples, CMake top) -- the mature
open-source C-library distribution shape. The user's boundary: adding the submodule is a
SEPARATE ruling, never automatic.
**Ruling**: the first push is a MINIMAL COMPLIANCE SKELETON, not the P0 deliverable:
six files -- README.md (positioning + link back to the main repo's docs + quick start),
LICENSE (permissive single-track: MIT or Apache-2.0 -- the industrial integrated-library
positioning, D46's C face is exactly "link into commercial firmware", and GPL would
deter that adopter; the family convention is permissive), .gitignore, SECURITY.md (the
qpc shape -- a disclosure channel), CMakeLists.txt (the R-9 shape as a stub), and a
docs/ pointer note (content lives in the main repo -- the single-source discipline).
Push != wiring: the first push (this skeleton) and `git submodule add` are TWO separate
maintainer actions; the main repo references NO subrepo path before the gitlink exists;
the wiring itself is its own adjudication per the user's standing rule. The ports/ tree
gets a directory scaffold at push time (five platform dirs + README placeholders --
qpc's 16-port layer is the shape; the shim code is P1+ per D24). The six files are
PREPARED in the main repo (under docs/plans/rte-phase1/ as attachments) by the AI session;
the maintainer copies and pushes -- the agent still never touches subrepo git. The
per-batch cadence after the push: each P0 batch lands as its own commit in the subrepo
(the git history mirrors the batch table).
**Why A+A1**: the full-P0-at-push option (B) turns S-1 from a ten-minute maintainer
action into an engineering event with dangling local code; the empty-repo option (C)
wastes the first post-S-1 session on repo chores. The qpc shape is copied in form, not
in scale (20 years vs P0). The permissive license is self-consistent with the ruled
SDK positioning; the dual-track qpc shape presumes a commercial rail this project has
no plan for.
**Impact**: rte-plan P0-0 gains the six-file manifest; the S-1 idle track gains the
file-preparation task (the first concrete idle-track output); the subrepo's own README
links back to this repo's contract and docs.

## D54: P1 batch split + the acceptance-repair batch — ten batches, executable per-batch legs, three missing DAG nodes (2026-12-10)
**Status**: accepted (maintainer-ratified; the user ruled "fix the batch" after a four-lens
expert panel review of the P1 plan).
**Context**: P1 was the only phase with prose and a DAG but no batch table, and it is the
largest block (nine crates + the ST compiler + the CLI + the deploy leg). A first draft
split it and then a four-lens panel (correctness / evidence / ABI / gate-discipline) found
the split *unexecutable*: ten rows but the text said nine; the only row with a literal
command (P1-0) red on a PATH detail its own footnote named; no row's acceptance registered
anywhere in the 16-leg gate; the exit block un-runnable (`opendiads` does not exist,
`./opendiads.sh build` exits 127); and two rows (P1-3, P1-6) whose acceptance depended on
prerequisites no row builds -- the linked C89 library and the D35 ring.
**Ruling**: P1 is TEN batches, P1-0 .. P1-9. P1-0 (the bindgen FFI toolchain) is landed;
P1-1..P1-9 are open. Every batch carries exactly one acceptance that is a registered gate
leg (`scripts/batch/p1-<n>.sh` + a `check.sh` entry) with a named sabotage that reddens it.
Three DAG nodes are added that the draft assumed into existence: (1) the C89 static library
compile-and-link into the Rust build, owned by P1-2 (bindings alone do not link -- bindgen
emits no library); (2) the D35 ring in the C89 core, owned by P1-6 (it exists nowhere today:
`grep -c ring src/*.c` is 0/0/0); (3) the `opendiads run` verb, whose producer falls in the
seam between the draft's P1-6 ("run-equivalent") and P1-7 ("build only") -- P1-7 is widened
to emit AND run. Two hardware rows are split into a gate-able half and a human-in-the-loop
half (P1-8/P1-9), because a hardware predicate cannot be observed red-then-green.
**Toolchain bindings the split depends on, measured not assumed**: bindgen must be 0.73.2+
(`--formatter=none`) because 0.69.5 emits `extern "C" {}` which edition 2024 rejects with 9
errors (`extern blocks must be unsafe`); 0.73.2 emits `unsafe extern "C" {}` and compiles
clean, with a module-level `#![allow(non_camel_case_types, non_snake_case,
non_upper_case_globals)]` for the C-derived identifiers. The byte count is NOT an invariant
(6972 formatted vs 5165 raw) -- idempotence is, and only with `--formatter=none` pinned.
`deny.toml` + the cargo-deny leg land with P1-2, the first crate with a real dependency
graph (D16's trigger, finally firing). `Cargo.lock` is committed from P1-1 onward.
**Why not defer the repair to batch time**: D51's whole point is that a batch is a milestone
with its own acceptance; a table whose acceptances are prose re-invents the improvisation
D51 exists to prevent. The repair is small (one plan section, one gate-leg family, three
added DAG nodes) and it is cheapest now, before the first crate exists.
**Impact**: roadmap P1 section rewritten; D47's registry gains the V42 -> D54 mapping in
spirit -- V42 was cited before it was minted, which is the exact dangling-id class D47 kills;
this entry is its anchor. The rte-phase1 deferred table's stale "Rust emitter: no consumer
until Phase 2" line is corrected in the same pass (it contradicted P1-1).

## D55: Compliance stance — no conformance claim, but a machine-checked subset (2026-12-10)
**Status**: accepted (maintainer-ratified, adjudication V43 = A+C).
**Context**: the whitepaper names GJB 5369-2005 and MISRA C:2004 as target standards, but
the P0 feasibility probe recorded a NEGATIVE result: cppcheck 1.90 has no MISRA rule set,
gcov gives line coverage only (no MC/DC), and the commercial toolchains that could produce a
verdict are not licensed here. The whitepaper itself marks the C89 basis of GJB 5369 as
UNCERTAIN -- read from a secondary explanation, never the standard text. So the project was
pointing at a standard it had not verified, with no instrument to verify it.
**Ruling**: two parts, both required, and neither substitutes for the other.
(1) **No conformance claim.** OpenDIADS does not claim MISRA C:2004 or GJB 5369 conformance
and will not imply it. NOTICE and the present-state docs say so explicitly. The whitepaper's
target-standard paragraph stands as a POSITIONING statement, with the UNCERTAIN marker kept.
(2) **A machine-checked subset.** The GJB constraints that are structurally checkable are
pinned as gate legs (`scripts/gate-gjb-subset.sh`, leg `gjb-subset`): no allocator in the
core, no function-pointer dispatch table, the step does not recurse, every core translation
unit is strict-C89 clean, no `//` comments, and the fixed-width assertions are present. Each
rule carries a named sabotage that reddens it, and all six were observed red before trust.
**Why A+C, not B (buy a tool)**: purchasing an LDRA/Polyspace-class tool is the maintainer's
decision, not an agent's, and it must not be made before the standard's C89 basis is confirmed
against the actual text -- otherwise the money buys conformance to a standard we mis-identified.
**Why not A alone**: the subset rules cost almost nothing and they are the difference between
"the code happens to satisfy GJB today" and "the code cannot silently stop satisfying it".
That is a quality property independent of any compliance claim, which is why it survives even
if the compliance question is later reopened.
**Impact**: `docs/compliance-probe.md` gains the stance section; the roadmap's P3 compliance
batch is rewritten from "the compliance gate" to "the subset gate, already landed"; NOTICE
gains the explicit non-claim sentence. P3 splits into four tracks, not five.

## D56: P2 cross-check — a second VM in Rust, not a third-party comparison (2026-12-10)
**Status**: accepted (maintainer-ratified, adjudication V44 = A).
**Context**: F-2 ruled "Phase 2 cross-check runs against the reference repo in place", and
the P2 exit predicate reads "the same `.hex` produces identical output from two independent
implementations". Auditing the reference corpus showed the predicate cannot be met that way:
`.refinfo/openplc-runtime` has no bytecode image (its core/src contains no bytecode format),
it compiles ST to C++ through matiec and native-builds the result, and its "opcode" hits are
PLC state-machine and debug-protocol constants, not VM instructions. There is no artifact two
systems could share.
**Ruling**: the cross-check is between OUR two implementations, not against a third party.
A pure-Rust interpreter lives in `opendiads-sim` and executes the same `.hex` as the C89 core;
the P2 acceptance drives both over every golden and asserts they agree field by field (pc,
the 16 registers, the zero flag, error latch, and every signal slot) at every step boundary
and at halt. The Rust side is deliberately unconstrained by GJB (it may allocate, recurse and
use generic collections) because its job is to be an INDEPENDENT reading of the contract, not
a second compliance subject.
**Why A over B/C**: B (semantic comparison against OpenPLC) compares two different language
subsets through two different compilers, so a difference proves nothing about our correctness
and a match proves less. C (raw FFI vs safe wrapper) is not a cross-check at all: both paths
call the same C functions, which is exactly the false-comfort shape this repository keeps
finding. A is the only option where a difference indicates a real defect on one side.
**Why this is a NEW batch, not part of the pre-staged seven**: the pre-staged list assumed a
reference implementation existed to compare against. It does not, so the work the assumption
hid has to be scheduled. It is added as P2-1 (the first P2 batch), and the pre-staged FFI
hardening remains P2-2.
**Impact**: `docs/modules/runtime/source-layout.md` gains the second-implementation note; the
roadmap's P2 list gains P2-1 with its acceptance; F-2's ruling text is annotated (the ruling
stands -- no reference code is ported in -- but the comparison target is corrected).

## D57: Version discipline — three numbers, independent evolution, one executable declaration (2026-12-11)
**Status**: accepted (maintainer-ratified, adjudication V45 = A, walked under the
adjudication-walkthrough protocol).
**Context**: D46 ruled that "bc.h contract version x crate semver x image magic version align
as a rule (details land with the P2 release batch)". The P2 release batch is now open and the
details were never written, so the law had no content. A census of the release surface found:
eight crates all inheriting a single workspace `0.1.0`; no `repository`/`readme`/`keywords`/
`categories` on any of them; no `publish` field anywhere; every path dependency carrying
`path` WITHOUT `version` (which `cargo publish` refuses); no CHANGELOG; zero git tags; and on
the RTE side only the image-format byte `ODI_BC_VERSION 0x01`, no package version at all.

**Ruling**: the three numbers are INDEPENDENT and each moves for its own reason.
- **Image format** (`ODI_BC_VERSION`, a byte inside every `.hex`) changes when the byte
  layout or machine semantics change (D26 arithmetic, D32 boundary, a new opcode).
- **Crate semver** follows ordinary Rust API rules and knows nothing about the format.
- **Contract document** version tracks the spec's own evolution (D20 already fixed that the
  IL subset rides contract v3).

What "alignment" means concretely: every build DECLARES which image versions it reads, and
that declaration is data, not prose. `opendiads-bytecode::SUPPORTED_IMAGE_VERSIONS` is the
single source; every loader consults it (the parser and the reference interpreter both do);
a test pins it non-empty, ascending, duplicate-free and containing the contract's own
version; and an unlisted version must be refused by the parser, which is asserted.
Adding a format version is therefore one slice extension, never a major crate bump.

**Why A over B/C/D**: B (major crate == format) makes a Rust API change look like a format
change, and cannot express a build that reads TWO versions during a transition. C (format
in the minor) overloads semver's "backward-compatible addition" meaning. D (all three equal)
welds three differently-paced facts to one number, and contract v3 is already ruled to come
(D20), so D guarantees a future forced renumber of all eight crates. The one honest weakness
of A is that a consumer cannot infer compatibility from the version number alone and must
read the declaration; that is answered by the declaration being machine-checked, where B/C/D
offer a human-readable number with no check behind it.
**Community evidence (caliber stated)**: QP/C keeps TWO numbers alive for two decades -- the
package version 8.1.7 and `QP_API_VERSION` as a compatibility-layer generation, with
`#if (QP_API_VERSION < 816)` conditionals in the shipped header (in-repo first-hand:
`.refinfo/qpc/include/qpc.h:40-67`, `qpc_8.1.7.sha256`). iceoryx2 pins path dependencies with
`version` AND `path` together (in-repo first-hand: `.refinfo/iceoryx2/Cargo.toml:128-140`).
Model-knowledge claims about the broader Rust ecosystem were not web-verified this session.
**Impact**: `opendiads-bytecode` gains the declaration constant plus two tests; the parser
and the reference interpreter consult it instead of a literal; release notes must state the
supported format versions; the P2 release batch's version-matrix item now has content.

## D58: Publishing the -sys layer — vendoring the C89 core, machine-generated and gate-pinned (2026-12-11)
**Status**: accepted (maintainer-ratified, adjudication V45 part 2 = B, walked under the
adjudication-walkthrough protocol).
**Context**: preparing the eight crates for publication (D57's batch) hit a structural wall:
`opendiads-rte-sys`'s build script compiles `../../3rdparty/OpenDIADS-RTE/src/*.c`, and a
crates.io tarball contains only the crate's own directory. Measured with
`cargo publish --dry-run`: the package verified fine but failed to BUILD, with
`cc: error: .../3rdparty/OpenDIADS-RTE/src/vm.c: No such file or directory`. So the crate was
unpublishable as written, and six of the other seven crates depend on it, so they were
blocked too. The first check also exposed that all nine names ARE free on crates.io (404);
the earlier 403s were a user-agent rejection, not occupancy.
**Ruling**: vendor the C89 core INTO `opendiads-rte-sys/c89/`, but only as a MACHINE-
GENERATED, gate-checked product. Three conditions, all required:
(1) `scripts/batch/vendor-c89.sh` is the only writer of that directory; each vendored file
carries a banner naming the submodule commit it came from, and a `VENDORED` stamp records
the pin;
(2) `vendor-c89.sh --check` re-renders into a scratch tree and byte-compares against the
committed copy, so a hand edit or a stale copy reddens (leg `p2-4-vendor`, observed red by
appending a line to a vendored file);
(3) the submodule remains the single source of truth: the vendored directory is a product,
never a place to patch. This is the distinction from T-1's forbidden "two hand-written
copies" -- there, two authors write two sources; here, one source emits one verified cache.
**Why not A (do not publish rte-sys)**: it would retract half of D46 ("the Rust surface:
the crate family ships on crates.io") at execution time instead of amending the ruling
openly, and it would leave seven of eight names unclaimed.
**Why not C (fetch the submodule at build time)**: it makes the build network-dependent and
breaks reproducibility -- the same lockfile could produce different bytes on different days.
Community evidence (in-repo first-hand): iceoryx2 ships `iceoryx2-ffi/c/` with the C
sources inside the published crate. Model-knowledge claims about the wider `-sys` ecosystem
were not web-verified this session.
**Impact**: `crates/opendiads-rte-sys/c89/` (7 files, 844 lines) enters the tree as generated
content; `build.rs` compiles and binds from it; a new leg `p2-4-vendor` guards coherence; the
crate becomes publishable in principle, and the six dependents unblock once it is published.

## D59: bindgen is a development tool — the binding is committed, the build needs no LLVM (2026-12-11)
**Status**: accepted (maintainer-ratified, adjudication V45 part 2, third layer = B).
**Context**: after D58 made the C89 sources vendorable, `cargo publish --dry-run` on
`opendiads-rte-sys` STILL failed, this time inside the tarball verification with
`Unable to find libclang`. The build script ran bindgen, so every consumer of the crate
would need an LLVM toolchain installed before `cargo add` could compile. That is the wrong
requirement for a `-sys` crate, whose whole value is that the consumer installs nothing.
**Ruling**: the generated binding is COMMITTED at `crates/opendiads-rte-sys/src/bindings.rs`
and `lib.rs` `include!`s it; bindgen leaves `[build-dependencies]` entirely. The generator
(`scripts/batch/gen-bindings.sh`) remains the only writer, and its `--check` mode now
compares the COMMITTED file against a fresh generation, so a stale or hand-edited binding
reddens leg `p2-2-idempotence`.
**Why B over A/C**: A (require libclang) moves a development-time tool requirement onto
every user, and `-sys` crates exist precisely to avoid that. C (a `regenerate` cargo
feature) adds a persistent mechanism for a rare manual action; the generator script already
is that action, and the rule "fix the emitter, never the artifact" is already minted
(edit-safety #29). B uses only what the repo already has.
**Evidence caliber**: the reference corpus contains no bindgen sample -- `iceoryx2-ffi` uses
**cbindgen** (Rust-to-C, the opposite direction). Claims about the wider `-sys` ecosystem
committing generated bindings are MODEL KNOWLEDGE and were not web-verified this session.
The in-repo precedent that does apply is our own: generated artifacts are committed with a
banner, regenerated by a script, and watched by a leg.
**Honest cost**: a committed binding can go stale if a header changes without a regeneration.
Two guards already cover it -- `abi_frozen` pins the layout numbers, and `gen-bindings.sh
--check` compares bytes -- and the failure mode is better than A's: our leg reddens before
release instead of a user's build failing after.
**Impact**: `src/bindings.rs` (8,096 bytes, banner-tagged) enters the tree; `build.rs` keeps
only the C compile; `[build-dependencies]` drops to `cc` alone. Measured: publishing verifies
with `LIBCLANG_PATH` explicitly unset, and the workspace's 27 test suites stay green.

## D60: The C surface's version — a development VERSION and a release TAG are different paces (2026-12-11)
**Status**: accepted (maintainer-ratified, adjudication V45 part 3 = A-prime; the user split
the two meanings, which the original A conflated).
**Context**: D46 promises a C surface ("a firmware team find_package's it and links") but the
RTE repo carried NO version at all: `project(opendiads_rte C)` with no VERSION, no tags, and
only the image-format byte `ODI_BC_VERSION 0x01`. A consumer could reference it only by
commit hash, so `find_package(... 0.1 REQUIRED)` was unexpressible.
**Ruling**: two artefacts with two different paces, deliberately not required to be equal.
- `project(opendiads_rte VERSION x.y.z)` is the **development** version: it moves as the code
  moves, and a developer reads it to know what they are building.
- `git tag vX.Y.Z` is the **release identity**: a snapshot, and what a firmware team pins.
Neither is the image-format version (D57 keeps the three independent: the format moves when
the byte layout does, this moves when the C library's behaviour does).
Coherence is enforced at the ONE moment it must hold: `scripts/gate-rte-version.sh` compares
tag against VERSION **only when HEAD is exactly at a tag**. No tags yet means nothing to
compare (ok); HEAD past a tag means development has moved on (ok); HEAD at a tag that
disagrees FAILS. A generated `opendiads_version.h` (build tree, never source tree) lets a
consumer record which library it was built against, so CMake's VERSION stays single-source.
**Why A-prime over the original A**: A required tag and VERSION to agree, which is false --
the next commit after a release legitimately bumps VERSION while the old tag stays put. The
user's split removes a false invariant instead of encoding it.
**Community evidence (in-repo first-hand)**: qpc keeps THREE surfaces alive --
`#define QP_VERSION_STR "8.1.7"` and `#define QP_VERSION 817U` in `include/qp.h:40-41`, a
`version-*` file name that CMake globs for its package config
(`CMakeLists.txt:253-255, 291-293`), and `project(qpc LANGUAGES C)` with NO VERSION at all
(`:48`). Its package compatibility is `ExactVersion`, worth carrying forward when this repo
gains CMake packaging: a frozen ctx ABI makes "exact" the honest policy. We adopt
`project(VERSION)` rather than qpc's filename mechanism because we have no CMake package
config yet (R-9 forbids it), and pre-building that machinery would be over-design.
**Impact**: RTE `CMakeLists.txt` gains VERSION 0.1.0 and the generated header; a new leg
`rte-version` guards the tag-moment coherence; the first release tag is now a meaningful
action rather than an arbitrary one.

## D61: Release records — an INDEX changelog, ruled now, created at the first release (2026-12-11)
**Status**: accepted (maintainer-ratified, adjudication V45 part 4 = B-prime; the presenter's
original "no CHANGELOG" recommendation was refuted by in-repo evidence during the
community/long-term follow-up).
**Context**: neither repo keeps a CHANGELOG, and the P2 release batch is open. The first
recommendation was to skip one entirely and rely on `git log`, on the argument that a
hand-maintained document rots. The community follow-up falsified that: a first-hand survey
of the nine reference checkouts found NINE of nine keep some release record -- libuv's
`ChangeLog` (7,034 lines), MediaServo's `CHANGELOG.md` (1,256), CppMicroServices'
`CHANGELOG.rst` (1,088), celix's `CHANGES.md` (435), dora's `Changelog.md` (485) as the
accumulating shape; iceoryx2's `CHANGELOG.md` as a 16-LINE INDEX into
`doc/release-notes/vX.Y.Z.md`; qpc and zenoh as CHANGELOG files that point to an external
page (qpc's README sends readers to state-machine.com's history page; zenoh's file says
changes are tracked in GitHub Releases). The zero-option has no in-repo precedent.
**Ruling**: the form is the INDEX. `CHANGELOG.md` holds one line per released version,
linking to a per-version file under `docs/release-notes/`. It is created at the FIRST real
release, not now: no tag has been cut, so building the directory today produces an empty
promise rather than a record. The accumulating single-file shape is rejected on the same
evidence that makes it common -- it grows without bound (libuv's 7,034 lines show where that
road ends) and every release edits one large shared file.
**Why not A (no CHANGELOG)**: refuted by the survey. Why not B (accumulating)**: it is the
majority shape but the worst one to live with at version 10; iceoryx2 shows the index
survives maturity with 16 lines. Why not C (auto-generated)**: it adds a generator and a
template to save one manual action per release, and the generated artifact would need its own
staleness guard -- machinery this repo prices carefully.
**Impact**: the roadmap's release section now carries the ruling and its trigger (the first
`git tag` on either repo). No files are created by this entry; that is the deferral, stated
explicitly rather than left as an omission.

## D62: The P2 exit predicate, executed — bidirectional frames, both directions proven (2026-12-11)
**Status**: accepted (maintainer-ratified; the user directed the batch after the presenter
recommended it, on the ground that P1's never-executed exit block carried three defects).
**Context**: P2's exit reads "bidirectional golden frames pass; the same `.hex` produces
identical output from two independent implementations". After D56 the second clause was
covered by `p2-1-crosscheck`, but the FIRST clause -- "bidirectional" -- was asserted nowhere.
P1's precedent is the reason this matters: its exit block sat in the roadmap unexecuted and
turned out to name a directory that did not exist (`out/` vs `build/`), a flag the verb did
not take (`--image` vs `--project`), and a verb that was never implemented (`deploy`).
**Ruling**: the predicate is one runnable command, `scripts/gate-p2-exit.sh`, leg `p2-exit`,
asserting two directions:
- **C -> Rust**: the assembler's bytes decode in the reference interpreter, re-encode to an
  identical token stream (including the header-on-one-line shape the C writer emits), and
  reach the same signal state as the C side over the same pass count.
- **Rust -> C**: an image BUILT BY the Rust toolchain (`opendiads-st`) loads in the C library
  and reaches the state its source implies -- the path an SDK user actually takes. This is
  the clause a golden-only suite cannot see: if it broke, every checked-in golden would still
  pass, because goldens are all C-authored.
Both directions are also asserted to REJECT the corrupt image for the same rule 6.
**Why this is a ruling and not just a test**: it fixes what "bidirectional" MEANS. The word
was in the roadmap with no definition; two readings were possible (decode-and-re-encode vs
compile-and-execute) and both turned out to be intended, so both are now asserted. An
undefined predicate is exactly the shape that lets an exit be declared met without evidence.
**Sabotage evidence**: the leg was observed red twice -- once from an opcode constant change
(7 failures) and once from a header-line shape regression (5 failures) -- and separately red
end-to-end from a bad checksum in the Rust emitter, which is the Rust->C direction failing
while the lockstep half stayed green. That last one is the proof the two clauses are
independent.
**Impact**: the roadmap's P2 exit is now a command; `crates/opendiads-sim/tests/p2_exit.rs`
carries the two-direction set; `p1-exit` and `p2-exit` stand side by side in the gate census.

## D63: The three decision lenses are always on — and the superpowers design pipeline lands (2026-12-11)

**Status**: accepted (user-adjudicated one by one; two rulings, this entry records both).
**Context**: the user reported re-typing the same three prompts ("community/mainstream
practice?", "long-term account", "most reasonable option") at every adjudication. Root
cause: `adjudication-walkthrough` rule 5 held the lenses as opt-in follow-ups, so the
content only appeared when summoned. Separately, the user ruled porting three skills from
obra/superpowers (MIT, Jesse Vincent 2025): brainstorming, writing-plans, executing-plans.
**Ruling (lenses)**: a new skill `decision-lenses` makes the three lenses default-on for
ANY option set presented for a choice — community comparison WITH an evidence-caliber
column (first-hand vs model knowledge, online-not-run disclosed once per session), the
long-term account anchored to version horizons, and an explicit stand (or no-contest).
The three user phrases stay as manual fallback triggers, not the interface.
`adjudication-walkthrough` rule 5 now points at this skill instead of restating the lenses.
**Ruling (port)**: the three superpowers skills land under `.agents/skills/` with their
donor names kept for provenance. References re-scoped to this repo's equivalents —
superpowers:subagent-driven-development -> parallel-subagent-delivery,
superpowers:test-driven-development -> test-driven-development,
superpowers:systematic-debugging -> debugging-and-error-recovery,
superpowers:requesting-code-review -> code-review-and-quality,
superpowers:finishing-a-development-branch -> shipping-and-launch,
superpowers:using-git-worktrees -> the host worktree discipline. Donor scripts
(sdd-workspace / task-start / task-done / review-package) re-scoped to manual ledger
discipline inside the skill bodies. Spec/plan homes follow this repo's
`docs/plans/<track>/DESIGN.md` + `PLAN.md` convention.
**Community baseline (lens 1, first-hand)**: obra/superpowers is the leading community
skill library (Superpowers 6); decision/trade-off is a recognized community category
(mcpmarket "Decision Making" skill, awesome-claude-skills collections), but no surveyed
skill ships the three lenses default-on — hence the gap this skill fills.
**Impact**: four new skill directories; TRIGGERS gains four rows; adjudication rule 5
upgraded; NOTICE gains an MIT attribution paragraph for the three ported skills; the
Rust-side sync chain lands via `agents sync` (gates below). Rollback: remove the four
directories + the four TRIGGERS rows + the NOTICE paragraph; rule 5 revert restores the
opt-in follow-up regime.

## D64: Plant models are host-side, between passes, and meet the program only at the signal array (2026-12-11)
**Status**: accepted (user-adjudicated one by one, adjudication 1 of 6: A).
**Context**: the runtime has only the PLC side of a control loop. A signal holds whatever the
program assigns; nothing plays the tank, the motor or the conveyor. Every test program so far
is therefore a counter ("x := x + 1, assert x"), which proves the VM but cannot prove a control
program such as "level above 80 -> stop the pump". Three homes for the missing side were on
the table: the Rust host between passes, the C89 core itself, or the bytecode image running
plant code inside the same VM.
**Ruling**: the plant ("the controlled object": tank, motor, conveyor -- whatever the PLC drives)
is MODELLED ON THE HOST, BETWEEN PASSES, AND MEETS THE PROGRAM ONLY AT THE SIGNAL ARRAY.
1. **Layer**: the model is ordinary host code (Rust, in `opendiads-sim`), never core code. It
   runs AFTER one pass completes and BEFORE the next pass begins. The C89 core is unchanged,
   and still knows nothing about platforms or models -- the D24 boundary is untouched.
2. **Interface**: a model reads the signal array, computes, and writes the signal array. It
   never touches registers, the program counter, or code bytes. A model is therefore blind to
   HOW the program produced an output; it reacts to what the program DID, which is what real
   hardware does.
3. **Consequence for the image**: the plant never enters the `.hex`. The same image runs on
   x86 with a model behind it and on steel with real I/O behind it. A cross-target golden that
   runs a control program against a plant model is thereby a test of the PROGRAM, on both
   targets, through one image.
4. **Rejection of the core-home option**: plant code in the core would be test-only code inside
   a GJB/MISRA-checked freestanding core, compiled into firmware that never executes it, and
   writable only in C89.
5. **Rejection of the bytecode-home option**: v1 arithmetic is integer-only and has no
   register-to-register add, so a plant cannot be expressed; and a plant inside the same VM
   shares registers and signals with the program, so the result stops being the program's
   behaviour.
**Community baseline (lens 1, model knowledge -- NOT verified online this session)**: Renode
models peripherals in the simulator, not in the firmware; hardware-in-the-loop benches put the
plant outside the controller under test. Both converge on the same shape: the simulated world
is the simulator's business, the controller never knows it is being simulated.
**Long-term account**: plants grow (PID tuning, interlocked devices) while the core must stay
small enough to audit. Keeping every plant on the host side keeps that growth out of the core
permanently, instead of inviting a future cleanup.
**Impact**: `opendiads-sim` gains a between-pass hook and its first plant model; `opendiads run`
gains a multi-pass loop (it runs exactly one pass today, `crates/opendiads-cli/src/main.rs`
`fn run`); the published crates are unaffected (no C surface changes). The model declaration
format is adjudication 2 and is NOT fixed here. Rollback: remove the hook and the model; nothing
else depends on them.


## D65: Plant declaration -- models are code, the choice is configuration; built-ins first, FMI later and optional (2026-12-11)
**Status**: accepted (user-adjudicated one by one, adjudication 2 of 6: A).
**Context**: D64 put the plant on the host, between passes. The next question is how a user
says "this run simulates a tank". Three forms were on the table: built-in models parameterised
from YAML; models written in Rust and linked in as library plugins; or adopting the FMI
standard (the industrial inter-operability format for simulation models).
**Ruling**: A PLANT MODEL IS CODE; WHICH MODELS A RUN USES AND THEIR PARAMETERS ARE
CONFIGURATION.
1. **Form**: the first models are built in, written in Rust inside `opendiads-sim`. The user
   selects a model and supplies its parameters from a YAML file. The model's mathematics is
   never written in the configuration file.
2. **First set**: three models, chosen from what the present runtime can express -- a tank
   (a level that integrates inflow minus outflow), a pure delay (an output that appears N
   passes after its input), and an on/off device (a two-state component with a switch-on and
   a switch-off threshold). The set is expected to grow; adding one is an ordinary code change.
3. **FMI is not adopted now**: FMI 3.0 brings no benefit while signals are 32-bit integers
   and the core has no floating point (zero `float`/`double` in `include/` and `src/`). FMI's
   strength is floating-point exchange, and no ruling puts floating point into v2 -- v2 is
   typed arithmetic, timers and counters. FMI stays a possible OPTIONAL import path once
   floating point exists in the contract.
4. **No Rust-plugin interface is published now**: a public trait is a compatibility promise.
   It is published when a second author needs one, not before.
**Correction recorded**: an earlier draft of this adjudication said v2 introduces floating
point. That was wrong; the correction is item 3.
**Community baseline (lens 1)**: three checked sources agree on the same split. Renode: a
peripheral model is written in C#; the platform is a `.repl` file and the scenario a `.resc`
script (Renode documentation, online first-hand). FMI 3.0.2: the model ships as a package
whose interface is described by `modelDescription.xml`, in three interface types (online
first-hand). openplc-runtime, a checkout in this repo: drivers are code and are enabled from a
configuration file (in-repo first-hand, `.refinfo/openplc-runtime`). In all three the model is
code and the selection is configuration. OpenModelica and Simulink follow the same shape by
model knowledge, not verified this session.
**Long-term account (lens 2)**: A locks in the least. The models are plain Rust functions and
the YAML is a parameter table, so both move unchanged to a plugin interface or to FMI. A Rust
trait published now (B) would become a compatibility promise before a second author exists.
FMI now (C) would be designed against integer signals, the case it is weakest at, and would
likely be redone when floating point arrives.
**Impact**: `opendiads-sim` gains three models and a parameter reader. WHERE the configuration
lives is not fixed by this entry: `project.yaml` has exactly five fields by D31, so the home of
the plant section is the next adjudication. The published crates are unaffected until the next
version. Rollback: remove the three models and the reader.

**Correction note (2026-12-15, appended by the fourth panel's adjudication 6, option A; the text above is unchanged)**: item 3's sentence "no ruling puts floating point into v2 -- v2 is typed arithmetic, timers and counters" is wrong: D19 item 5, two days earlier, put REAL into v2 ("REAL via banked registers, no runtime type checking"). D19's six-item manifest stands frozen and REAL stays in v2; this note corrects the factual claim only, and the FMI reasoning of item 3 is unaffected. Evidence: the ledger's own D19 ruling text; `grep -i float` over `3rdparty/OpenDIADS-RTE/include/` and `src/` returns zero, so the half of the sentence about v1 (no floating point today) holds.


## D66: The plant configuration lives in its own file, `sim.yaml`; project.yaml keeps its five fields (2026-12-11)
**Status**: accepted (user-adjudicated one by one, adjudication 3 of 6: A).
**Context**: D65 made the plant choice configuration. The question is which file holds it.
`project.yaml` is ruled by D31 to have exactly five fields and no platform field, because the
manifest describes the PROGRAM and one program runs on many platforms. The plant is part of
the environment, not the program. Three homes were on the table: a separate file, a sixth
field in `project.yaml`, or command-line flags with no file at all.
**Ruling**: THE PLANT CONFIGURATION IS A SEPARATE FILE, `sim.yaml`, AT THE PROJECT ROOT.
`project.yaml` IS NOT TOUCHED.
1. **Separation**: `project.yaml` describes the program; `sim.yaml` describes the simulated
   environment it is tested against. Changing the plant never edits the program's manifest.
2. **D31 stands unchanged**: five fields, no platform field. No sixth field is added and the
   manifest validator is not modified.
3. **Optional by absence**: when `sim.yaml` does not exist, `opendiads run` behaves exactly as
   it does today. A project with no plant to simulate is not affected in any way.
4. **Division of labour going forward**: `sim.yaml` describes the simulated environment.
   `platform.yaml` (D41, not yet built) will describe the deployment target. Neither restates
   the other.
5. **Command-line flags are not the home of configuration**: a flag cannot be kept with the
   project, and D40 rules configuration to be a single YAML source.
**Community baseline (lens 1)**: every checked source keeps environment configuration apart
from the artifact under test. Renode: the platform is a `.repl` file and the scenario a `.resc`
script, both separate from the firmware (online first-hand). openplc-runtime: plugins are
enabled from a separate configuration file beside `project.yml` (in-repo first-hand,
`.refinfo/openplc-runtime`). FMI 3.0.2: a model carries its own `modelDescription.xml` and
does not ask the user to edit a project file (online first-hand). Simulink keeps the plant as
its own model file by model knowledge, not verified this session.
**Long-term account (lens 2)**: A reverses cheaply -- merging the section into another file
later is a move, not a redesign. A sixth field (B) would have overturned an explicit sentence
of D31 and set the precedent that environment concerns go into the program manifest, which
grows worse with every new environment concern. Command-line flags (C) cannot become a UI
project, which D40 requires, and end by needing a file anyway.
**Impact**: one file convention and one reader in the CLI. D31, the manifest validator and
`docs/contracts/project-yaml-v1.md` are unchanged. The FIELDS of `sim.yaml` are fixed by the
plan document, not by this entry. Rollback: remove the reader; projects without the file were
never affected.


## D67: The bare-metal shim is the three core functions plus minimal start-up code, nothing more (2026-12-11)
**Status**: accepted (user-adjudicated one by one, adjudication 4 of 6: A).
**Context**: only `ports/linux` has code; the other four port directories hold a README. A
bare-metal shim is what lets the same C89 core run on a microcontroller. Three scopes were on
the table: the three functions the core needs plus start-up; the same plus a serial output
function; or building on a vendor hardware library or FreeRTOS.
**Ruling**: THE BARE-METAL SHIM SUPPLIES EXACTLY WHAT THE CORE NEEDS -- INIT, A MICROSECOND
CLOCK, THE SIGNAL COUNT -- PLUS THE MINIMUM START-UP CODE. NOTHING ELSE.
1. **Scope**: one shim file mirroring `ports/linux/plat.c` function for function, plus a
   start-up file (reset entry, the vector table, the stack top). The start-up file is board
   support, kept in its own file so the shim stays comparable with the Linux one line for line.
2. **No serial output**: the core has no output facility and no frozen interface gains one
   today. Run results are read from the signal array in memory. A serial port can be added
   later as an increment; nothing in this ruling would be undone.
3. **No vendor library and no operating system**: the core depends on nothing outside its own
   headers and `<stddef.h>`, and the shim keeps that property. `ports/bare-metal` and
   `ports/freertos` stay two separate shims, as D24 planned; they are not merged.
4. **Linux is wired first**: the three shim functions have no caller today -- they are defined
   in `ports/linux/plat.c`, declared in no header, and invoked from neither the core, the
   tests nor the assembler. The bare-metal work is the first time a shim is actually wired
   into execution, so the wiring is proven on Linux before it is written a second time for
   the microcontroller.
**Community baseline (lens 1)**: portable C projects keep the port thin -- the few functions
the layer above needs -- and treat board start-up as separate support code. QP/C is recorded
as the precedent D24 adopted (in-repo ledger, not re-opened this session). libuv's one-file
per-platform shape is model knowledge, not verified this session. Renode takes no position on
what the firmware contains; its STM32F103 platform file models the chip and runs either
bare-metal firmware or an operating system (online first-hand, `platforms/cpus/stm32f103.repl`).
**Long-term account (lens 2)**: A locks nothing in. A serial port, a vendor library and an
operating system are all additions on top of it, and the clock function carries into a FreeRTOS
shim unchanged. B would extend a frozen interface and bring chip-specific pin and clock setup
into the shim. C would surrender the core's zero-dependency property, which is expensive to
recover once third-party code is relied on.
**Impact**: one shim file and one start-up file under `ports/bare-metal/`. The core, the
frozen header and the published crates are unchanged. The wiring work on Linux is part of the
plan, not of this entry. Rollback: remove the two files.


## D68: Cross tools come from a provisioning script in git; the tools themselves never enter git (2026-12-11)
**Status**: accepted (user-adjudicated one by one, adjudication 5 of 6: C-prime -- the user
chose C and added the question of whether the tools should be committed; the answer is no).
**Context**: direction two needs an ARM compiler and Renode, and this machine has neither.
Installing needs an administrator password, which the agent does not have. Three routes were on
the table: install each tool by hand with nothing recorded; declare both in `pixi.toml`; or a
provisioning script kept in the repository.
**Ruling**: A PROVISIONING SCRIPT IN THE REPOSITORY RECORDS HOW THE TOOLS ARE OBTAINED. THE
TOOLS THEMSELVES ARE NEVER COMMITTED.
1. **Script, not tools**: the script names each tool, its source and its version, and the user
   runs it once with an administrator password. The compiler comes from the Ubuntu archive
   (`gcc-arm-none-eabi`, five packages, about 271 MB). Renode comes from its official release
   page (the `.deb` package, about 38.7 MB, release 1.17.1 at the time of this entry).
2. **Why the tools stay out of git**: the repository is 14 MB today and its largest tracked
   file is about 0.33 MB; the two tools total about 310 MB, roughly twenty times the whole
   repository, and what enters git history never leaves it. A compiler is also installed into
   system directories, so a committed package would still need the install step and would only
   serve as a file store. Committing third-party binaries would add a redistribution duty the
   project does not otherwise carry.
3. **`pixi.toml` is not the route for these two**: neither tool exists on conda-forge, so the
   mechanism that provisions the C toolchain cannot provision these. Tools that DO exist on
   conda-forge keep using `pixi.toml`.
4. **Renode is installed from the system package**: it is the form the project publishes for
   Ubuntu and installs for every project at once. The portable archive remains the fallback
   for a machine without an administrator password.
**Community baseline (lens 1)**: this repository already keeps the recipe and not the tool --
`pixi.toml` and `pixi.lock` are tracked while `.pixi/` is ignored (in-repo first-hand). The
Renode documentation's install page points at the GitHub release page and offers no Ubuntu
archive package (online first-hand). Committing toolchains to a repository is not a practice
the presenter could name a mainstream project for; that absence is model knowledge, not a
checked fact.
**Long-term account (lens 2)**: the script is cheap to change -- a version bump is one line.
A committed toolchain is the opposite: the bytes stay in history after the tool is dropped.
**Impact**: one script under `scripts/`, one entry in the project's setup documentation. No
binary enters the repository. Renode's package dependencies on Ubuntu were NOT verified this
session and are to be confirmed when the script is written. Rollback: remove the script.


## D69: Simulation time advances by a fixed step per pass -- virtual, deterministic, never the host clock (2026-12-11)
**Status**: accepted (user-adjudicated one by one, adjudication 6 of 6: A).
**Context**: a real controller reads time from a hardware clock once per pass. A simulator has
no hardware clock, so something must decide how much time passes. This matters because the
goal of the steel direction is one program producing the same result on x86 and on the
microcontroller: if the two disagree about time they can disagree about the result. In the
core, time has exactly one consumer today -- the single-pass watchdog (`src/sched.c` reads
`now_us` only to compare against the budget); no instruction reads time in v1.
**Ruling**: IN SIMULATION, TIME IS VIRTUAL: THE CLOCK ADVANCES BY ONE FIXED AMOUNT PER PASS.
1. **Step**: after each pass the simulator advances the virtual clock by one configured amount
   (a pass period). The amount is a `sim.yaml` setting, not a constant buried in code.
2. **Never the host clock**: simulation never reads the wall clock of the machine it runs on.
   The same program therefore yields the same virtual time on every run and on every target,
   which is the property the cross-target comparison needs.
3. **The core is unchanged**: the core already takes time as a caller-supplied value
   (`odi_sched_run_pass` reads through a pointer the caller owns). The simulator supplies that
   value from its virtual clock instead of from a platform clock.
4. **Fit with the plant**: a plant reacts once per pass (D64). A fixed step per pass gives the
   plant exactly one elapsed time per update, which keeps the plant's arithmetic reproducible.
5. **Known limit, stated**: a fixed step cannot exercise the single-pass watchdog, because a
   long pass does not advance virtual time. The watchdog stays covered by the tests that
   supply time values directly. Instruction-count timing (one tick per instruction) remains
   available for a dedicated watchdog test if one is ever wanted; it is not the default.
**Community baseline (lens 1)**: the one checked source is this repository -- the core is
designed for caller-supplied time (in-repo first-hand, `src/sched.c`). Renode's virtual time
flow and the caller-supplied clock of PLC simulation tests are MODEL KNOWLEDGE, not verified
online this session.
**Long-term account (lens 2)**: A fixes one number, the pass period, and reverses cheaply.
The host clock (C) would make results irreproducible and would leave behind tests that depend
on machine load. Instruction-count timing (B) would tie plant and timer behaviour to the number
of executed instructions, which has no physical meaning once timers arrive in v2.
**Impact**: the simulator gains a virtual clock and one `sim.yaml` setting. The core, the
frozen header and the published crates are unchanged. Rollback: remove the clock.

    **Evidence note (2026-12-14, appended by the doc audit; the text above is unchanged)**: the
    sentence "The watchdog stays covered by the tests that supply time values directly" named no
    test, and on 2026-12-14 a search of `3rdparty/OpenDIADS-RTE/tests/`, `ports/linux/` and every
    `crates/*/tests/` found no test that produces `ODI_BC_ERR_WATCHDOG`: the goldens pass a budget
    they never exceed, and `ports/linux/test_plat.c` exercises the clock, not the watchdog. The
    claim was not true when written. The single-pass watchdog of D27 has no test, and one is owed
    with the D80 instruction bound that replaces it: a pass that exceeds its bound must be observed
    to stop with the bound's error code, red once before it is trusted.


## D70: No simulator interface now -- the interface belongs to Studio; the DAP transport gap is registered, not built (2026-12-11)
**Status**: accepted (user-adjudicated one by one: A).
**Context**: with the plant and steel plan written, the question was whether the simulator
needs an interface of its own now -- a command-line view, a full-screen terminal interface,
or a graphical one. D48 and D50 already rule that every interface lives in Studio and that
D40's files are its only data source. A check of the DAP adapter found a fact worth keeping:
it is a library with no transport and no entry point -- `crates/opendiads-dap-adapter/src/`
holds `json.rs`, `lib.rs` and `server.rs` and no code reads or writes a stream or a socket,
the crate declares no binary, and only its own tests call it. It has passed its tests and
has never faced a real editor.
**Ruling**: THE SIMULATOR GETS NO INTERFACE OF ITS OWN NOW.
1. **No terminal interface and no graphical interface in this phase**: both would contradict
   D48 and D50, would add the workspace's first external crates, and would have no plant data
   to show. They are not built.
2. **The command line stays the simulator's face**: `opendiads run` prints the signal array,
   and that is sufficient while programs are a few lines long.
3. **The editor connection is not a configuration file**: an earlier message in this session
   said a VS Code connection needed only a short configuration file. That was wrong and is
   corrected here. It needs a transport (messages over standard input and output), an entry
   point that starts it, and then the configuration file. That is a feature, not a check.
4. **The gap is registered, not closed**: the missing transport is an open item in the
   backlog. It becomes required when Studio's debug face is built, which D48 places in P2.
   Building it then is not extra work, because Studio needs it.
5. **Order of work**: data before drawings. A plant trace needs a plant (D64), a clock (D69)
   and a record of each step; the first two are the plan's Track A.
**Community baseline (lens 1)**: the two reference PLC checkouts in this repo keep the
interface out of the runtime core -- openplc-editor carries the graphical program and a
preview module, openplc-runtime's core holds drivers and libraries (in-repo first-hand,
directory structure; not read file by file). That debugger tools implement the protocol and
leave the view to the editor is model knowledge, not verified this session.
**Long-term account (lens 2)**: A locks nothing in. A separate interface (C) would be replaced
when Studio starts and would first have to overturn two standing rulings. The editor
connection (B) is worth doing and nothing in it is wasted -- the transport is what Studio's
debug face needs too -- so the choice is about WHEN, and the answer is with Studio.
**Impact**: one line in the plan's "does not do" list and one backlog row. No code changes.
Rollback: remove both.


## D71: The reference interpreter gains a public pass boundary -- `begin_pass` -- so a host can act between passes (2026-12-11)
**Status**: accepted (user-adjudicated one by one, adjudication 1 of 2 from the plan review: A).
**Context**: the plant plan (D64) needs pass -> plant -> pass. The Rust reference interpreter
could not do that: it has no public way to start a new pass. The pass-boundary resets (pc, zero
flag, halt flag) exist only inside `run_passes`, which runs every pass in one call, and the
struct fields are private. A probe run on 2026-12-11 confirmed it: after a halt, a second
`run` returned `Ok` with `halted == true` and the signal unchanged -- the second pass did not
execute and nothing reported it. The expert panel's review of the plan found this as its one
blocking finding.
**Ruling**: `Interp` GAINS ONE PUBLIC METHOD, `begin_pass(&mut self)`, THAT PERFORMS THE PASS
BOUNDARY AND NOTHING ELSE.
1. **What it does**: exactly the D32 resets the interpreter already applies inside
   `run_passes` -- `pc = 0`, zero flag cleared, halt flag cleared -- and nothing when a fault
   is latched (the D32 error latch: a faulted interpreter runs no further pass).
2. **`run_passes` is unchanged in behaviour** and becomes a caller of `begin_pass`, so the
   boundary has ONE implementation in the interpreter and cannot fork into two.
3. **It copies no host-side concern**: no breakpoint, no ring record, no clock. It is the
   contract's pass boundary, which the interpreter already implements (interp.rs header, "What
   it must agree on").
4. **Shape, not callback**: the library offers the boundary and the step; the host owns the
   loop. A run-with-callback method was rejected because it fixes what a host may do between
   passes and overlaps `run_passes`.
5. **Same shape as the C side**: the C wrapper's `Vm::run_passes` already calls the core's
   `odi_sched_pass_begin`; the interpreter now mirrors it.
**Community baseline (lens 1)**: both existing implementations in this repository -- the C89
core (`odi_sched_pass_begin`, `src/sched.c`) and the Rust wrapper over it (`Vm::run_passes`) --
separate the boundary from the step and leave the loop to the host (in-repo first-hand).
FreeRTOS tick hooks and other interpreters following the same shape is model knowledge, not
verified this session.
**Long-term account (lens 2)**: A promises one small thing, the boundary, and reverses cheaply.
A callback-based API (B) would promise a signature that later timer work could force to
change. Routing the session through the C core instead (C) is not available: `Vm::run_passes`
has the same all-passes-in-one-call shape, and the steel comparison needs the interpreter as
the independent x86 reading (D56).
**Known cost, stated**: a host that forgets `begin_pass` gets a silent no-op second pass -- the
exact failure the probe showed. The session type that wraps the loop exists to make that
mistake impossible for plant users; a direct user of `Interp` must call `begin_pass`.
**Correction to the panel record**: the panel also doubted the plan's division-by-zero test,
saying v1 could not express a run-time division by zero. A probe disproved that: `S[0] := 1 / 0;`
compiles and the run returns `Fault::DivZero`. That test stands unchanged.
**Impact**: one method on `Interp`; `run_passes` refactored to call it; the published `0.1.0`
is unaffected until the next version. The plan's global constraint that the interpreter is not
modified is narrowed to: its CONTRACT reading is not modified; the pass boundary is factored
out. Rollback: inline the resets back into `run_passes`.


## D72: HALT ends a PASS, never the run -- a session runs every pass it is given; only the budget, a step timeout or a fault stops it (2026-12-11)
**Status**: accepted (user-adjudicated: A; raised during Task 3 of the plant plan when the
session's red-first check could not be made to redden).
**Context**: the session loop (D64) ran one pass, called the plant, and then stopped as soon as
the program reported a halt. Because every image the v1 toolchain lowers ends in `HALT`
(`crates/opendiads-st/src/lower.rs`, `ODI_BC_OP_HALT` emitted as the last instruction), that
meant exactly one pass per session, whatever the pass budget: measured with a budget of three
passes, virtual time stopped at one step. A plant that never sees a second pass cannot simulate
anything. Neither the contract nor any ruling had defined "the program finished".
**Ruling**: HALT MEANS THE PASS IS OVER. IT DOES NOT MEAN THE RUN IS OVER.
1. **A session runs every pass it is given.** After a pass ends, the plant runs, the clock
   advances, and the next pass starts through the pass boundary. v1 has no notion of "the
   program finished": an image is written to be run once per pass, forever.
2. **What stops a run**: the pass budget, a step budget exhausted inside one pass, or a fault.
   There is no "halted" outcome, and the `Stop::Halted` variant the plan listed is removed.
3. **This restates the core, it does not change it.** `odi_sched_run_pass` returns `ODI_BC_OK`
   when the program halts and `odi_sched_pass_begin` clears the halt flag at the next boundary
   (`src/sched.c`). The multi-pass golden `g003_multi_pass` ends in `HALT` and accumulates 5
   per pass (`S[0]` = 5 after one pass, 10 after two). D32 rules the same resets. A host that
   stopped at the first halt would disagree with the core running the same image.
4. **Starting or stopping a controller is the host's state**, not the program's. A run/stop
   control belongs to the host persona when one exists; the image never expresses it.
**Community baseline (lens 1)**: every checked source is this repository and agrees -- the C89
core, the `g003_multi_pass` golden, D28 ("one pass is one atomic observation window") and D32
(in-repo first-hand). That cyclic scan under a run/stop switch is the PLC industry's shape is
model knowledge, not verified this session. The openplc-runtime checkout's main loop was NOT
found by this session's search and is not cited.
**Long-term account (lens 2)**: A adds no concept. B (halt ends the run) would have made the
host disagree with the core on every multi-pass image and would have had to be undone when v2
timers arrive, since a timer needs many passes. Reversing A is a one-line change in the session
loop and nothing depends on it beyond that loop.
**Impact**: `Session::run` loses its early return on halt; `Stop` is `PassesDone`,
`BudgetExhausted`, `Fault`. The plan's Task 3 test that expected three passes at `3_000` us is
correct under A and was wrong only under the earlier reading. No C surface changes; the
published crates are unaffected until the next version. Rollback: restore the early return.


## D73: Renode ships as the portable archive inside the kit, not as a system package (2026-12-11)
**Status**: accepted (user-adjudicated: A). Corrects D68 item 4.
**Context**: D68 ruled that Renode comes from its system package (the `.deb`), with the portable
archive as a fallback. The user's goal for the eventual IDE kit is that a developer can run the
simulator without installing anything, so the form matters more than the install path. Three
forms were on the table: the portable archive, the system package, or both.
**Ruling**: THE KIT CARRIES THE PORTABLE ARCHIVE. THE SYSTEM PACKAGE IS NOT USED.
1. **Measured, not assumed**: the 1.17.1 portable archive is 69.4 MB packed and 204 MB unpacked;
   `./renode --version` answers `Renode v1.17.1` on this host with no install step; the runtime it
   carries is .NET 10.0.15, so no mono and no system dependency is needed. The STM32F103 platform
   loads headless and `sysbus ReadWord` exists (it returned `0x0000`).
2. **Licence permits redistribution**: Renode is MIT, copyright Antmicro, and the archive carries
   its own `licenses/` directory. The kit reproduces the licence text with it.
3. **Cost accepted**: 204 MB unpacked in the kit, and updates are ours to follow rather than the
   package manager's. Both are the price of "no install step for the developer".
4. **One thing the archive does NOT do out of the box**: loading the STM32F103 platform fetches an
   SVD description from `https://dl.antmicro.com/...` every time, with no local cache
   (`platforms/cpus/stm32f103.repl`, line 289). A kit that only works online is not what this
   ruling is for, so the SVD is fetched once, stored beside the kit, and the `.repl` copy points
   at the local file. That is a packaging step, not a change to Renode.
5. **The compiler is unchanged**: `gcc-arm-none-eabi` still comes from the Ubuntu archive as D68
   item 1 rules. Only the Renode half of D68 item 4 is superseded.
**Community baseline (lens 1)**: the Renode release page offers `.deb`, `.rpm`, a Linux portable
archive, and Windows/macOS portable archives (online first-hand), so portable is a supported form,
not a workaround. That IDE-class tools commonly ship both an installer and an archive is model
knowledge, not verified this session.
**Long-term account (lens 2)**: A fixes the kit's size at about 204 MB for this component and puts
version tracking on us. B would have made "no install step" impossible, which is the whole point.
C (both) doubles the install paths and test surface before a single external user exists. A can
gain a system-package path later without undoing anything.
**Impact**: `scripts/provision-cross.sh` downloads the portable archive and unpacks it under a
git-ignored directory; `scripts/gate-steel.sh` (Task 11) looks for `renode` there; the SVD is
cached locally; the kit's size budget grows by about 204 MB. No binary enters git (D68 item 2
stands). Rollback: point the script back at the `.deb`.


## D74: Tool acquisition is a Python module, not shell -- it is the one script a user runs, and users are not all on Linux (2026-12-11)
**Status**: accepted (user-adjudicated: B). Extends D68 (script in git, tools never in git).
**Context**: `scripts/provision-cross.sh` obtains two tools (D68, D73). The question was what
language that acquisition step should be written in, given that the eventual IDE kit will be
run by people who are not on Linux. Three candidates: keep bash, move to Python, or build a
Rust binary.
**Ruling**: TOOL ACQUISITION IS A PYTHON MODULE. THE EXISTING BASH GATE SCRIPTS ARE UNCHANGED.
1. **The split is by audience, not by taste.** The 26 `gate-*.sh` scripts run in this project's
   Linux CI and are not user-facing; they stay shell. Acquisition is the ONE step a user
   executes on their own machine, so it is the one step that must be portable.
2. **Python is not a new dependency**: 9 scripts under `scripts/agents/` already run on it and
   `pixi.toml` declares `python = "3.12.*"`. The acquisition module adds no requirement the
   project does not already carry.
3. **The standard library is enough**: `urllib` downloads, `tarfile`/`zipfile` unpack, `hashlib`
   verifies. No third-party package enters the tree.
4. **Platform choice is data, not code**: one declarative table names each tool's URL, size,
   hash and unpack rule per platform. Adding Windows means adding rows, not a second script
   (D24 already makes Windows/macOS official simulator host personas).
5. **Rust was rejected on ordering**: a Rust binary must be compiled before it can fetch a
   toolchain, which inverts the problem it exists to solve.
6. **Node was rejected on availability**: node exists only inside the pixi environment on this
   host, so an acquisition entry point written in it would depend on pixi being present first.
**Community baseline (lens 1)**: Zephyr documents plain `wget`/`tar` shell commands for its SDK
(online first-hand); CMake uses FetchContent (online first-hand); Bazel uses `register_toolchains`
(online first-hand). That PlatformIO -- the closest analogue, a tool that downloads toolchains and
builds firmware -- is written in Python is model knowledge, not verified this session, and is
cited as corroboration only.
**Long-term account (lens 2)**: B locks in "the user has python3", which the project already
requires. A (bash) would have locked in "the user has a POSIX shell", false on Windows and
therefore a reversal later. C (Rust) would have locked in a compile step before acquisition.
The declarative table is the piece that pays off at the second platform, not at the first.
**Impact**: a new module under `scripts/tools/`; `provision-cross.sh` becomes a thin wrapper or
is retired; the gate legs keep their shell form. Rollback: keep the bash script.


## D75: Port directories are laid out by what decides the architecture -- the bare-metal tree gets three levels, every OS-backed port gets one (2026-12-11)
**Status**: accepted (user-adjudicated: A + none). Extends D24's port pattern.
**Context**: `ports/` held five directories at one level (`bare-metal`, `freertos`, `linux`,
`win32`, `macos`) with no rule behind the names. QP/C -- the precedent D24 cites -- does not lay
its ports out flat: `arm-cm/` carries three levels (architecture, then kernel, then compiler:
`arm-cm/qv/gnu/`) while `freertos/`, `posix/` and `win32/` carry one. The question was whether to
copy that shape and, if so, how.
**Ruling**: A PORT DIRECTORY IS AS DEEP AS THE NUMBER OF THINGS NOTHING ELSE DECIDES FOR IT.
1. **The rule, read from QP/C's own tree**: `freertos/` is one level because it calls FreeRTOS's
   API (32 call sites in `qf_port.c`), so FreeRTOS's BSP has already decided architecture and
   compiler. `arm-cm/` needs three because a bare-metal port has nothing standing behind it:
   the architecture, the kernel and the compiler are all ours to choose.
2. **Applied here**: the bare-metal port becomes `ports/arm-cm/none/gnu/`; `linux`,
   `freertos`, `win32` and `macos` stay one level each.
3. **The second level is `none`, not `bare` and not `qv`**: QP/C's second level names a
   KERNEL (`qv`, `qk`, `qxk`) because its ports carry one. Our shim contract is four
   functions and contains no scheduler -- the pass scheduler lives in the core's `sched.c`,
   which is not portable. `none` states that truth; `qv` would claim a kernel we do not have;
   `bare` (this session's earlier proposal) is a word QP/C never uses.
4. **The third level is the compiler** (`gnu`), kept because it is a real choice: a second
   toolchain is a sibling directory, not a redesign.
5. **`freertos/` stays at the top level** and does not move under `arm-cm/`: when it lands it
   will call FreeRTOS's API, which decides the architecture for it, exactly as QP/C's does.
**Community baseline (lens 1)**: QP/C's tree was read directly (`.refinfo/qpc/ports/`): 16
directories, three-level `arm-cm/qv/{gnu,iar,armclang}`, one-level `freertos/`, `threadx/`,
`embos/`, `posix/`, `win32/`, plus `qep-only/` for a trimmed build. `arm-cm/README.md` states the
supported cores (M0/M3/M4/M7) and the three compilers. libuv, Zephyr and FreeRTOS's own layout
are model knowledge, not verified this session.
**Long-term account (lens 2)**: the depth now varies between ports, which reads as inconsistency
until the rule is known -- the rule is written into each README to pay that cost. A flat tree
(this session's status quo) would have had to be rebuilt the first time a second architecture or
a second compiler appeared. A uniformly three-level tree would have created empty levels for
every OS-backed port (no `x86_64/linux/gnu/` content exists, because the four functions do not
vary by architecture there).
**Impact**: `ports/bare-metal/` moves to `ports/arm-cm/none/gnu/`; build and run scripts, the
plan document and this ledger's D67 sentence follow. No C content changes. Rollback: move the
directory back and restore the references.


## D76: The task scheduler is a core file of its own, `src/task.c` -- never folded into `sched.c`, never placed in a port (2026-12-11)
**Status**: accepted (user-adjudicated one by one, adjudication 1 of 4: A).
**Context**: the user requires IEC 61131-3 configuration-level compliance and several programs
running at different periods on one controller, on bare metal, FreeRTOS or Linux, implemented
in C inside the RTE. A prior analysis in this session held that scheduling belongs to "the host"
and assumed that host was Rust; that was wrong for bare metal, where the host loop is C (D24
names a bare-metal main loop as a host persona). So the scheduler has to exist in C, and the
question was where.
**Ruling**: TASK SCHEDULING IS A SEPARATE CORE FILE, `src/task.c`, BESIDE `sched.c`.
1. **Two responsibilities, two files.** `sched.c` stays what it is: how ONE program runs ONE
   pass (the D32 boundary and the D27 watchdog, 81 lines). `task.c` owns which program runs
   next and when. Neither includes the other's logic.
2. **It is core, not port**: the rule "run the ready task with the highest priority" does not
   vary by architecture. Five port copies would give five behaviours and make the cross-target
   comparison (D62) meaningless.
3. **Zero cost for anyone not using tasks**: a program that links only `sched.c` behaves exactly
   as today. `task.c` is opt-in by linking it.
4. **What `task.c` may assume**: each task owns one `odi_vm_ctx` (D23 already makes instances
   independent), and it starts a pass through the existing `odi_sched_run_pass`. It adds no
   opcode and changes no bytecode.
5. **GJB scope follows automatically**: the subset gate inspects `src/*.c`, so the new file is
   covered by the no-allocator, no-function-pointer-array and no-recursion checks from its
   first commit.
**Community baseline (lens 1)**: both reference projects whose source can be read keep the
scheduler in the runtime's own tree as its own file, and neither puts it in the platform layer:
QP/C in `src/qv/qv.c` and `src/qk/qk.c` (its `ports/` supply clock and critical sections only),
openplc-runtime in `core/src/plc_app/task_policy.c` (in-repo first-hand, directory listings).
Beckhoff documents multi-core support without naming a file layout (in-repo first-hand,
`docs/reference/beckhoff.md` line 118).
**Long-term account (lens 2)**: A locks in nothing about the policy -- priority order today,
something else tomorrow, is a change inside one file. Folding it into `sched.c` (B) would have
buried the D32 boundary inside task logic. Placing it in ports (C) would have contradicted D75
(the depth of a port follows what decides the architecture, and scheduling does not) and would
have surrendered one-behaviour-everywhere.
**Impact**: a new `src/task.c` and `include/opendiads_task.h`; no change to `sched.c`, `vm.c`,
`hal.c` or the bytecode. The multi-core dispatch and its synchronisation are adjudications 2 and
3 and are NOT fixed by this entry. Rollback: delete the two files.


## D77: A task is bound to one core at configuration time; cores never share a scheduler, so no core-to-core lock exists (2026-12-11)
**Status**: accepted (user-adjudicated one by one, adjudication 2 of 4: A).
**Context**: with the scheduler in the core (D76), the next question is how tasks are spread
over cores. One fact bounds the answer: the only target that exists today, the STM32F103, has
ONE Cortex-M core (its Renode platform description declares one `CPU.CortexM`). So this ruling
fixes the model for the future while what gets built now is the single-core path. QP/C offers
no help here: its kernels are single-core by construction (one ready set, no core field), and
its tree contains no multi-core implementation.
**Ruling**: EACH TASK IS ASSIGNED TO ONE CORE IN THE CONFIGURATION, AND EACH CORE RUNS ITS OWN
SCHEDULER OVER ITS OWN TASKS. TASKS DO NOT MIGRATE BETWEEN CORES.
1. **Binding is static**: the task table carries a core number per task. Every core has its own
   ready set and its own dispatch loop; no scheduler state is shared between cores.
2. **No core-to-core lock in the scheduler**: because nothing is shared, there is nothing to
   protect. This is the reason A was chosen over a shared queue.
3. **On a single-core machine every task's core is 0**, and the model collapses to one scheduler
   over all tasks -- which is the whole of what is built now.
4. **A fault stays on its core**: one core's task overrunning does not stall another core's
   dispatch. (What a task may still share with another -- the signal array -- is not fixed here;
   that is adjudication 3.)
5. **Load balance is a configuration concern**: if one core is busy and another idle, the
   assignment is edited. The runtime does not move tasks to even things out.
**Community baseline (lens 1)**: Beckhoff documents the same shape -- one core runs the PLC
while the others run HMI and other software, and a dedicated core can be reserved for the real-
time runtime (`docs/reference/beckhoff.md` lines 118 and 599, in-repo first-hand). QP/C has no
multi-core model to compare against (in-repo first-hand: `include/qv.h` and `include/qk.h` carry
no core field). ARINC 653's time-partitioned model is cited from model knowledge only.
**Long-term account (lens 2)**: A fixes "assignment is static", and dynamic migration would be
an addition on top of it, not a rewrite. A shared queue (B) would have required a lock from the
first day, and a lock is close to impossible to remove once relied on. A dispatching master core
(C) would have made every other core depend on one point.
**Impact**: the task table gains a core-number field; `src/task.c` keeps one ready set per core.
Nothing is built for more than one core until a multi-core target exists. Rollback: remove the
field.


## D78: A shared signal has one writing core by default; core-to-core protection, when ever needed, is supplied by the port -- the core never grows a lock (2026-12-11)
**Status**: accepted (user-adjudicated one by one, adjudication 3 of 4: A, with B as the default
rule). ADDS to D24 and D28; it overturns neither.
**Context**: D77 bound each task to one core and gave every core its own scheduler, so the
schedulers share nothing. Tasks can still share a signal. Two standing rulings meet here: D24
makes the core "strict freestanding C89 -- no OS call", and D28 says "the core has zero
mechanisms: no locks, no barriers -- the discipline is the spec line, not core code". A third
fact bounds the work: the only target today has one core, so nothing that protects core-to-core
access can be exercised on real hardware yet.
**Ruling**: TWO LAYERS, AND THE FIRST IS THE ONE THAT APPLIES TODAY.
1. **Default rule (B): every signal has exactly one writing core.** Other cores may read it.
   A 32-bit write is atomic on the targets in scope (the signal type is `odi_i32`), so a reader
   sees either the old value or the new one. The loader REJECTS an image or configuration in
   which two cores both write one signal: a single-writer violation is a load-time error, not a
   run-time race.
2. **Escape hatch (A): a port MAY supply a critical-section pair.** A port that supplies it lets
   tasks on different cores write one signal under the port's own protection -- interrupts off
   on bare metal, a mutex on Linux, a suspended scheduler on FreeRTOS. A port that does not
   supply it gets today's behaviour with no overhead. The core contains the call site only.
3. **Neither standing ruling is edited.** D24's "no OS call" holds: the core does not know what
   the protection is, only that a port may offer it. D28's "no locks in the core" holds: there is
   no lock in the core, and the single-writer rule needs none. D24's shim contract is described
   from now on as four required functions plus one optional pair; that is an addition.
4. **Why the default is the single-writer rule**: it costs nothing, it is checkable before any
   pass runs, and it keeps both rulings intact. Why the escape hatch exists: the signal type may
   one day be wider than one atomic write, and at that point a single writer would no longer be
   sufficient.
5. **Nothing is built for the escape hatch now**: it cannot be tested on a one-core target. The
   call site and the port hook land with the first multi-core target.
**Community baseline (lens 1)**: QP/C's kernels contain no lock; a port supplies the critical
section and the kernel only invokes it (in-repo first-hand, `.refinfo/qpc/ports/`). Beckhoff
isolates its real-time runtime on a dedicated core rather than locking against other software
(in-repo first-hand, `docs/reference/beckhoff.md` line 118). That IEC 61131-3 tasks commonly
exchange global variables kept consistent for a pass is model knowledge, not verified.
**Long-term account (lens 2)**: the single-writer default is cheap to keep and cheap to leave --
the escape hatch is an addition, not a replacement. A spinlock in the core (the rejected option)
would have amended the central sentence of both D24 and D28 and could not be removed once
relied on. A spinlock also spins forever on bare metal, where nothing pre-empts it.
**Impact**: the task table gains a writing-core field per signal, or derives it; the loader gains
a single-writer check. `src/task.c` needs no protection code. The shim contract gains an optional
pair that no port supplies yet. Rollback: remove the check and the field.


## D79: The task table is part of the image, validated by the loader with the code -- and it lands in two steps (2026-12-11)
**Status**: accepted (user-adjudicated one by one, adjudication 4 of 4: A).
**Context**: D76 put the scheduler in the core, D77 bound tasks to cores, D78 set the single-
writer rule. What remained is where the list of tasks -- which program, what period, what
priority, which core -- lives. The v1 image is a 12-byte header plus one code segment, and the
loader has six rules plus three header checks, each with its own error code.
**Ruling**: THE TASK TABLE BELONGS TO THE IMAGE. THE LOADER VALIDATES IT TOGETHER WITH THE CODE,
IN ONE PASS.
1. **One image is one deployment**: the task table and the program segments it refers to cannot
   disagree, because they travel in one file and are accepted or rejected together.
2. **Same reasoning as D21**: that entry ruled the 61499 object tables into the image because
   host-side tables split deployment into two artifacts with no owner of atomicity and kept the
   largest new content out of cross-implementation comparison. Both reasons apply unchanged.
3. **New loader rules**: every task's program segment exists; every task's core is below the
   core count of the machine; no signal is written from two cores (D78's check). Each new rule
   gets its own error code, as the existing ones do.
4. **The image format version moves to 2**, and `SUPPORTED_IMAGE_VERSIONS` lists 1 and 2, so
   every v1 image keeps loading. D57 rules the three version numbers independent; this moves
   the image-format one.
5. **It lands in two steps, and the first is useful on its own**:
   - Step 1: `src/task.c` takes a task table that its caller hands it in memory. No image format
     change. The whole scheduler is written and tested on the single-core target.
   - Step 2: the table is written into the image and the loader learns to validate it. Nothing
     from step 1 is discarded.
6. **Field layout is not fixed here**: the byte layout of the table is specification work, the
   same as D21 left its section ordering open.
**Community baseline (lens 1)**: D21 is this repository's own precedent (in-repo first-hand).
The reference runtime reads its task configuration from the project and enforces an IEC priority
range of 0 (highest) to 48, with a stuck-task bound of ten of the task's own periods and a first
scan exempt from that count (in-repo first-hand, `.refinfo/openplc-runtime/core/src/plc_app/
task_policy.h`). That commercial PLC tools download tasks together with the program is model
knowledge, not verified.
**Long-term account (lens 2)**: A fixes the image format at version 2, a one-time cost; later
additions to the table are increments. A table outside the image (B) would have made deployment
two files that must match and would still need a format bump to be brought inside later. A
hard-coded table (C) would have been thrown away.
**Impact**: eventually the image format, the assembler, the C loader, the Rust bytecode crate,
the reference interpreter and the contract document. Not yet: step 1 touches only `src/task.c`
and its header. The published crates move to a new minor version when step 2 lands. Rollback of
step 1: delete `task.c`; step 2 has not been built.


## D80: A runaway program is stopped by an instruction-count bound in the core; D27's time watchdog no longer carries that guarantee (2026-12-11)
**Status**: accepted (user-adjudicated one by one, adjudication 1 of 7: A). AMENDS D27 item 3.
**Context**: a five-role expert panel found that the single-pass watchdog cannot fire on any host
that exists. `odi_sched_run_pass` re-reads `*now_us` on every instruction (`src/sched.c:50`), but
`ports/linux/host.c:77-78` reads the clock once into a local and passes its address, so the
difference is always zero; the bare-metal build links the same host file
(`ports/arm-cm/none/gnu/build.sh:60`); no test anywhere asserts `ODI_BC_ERR_WATCHDOG`; and the
simulator's virtual clock advances only after a clean pass (D69), so a time budget cannot fire
there at all. A program of `LOAD r0,1; JMP 0` passes all six load rules and hangs its core.
**Ruling**: THE CORE BOUNDS A PASS BY INSTRUCTION COUNT, SUPPLIED BY THE CALLER. EXCEEDING IT SETS
`ctx->err = ODI_BC_ERR_WATCHDOG` AND HALTS, EXACTLY AS THE TIME BUDGET WAS SPECIFIED TO DO.
1. **What it guarantees**: a pass terminates. That is the "must not hang" guarantee and nothing
   more.
2. **What it does not guarantee**: real-time behaviour. A count is not a duration, and a loop of
   cheap instructions can run long without reaching it. Real-time overrun -- a pass that runs too
   long but does finish -- is NOT decided here; it belongs to the task time and fault rules
   (adjudications 4 and 5).
3. **D27 item 3 is amended**: the watchdog is a count bound, not a microsecond budget. D27's clock
   rules (u32 microseconds, wrap-safe difference) stand unchanged for everything else that uses
   them.
4. **The traced variant gets the same bound**, so a pass that writes the ring cannot hang either.
5. **This aligns the C core with what the project already does**: the Rust wrapper
   (`crates/opendiads-rte/src/lib.rs`) drives `odi_vm_step` in its own loop with a step cap and
   never calls the core's pass function; the Rust interpreter (`interp.rs`) bounds by step count.
   The C core was the only implementation whose bound could not fire.
6. **A test must exist and must be observed red first** (C0): no test asserts the watchdog code
   today.
**Community baseline (lens 1)**: Zephyr supervises tasks with a software watchdog built on KERNEL
TIMERS, one channel per task, with an optional hardware watchdog as fallback (online first-hand,
Zephyr documentation). The reference runtime in this tree uses a monitoring thread above every
task, ten of the task's own periods as the stuck bound, a separate first-scan limit, and a signal
to abort (in-repo first-hand, `.refinfo/openplc-runtime/core/src/plc_app/task_policy.h`). CODESYS
is described as "high-priority tasks can preempt low-priority tasks, with watchdog support"
(in-repo first-hand, `docs/reference/codesys.md`). QP/C has no watchdog or overrun concept in its
own sources (in-repo first-hand). Both mechanisms that watch real time need an operating system;
a count is the only bound that works without one. RTEMS and FreeRTOS pages were not retrieved this
session and are not cited.
**Long-term account (lens 2)**: this locks "the termination bound is a count". A real-time budget
later is an addition on top -- the caller's own loop, or a second bound -- not a replacement. The
count must be re-calibrated when timers arrive in the image format's next version, because
instruction cost then stops being uniform.
**Impact**: `src/sched.c` and its traced variant, the declaration in `include/opendiads_bc.h`,
every caller (`ports/linux/host.c`, `ports/arm-cm/none/gnu/main.c`,
`crates/opendiads-diag/tests/ring_drain.rs`), and one new test. The bytecode and the load rules are
untouched. Rollback: restore the time comparison.


## D81: Tasks preempt each other at instruction granularity -- no assembly, because the v1 bytecode has no call stack; D28's atomic window is amended (2026-12-11)
**Status**: accepted (user-adjudicated one by one, adjudication 2 of 7: B). AMENDS D28.
**Context**: an earlier message in this session asserted that "tasks run one after another" and
drew it into the architecture diagram; nothing had ruled it. A panel then showed the consequence:
with a 10 ms / 1 ms high-priority task and a 100 ms / 12 ms low-priority task both due at t=0, the
high-priority task waits for the low one and is 3 ms late at 22% utilisation. A second claim from
earlier in this session -- that preemption would need per-architecture assembly -- was checked and
found false for this bytecode: `odi_vm_step` keeps no state outside `ctx` (`src/vm.c:268-283`),
the core has no mutable file-scope state, and the seven v1 opcodes contain no CALL/RET, so there
is no call stack to switch.
**Ruling**: A TASK MAY BE PREEMPTED BY A HIGHER-PRIORITY TASK BETWEEN ANY TWO INSTRUCTIONS, AND
RESUMES WHERE IT STOPPED.
1. **Mechanism**: the scheduler drives `odi_vm_step` per task. Everything a task owns is already
   in its `odi_vm_ctx` (pc, flags, registers through a pointer, the signal pointer, the
   breakpoint table, pause), so a switch is a change of which ctx the loop steps -- not a context
   switch in the usual sense. No assembly, no stack switching, plain C89.
2. **Where a pass starts and ends is unchanged**: `odi_sched_pass_begin` still marks a task's
   pass boundary (D32) and the pass still ends at that task's HALT (D72). A pass may now be split
   into several slices; it is still one pass.
3. **The D80 count bound is per task**: each task carries its own step counter, incremented every
   time that task executes an instruction, so an interleaved pass still terminates.
4. **D28 is amended**: one pass is an atomic observation window only while it runs to completion.
   Under preemption a task can be interrupted after reading one signal and before writing
   another, so it may observe another task's writes mid-pass. The ruling accepts that; it does NOT
   add the snapshot-and-publish variant (the rejected option C), because that would change the
   core's signal interface.
5. **Not decided here**: which task's write wins when two write one signal; what a task sees of
   another task's outputs inside the same tick; whether the host samples inputs once per tick or
   between slices; priority direction; tie-break; what a breakpoint in one task does to the
   others. Those belong to later adjudications.
6. **The gate's list of legitimate step callers grows**: `scripts/gate-gjb-subset.sh` names the
   scheduler file and the tests; `src/task.c` becomes a third legitimate caller.
**Correction recorded**: two statements from earlier in this session were wrong and are corrected
here -- "tasks run one after another" was never ruled, and "preemption needs per-architecture
assembly" does not hold for a bytecode without CALL/RET.
**Community baseline (lens 1)**: the reference runtime in this tree gives every IEC task its own
thread and lets the OS preempt by priority (in-repo first-hand,
`.refinfo/openplc-runtime/docs/ARCHITECTURE.md:173`); CODESYS is documented as "high-priority
tasks can preempt low-priority tasks" and as supporting preemptive multitasking (in-repo
first-hand, `docs/reference/codesys.md` lines 152, 188, 225); QP/C ships both a cooperative (QV)
and a preemptive (QK) kernel (in-repo first-hand). All three checked sources offer or use
preemption; run-to-completion has no precedent among them.
**Long-term account (lens 2)**: this holds only while the bytecode has no call stack. When the
image format's next version adds CALL/RET, a task owns a stack and a switch is no longer just a
change of ctx; the mechanism must be re-examined then. The amendment to D28 is the other cost:
any later requirement for a consistent multi-signal view inside one pass would need the snapshot
variant that was rejected here.
**Impact**: `src/task.c` drives `odi_vm_step`; the gate's caller list gains a third entry; D28
carries an amendment note. No bytecode change, no load-rule change. Rollback: run each pass to
completion.


## D82: Only one core is implemented now; the multi-core model stays ruled but unbuilt until a multi-core target exists (2026-12-11)
**Status**: accepted (user-adjudicated one by one, adjudication 3 of 7: A).
**Context**: D77 binds a task to a core and D78 gives each signal one writing core, so the model is
settled. What is not settled is how much of it can be built. Three facts bound the answer: the only
target has ONE Cortex-M core (`platforms/cpus/stm32f103.repl` declares one); Renode's only
dual-core candidate, `platforms/cpus/stm32h747.repl`, is a 141-byte, 7-line placeholder with no
processor declared, so it cannot run anything; and three multi-core questions have no answer and
no hardware to answer them with -- where the core count comes from (no function in the runtime or
the shim returns it), how a second core is started, and how per-core observability rings are ordered
when the cores share no clock.
**Ruling**: THE IMPLEMENTATION COVERS ONE CORE. EVERY TASK'S CORE NUMBER IS 0. THE MULTI-CORE HALF
OF D77 AND D78 STAYS RULED AND UNBUILT.
1. **The task table keeps its core field**: the model is not rewritten, only the range that is
   accepted today.
2. **The loader rejects a task whose core is not 0**, until a multi-core target exists. This
   narrows D79's second rule: without a core count anywhere in the runtime, "core below the core
   count" cannot be evaluated, so the check that can be evaluated is "core equals 0". It gets its
   own error code like every other load rule.
3. **One scheduler instance**: the per-core ready set of D77 exists as a design, not as a second
   instance.
4. **Why not build it now**: untested code is a liability. This review found two defects in code
   that was already committed and could have been exercised (a watchdog that cannot fire on any
   host, a bare-metal clock that does not advance). Multi-core code written today could not be
   exercised at all.
5. **Reopen trigger**: a multi-core target that can run this firmware -- a Renode platform that
   declares two processors, or real hardware -- or a user requirement for core partitioning.
6. **Still undecided even then**: the core-count source, second-core start-up, per-core ring
   ordering, and cross-core signal consistency beyond D78's single-writer rule.
**Community baseline (lens 1)**: the three checked references all realise multi-core through the
operating system -- the reference runtime gives every task a thread and relies on OS affinity
(in-repo first-hand, `.refinfo/openplc-runtime/docs/ARCHITECTURE.md:173`), CODESYS documents
multi-core support, and Beckhoff reserves a dedicated core for the runtime (in-repo first-hand,
`docs/reference/beckhoff.md:118`). None of them solves "start a second core on bare metal", which
is exactly the part this project would have to invent.
**Long-term account (lens 2)**: A locks nothing. Extending one scheduler instance to several is
additive once a target exists, and the rules that might turn out to be wrong are still cheap to
revise. Building the multi-core structure now (the rejected option) would have frozen an untested
shape and would be reworked when the first real dual-core target contradicts it.
**Impact**: `src/task.c` holds one scheduler; the loader gains a "core must be 0" rule with its own
error code; D79's second rule is narrowed as described. Rollback: none needed; the model is intact.


## D83: The scheduler counts ticks and never reads a clock; the host emits ticks, and a period is a whole number of ticks (2026-12-11)
**Status**: accepted (user-adjudicated one by one, adjudication 4 of 8: A). AMENDS D69.
**Context**: D76 put the scheduler in the core, D81 made tasks preemptable, D82 limited the build
to one core. Nothing said what tells the scheduler that time has passed. The reference runtime in
this tree uses a base tick equal to the greatest common divisor of all task intervals and releases
a task when the master tick count divides by that task's divisor
(`.refinfo/openplc-runtime/core/src/plc_app/plc_state_manager.cpp:948-950, 1001-1007`); it refuses
to clamp a sub-millisecond base tick because clamping "breaks the per-task time grid". The shim
contract has no wait function, and the Linux host loop runs back to back without pacing.
**Ruling**: THE SCHEDULER COUNTS TICKS AND NEVER READS A CLOCK. THE HOST DECIDES WHEN A TICK HAS
HAPPENED.
1. **The scheduler's input is a tick**: one call means one tick. It marks every task whose period
   has elapsed as ready and runs them by priority (D81). It contains no time comparison and no
   clock call.
2. **A period is a whole number of ticks.** The tick length is the host's choice; the natural one
   is the greatest common divisor of the declared periods, so every period lands on the grid.
3. **The host paces ticks against the shim clock**: a bare-metal main loop polls `plat_now_us()`
   and emits a tick when the boundary has passed; a Linux host sleeps until it. The shim contract
   gains nothing.
4. **A hard constraint on bare metal**: the clock's accumulator detects one wrap per read, and a
   full-range SysTick wraps every 233 ms, so the loop must read the clock at least that often or
   the clock under-counts. Recorded as a limit of the current bare-metal shim, to be written into
   its notes when that clock is repaired.
5. **D69 is amended**: virtual time in the simulator advances one configured step per TICK, not
   per pass. A tick may contain several tasks and several pass slices; the step belongs to the
   tick.
6. **Not decided here**: what happens when a tick arrives late, or when a task is still inside its
   pass at its next release (adjudication 5); how many missed activations become a fault
   (adjudication 6); how a period that is not a multiple of the tick is handled if the greatest
   common divisor is not used.
**Community baseline (lens 1)**: the reference runtime (in-repo first-hand, cited above). No
checked source has a scheduler read a clock to decide releases; the ones examined count ticks.
Zephyr's task watchdog runs on kernel timers, which is the kernel supplying the tick (online
first-hand, Zephyr documentation).
**Long-term account (lens 2)**: A makes the scheduler a pure function of a tick sequence, which is
why it can be tested with a fixed sequence and compared across implementations. A clock-reading
scheduler (the rejected option) would make dispatch depend on call timing and would have needed
D69 rewritten before it could be tested at all.
**Impact**: `src/task.c` takes a tick and a task table; the hosts emit ticks; D69 carries an
amendment note; the bare-metal shim notes gain the 233 ms constraint. No bytecode or load-rule
change. Rollback: none needed while no scheduler exists.


## D84: A release that finds a task still inside its pass is skipped, never queued; the task runs at a lower effective rate and the others are unaffected (2026-12-11)
**Status**: accepted (user-adjudicated one by one, adjudication 5 of 8: A).
**Context**: D83 made the scheduler count ticks. Two things can go wrong at a tick: the host may
emit it late, and a task's period may elapse while its previous pass has not reached HALT. The
reference runtime in this tree answers the second: "worker still in its previous scan -> overrun.
Do NOT re-release (binary), so activations never pile up. The task simply runs at a lower effective
rate; the others are unaffected"
(`.refinfo/openplc-runtime/core/src/plc_app/plc_state_manager.cpp:1244-1247`), and it counts the
skipped tick unless the task is in its first scan (lines 1249-1261). A second in-repo reference
separates an overall loop timeout, which trips a watchdog, from a single body timeout, which only
raises an alarm and "execution continues (not blocking other machines)"
(`docs/reference/qitech-control.md:315-317`).
**Ruling**: A RELEASE THAT FINDS THE TASK STILL INSIDE ITS PASS IS SKIPPED. THE ACTIVATION IS NOT
QUEUED AND THE PASS IS NOT ABANDONED.
1. **The task finishes its current pass**, then waits for its next release. Its effective rate
   drops; nothing piles up.
2. **Other tasks are unaffected**: the scheduler moves on exactly as it would have.
3. **A late host tick is not a catch-up**: ticks the host emits late are counted as missed
   deadlines, not replayed into extra activations.
4. **Every skipped release is counted**, so a task running at a reduced rate is visible. The first
   pass of a task is exempt from that count, so a slow initialisation is not read as an overrun.
5. **Not decided here**: how many skipped releases, or how many consecutive faults, become a
   controller-level stop (adjudication 6); what the outputs do on a stop; how long a task's outputs
   may stay stale before that is itself a fault.
6. **What this implies for the scheduler's state**: a released/completed pair per task (the
   reference uses exactly that to tell an idle task from a busy one) and an overrun counter per
   task. The observability ring carries neither a task id nor a duration today; this ruling
   surfaces that gap and does not fix it.
**Community baseline (lens 1)**: the reference runtime and the qitech-control document (both
in-repo first-hand, cited above); Beremiz documents runtime statistics showing min/max/current cycle
time (in-repo first-hand, `docs/reference/beremiz.md:693`). QP/C's framework sources contain no
missed/overrun/dropped concept (in-repo first-hand, empty search). FreeRTOS and RTEMS pages could
not be retrieved this session and are not cited.
**Long-term account (lens 2)**: A locks "a pass is never abandoned", which keeps D32's state rules
simple: a pass ends only at HALT or at a fault. Restarting an unfinished pass (the rejected option)
would have produced mixed output frames and has no precedent. Catching up (the other rejected
option) adds load exactly when the system is already overloaded.
**Impact**: the scheduler carries a released/completed pair and an overrun counter per task. No
core change beyond what D80 and D81 already require. Rollback: none needed while no scheduler
exists.


## D85: One task's fault or overrun stops that task and is counted; only a threshold escalates to a controller stop (2026-12-11)
**Status**: accepted (user-adjudicated one by one, adjudication 6 of 9: A).
**Context**: D32 latches an error per context, so a faulted task already cannot run again until its
image is re-loaded. D84 skips a release that finds a task busy and counts it. What was undecided is
how far a task's problem reaches. Two in-repo references answer it the same way: the reference
runtime lowers the offending task's rate and leaves the others "unaffected", then stops the whole
controller when a task stays inside one scan for ten of its own periods
(`.refinfo/openplc-runtime/core/src/plc_app/plc_state_manager.cpp:1244-1247, 1286-1300`;
`task_policy.h:28,32`); the qitech-control document raises only an alarm for a single body timeout
and trips the watchdog on an overall loop timeout (`docs/reference/qitech-control.md:315-317`).
**Ruling**: ONE TASK'S FAULT OR OVERRUN STOPS THAT TASK AND IS COUNTED. IT DOES NOT STOP THE
CONTROLLER. A THRESHOLD ESCALATES.
1. **Scope**: a faulted task's context stays latched (D32) and leaves the ready set. Every other
   task is scheduled exactly as before.
2. **Counting**: each task carries a fault count and an overrun count (D84). The first pass is
   exempt from the overrun count.
3. **Escalation**: when a task's count reaches a threshold, the scheduler stops the controller. The
   threshold is a configuration value, not a constant compiled into the core, and it is NOT fixed
   by this ruling: the reference's "ten of its own periods" was measured with one operating-system
   thread per task, and the preemptive model here has no measurement behind it yet. A default is
   chosen at implementation time and marked as needing measurement.
4. **Recovery of a single task** stays a re-load of its image, which is the only thing that clears
   the latch today; nothing in this ruling makes recovery automatic.
5. **Not decided here**: what the outputs show when a task stops or the controller stops
   (adjudication 7); whether a stale output is itself a fault after some time; the first-scan and
   initial-value rules (adjudication 8); what a breakpoint in one task does to the others
   (adjudication 9).
6. **Surfaced gap, now a requirement**: the observability ring record carries a sequence number, a
   kind and two payload words, and neither a task id nor a duration, so once several tasks exist a
   fault record cannot say which task faulted.
**Community baseline (lens 1)**: the two in-repo references cited above. No checked source stops
the whole controller on the first single-task event.
**Long-term account (lens 2)**: A locks "there is an escalation threshold"; the number stays
adjustable, so a later measurement only changes a configuration value. An immediate controller stop
(the rejected option) would have made one task's defect take down unrelated tasks. Never escalating
(the other rejected option) would have left a repeatedly failing task in its slot with nothing
reporting it.
**Impact**: the scheduler carries two counters per task and one controller-level stop rule; the ring
record gains a task id. No bytecode or load-rule change. Rollback: none needed while no scheduler
exists.


## D86: On a controller stop every output goes to zero; a single stopped task keeps its outputs and is reported by its counters (2026-12-11)
**Status**: accepted (user-adjudicated one by one, adjudication 7 of 9: B).
**Context**: D85 stops one task without touching the others and escalates at a threshold. What the
outside world sees was undecided. Three facts framed it: the reference runtime zeroes every output
on stop, runs one last I/O frame and holds it for 500 ms
(`.refinfo/openplc-runtime/core/src/plc_app/plc_state_manager.cpp:708-722`;
`task_policy.h:34-36`); our signals are written in place (`src/vm.c:218-224`), so a task that faults
leaves a frame that is part new and part old; and the function that can fill the whole array exists
with no caller anywhere (`src/hal.c:10-20`).
**Ruling**: A CONTROLLER STOP SETS EVERY SIGNAL TO ZERO, THROUGH THE EXISTING FILL FUNCTION. A
SINGLE TASK'S STOP CHANGES NO SIGNAL.
1. **Controller stop**: every signal becomes 0. No new interface is introduced; the function that
   fills the array is called with 0.
2. **A single task's stop leaves its outputs alone**: they keep their last values, and the task's
   fault and overrun counters (D85) are the report that they are stale.
3. **Why a stopped task's outputs are not zeroed**: the reference leaves them, and zeroing a subset
   would change what the other tasks read inside the same tick.
4. **Hold time is an implementation decision**: the reference waits 500 ms so that plugins on other
   threads can send the last frame. This host is single-threaded; whether any wait is needed is
   decided when the stop path is written.
5. **Zero is the default safe value.** A per-signal safe value is a later addition and needs a place
   to declare it (task table or image); that place is not decided here.
6. **A stale output is not itself a fault** under this ruling; the counters are the signal.
7. **Not decided here**: the initial value of the signal array at load (adjudication 8); whether a
   program can tell its first pass (9); what a breakpoint in one task does to the others (10);
   retained variables across a power loss (11).
**Community baseline (lens 1)**: the reference runtime, cited above (in-repo first-hand). The
qitech-control document says a watchdog is triggered but does not say what happens to outputs
(in-repo first-hand). No per-signal safe value exists anywhere in this project's contracts or
reference documents (in-repo first-hand, empty search).
**Long-term account (lens 2)**: B locks "the default safe value is 0". Declaring a per-signal value
later is additive, not a reversal. Holding the last value (the rejected option A) would have left
an invisible failure: nothing outside would learn that the value stopped being maintained. Per-signal
safe values (the rejected option C) would have needed a declaration site, and therefore a contract
change, before anything could be built.
**Impact**: one call to the existing fill function on the controller-stop path. Nothing else
changes. Rollback: remove the call.


## D87: The signal array is zeroed when an image is loaded; a loaded image starts from the same values on every platform (2026-12-11)
**Status**: accepted (user-adjudicated one by one, adjudication 8 of 11: A).
**Context**: three facts framed it. The loader stores the caller's signal pointer and writes nothing
(`src/vm.c:152`). On bare metal nothing zeroes memory: the start-up file says there is no `.bss`
zeroing loop (`ports/arm-cm/none/gnu/start.c:10`), so the array holds whatever RAM held at power-up.
And the language subset has no way to declare an initial value
(`docs/contracts/st-subset-v1.md:30-42`). The reference runtime seeds its image from the values the
program declares, then overlays retained values
(`.refinfo/openplc-runtime/core/src/plc_app/plc_state_manager.cpp:827-831`) -- a shape this project
cannot copy yet, because nothing here declares such values.
**Ruling**: LOADING AN IMAGE SETS EVERY SIGNAL TO 0, THROUGH THE EXISTING FILL FUNCTION.
1. **Who does it**: the load path, before the first pass. The function is `odi_hal_signal_init`
   (`src/hal.c:10-20`), which exists and has had no caller until now.
2. **Why zero and not "declared values"**: zero needs no new format, makes the same image start
   identically on every platform (which the cross-target comparison needs), and removes the
   bare-metal dependence on RAM happening to be zero. Declared initial values belong to the image
   format's next version, together with a language subset that can express them.
3. **Consequence for programs**: a non-zero initial value must be assigned by the program itself.
   A pass restarts at pc = 0 every time (D32) and the signal array persists across passes, so a
   program can assign a value once by guarding the assignment with a signal that starts at 0 --
   the idiom that ruling 9 makes explicit.
4. **A controller stop sets the array to zero again** (D86), so a restart after a stop re-runs
   whatever initialisation the program guards that way. That is a cold restart and is intended.
5. **Not decided here**: whether a first pass is distinguishable in any other way (adjudication 9);
   retained variables across a power loss (adjudication 11).
6. **A companion gap**: the register block the context points at is caller-provided too and is
   likewise never written at load, so on bare metal it also holds uninitialised RAM. It should be
   zeroed on the same path. That is the same decision applied to the other caller-provided block,
   and it is listed as a no-discretion follow-up, not a new ruling.
**Community baseline (lens 1)**: the reference runtime's declared-value seeding (in-repo
first-hand, cited above). Nothing in this project's contracts or reference documents describes a
signal initial value (in-repo first-hand, empty search).
**Long-term account (lens 2)**: A locks "a loaded image starts from zero". Declared initial values
later are written on top of that zero, so nothing here is reversed. Leaving initial values to the
host (the rejected option) would have made the same image start differently on different platforms
and left bare metal reading uninitialised RAM.
**Impact**: one call on the load path. No new interface, no bytecode or load-rule change.
Rollback: remove the call.


## D88: No first-pass mechanism is added; a program marks its own first pass with a signal that starts at zero (2026-12-11)
**Status**: accepted (user-adjudicated one by one, adjudication 9 of 11: A).
**Context**: a program that must initialise something once cannot tell its first pass. Every pass
restarts at pc = 0 (D32), the context's flag byte holds only the zero flag
(`include/opendiads_bc.h:76,130`), and the language subset has no special identifier for it. A probe
on 2026-12-11 showed that a program can do it today with no new mechanism:
`f := S[7]; if f = 0 then S[0] := 5; S[7] := 1; end_if;` compiled, ran, assigned on the first pass
and not again on the next two (`S[0]=5, S[7]=1` on passes 1 to 3). It works because a loaded image
zeroes its signals (D87) and signals persist across passes (D32).
**Ruling**: NO FIRST-PASS MECHANISM IS ADDED. A PROGRAM MARKS ITS OWN FIRST PASS WITH A SIGNAL THAT
STARTS AT 0.
1. **The idiom**: read a signal into a variable, test it against 0, do the one-time work, then set
   the signal to 1. It is written into the language subset's documentation as the way to do
   one-time initialisation.
2. **Why no slot supplied by the host**: the host would become the writer of a signal that no task
   owns, which D78's single-writer rule does not allow, and the scheduler would carry extra state
   for it.
3. **Why no flag bit and instruction**: that is a new opcode and therefore a contract version, and
   nothing needs it yet.
4. **What a controller stop does**: the array is zeroed (D86), so the mark is lost and the one-time
   work runs again after a restart. That is a cold restart and is intended.
5. **Cost, stated**: each task that needs one-time initialisation spends one signal slot on its
   mark, and nothing checks that the idiom is used correctly.
6. **Not decided here**: what a breakpoint in one task does to the others (adjudication 10);
   retained variables across a power loss (adjudication 11).
**Community baseline (lens 1)**: D32 already rules that re-initialisation is the program's own load
prefix (in-repo first-hand). The reference runtime's "first scan" is internal -- it only exempts
the first scan from the stuck count (`task_policy.h:85-88`) -- and its initial values come from what
the program declares, not from a first-scan test (in-repo first-hand). No checked reference document
describes a program-visible first-scan flag (in-repo first-hand, empty search). That commercial PLCs
expose one is model knowledge, not verified.
**Long-term account (lens 2)**: A locks nothing. A language-level flag later (the rejected option)
would be an addition for the image format's next version, and programs written with the idiom keep
working.
**Impact**: a documentation change in the language subset; no code change. Rollback: none needed.


## D89: A breakpoint pauses its own task only; every other task and the tick continue (2026-12-11)
**Status**: accepted (user-adjudicated one by one, adjudication 10 of 11: A).
**Context**: D36 rules that a paused VM "finishes the current pass and stops at the pass boundary --
never mid-scan", with the host polling the pause bit at about 10 Hz. The code differs: a breakpoint
sets `pause` at once (`src/vm.c:292-293`) and the step function returns on it between two instructions
(`src/vm.c:280`). In a task loop that clears `pause` at every pass boundary (`src/sched.c:23`), a
paused task would restart on its next release before a debugger could look at it. No checked source
shows a multi-task breakpoint policy: the reference runtime does no instruction-level debugging (no
file under `plc_app` mentions breakpoints), and the GDB page that describes all-stop versus non-stop
was not retrieved this session.
**Ruling**: A BREAKPOINT PAUSES THE TASK THAT HIT IT AND NOTHING ELSE.
1. **The paused task does not start a new pass**: the scheduler leaves it out of the ready set while
   its pause flag is set. The flag is cleared only by whoever resumes it, not by the pass boundary.
2. **Every other task keeps running**, and the host keeps emitting ticks. This follows D85: one
   task's condition does not reach the others.
3. **What this costs**: while a task is paused, the others go on changing signals, so what the
   paused task sees when it resumes depends on what they did in the meantime. Single-stepping is
   therefore not guaranteed to be repeatable across a pause.
4. **The paused task's outputs hold their last values** (D86 for a single stopped task). A
   breakpoint in a task that drives equipment is a condition the user must account for.
5. **Not decided here**: whether D36 or the code is right about where a pause takes effect; that is
   a separate no-discretion correction and needs the user's choice of direction. Retained variables
   across a power loss are adjudication 11.
**Community baseline (lens 1)**: D85 in this ledger (in-repo first-hand). The reference runtime has
no instruction-level debugging (in-repo first-hand, empty search). The all-stop versus non-stop
distinction in GDB is model knowledge this session and is not cited as evidence.
**Long-term account (lens 2)**: A locks "debugging does not stop the rest of the system". A
freeze-everything mode later (the rejected option B) would be an addition for whoever needs
repeatable stepping, and would have to decide what happens to equipment whose outputs freeze.
Disallowing breakpoints with several tasks (the other rejected option) would have left a permanent
gap in a multi-task runtime.
**Impact**: the scheduler skips a paused task; the resume path clears the flag. No change to the
breakpoint table or the D36 polling model. Rollback: none needed while no scheduler exists.


## D90: Retained variables are not built now; the reference runtime's three-call shape is recorded so the work can start without new research (2026-12-11)
**Status**: accepted (user-adjudicated one by one, adjudication 11 of 11: A). DEFERRED with an unlock
condition.
**Context**: a controller usually keeps some values across a power loss -- a running total, the state
before a fault. A five-role panel rated this a high-importance gap in D76-D79 and called it a
standard IEC requirement (the standard text itself was not verified). The reference runtime in this
tree answers it with three calls: read once at start before the first scan, save once every scan
while running, flush once as the program is unloaded
(`.refinfo/openplc-runtime/core/src/plc_app/plc_retain.h:36-41`). It saves unconditionally every
scan, without comparing values (lines 44-50); with no storage driver the three calls are no-ops and
retention degrades to none (lines 32-34); the storage backend is optional and a file-backed one
exists (`plc_retain.cpp:139-142`). Nothing in this runtime has a non-volatile concept: the shim
contract is four functions, the core and the start-up code mention none, and on bare metal the image
is a const array in a flash region declared as 128 KiB with no spare area (`main.c:34-35`;
`stm32f103.ld:16`).
**Ruling**: RETAINED VARIABLES ARE NOT BUILT NOW.
1. **Nothing is implemented and no interface is added.** The shim contract stays at four required
   functions plus the one optional pair of D78.
2. **Unlock condition**: the first program that needs a value to survive a power loss, or the first
   target with a usable non-volatile store.
3. **The shape to use then, recorded from the reference**: read at start, save on a cadence, flush
   at stop; with no driver the calls are no-ops.
4. **One question the reference does not answer for bare metal**: it saves every scan and relies on
   a file store or a caching driver. A microcontroller's flash is erased a page at a time and has a
   limited number of erase cycles, so "every scan" cannot be copied as it is. How often to save is
   a separate design decision for that target.
5. **Still open when the work starts**: where the list of retained signals is declared (it has no
   home in the image or in any configuration file today), and what a retained value means together
   with D87 (a loaded image zeroes its signals) -- a retained value must be applied after that
   zeroing, which is the order the reference uses.
**Community baseline (lens 1)**: the reference runtime, cited above (in-repo first-hand). That IEC
61131-3 requires retained variables is the panel's statement; the standard text was not read.
**Long-term account (lens 2)**: A locks nothing. The three-call shape is recorded, so the later
work starts from a verified design instead of a new survey. Defining the interface now (the rejected
option B) would have added three functions no platform implements and no test can exercise.
Building it now (the rejected option C) would have needed a contract change for the retained list and
a flash driver that could not be exercised on any target.
**Impact**: none. A backlog entry carries the unlock condition. Rollback: not applicable.


---

## Addenda recorded 2026-12-11, after a five-role panel review of D76-D79

The ledger is append-only, so these corrections are new text. The entries they correct keep their
original wording.

### Addendum to D77: the Beckhoff citation does not say that a task is bound to a core

D77 cites `docs/reference/beckhoff.md` lines 118 and 599 as the community baseline for binding each
task to one core. Both lines were re-read on 2026-12-11. Line 118 says a dedicated core can be
reserved for the real-time runtime as a whole ("configurable dedicated core (isolated core) for
TwinCAT exclusive use"), and line 599 says one core runs the PLC while other cores run other
software. Neither says that an individual task owns an individual core. The citation supports "a
runtime may keep a core to itself", not "a task keeps a core to itself". The ruling's own reasons
(no scheduler state shared between cores, therefore no lock) do not depend on the citation, and D82
keeps the model while limiting what is built. The ruling stands; its citation is corrected here.

### Addendum to D69: no test covers the watchdog

D69 item 5 ends with "The watchdog stays covered by the tests that supply time values directly."
That sentence was checked on 2026-12-11 and is false. No test in the workspace asserts
`ODI_BC_ERR_WATCHDOG` or hands the pass function a clock that advances during a pass: the symbol
appears only in its definition, in `src/sched.c`, in the generated binding, and in the Rust
wrapper's step-cap conversion. D80 replaces the time watchdog with an instruction-count bound and
requires a test that is observed red before it is trusted. D83 has already amended D69 item 1
(virtual time advances per tick). This addendum records the false coverage claim only.

## D91: Tasks do not preempt each other; a task runs its pass to the end before another starts -- D81's instruction-granularity preemption is withdrawn (2026-12-11)
**Status**: accepted (user-adjudicated one by one, restart of the D76-D90 queue, adjudication 1 of 8: B).
**Supersedes**: D81 items 1, 2 and 3. D81 item 4 (the amendment to D28) is withdrawn with them,
because the condition it amended for no longer exists. D81 items 5 and 6 stand: item 6's
correction of two false statements from that session remains true, and the clause it added to
`scripts/gate-gjb-subset.sh` is unaffected.
**Context**: D81 ruled that a higher-priority task may take over between any two instructions,
and that a pass may therefore be split into slices. A panel review of D76-D90 found that ruling
had three consequences nobody had costed. (1) It contradicts D76 item 4, which has `task.c`
start a pass through the existing `odi_sched_run_pass` and promises "no change to `sched.c`" --
that function resets `pc` at entry (`src/sched.c:38`, resets at `:20-23`), so it cannot deliver a
slice. (2) It contradicts the bytecode contract's "one pass is one atomic observation window"
and its "a `SIG` write publishes at pass end" (`docs/contracts/opendiads-bc.md:69-72`), while the
code writes the shared array at once (`src/vm.c:222`). (3) Nothing in the ruling set said how
often the switch happens, so the scheduler -- which by D83 never reads a clock -- had no way to
know when a tick had ended, and a high-priority task could consume the whole tick while a
low-priority task never ran. Costing the alternatives: QP/C's preemptive kernel QK carries a
priority-ceiling lock (`actPrio/actThre/lockCeil`, `.refinfo/qpc/include/qk.h`) while its
non-preemptive kernel QV defines the scheduler lock as an empty macro because it needs none
(.refinfo/qpc/include/qv.h); the reference runtime gets preemption free from one OS thread per
task (`PLC_FIFO_TASK_MAX 49`, `.refinfo/openplc-runtime/core/src/plc_app/task_policy.h`). This
target is a single-threaded bare-metal loop, so preemption would have to be written by hand.
**Ruling**: A TASK RUNS ITS PASS TO THE END. NO TASK TAKES OVER FROM ANOTHER.
1. **Dispatch**: the scheduler picks the highest-priority ready task and runs one whole pass of
   it through `odi_sched_run_pass`. While that call is running, no other task executes.
2. **A pass is atomic again**: D28's "one pass is one atomic observation window" holds without
   qualification, and the contract's "publishes at pass end" (`opendiads-bc.md:72`) describes
   the implementation truthfully again. No code change is needed for that sentence to become
   true.
3. **No switch point, therefore no quantum**: the number the earlier adjudication would have had
   to invent (how many instructions before yielding) does not exist. `src/task.c` needs no such
   field and no default value that could only be guessed.
4. **D76 item 4 now holds as written**: `task.c` starts a pass through the existing
   `odi_sched_run_pass`, and `sched.c` is not modified. The contradiction the panel found between
   D76 and D81 is dissolved by withdrawing D81, not by editing D76.
5. **Worst-case response, stated honestly**: a task waits for its own pass plus the longest single
   pass of any lower-priority task, plus the passes of any higher-priority tasks that release in
   between. It is NOT the sum of all tasks' periods.
6. **The limit this ruling accepts**: if two tasks' periods differ by an order of magnitude (the
   commercial norm is 1 ms / 10 ms / 100 ms, `docs/reference/codesys.md:221`), a fast task can
   miss many releases behind one long scan. **Unlock condition: the first program whose fastest
   and slowest task periods differ by more than 10:1 reopens this adjudication.** That ratio is
   chosen because at 10:1 the longest blocking already consumes a tenth of the fast task's
   period. Recorded in the backlog so it is not forgotten.
7. **What this does not decide**: whether a task's outputs may be stale before that is a fault
   (D86 item 6 says not); priority direction and tie-break (adjudications 2 and 3 of this
   restart); how a task recovers (adjudication 6); whether a paused task counts as overrunning
   (adjudication 5).
**Community baseline (lens 1)**: QP/C's QV kernel is the same shape and its scheduler lock is an
empty macro, in-repo first-hand (`.refinfo/qpc/include/qv.h`). QP/C's QK shows what preemption
costs -- a priority-ceiling lock, in-repo first-hand (`.refinfo/qpc/include/qk.h`). The reference
runtime takes the opposite route because its platform supplies threads, in-repo first-hand
(`task_policy.h`). CODESYS documents preemptive priorities with a watchdog and typical 1/10/100 ms
periods, in-repo second-hand translation (`docs/reference/codesys.md:221-225`). No claim here was
verified online.
**Long-term account (lens 2)**: this locks "a pass is atomic", which is the property the IEC scan
model exists to provide and the property a control law needs -- a controller must see one
consistent snapshot of its inputs. It locks out "a fast task is never delayed by a slow one". The
unlock condition in item 6 is what makes that lock reversible: the ratio, not a vague "later".
Option A (an instruction quantum) would have kept preemption and cost a field whose default value
had no measurement behind it, plus a permanently false contract sentence. Option C (a time slice)
would have required the scheduler to read a clock -- against D83 -- and would have rested on the
bare-metal clock that is currently defective (`ports/arm-cm/none/gnu/plat.c:30-31,35,66-69`).
**Impact**: `src/task.c` calls `odi_sched_run_pass` once per task release and has no slice logic;
`sched.c`, `vm.c` and `hal.c` are untouched, as D76 promised. The architecture document's
preemption row, the runtime module README's rulings table, `source-layout.md` section 9 and
`status.md` lose their preemption wording. Rollback: re-mint D81 items 1-3; nothing is built yet.


## D92: A task's priority defaults to a rate-monotonic derivation from its period and may be overridden; 0 is the highest number (2026-12-11)
**Status**: accepted (user-adjudicated one by one, restart of the D76-D90 queue, adjudication 2 of 8: D).
**Context**: D91 rules that the scheduler runs the highest-priority ready task to the end of its
pass, but nothing in the ledger says where a priority comes from or which direction is high. Two
in-repo sources disagree in shape. The reference runtime takes an explicit number per task -- its
task record carries `interval_ns` and `priority` as independent fields
(`.refinfo/openplc-runtime/core/src/plc_app/plc_state_manager.h:52-53`) and its policy header says
"IEC TASK priority range accepted by the runtime. 0 is the highest", range 0-48, out-of-range
values clamped to the nearest end (`task_policy.h:65-66,70-79`). TwinCAT does the opposite by
default and keeps the manual route open: "by default the system automatically assigns priorities
on the principle that shorter cycle = higher priority, but it can be adjusted manually"
(`docs/reference/beckhoff.md:205`). This repository's own reference note recommends TwinCAT's
strategy by name: "OpenDIADS can reference TwinCAT's Rate-Monotonic Scheduling strategy to assign
fixed priorities" (`beckhoff.md:734`). Neither source states a direction in the same sentence as
the derivation, and only the reference runtime states one at all.
**Ruling**: THE DEFAULT PRIORITY IS DERIVED FROM THE PERIOD, AND A TASK MAY OVERRIDE IT.
1. **Default (empty priority field)**: the task's priority is derived so that a shorter period
   gets a higher priority -- rate monotonic. A program that never mentions priority gets a
   sensible schedule for free.
2. **Override (priority field filled)**: the declared number wins. This is the case TwinCAT
   keeps open and the only one that can express "a 10 ms task outranks a 5 ms task because it
   drives a safety output".
3. **Direction**: 0 is the highest, matching the reference runtime's policy header
   (`task_policy.h:65`). The range is 0-48, taken from that same header, because it is the IEC
   TASK priority range this project will meet when it consumes a compiler.
4. **Out of range is REJECTED, not clamped.** The reference runtime clamps to the nearest end
   (`task_policy.h:76`); this ruling refuses instead, because D79's loader rules are all
   "reject rather than guess" and a clamped 99 silently becoming 48 is exactly the class of bug
   those rules exist to prevent.
5. **An override costs the rate-monotonic guarantee, and the loader says so.** Rate-monotonic
   schedulability bounds are derived from "shorter period, higher priority". Once a task
   overrides, that bound no longer describes the system, so the worst-case response has to be
   measured rather than computed. The loader emits a warning naming the task; it does NOT
   refuse, because an override is a deliberate act.
6. **Two checks are required** (this is where the shape's cost lands): when the field is empty,
   check that the derived priorities are actually distinct or that the tie is intended (D22's
   insertion order breaks the tie, so it must be a stable order); when the field is filled,
   check the range and warn on a suspicious pair such as a 1 ms task declared at 20 while a
   100 ms task sits at 0.
7. **What this does not decide**: the field's width, its sentinel value for "empty", and the
   task table's byte layout -- D79 item 6 leaves the layout open until the image format v2 lands.
   This ruling fixes only the semantics: the field MAY be empty, and empty means derived.
**Community baseline (lens 1)**: TwinCAT's automated-but-adjustable shape is the direct source,
in-repo second-hand translation (`docs/reference/beckhoff.md:205`), and this repository's own note
recommends adopting it (`beckhoff.md:734`). The direction and the 0-48 range come from the
reference runtime's policy header, in-repo first-hand
(`.refinfo/openplc-runtime/core/src/plc_app/task_policy.h:65-66`). CODESYS documents preemptive
priorities but not their direction (`docs/reference/codesys.md:225`, second-hand). Whether IEC
61131-3 itself fixes 0 as highest was NOT verified -- the standard text was not read.
**Long-term account (lens 2)**: this is the only shape of the three that grows. Starting with
explicit-only (the rejected option A) leaves no default; starting with derived-only (the rejected
option B) has to add a field before anyone can say "this short task must not outrank that one".
Starting here costs two loader checks instead of one, and the price of an override is stated
rather than hidden. The option with the reversed direction (the rejected option C) contradicted
IEC, the reference runtime and TwinCAT at once, and would have forced a conversion at every
boundary with an external tool.
**Impact**: the task table needs a priority field that admits an "empty" value; the loader gains
a range check, a suspicious-pair warning and an override warning; `src/task.c` derives priorities
once at start-up rather than per tick. No opcode, no bytecode change, nothing in `sched.c`.
Rollback: make the field mandatory and the ruling collapses to option A.


## D93: Tasks preempt each other at instruction granularity again, and an input snapshot restores the consistent view; time and space partitioning is deferred with a hardware condition (2026-12-11)
**Status**: accepted (user-adjudicated one by one, restart of the D76-D90 queue, adjudication 3 of 8: E).
**Supersedes**: D91 item 1 (a task runs its pass to the end) and D91 item 3 (no switch point, therefore
no quantum). D91 item 2 stands in amended form: a pass is no longer atomic as a whole, but the INPUT
a pass observes is atomic (item 3 below). D91 items 4-7 stand; item 4 needs the correction recorded
here, because `sched.c` must now change.
**Context**: D91 was chosen on the argument that preemption would have to be written by hand and
would contradict D76's "no change to `sched.c`". A user challenge asked why the runtime could not be
preemptive and cooperative, and partitioned, from the start, citing QP/C. Checking the citations
showed the argument rested on two analogies that do not hold here.
(1) QP/C's preemptive kernel is **pure C**: `src/qk/qk.c` is 380 lines of C, and the context switch
lives in the PORT (`ports/arm-cm/qk/gnu/qk_port.c:345`, a `PendSV_Handler` containing
`__asm volatile`). QP/C's non-preemptive kernel is `src/qv/qv.c`, 197 lines. So "preemption needs
assembly" is true only of the switch, never of the scheduler.
(2) More important, the switch is **cheap for this runtime and expensive for QP/C**. `src/vm.c` has
no file-scope mutable state (`grep '^static'` finds no variables; the header comment states the
rule) and `odi_vm_step` reads and writes only its `odi_vm_ctx` (`include/opendiads_bc.h:127-139`,
40 bytes). Switching a task is therefore choosing which ctx the next `odi_vm_step` receives -- one
pointer -- while QK must `PUSH {r0,lr}` and save a real call stack. The cost argument that decided
D91 was imported from a runtime with a different structure.
(3) The real cost of preemption here is not the switch, it is CONSISTENCY: with `SIG` writing the
shared array immediately (`src/vm.c:222`), a preempted task's control law can read a half-updated
pair of signals. That is what D28's atomic window existed to prevent. The contract already names the
mechanism that prevents it -- "inputs latch at the scan point" (`docs/contracts/opendiads-bc.md:72`)
-- and the array is only 256 slots of 4 bytes (`ports/arm-cm/none/gnu/plat.c:39`;
`bc.md:114`), so a snapshot costs 1 KiB of the 20 KiB RAM. TwinCAT does exactly this:
"unified input update -> module execution (sorted) -> output update"
(`docs/reference/beckhoff.md:208`).
(4) Partitioning was checked against the hardware: the only steel target declares
`@platforms/cpus/stm32f103.repl` (`ports/arm-cm/none/gnu/renode/steel_run.resc:12`), a Cortex-M3
with no MPU, so SPACE partitioning cannot be built on it at all.
**Ruling**: PREEMPTION AT INSTRUCTION GRANULARITY, WITH AN INPUT SNAPSHOT PER TICK; PARTITIONING
DEFERRED.
1. **The scheduler dispatches at a step boundary.** Each task carries a count of instructions
   executed since it was last dispatched. On reaching the caller-supplied quantum N, the scheduler
   checks whether a higher-priority task is ready; if one is, it switches -- which is selecting
   another `odi_vm_ctx` for the next `odi_vm_step`, not a machine context switch. No assembly is
   required, because no stack is switched.
2. **Four events share that one boundary**: preemption (item 1), a fault (the ctx latch),
   a breakpoint (D36's pc match), and a pause (D89). A task's state is always consistent at the
   point the scheduler looks at it, because the boundary is the same for all four.
3. **The input snapshot is what makes preemption safe.** At the start of a tick the host copies
   the 256-slot signal array into a read-only snapshot. A task's `SIG dir=0` reads the snapshot; its
   `SIG dir=1` writes the live array. A running pass therefore sees one consistent set of inputs
   for its whole duration, whatever other tasks do. D28 is amended accordingly: a pass is not an
   atomic window, but **the inputs one pass observes are atomic**.
4. **What this costs, stated**: outputs are visible to the next tick's snapshot, not to a
   concurrent pass in the same tick. Two tasks in one tick do not see each other's outputs. That is
   deliberate -- it is the scan model -- and it must be written into the contract rather than left
   implicit.
5. **`sched.c` must be split, and D76 item 4's promise is withdrawn.** `odi_sched_run_pass` resets
   `pc` at entry (`src/sched.c:38`, resets at `:20-23`) and loops to `HALT` (`:42-56`), so it cannot
   deliver a slice. The split is: `odi_sched_pass_begin` (already exists, unchanged) plus a step
   loop that runs at most N instructions and returns a "still inside the pass" status distinct from
   "halted". D76's "no change to `sched.c`" no longer holds; this entry replaces that promise.
6. **The quantum N is a configuration value with a default that needs measurement.** No evidence in
   this tree fixes it. A default is chosen at implementation time, marked as unmeasured, and
   recorded with the measurement that replaces it. This is the same discipline D85 item 3 applies
   to the fault threshold.
7. **Cooperative yielding is NOT added now.** A `YIELD` opcode would take the eighth and last slot
   under the R-1 ceiling (`bc.md:11`; seven opcodes used, `include/opendiads_bc.h:88-94`), and it
   cannot replace preemption -- a program that never yields still needs the bound. It is recorded as
   an option for when a program genuinely needs to choose its own switch points.
8. **Time and space partitioning is DEFERRED, with a hardware unlock condition.** Unlock: a target
   with an MPU (Cortex-M33/M7 class) for space partitioning, and a certified deployment for time
   partitioning, which also needs a clock-reading scheduler -- against D83 item 1. Until then the
   static core binding of D77 and the single-writer rule of D78 are the isolation story.
9. **Not decided here**: the value of N (item 6); whether the snapshot is taken at tick start or at
   each task's dispatch (item 3 says tick start, which is the scan model, but a per-task snapshot
   would suit a different model); how the snapshot interacts with D86's zeroing on a stop.
**Community baseline (lens 1)**: QP/C's two kernels were read directly -- `src/qk/qk.c` (380 lines,
pure C, switch in `qk_port.c:345`) and `src/qv/qv.c` (197 lines, no preemption). TwinCAT's input
update / execute / output update sequence is in-repo second-hand (`beckhoff.md:208`). The reference
runtime takes the thread route and therefore never faces the starvation question
(`plc_state_manager.cpp:488-492`). ARINC-653 time-and-space partitioning is model knowledge and is
NOT cited as evidence.
**Long-term account (lens 2)**: this keeps three concerns separate instead of trading them against
each other. Preemption buys responsiveness; the snapshot buys a consistent control law; the
deferral keeps partitioning honest about needing hardware. D91 (the rejected default) bought
consistency by giving up responsiveness. A preemptive design without the snapshot (the other
rejected option) would have bought responsiveness by giving up the property the scan model exists
to provide. The snapshot is the cheap part: 1 KiB, one copy per tick, and it is already named in
the contract's vocabulary.
**Impact**: `src/task.c` gains the quantum, the four-event boundary and the snapshot hand-off;
`sched.c` gains a step-limited pass function and a "still running" status; `vm.c` gains a
read-from-snapshot path for `SIG dir=0` (the signal pointer becomes "inputs" plus "outputs", which
touches the frozen `odi_vm_ctx` -- an append-only change under D38); the contract's D28 paragraph
and its publish sentence are corrected; `docs/architecture.md`, the runtime README,
`source-layout.md` and `status.md` lose the D91 wording. RAM cost 1 KiB. Rollback: drop the snapshot
and the design collapses to D91.


## D94: A task fault stops the controller; a fault is never isolated to one task -- D85's fault scope and escalation are withdrawn (2026-12-11)
**Status**: accepted (user-adjudicated one by one, restart of the D76-D90 queue, adjudication 4 of 8: A).
**Supersedes**: D85 items 1, 2 and 3 (fault scope, fault counting, escalation by threshold) and
D86 item 2 (a single task's stop leaves its outputs alone), which had no subject once faults stop
stopping a single task. D85 items 4, 5 and 6 stand. D86 items 1, 3-7 stand; item 3's reason ("the
reference leaves them") now applies only to an overrunning task, not to a faulted one.
**Context**: D85 contradicted itself. Item 1 latched a faulted context and removed it from the ready
set -- a behaviour the code already has (`src/sched.c:17-19`: `err != ODI_BC_OK` returns at once).
Items 2 and 3 then asked that same context to accumulate a fault count until a threshold escalated
to a controller stop. A context that has left the ready set is never dispatched again, so its fault
count can only ever be 1 and no threshold above 1 is reachable. The task dies silently, the
controller keeps running, and nothing reports it -- exactly the outcome D85's own opening sentence
said it existed to prevent.
The reference runtime does the opposite of D85 and does it without contradiction: an overrunning
task is warned about and allowed to run at a reduced rate ("running at reduced rate, other tasks
unaffected", `.refinfo/openplc-runtime/core/src/plc_app/plc_state_manager.cpp:1244-1261`), while a
task stuck in one scan for ten of its own periods stops the whole controller ("stopping the PLC",
`.cpp:1286-1299`, `task_policy.h:28`), and a first scan over 10 s does the same (`.cpp:1289-1291`,
`task_policy.h:32`). Its disposal is binary -- warn, or stop -- so it needs no fault counter at all.
Three independent in-repo sources agree that a program-level error stops the whole machine:
Beremiz's state machine goes `RUNNING -> ERROR -> STOPPED` on an exception (`docs/reference/
beremiz.md:118,250`), forklift-plc defines `ERROR` as "program execution stopped" entered on
"runtime error or watchdog timeout" (`docs/reference/forklift-plc.md:484`), and IGH EtherCAT calls
`ERROR` "an unrecoverable error has occurred" (`docs/reference/igh-ethercat.md:153`). IEC 61131-3's
EN/ENO propagation (`docs/reference/trust-platform.md:265`) is the one apparent counter-example, but
it is function-block scope, not program scope.
**Ruling**: A TASK FAULT STOPS THE CONTROLLER. FAULTS ARE NOT ISOLATED PER TASK.
1. **What counts as a fault**: a context whose `err` is no longer `ODI_BC_OK`. Today that is one of
   `ODI_BC_ERR_DIV_ZERO`, `ODI_BC_ERR_WATCHDOG`, `ODI_BC_ERR_OP_UNKNOWN`
   (`include/opendiads_bc.h:115-118`) -- all three are program errors, so continuing to run the
   same program can only reproduce the same failure.
2. **What happens**: the scheduler stops the controller on the tick it observes the fault, records
   which task faulted and with what code, and every signal goes to zero through the existing fill
   function (D86 item 1). Recovery is a re-load, which is also the only thing that clears the latch
   (D32; D85 item 4 stands).
3. **No fault counter and no fault threshold.** The escalation machinery D85 described is removed;
   with a binary disposal there is nothing to count. This also removes the configuration value
   D85 item 3 could not fix.
4. **Overrun is untouched and stays per task.** A task that merely runs long is skipped on its next
   release and counted (D84); the other tasks and the controller continue. This is the same split
   the reference runtime makes, and it is why D84 is not wasted by this ruling.
5. **What this gives up, said plainly**: one task's program error now stops the machine, so a
   fault in a low-value task halts a high-value one. That is the price of the consistency the
   sources show. If error codes ever gain a recoverable class, a graded rule (the rejected option
   D) becomes available and this entry reopens.
6. **The gap this exposes and does not close**: the reference distinguishes "slow" from "stuck" --
   ten of its own periods inside one scan is a stop, while merely exceeding a period is a warning.
   This runtime counts skipped releases (D84) but has no notion of "stuck". A task that never
   returns from one pass is caught only by D80's instruction bound, which bounds instructions, not
   wall time. Recorded as an open item, not fixed here.
7. **D85 item 6 stands and now matters more**: the observability ring record carries neither a task
   id nor a duration, so a fault record cannot say which task faulted -- and under this ruling the
   whole controller stops, so that identification is the first thing an operator needs.
**Community baseline (lens 1)**: four in-repo sources, three of them first-hand code or first-hand
translations. The reference runtime's binary disposal is first-hand code
(`plc_state_manager.cpp:1244-1299`); Beremiz, forklift-plc and IGH EtherCAT are second-hand
translations in `docs/reference/`. IEC 61131-3's own text was NOT read. No online verification was
performed for this entry.
**Long-term account (lens 2)**: this locks "a program error stops the machine", which is what three
of the four sources do and what a controller with no redundant program can safely do -- a partially
running plant under a program that has already divided by zero is a worse state than a stopped
plant. Reversal is cheap: adding a graded rule later is a new entry, and D86's zeroing path stays.
The rejected per-task isolation (option B) would have preserved D85's intent but needed a
"reloaded N times" semantic that no source uses and that an operator cannot reason about at 3 a.m.
The rejected non-latching retry (option C) would have discarded the D32 latch, which is implemented
and tested, to make a counter move.
**Impact**: `src/task.c` needs no fault counter and no fault threshold; it needs a stop path that
identifies the faulted task. `docs/architecture.md`, the runtime README, `source-layout.md` and
`status.md` lose their per-task-fault-scope wording. The task table loses a field that D85 had
implied. Rollback: re-mint D85 items 1-3; nothing is built yet.


## D95: A paused task is counted apart from an overrunning one; pause is cleared only by a resume, never by the pass boundary (2026-12-11)
**Status**: accepted (user-adjudicated one by one, restart of the D76-D90 queue, adjudication 5 of 8: C).
**Completes**: D89 item 1, which required that "the flag is cleared only by whoever resumes it, not
by the pass boundary" but named no counter. Also corrects `src/sched.c:23`, which violates that
sentence today.
**Context**: D89 pauses only the task that hit a breakpoint and lets every other task and the tick
continue. Nothing said what that paused task looks like to the scheduler. D84's rule is that a
release finding a task still inside its pass is skipped and counted; a task held at a breakpoint for
seconds would therefore accumulate skipped releases at the tick rate. Two things follow. First, the
overrun counter -- the only signal that a task is running too slowly -- fills with debugger noise,
so any later performance reading is meaningless. Second, D94 has just removed the escalation path,
so nothing stops the machine today; the damage is to the measurement, not to the running plant.
The reference runtime has no instruction-level debugger (no file under `plc_app` mentions
breakpoints), so it never faces this; but its counter does show what would happen, because
`stuck_ticks` is cleared only when a task completes normally
(`.refinfo/openplc-runtime/core/src/plc_app/plc_state_manager.cpp:1233`) and ten of its own periods
in one scan stops the machine (`.cpp:1286-1299`). A task held externally would drive that counter
straight to the stop. Its behaviour cannot be adopted as guidance here, because the premise it
assumes -- no debugger -- is exactly what we are adding. GDB's non-stop mode was not retrieved this
session and is not cited.
**Ruling**: TWO COUNTERS, NOT ONE, AND THE FLAG SURVIVES THE PASS BOUNDARY.
1. **A paused task is skipped but counted separately.** Each task carries an overrun count (D84,
   unchanged) and a pause-skip count. A release that finds the task paused increments only the
   pause-skip count. The overrun counter therefore describes the program, not the debugger.
2. **The pause flag is cleared only by a resume.** `src/sched.c:23` currently sets `ctx->pause = 0`
   at the start of every pass, which contradicts D89 item 1 and would silently un-pause a task the
   moment the scheduler ran it again. That assignment moves to the resume path. Until it does, a
   paused task cannot stay paused across a pass boundary and this ruling cannot hold.
3. **A pause is never a fault and never escalates.** D94 stops the controller on a fault; a pause is
   not a fault. A task left paused forever keeps the machine running with that task's outputs frozen
   at their last values (D89 item 4), and the pause-skip counter is the only report.
4. **`pause` is host-set and host-cleared by design.** The scheduler does not clear it, does not
   time it out, and does not escalate on it. A host whose debugger disconnects is responsible for
   resuming the task; this ruling gives that responsibility a visible consequence (item 1's counter)
   instead of inventing an automatic recovery.
5. **The counters need a reader, and none exists.** D84 item 6 and D85 item 6 both recorded that the
   observability ring carries no task id; this ruling adds a second counter whose value is invisible
   without one. The requirement is not new; it is now the blocker for using either counter.
6. **Not decided here**: whether a pause longer than some limit should force a resume with a warning
   (that is automatic recovery, a separate ruling); how the DAP adapter reports a paused task's
   state to an operator; whether the pause-skip count belongs in the task table or beside it.
**Community baseline (lens 1)**: the reference runtime has no instruction-level debugger -- an
in-repo first-hand negative result (no `breakpoint` mention under
`.refinfo/openplc-runtime/core/src/plc_app`) -- and its stuck counter is cleared only on normal
completion, first-hand (`plc_state_manager.cpp:1233`), which shows why adopting its single-counter
shape would let a debugger stop the machine once escalation exists. Beremiz's state machine does not
document debug-time accounting (`docs/reference/beremiz.md`, second-hand, silent on this). GDB's
non-stop mode is model knowledge and is NOT cited as evidence.
**Long-term account (lens 2)**: two counters keep the two questions separable for the life of the
runtime -- "is the program too slow" and "is something holding this task". One counter (the rejected
option B) would have confused them permanently and, with any future escalation restored, would let a
debugger stop the plant. Counting nothing (the rejected option A) would have been cleanest for
measurement but would make a task that is never resumed disappear silently -- the hardest failure to
diagnose in the field, because nothing reports it. This locks "pause is host-owned and observable,
never auto-recovered"; reversing is deleting one counter or adding a timeout rule.
**Impact**: `src/task.c` keeps two counters per task and branches its skip accounting on `pause`;
`src/sched.c:23` must be removed and the resume path must clear the flag; `odi_vm_ctx.pause` keeps
its meaning but loses its per-pass reset. No opcode, no bytecode change. The architecture document,
the runtime README, `source-layout.md` and `status.md` gain the two-counter rule. Rollback: count
both together again, i.e. delete one field.


## D96: A pause takes effect at a step boundary, as the code already does; D36's pass-boundary sentence is withdrawn (2026-12-11)
**Status**: accepted (user-adjudicated one by one, restart of the D76-D90 queue, adjudication 6 of 6: A).
**Withdraws**: the sentence in D36 that "a paused VM finishes the current pass and stops at the pass
boundary -- never mid-scan", together with its stated reason. The rest of D36 stands: the fixed
8-slot u16 breakpoint table, the pc comparison, the host polling the pause bit at human pace, and
the refusal of callbacks under GJB 5369.
**Context**: the ledger and the code have disagreed since the day the breakpoint path was written.
D36 says a pause stops at the pass boundary and forbids a mid-scan stop because that would tear
D28's atomic observation window. The code sets `pause` the moment a breakpoint matches
(`src/vm.c:293`) and the step function returns on the flag between two instructions (`src/vm.c:280`).
D93 then ruled that preemption, a fault, a breakpoint and a pause all land on the SAME step
boundary -- which cannot coexist with a pass-boundary pause. Finally, D36's stated reason no longer
holds: D93 replaced D28's atomic pass with an atomic INPUT (the tick snapshot), so stopping mid-pass
tears nothing. The sentence's premise was removed by a later ruling, and the code had already been
behaving as if it were removed.
**Ruling**: A PAUSE TAKES EFFECT AT A STEP BOUNDARY.
1. **The code is the specification here.** `odi_vm_step` sets `pause` on a breakpoint match and
   returns on the flag at the next step; that behaviour is now what the ledger says. No code change.
2. **D36's prohibition is withdrawn because its reason is gone.** The prohibition existed to protect
   D28's observation window; D93 made the input atomic instead of the pass, and a read-only
   snapshot is unaffected by where a task stops. This is a withdrawal after the premise was removed,
   not a reversal of a live judgement.
3. **One boundary, not two.** A pause joins preemption, a fault and a breakpoint on the step
   boundary D93 named, so the scheduler and the debugger look at task state at the same instant.
   A separate pass-boundary pause path would have been a second mechanism with its own bugs.
4. **What a debugger gets, said plainly**: it can stop on any instruction, which is what
   single-stepping is for. Stopping only at a pass end would show only the final state of a scan and
   would make stepping through an expression impossible.
5. **What a paused task's signals look like**: the live array may hold a partial control cycle, but
   no reader is affected, because every task reads the tick snapshot (D93 item 3). The observation
   that a paused task's own outputs stay at their last values is D89 item 4, unchanged.
6. **The contract's field table must follow**: `docs/contracts/opendiads-bc.md` says the pause flag
   makes "a paused VM stop at the pass boundary (D36)". That line describes the withdrawn sentence,
   not the code, and is corrected with this entry.
7. **Not decided here**: whether a paused task can be resumed mid-instruction (it cannot -- a step
   boundary is the only place the flag is read); how the DAP adapter presents a mid-pass stop to a
   user who expects scan-granular state.
**Community baseline (lens 1)**: the reference runtime offers no instruction-level debugging at all,
so it supplies no precedent for where a pause lands -- an in-repo first-hand negative result (no
breakpoint mention under `.refinfo/openplc-runtime/core/src/plc_app`). This repository's own D36
reasoning cited JVM safepoints, Chrome's inspector and CODESYS's breakpoint-in-scan-cycle as
"flag plus poll" precedents, which is about the MECHANISM, not about the boundary. General debuggers
that stop on an instruction boundary are model knowledge and are NOT cited as evidence. No online
verification was performed.
**Long-term account (lens 2)**: this locks "one boundary serves every stop reason", which is what
makes a single scheduler loop and a single debugger loop coherent. Reversing it means re-introducing
a second boundary and losing instruction-level stepping. The rejected alternative (keeping D36 and
changing the code) would have modified a working breakpoint path to satisfy a sentence whose reason
had already been deleted by D93 -- work to make the record match a premise nobody holds any more.
**Impact**: `docs/contracts/opendiads-bc.md`'s pause-flag row is corrected; `source-layout.md`'s D36
mechanism note is corrected to say the pause lands at a step boundary; the ledger gains this
withdrawal. No code change -- `src/vm.c:280,293` already behave this way. Rollback: none needed,
since nothing is changed.


## Addendum to D93 recorded 2026-12-11, after a panel review of the new rulings

The ledger is append-only, so these are new text. D93 keeps its original wording.

### Addendum 1 to D93 item 7: the opcode ceiling cited there says the opposite of what it was cited for

D93 item 7 rejects a `YIELD` opcode because it "would take the eighth and last slot under the
R-1 ceiling (`bc.md:11`; seven opcodes used)". Line 11 does say "R-1: <= 8 opcodes", but the same
contract states twelve paragraphs later: "Budget language is per-segment occupancy, **not a single
count**" (`docs/contracts/opendiads-bc.md:145-146`), and the control-flow segment `0x50-0x6F` holds
only `JMP 0x50` and `JZ 0x51`, with `CALL`/`RET` reserved for v2 in that same segment
(`bc.md:144`). Under the contract's own rule a `YIELD` at `0x52` costs nothing. The binding
constraint is not the contract but two gates that hardcode the count:
`3rdparty/OpenDIADS-RTE/check.sh:88` (`[ "$n" -eq 7 ]`) and `scripts/gate-p1-batches.sh:108`.

What survives from item 7 is the decision, not the reason: `YIELD` is not needed. A quantum of
N = 1 gives a switch opportunity at every instruction boundary, which strictly contains every
voluntary yield point a task could name, and needs no opcode at all. Cooperative execution is
therefore not "preemption plus a YIELD opcode"; it is "preemption with a large N". The ceiling
argument was wrong and is withdrawn; the outcome stands on a better argument.
**Evidence**: `opendiads_bc.md:11` vs `:144-146`; `opendiads_bc.h:88-94` (seven identifiers);
`check.sh:88`; `gate-p1-batches.sh:108`.

### Addendum 2 to D93 item 2: the four events share a boundary, but the order among them was never stated

D93 item 2 says preemption, a fault, a breakpoint and a pause "share that one boundary" without
saying what happens when two are due on the same step. The code already decides part of it: a
faulted context returns before anything else (`src/vm.c:277-279`), and a breakpoint match sets
`pause` and returns before the instruction executes (`src/vm.c:288-297`). The quantum check lives
in `src/task.c`, which does not exist, so the scheduler-side order is not merely undocumented --
it is unwritten and would be chosen by accident by whoever writes that file.

Recorded order, to be used when `task.c` is written: **fault, then breakpoint or pause, then
preemption**. The reason is that a pause is observable to a human and a preemption is not: if
preemption won a tie, single-stepping across a quantum boundary would silently skip a stop the
debugger asked for, while if the breakpoint wins the preemption is merely deferred one quantum and
nothing is lost. D89 item 1 then makes this self-consistent without a second rule, because a paused
task leaves the ready set.

### Addendum 3 to D93 item 3: the snapshot needs an input/output pair, not "one pointer"

D93 item 3 says the host copies the array and that `SIG dir=0` reads the snapshot while
`SIG dir=1` writes the live array. D93's impact note then says the change is "a second pointer in
`odi_vm_ctx`". The code shows why one extra pointer is not enough: both directions go through the
same field today -- `ctx->reg[ins[3]] = ctx->signal[ins[2]]` for a read and
`ctx->signal[ins[2]] = ctx->reg[ins[3]]` for a write (`src/vm.c:219-223`). Separating them needs
either two fields (`inputs` and `outputs`, with the existing `signal` becoming one of them) or one
field plus a per-tick mode flag. Which of the two is an implementation choice; the point of this
addendum is that "one more pointer" undersells the change, and that the append-only field rule of
D38 makes either option a tail addition that must be recorded when it lands.
**Evidence**: `src/vm.c:219-223`; `opendiads_bc.h:127-139`; D38.


## D97: A 0-48 priority range is not a band reservation, and the runtime owns no priority because it is not a thread (2026-12-11)
**Status**: accepted (panel-reviewed; closes a question the SylixOS profile raised against D92).
**Context**: the SylixOS source profile shows a priority banding scheme -- 0 reserved for the
exception thread, 10 for the tick thread, 20 for the interval timer, and application bands below
(`.refinfo`-stage archive read as `docs/reference/sylixos.md` section 3.1). D92 gives tasks 0-48
with no reserved range, which reads like a defect against that reference.
**Ruling**: D92's range stays as it is. The banding comparison does not transfer.
1. **SylixOS reserves 0 because a real kernel thread lives there.** The exception thread can be
   starved, so it needs the top. Our scheduler is not a thread: D83 item 1 has the host emit ticks
   and the scheduler run inline, so there is no thread to protect and nothing for band 0 to buy.
2. **Nothing breaks today if a task declares 0.** Under D93 it runs first at every quantum; the
   tick emitter and the debugger are host code that runs when the scheduler returns, so they cannot
   be locked out; the pass is still bounded by D80's count.
3. **The one future cost, recorded rather than pre-paid**: the day the runtime injects its own
   ready-set client (an idle or sanity task), it has nowhere above 0 to sit. Reserving a band then
   is a backward-incompatible change, because D92 item 4 rejects out-of-range values rather than
   clamping, so narrowing the range reds images that already declare 0.
4. **0-48 is a mapping table's endpoints, not a band schedule.** It comes from the reference
   runtime's IEC priority mapping (`task_policy.h:65-77`, 0 to SCHED_FIFO 49, 48 to 1). Copying
   SylixOS's bands would mean re-deriving the range against a different scheduler, not narrowing
   this one.
**Community baseline (lens 1)**: SylixOS bands are `k_priority.h` (in-repo archive read, quoted in
`sylixos.md` section 3.1). The reference runtime's 0-48 comes from `task_policy.h:65-77`, in-repo
first-hand. QP/C has no priority banding at all (a fixed number of priorities), in-repo first-hand.
**Long-term account (lens 2)**: documenting "0 is available to applications" costs nothing and is
reversible; reserving a band costs an image-format rule that cannot be narrowed later without
breaking images. The YAGNI reading and D92's own reject-rather-than-guess discipline point the same
way.
**Impact**: one clarification, no code. `src/task.c` needs no reserved range. Rollback: none
needed.


## D98: Partitioning's unlock condition is two independent capabilities, not one conjunction -- an MPU for space, a clock-reading scheduler for time (2026-12-11)
**Status**: accepted (panel-reviewed; corrects D93 item 8's unlock condition, which could never open as
written).
**Context**: D93 item 8 deferred time AND space partitioning behind one sentence: "Unlock: a target
with an MPU (Cortex-M33/M7 class) for space partitioning, and a certified deployment for time
partitioning". Read as written that is a conjunction, and each half is wrong for the other's
purpose. An MPU is necessary for space partitioning and irrelevant to time partitioning; a
certified deployment is the reverse. Gated together, the condition can never be satisfied by any
single target, so "deferred" silently becomes "abandoned".
Two reference profiles bear on the question. SylixOS sells partitioning as **Matrix653**, a
separate OS, and its general RTOS has no partition mode
(`docs/reference/sylixos.md` section 4). Wind River sells it as **VxWorks 653** and the **Helix**
hypervisor, never as a mode of VxWorks (`docs/reference/vxworks.md` section 3). A third fact
settles the technical half: the only steel target declares a bare `CPU.CortexM` with no MPU node
at all -- Cortex-M3 has none.
**Ruling**: TWO UNLOCK CONDITIONS, EACH NAMING A CAPABILITY RATHER THAN A PRODUCT.
1. **Space partitioning unlocks on an MPU that can isolate signal-array regions.** An MPU target is
   sufficient by itself here, because the runtime is the only software running on the machine --
   unlike Matrix653 or VxWorks 653, which must partition FOREIGN code. We would partition our own
   tasks, so no hypervisor and no second OS is needed.
2. **Time partitioning unlocks on a scheduler allowed to read a clock.** This is the real blocker
   and it is self-inflicted: D83 item 1 forbids the scheduler any clock call, and a fixed
   time-window schedule is by definition a clock-reading scheduler. Buying a hypervisor would not
   fix it, and would import a product dependency this project does not need.
3. **"A partitioned OS or a hypervisor" is the correct COMMERCIAL framing and the wrong technical
   requirement.** It describes what the two vendors sell; it does not describe what we would have to
   build. Recorded so a future reader does not mistake the market shape for our unlock.
4. **Neither half is being started.** D82 builds one core, the steel target has no MPU, and D83
   forbids the clock. This entry changes a gate, not a plan.
**Community baseline (lens 1)**: both vendors' product splits are in-repo second-hand translations
of vendor pages (`docs/reference/sylixos.md` section 4, `docs/reference/vxworks.md` section 3).
Matrix653's and VxWorks 653's internal partition-scheduling algorithms were NOT read, and this entry
does not depend on them. ARINC 653 itself was not read.
**Long-term account (lens 2)**: naming capabilities keeps both halves reachable and independent --
either can arrive first. Naming products would have made both wait for a purchase decision. The
conjunction, which is what D93 actually wrote, made both unreachable.
**Impact**: `docs/plans/rte-phase1/PLAN.md`'s deferred table splits into two rows. No code, no
contract change. Rollback: restore the single sentence.


## D99: "The core carries no lock" covers the signal path only; three other shared objects have no ruling, and two are named here for the first time (2026-12-11)
**Status**: accepted (panel-reviewed; an incompleteness in D78 and D93, not a reversal of either).
**Context**: the contract's D28 paragraph ends "The core carries no lock or barrier"
(`docs/contracts/opendiads-bc.md`, amended by D93). A panel enumerated every shared mutable object
in the committed core against the rulings and found that the sentence is true of the signal path
and false of the diagnostic path. Three objects carry no ruling:
1. **The observability ring** (`include/opendiads_ring.h:41-47`, written by `src/ring.c:42-65`, read
   by `:67-99`). D35 relies on "single-writer structure discipline" plus "volatile hints" to keep
   it safe. **The core contains zero `volatile` qualifiers** -- `grep -rn volatile src/ include/`
   returns nothing. Single-threaded execution makes that harmless today; nothing in the ledger says
   whether the ring becomes per-core or stays shared once a second core exists.
2. **`ctx->pause`** (`include/opendiads_bc.h:135`) has two writers with no ordering rule between
   them: `src/vm.c:293` sets it on a breakpoint match and `src/sched.c:23` clears it at every pass
   boundary. D95 item 2 already calls the clear site a known defect and says the ruling "cannot
   hold" until it moves; D96 then ruled that the code defines WHERE a pause lands, without fixing
   the clear site. The ledger and the code still disagree.
3. **The caller-provided register block** (`odi_i32 *reg`, `opendiads_bc.h:128`) is reset by nobody.
   `odi_vm_load` clears `pc`, `flags`, `err`, `halted`, `pause` and the breakpoint table
   (`src/vm.c:143-151`) but never the register contents, so a reloaded image inherits the previous
   program's registers. D87 zeroes the signal array and lists the register block as a
   "no-discretion follow-up"; it has stayed a follow-up.
**Ruling**: THE SCOPE OF "NO LOCK IN THE CORE" IS DECLARED, AND THE TWO UNRECORDED GAPS BECOME
RECORDED REQUIREMENTS.
1. **The claim covers the signal path**: signal slots are protected by D78's single-writer
   load-time check and by D93's tick snapshot. That is the path D28 and D93 are about.
2. **The ring is explicitly out of scope and needs its own rule before a second core exists.** Until
   then: one ring per controller, written only by the scheduler between steps, which is single-
   threaded by construction. The moment D82's single-core restriction lifts, either the ring becomes
   per-core or D35's single-writer rule gains a lock supplied by the port -- the same shape D78 uses
   for signals. **Unlock: the first multi-core target.**
3. **The pause flag's clear site is fixed as part of D95, not re-ruled here.** `src/sched.c:23`
   loses the assignment; the resume path clears the flag. This entry only records that until that
   edit lands, D93 item 2's "a task's state is always consistent at the point the scheduler looks at
   it" is not true of `pause`.
4. **The register block is zeroed on the load path, alongside the signals.** This promotes D87's
   follow-up from a note to a requirement with a named anchor: `odi_vm_load`, `src/vm.c:143`.
   Without it a reloaded image starts from another program's registers, which contradicts D87's own
   purpose -- "a loaded image starts from the same values on every platform".
5. **No new mechanism is introduced.** Two edits to existing files and one rule for a future target.
**Community baseline (lens 1)**: no in-repo source answers "who writes the diagnostic ring on a
multi-core machine". D35's own text is the only guidance and it assumes one writer. SylixOS solves
the same class with spinlocks and IPIs (`docs/reference/sylixos.md` section 2), which we cannot use
because D24 forbids the core an OS call -- so the port must supply it, exactly as D78 already does
for signals. No claim here is online-verified.
**Long-term account (lens 2)**: declaring the scope costs one paragraph and prevents a future
reader from believing a guarantee the core never made. Deferring the ring rule is safe only because
D82 builds one core; recording the unlock here is what makes that deferral honest rather than
forgotten. Zeroing the register block is a two-line change that removes a cross-program state leak.
**Impact**: `src/vm.c:143` gains a register-block reset; `src/sched.c:23` loses an assignment
(already owed to D95); the contract's D28 paragraph gains a scope sentence;
`docs/plans/rte-phase1/PLAN.md` gains the ring-unlock row. No opcode, no ABI change.
Rollback: delete the scope sentence; the two code points are fixes either way.


## D100: A pause can hold a half-written output frame; zero is a defined safe value but not a proven one; and the trust boundary is undeclared (2026-12-11)
**Status**: accepted (panel-reviewed; three trust findings that the D91-D99 batch created or left).
**Context**: a safety panel reviewed the new rulings against the in-repo reference corpus and the
committed steel code. Three findings are load-bearing and each is independently verifiable.
(1) D96 moved a pause to the step boundary and justified it as "a mid-pass stop tears nothing".
That is true of INPUTS, because D93 made them atomic through the tick snapshot, and false of
OUTPUTS: `SIG dir=1` writes the live array immediately (`src/vm.c:222`, `op_data`), so a task
paused between two writes leaves a HALF-WRITTEN frame, while D89 item 4 says "the paused task's
outputs hold their last values" (`decisions.md:3040`) as though the frame were consistent. Before
D96 the pause landed at the pass boundary and the held frame was complete, so this ruling made the
property strictly worse. (2) D86 item 5 says "zero is the default safe value"; the in-repo
reference argues the opposite in as many words -- a fail-safe value must be "predefined ... rather
than the previous cycle value or a default zero value", with read-back verification and a
per-cycle watchdog (`docs/reference/hollysys.md:655-662`). Zero is safe only by luck of an
encoding: in the plant model zero closes both valves and holds the level
(`crates/opendiads-sim/src/plant.rs:71-83`), but a valve wired 1=closed or a brake that needs
energy to hold makes zero the dangerous direction. (3) No authentication, authorisation or
transport exists anywhere -- `grep -rn audit crates/` returns nothing while D37 states
"Force/write operations are audit-logged (engineer accountability)"
(`decisions.md:1139-1140`), and the debug adapter takes a bare string
(`crates/opendiads-dap-adapter/src/server.rs:75`).
**Ruling**: THREE THINGS ARE NAMED, ONE IS REVERSED, AND TWO ARE LEFT OPEN WITH AN OWNER.
1. **D96 item 5 is corrected**: a pause does not preserve an output frame. A task paused between
   two `SIG dir=1` writes leaves a partial frame that every other task reads as input at the next
   tick's snapshot, for as long as the pause lasts. D89 item 4's "outputs hold their last values"
   describes a hold, not a consistent set of values. This is the one property the D91-D99 batch
   made worse, and it is recorded as such rather than argued away.
2. **The mitigation is named and not built**: a task that drives equipment must be able to
   complete its output writes before yielding. That is a property of the program (write the frame
   as one coherent group) or of the runtime (a commit boundary), and neither exists. Until it
   does, a breakpoint in a task that drives equipment is a hazard the operator must account for,
   which is what D89 item 4 already said without saying why.
3. **Zero stays the controller-stop value and is no longer called "safe".** D86 item 5's phrase
   "Zero is the default safe value" is withdrawn. Zero is a DEFINED value; whether it is safe is
   a property of the machine, not of this runtime, and a per-signal safe value needs a declaration
   site that does not exist (D86 item 5 already said so).
4. **The trust boundary is declared**: the debug face is same-trust-domain. Whoever can call it can
   write `reg`, `signal` and `code` through raw pointers (`include/opendiads_bc.h:127-140`), so
   authenticating the debug API against a caller who already has the machine would be theatre.
   There is no transport and no network face in this repository, so there is nothing to
   authenticate yet. **The moment a transport is added, this declaration must be revisited.**
5. **D37's audit sentence is a C5 violation and is marked as such.** The ledger says force and
   write operations are audit-logged; nothing logs anything. D37 predates the D91 evidence gate, so
   no leg reds. The requirement stands, the implementation does not exist, and the sentence is
   wrong until it does.
6. **Not decided here**: whether to add a per-signal safe value and its declaration site (needs
   the image format's next version); whether to add read-back verification (needs a field-bus
   binding layer); whether a task should be able to declare an output frame as a coherent group.
**Community baseline (lens 1)**: the in-repo reference states the per-signal fail-safe rule,
read-back verification and per-cycle watchdog as HAL requirements
(`docs/reference/hollysys.md:655-662`, second-hand translation). The plant model's zero semantics
are in-repo first-hand (`plant.rs:71-83`). The absence of audit, auth and transport is in-repo
first-hand from grep. **DO-330, IEC 60204-1, ISO 13849 and ARINC 653 were not read**; every
statement about what a certifier requires is reasoning from the reference corpus, not from a
standard.
**Long-term account (lens 2)**: naming zero as "defined" rather than "safe" costs a sentence and
prevents a future reader from believing the runtime guarantees something about machinery it cannot
know. Declaring the trust boundary now means the transport work starts from an honest threat model
instead of retrofitting one. Correcting D96 item 5 is the only honest option: the alternative is a
ledger that says a paused task's outputs are consistent while the code makes them partial.
**Impact**: `docs/architecture.md` and the runtime README lose "zero is the safe value" and the
claim that a paused task's outputs are a coherent frame. The DAP adapter gains an audit requirement
it does not meet. No code change is made by this entry; three requirements are recorded, and the
transport one carries an explicit revisit trigger. Rollback: restore the two withdrawn sentences.


## D102: Partitioning belongs to the operating system, never to this runtime; the runtime takes the time an OS grants and schedules inside it (2026-12-14)
**Status**: accepted (user-adjudicated: the user proposed the split and confirmed it with "rule on it"). Closes D93 item 8 and D98 items 1-3.
**Context**: the user asked whether time and space partitioning should be left to an operating system such as Matrix653, with this runtime playing the role a CODESYS runtime plays. Every reference that sells partitioning was checked, and not one of them puts it in a general-purpose PLC runtime: SylixOS sells it as a separate OS, Matrix653, and its general OS has no partition mode (`docs/reference/sylixos.md` section 4, first-hand from the vendor archive); Wind River sells VxWorks 653 and the Helix hypervisor, never as a mode of VxWorks (`docs/reference/vxworks.md` section 3, second-hand, closed source); TwinCAT isolates only its safety runtime, TwinSAFE, from ordinary tasks (`docs/reference/beckhoff.md:191`, second-hand); CODESYS isolates only its safety runtime (`docs/reference/codesys.md:397`, second-hand). A third fact closes the question: this runtime interprets bytecode with no memory-access instruction, and the loader range-checks every register, signal and jump index (`3rdparty/OpenDIADS-RTE/include/opendiads_bc.h:105-109`), so a task can write a wrong VALUE into a signal but cannot reach another task's memory. The hazard space partitioning exists for is absent by construction.
**Ruling**: PARTITIONING IS AN OPERATING-SYSTEM PROPERTY. THIS RUNTIME DOES NOT IMPLEMENT IT, DEFER IT, OR RESERVE A FIELD FOR IT.
1. **Space partitioning is the OS's or the hardware's.** It needs an MPU or an MMU and the privilege to program them. The core has neither and shall not acquire them (D24: no OS call, no platform branch).
2. **Time partitioning is the OS's.** It needs a clock-reading scheduler that hands out time windows. D83 item 1 forbids the core a clock call on purpose, and that prohibition is what makes the scheduler the same on every platform. D98 item 2 called this "self-inflicted"; the better reading is that it is the division of labour: the OS reads the clock, the core counts ticks.
3. **D98 items 1 and 2 are withdrawn** (an MPU alone "suffices" for us to partition our own tasks; a clock-reading scheduler "unlocks" time partitioning). Both described this runtime building partitioning, which item 1 and item 2 here now rule out. D98 item 3 (products are a commercial framing, not our requirement) and item 4 (nothing starts) stand, and item 3 is now the whole of the ruling.
4. **What the runtime owes a partitioning OS: a bound.** An OS that hands out windows must be told how wide the runtime's window is. Today nothing records the most instructions one task or one tick consumes. **Requirement, unbuilt**: the per-task maximum instruction count is measured and reported, alongside the quantum measurement D93 item 6 already owes. Unlock: the first measurement run of `src/task.c`.
5. **What a partitioning deployment looks like**: the runtime is one process (or, on a bare MPU target with an OS, one partition) among several; inside its window its own `src/task.c` schedules its tasks. No port, no opcode and no header changes for this.
6. **The layer-1 load check proposed in discussion is rejected**: refusing an image in which two TASKS write one signal. No reference runtime enforces it (the OpenPLC editor's compile steps were listed and none checks writers, first-hand), IEC global variables exist to be written from several tasks, and the race D78 guards against is core-against-core, which cannot occur between two tasks that share a core. D78 is unchanged.
**Community baseline (lens 1)**: the four vendors above; calibre stated per row in the Context. ARINC 653 itself was not read, and no Matrix653 application code was read.
**Long-term account (lens 2)**: leaving partitioning to the OS costs nothing now and keeps one runtime for bare metal and for SylixOS. Building it would have meant a second runtime per partitioning OS and an MPU-only target line. The unbuilt bound in item 4 is the one debt this creates: without it, a future integrator cannot size a window, so it is recorded with its unlock rather than left implicit.
**Impact**: D93 item 8, D98 items 1-2, and the partitioning sentences in `docs/architecture.md`, `docs/modules/runtime/README.md` and `docs/plans/rte-phase1/PLAN.md` are superseded by this entry; the ledger text itself is not edited. No code, no contract change. Rollback: restore the withdrawn sentences.


## D103: The task scheduler is split in two -- `task.c` decides who runs, and how a task is switched to belongs to the port; a SylixOS port fits behind that seam (2026-12-14)
**Status**: accepted (user-adjudicated one by one, adjudication 1 of the architecture discussion: D). Amends D75 item 3 and D76 item 4.
**Context**: the user asked for the RTE architecture to be re-examined for SylixOS compatibility and asked why QP/C's approach was not followed. The port directory `ports/sylixos/` was an empty untracked directory with no ledger entry saying what a SylixOS port is. D24 and D75 item 3 say a port supplies "a platform, never a scheduler", which leaves no owner for the task SWITCH when an OS is present. QP/C was then read for what it builds rather than for what its README calls it, and that reading corrects a claim made earlier in the session: QP/C's preemptive kernel does not run on top of an RTOS. Its build list (`.refinfo/qpc/CMakeLists.txt:98-111`) compiles a native kernel only for the bare-metal tree (`:160-163` and `:193-198`, where `arm-cm/<kernel>/<compiler>/` adds a separate `<kernel>_port.c`); every OS-backed port (`:206-221`) compiles no native kernel, drops the framework's own queue file (`:212`) and hands scheduling to the OS, one thread per active object (`ports/freertos/qf_port.c:52-66`, `:290`). QP/C keeps the decision its own only on bare metal.
**Ruling**: THE SCHEDULER IS TWO THINGS AND THEY LIVE IN TWO PLACES.
1. **The decision stays in the core.** `src/task.c` decides which task runs next and when: release by tick (D83), priority (D92), step-boundary preemption (D93). It makes no OS call, as D76 ruled. This half does not vary by platform.
2. **The switch belongs to the port.** How execution moves from one task to another differs by platform: a pointer swap on bare metal and in a single-threaded host, an OS call when a port runs tasks on OS threads. Only the port knows which, so the port supplies it.
3. **D75 item 3 is amended.** A port still supplies no scheduling POLICY, but it may supply the task switch. The bare-metal second level stays `none`: that level names a kernel, and a pointer swap is not one.
4. **D76 item 4 is amended.** `task.c` starts a pass through `odi_sched_run_pass` and reaches a task's context only through the port's switch. It still adds no opcode and changes no bytecode.
5. **The SylixOS port is defined**: `ports/sylixos/` is a one-level OS-backed port (D75) supplying the four shim functions (D24) and the task switch. WHICH switch shape it uses -- one OS thread for the whole runtime with an internal pointer swap, or one OS thread per task -- is not decided here. It is decided when a SylixOS target exists, by measurement. Both shapes fit behind item 2 without a core change.
6. **One constraint on every port**: a switch may happen only at a step boundary (D93). A port that moves a task between threads in the middle of a step does not conform: D100 already lets a paused task hold a partial output frame, and a mid-step move would add instruction-level tearing on top of that.
**Community baseline (lens 1)**: QP/C's build list and both of its port shapes, first-hand (paths in the Context). The reference runtime `openplc-runtime` spawns one SCHED_FIFO thread per IEC task plus a dispatcher thread, first-hand (`core/src/plc_app/plc_state_manager.cpp:5`, `:1067`, `:1127`). Both references give the decision to the OS whenever one is present. No in-repo reference keeps its own release logic on top of an OS, so that half of this ruling rests on argument alone today; the evidence for it is owed to `tests/test_task_release.c`, a file that does not exist yet and is to be written with `src/task.c`.
**Long-term account (lens 2)**: the split costs one interface and costs least now, because `task.c` is unwritten. It keeps D76, D83 and D93 true on every platform and lets the SylixOS switch shape be chosen by measurement. The cost is that a port supplying a real thread switch owns a second piece of code to verify, and "the same program behaves the same everywhere" then rests on the step-boundary constraint in item 6. Waiting until `task.c` shipped with the switch folded in would have made the split a rewrite.
**Impact**: `src/task.c` (unwritten) gets one port-facing switch hook; `include/opendiads_plat.h` gains that hook when the first port needs it, not before. `ports/sylixos/` and `ports/zephyr/` get a README carrying this ruling (sub-repo change, needs its own commit and pin bump). `docs/modules/runtime/source-layout.md` section 8 and the five port READMEs change "never a scheduler" to "no policy; the switch may live here". No C content changes today. Rollback: fold the switch back into `task.c` and restore the two sentences.


## D104: This runtime interprets bytecode by ruling, not by accident; the choice trades speed for bounds, and its fitness for a target is a measurement that does not exist yet (2026-12-14)
**Status**: accepted (user-adjudicated: the user asked why mainstream projects generate machine code while this runtime interprets, and confirmed the analysis with "rule on it"). First entry to rule the execution model itself.
**Context**: one hundred and three entries were written on top of an interpreter without any of them ruling that an interpreter is what this runtime should be. The user asked whether that diverges from mainstream practice and whether it costs safety or real-time behaviour. The in-repo profiles show a split: CODESYS generates native machine code (`docs/reference/codesys.md:95`, `:126`, second-hand); the open-source projects generate C or C++ and compile it with an existing toolchain -- OpenPLC v3 through MatIEC, v4 through STruC++ (`docs/reference/openplc.md:124-126`, `:286`, second-hand), Beremiz through MatIEC (`docs/reference/beremiz.md:27`, second-hand), and the reference runtime compiles the program on the device with `make` (`openplc-runtime/README.md:107`, first-hand). Among the projects with a readable record, this runtime is the only one that defines its own bytecode and executes it with its own interpreter. No in-repo profile records how TwinCAT executes a program. The core today is seven opcodes (`include/opendiads_bc.h:34-40`), a single dispatch switch (`src/vm.c:304`), 350 lines, and nine load rules that reject an image before it runs (`include/opendiads_bc.h:105-113`).
**Ruling**: BYTECODE INTERPRETATION IS THE EXECUTION MODEL OF THIS RUNTIME, FOR FOUR REASONS, UNDER ONE CONDITION THAT IS NOT YET MET.
1. **One image runs on every platform.** The same bytes load on bare metal, on SylixOS and on Linux with no toolchain on the device. A code-generating runtime needs a compiler per target architecture, either on the device or in the host.
2. **A faulty program is bounded by construction.** The instruction set has no memory-access instruction, and the loader range-checks every register index, signal index and jump target. A task can write a wrong value into a signal; it cannot reach another task's memory. This is the property D102 relied on when it left space partitioning to the operating system.
3. **Timing is predictable per instruction.** One opcode takes one path through one switch, so the worst case of a pass is bounded by an instruction count. Native code varies with cache and branch prediction, and a code-generating runtime needs a separate timing-analysis tool to bound a pass. D80's count bound is only meaningful because of this item.
4. **A task can be interrupted at any step.** D93's step-boundary preemption needs a place to stop between two instructions; an interpreter has one after every instruction.
5. **The condition: the longest pass of the slowest task fits inside its period on the target processor.** Nothing measures this today. Interpretation is commonly estimated at ten to several tens of times slower than native code; that figure is general experience, not a measurement of this runtime, and no measurement of this runtime exists. Until there is one, fitness for a given target and period is an assumption. The measurement is the same one D102 item 4 owes (the per-task maximum instruction count), plus the cycles per instruction of the dispatch loop on the target. Unlock: the first measurement run of `src/task.c`.
6. **If the condition fails, two exits exist and neither rewrites this entry.** First, move the few expensive operations (mathematics, motion) into core-implemented instructions: the opcode map reserves a segment per family and numbers never move (`docs/contracts/opendiads-bc.md:140-148`). Second, add native code generation as an OPTIONAL path for tasks that need it, beside the interpreter. The second is a large change and is not designed here.
**Community baseline (lens 1)**: the execution model of each reference, with calibre per row in the Context. The ten-to-tens slowdown figure is model knowledge and was not measured.
**Long-term account (lens 2)**: this entry costs no code and locks in nothing that the contract did not already lock. It makes one assumption visible: that interpretation is fast enough for the targets in scope. Recording the assumption with its unlock is what lets a failed measurement open items 6 rather than reopen the architecture. A future requirement to run third-party bytecode would void item 2, because the loader checks structure, not intent.
**Impact**: no code, no contract change. `docs/architecture.md` gains the execution model as a ruled row. The performance measurement enters `docs/plans/rte-phase1/PLAN.md` with its unlock. Rollback: none needed while the condition in item 5 is untested; a failed measurement is handled by item 6.


## D105: This runtime aligns with IEC 61131-3 where the standard is visible to the user, and not in how it executes a program; two visible gaps remain, an I/O image and event-triggered tasks (2026-12-14)
**Status**: accepted (user-adjudicated: the user asked whether the architecture should align with the IEC standard and with mainstream projects, and confirmed the analysis with "rule on it").
**Context**: the user asked for an IEC 61131-3 configuration-level runtime and asked how far the architecture should follow the standard and how far the mainstream projects. The standard's own text is not in this repository; the elements below are taken from the standard's structure as generally described, not from a clause-by-clause reading, and no conformance claim is made (D55's stance applies). What the ledger holds today: one image is one deployment (D79), the task table belongs to the image (D79), the monitor and force face follows the IEC debug form (D37), and the event tier has an ordering rule (D22). What no entry rules: a process image, and a task released by an event.
**Ruling**: ALIGN WHERE THE USER SEES THE STANDARD. DO NOT ALIGN IN WHAT THE USER CANNOT SEE.
1. **Aligned, by rule**: the five languages (the compilers exist for them); the configuration hierarchy of configuration, resource, task and program, where one image is one configuration (D79) and one core plays the resource (D77, D82); cyclic tasks with priority and watchdog (D76-D95); the online monitor and force face (D37).
2. **Not aligned, deliberately**: how a program is executed (D104 interprets; CODESYS generates machine code, the open-source projects generate C); who schedules tasks when an OS is present (D103 keeps the decision in the core; QP/C and the reference runtime give it to the OS); partitioning (D102 leaves it to the OS). The standard does not prescribe any of these, and the mainstream projects disagree with each other on all three.
3. **Gap 1, a process image**: every mainstream PLC copies physical inputs once at the start of a cycle and writes physical outputs once at the end. D93 already gives each tick a read-only snapshot of the inputs; what is missing is the other side, the copy into and out of the physical devices. It belongs to the host between ticks, not to the core, and it changes no opcode. **Requirement, unbuilt.** Unlock: the first port that drives real hardware.
4. **Gap 2, event-triggered tasks**: the standard lets a task be released by an event as well as by a period. The scheduler today releases by tick only (D83), and D22 orders events without connecting them to tasks. **Unruled and unbuilt.** It touches the task table's layout, so it must be ruled before D79's step 2 fixes that layout. Unlock: the first program that needs one, or the task-table byte layout, whichever comes first.
5. **No conformance claim**: aligning with the standard's visible elements is a design direction. It is not a statement that this runtime conforms to IEC 61131-3, and nothing here licenses such a statement.
**Community baseline (lens 1)**: the process image is described in the in-repo profiles of CODESYS, TwinCAT and the reference runtime (second-hand for the first two). The execution-model and scheduling rows repeat D102-D104, whose calibre is stated there.
**Long-term account (lens 2)**: aligning the visible elements keeps programs and engineering habits portable between this runtime and mainstream tools, which is what a standard is for. Not aligning the internals keeps one core for bare metal and for SylixOS. The cost is that both gaps are user-visible: without a process image the runtime cannot drive a machine, and without event tasks some standard-legal programs cannot be expressed. Both carry an unlock so that neither is forgotten.
**Impact**: no code, no contract change. `docs/architecture.md` gains an alignment row; `docs/plans/rte-phase1/PLAN.md` gains two rows with their unlocks. Rollback: restore those rows.


## D106: The runtime has two levels -- an interpreted user level and a native environment level -- and native code enters the program ONLY as a function block that is linked at build time; one function block may have both an interpreted and a native implementation behind the same interface (2026-12-14)
**Status**: accepted (user-adjudicated: the user proposed the two-level split, chose option C for native algorithms, asked whether it sits at the same level as the standard function blocks, and on the community comparison chose to include the swap rule). Extends D18, D41 and D104; narrows D43.
**Context**: the user proposed that algorithms, functions and control code which can be made fixed be compiled as C into the runtime, leaving interpreted bytecode for the logic that still changes and for passing values. The ledger already held three pieces of that idea without naming the whole: standard function blocks are VM-native instructions written in C (D18), tailoring is a linking decision (D41), and interpretation is the execution model (D104). Two mainstream products were then read and both ship the same two-level shape. TwinCAT runs user-written C++ modules "scheduled in the same Task as IEC 61131-3 code", at "near bare-metal C++ performance", each module implementing an entry function and registering with the task (`docs/reference/beckhoff.md:278`, `:282`, `:287`, second-hand). OpenPLC v4 lets the user write a C++ block beside the other languages; the generator rewrites the user's two functions to `setup(struct *vars)` and `loop(struct *vars)`, so the block receives the variables it declares as one structure (`.refinfo/openplc-editor/src/backend/shared/utils/cpp/generateCBlocksCode.ts:250-254`, first-hand). Neither product uses a "call function number N" instruction, which was the shape proposed in the session before this ruling; both make the native code a function block. D43 allows calls out of the runtime only in the slow ring, which would keep native algorithms out of a fast task; that limit is about leaving the runtime process and does not apply to code linked into it.
**Ruling**: TWO LEVELS, ONE CALLING CONVENTION, AND A SWAP RULE.
1. **User level**: programs written in the IEC languages execute as interpreted bytecode (D104). This is where logic that still changes lives.
2. **Environment level**: code compiled into the runtime in C -- the VM, the task scheduler, the diagnostic ring, the standard function blocks (D18) and, from this entry on, native function blocks. It is tailored by linking (D41): a block that is not linked is absent.
3. **Native code reaches a program ONLY as a function block.** A native block has inputs, outputs and its own per-instance state, exactly like a timer, and a program uses it by placing an instance and wiring it. There is no "call function number N" opcode and no numbering table; D18's rule that per-instance state lives in signal slots applies to native blocks unchanged.
4. **The interface is the block's face, and it is fixed at build time.** Which blocks exist is decided when the runtime is built. A program that uses a block the build did not link is refused at load, the same rejection D41 already rules for an unregistered service.
5. **A function block may have two implementations behind one interface**: one written in an IEC language and interpreted, one written in C and native. A program names the block; the build decides which implementation it gets. Moving a block from interpreted to native, or back, changes no program.
6. **A native block is trusted code and is outside the guarantee D104 gives.** D104 item 2 holds because bytecode has no memory-access instruction. A native block is C with full access to memory, so a fault in one can corrupt any part of the runtime. The guarantee of D104 covers the interpreted program only.
7. **D43 is narrowed, not reversed.** A call that leaves the runtime process stays slow-ring only. A native block does not leave the runtime, so it may run inside a hard-real-time pass.
8. **Not decided here**: the C signature of a native block, how its state is laid out, how the build lists the blocks it links, and how the compiler is told which implementation a block uses. These are design work with a first real block as their trigger.
**Community baseline (lens 1)**: TwinCAT C++ modules (second-hand) and OpenPLC v4 C++ blocks (first-hand generator source), both native code scheduled in the same task as the IEC program and both passing data through a structure. CODESYS and Beremiz offer no user-facing native layer (second-hand). How either product schedules a native block internally was not read.
**Long-term account (lens 2)**: item 5 removes the need to guess before measuring. A block can start interpreted and become native when a measurement on the target shows it is the cost, which keeps D18's escape rule (nothing is promoted without a measured number) and makes the promotion invisible to programs. The lasting cost is item 6: the runtime then holds two classes of code with different fault behaviour, and every claim about what a faulty program can reach must say which class it means. The undefined interface in item 8 is deliberate: fixing a signature with no block to write against would fix the wrong one.
**Impact**: no code, no contract change, no opcode. `docs/architecture.md` gains the two-level row; `docs/plans/rte-phase1/PLAN.md` gains the native-block interface as an owed item. D104's statement of what a faulty program cannot reach is scoped by item 6. Rollback: remove the rows; items 1-4 restate D18, D41 and D104 and stand with or without this entry.


## D107: An event-triggered task is a task type beside the cyclic task; an event marks a task ready, the scheduler then runs ready tasks by priority alone, and nothing else changes (2026-12-14)
**Status**: accepted (user-adjudicated one by one, adjudication 2 of 2 of the architecture discussion: A, with the tie rule proposed in the same message taken as accepted). Closes D105 item 4. Extends D83 item 1; D22 and D76-D95 stand.
**Context**: D105 item 4 recorded that the standard lets a task be released by an event as well as by a period, that D83 releases by tick only, and that this had to be ruled before D79's step 2 fixes the task table's byte layout. Three shapes were compared. CODESYS lists cyclic, free-running and event-triggered tasks as three task types and describes an event task as "triggered by interrupts or variable changes" (`docs/reference/codesys.md:218-222`, second-hand). 4diac/FORTE has event connections only, with no scan period (`docs/reference/4diac.md:747`, second-hand). QP/C has events only and makes a timer one kind of event (`.refinfo/qpc/src/qf/qf_time.c:46`, first-hand). The reference runtime names no task kind other than an interval (`.refinfo/openplc-runtime/core/src/plc_app/task_policy.h`, first-hand: no other kind is declared). So PLC products carry an event task as a task type, and event-driven frameworks have events instead of tasks. The architecture document's event tier already says that a cyclic task is a function block subscribed to a timer event (D22's section in `docs/architecture.md`); that sentence and D83 item 1 ("the scheduler's input is a tick") were never reconciled, and this entry leaves the event tier's own text as it is.
**Ruling**: AN EVENT-TRIGGERED TASK IS A TYPE OF TASK. AN EVENT MAKES A TASK READY; FROM THERE ON IT IS AN ORDINARY READY TASK.
1. **Two ways a task becomes ready**: its period has elapsed (D83), or an event it is bound to has been raised. Both end in the same state, ready. There is no third path.
2. **The scheduler gains one input**: besides the tick, it accepts "event E was raised". It still reads no clock (D83 item 1). What raises an event -- a signal changing, a message arriving, a port's interrupt -- is the host's business and is not fixed here.
3. **Among ready tasks, priority alone decides the order** (D92), with D22's insertion order breaking a tie. Whether a task became ready by its period or by an event is not a factor. One rule, for both kinds.
4. **An event that finds its task not ready makes it ready; an event that finds it already ready, or still running, is counted and discarded.** It is never queued, which is D84's rule for a late release applied to events. A task therefore runs at most once per release, however many events arrive while it runs.
5. **Everything already ruled for a ready task applies unchanged**: step-boundary preemption (D93), the per-tick input snapshot (D93 item 3), the fault stop (D94), the pause and its counters (D95). An event-triggered task is not a second-class task.
6. **An event-triggered task reads the same input snapshot as every other task in the tick.** An event raised in the middle of a tick does not start a new snapshot. The cost is stated plainly: an event's effect on inputs is seen at the tick's snapshot, so the response is bounded by one tick, not by the event.
7. **Not decided here**: how a task says which event releases it in the task table; how an event is named; how a port reports an interrupt as an event; whether a free-running task exists (CODESYS has one; no requirement asks for it). The first two are part of the task-table byte layout and are settled with D79 step 2.
**Community baseline (lens 1)**: the four references in the Context, with calibre per row. How CODESYS orders an event task against a cyclic task was not read.
**Long-term account (lens 2)**: making an event a second way to become ready costs the scheduler one input and one counter, and it keeps every existing rule for ready tasks true without amendment. The alternative that kept the scheduler tick-only would have delayed every event by up to one tick and could not be undone once programs depended on it. The one lasting limit is item 6: an event never gets a fresher input than the tick's snapshot. If a future requirement needs a faster response than one tick, that is a new ruling about snapshots, not a change to this entry.
**Impact**: no code. `src/task.c` (unwritten) gains an event input and an event-discard counter; the task table gains a task kind and an event binding, in D79 step 2. `docs/plans/rte-phase1/PLAN.md` swaps the gap row for a design row. No opcode, no contract change. Rollback: remove the event input; cyclic tasks are unaffected by its absence.


## D108: A task's instruction bound counts across preemptions; a task that cannot finish one pass in ten of its own periods is stuck and the controller stops; the host does the counting (2026-12-14)
**Status**: accepted (user-adjudicated one by one, adjudication 1 of 7 of the panel follow-up: A-prime, which adds stuck detection to option A). Extends D80; closes the gap D94 item 6 records. The user asked whether a single task can legitimately run long in one pass, and the answer changed the recommendation.
**Context**: D80 bounds a pass by an instruction count "supplied by the caller". D93 then made a pass sliceable: a task runs N steps and the scheduler may switch away. D93 item 1 counts "instructions executed since it was last dispatched", so the count restarts at every switch, and a task that is switched away from often enough never reaches the bound. D81 item 3 ("the D80 count bound is per task") was withdrawn with D81 and never re-ruled. Separately, D80 item 2 says what the bound is not: "a count is not a duration, and a loop of cheap instructions can run long without reaching it". D84 counts a release that finds its task still running, and D94 item 6 records that this runtime "counts skipped releases (D84) but has no notion of 'stuck'". So one number was being asked to carry two different failures: a program that never ends, and a task whose pass is too long for its period. The reference runtime keeps them apart and judges the second by time: a task still in one scan after ten of its own periods is stuck, and a task's first scan is exempt from that count (`.refinfo/openplc-runtime/core/src/plc_app/task_policy.h:26-32`, first-hand). QP/C bounds neither (no watchdog or handler-time limit in `README.md` or `include/qf.h`, first-hand by search). How CODESYS's task watchdog decides was not found in this repository.
**Ruling**: THE INSTRUCTION BOUND COUNTS PER TASK ACROSS PREEMPTIONS, AND "STUCK" IS A SEPARATE JUDGEMENT MADE BY THE HOST.
1. **The instruction bound is per task, per pass.** Each task carries one count of the instructions it has executed since its pass began. Preemption does not reset it; the count is cleared when the pass ends. A task therefore cannot exceed the bound however many times it is preempted.
2. **The bound is a last line against a program that never ends, and nothing else.** Its value is set far above what a correct program executes in one pass. A correct pass that is merely long is handled by item 3, not by this bound.
3. **Stuck means: a task has not finished one pass for ten consecutive releases of its own.** The host, which paces ticks (D83 item 3), counts for each task the consecutive releases that found it still in its pass (D84's skip). At ten the controller stops through the D94 path: the task is named, and every signal goes to zero. The count returns to zero whenever the task finishes a pass.
4. **The first pass of a task is exempt** from the count in item 3, so that a long initialisation is not mistaken for a hang. This is the reference runtime's rule.
5. **The host counts, not the core.** Judging "ten periods" needs time, and the core reads no clock (D83 item 1). The host already emits ticks and can see each skip; the core gains nothing but the per-task instruction count of item 1.
6. **The number ten is taken from the reference runtime and is NOT measured on this runtime.** It becomes a value in the task table when D79 step 2 fixes that layout, with ten as the default, and it is revisited with the first measurement run.
7. **The loader rejects a bound that is not larger than the quantum N.** Both are caller-supplied today and no ruling related them. A bound at or below N would trip item 1 on every slice of a healthy task.
**Community baseline (lens 1)**: the reference runtime's two-level rule is first-hand (`task_policy.h:26-32`; the watchdog that acts on it is `core/src/plc_app/utils/watchdog.c`, read in part). QP/C's absence of any bound is first-hand by search. CODESYS is second-hand (`docs/reference/codesys.md:225`, "with watchdog support", which says nothing about how it decides).
**Long-term account (lens 2)**: two numbers with two meanings replace one number asked to carry both. Item 1 keeps D80's guarantee true under preemption; item 3 gives D84's counter a consequence, which it lacked. The cost is one task-table field and one host-side count per task. Both numbers are unmeasured; each is written with the place it will be revised, so a measurement changes a value and not a rule.
**Impact**: no code today. `src/task.c` (unwritten) carries a per-task instruction count; the task table (D79 step 2) gains a stuck-period field with default 10; the loader gains the bound-versus-N check with its own error code. D80 item 1 is extended by item 1 here; D94 item 6's gap is closed by item 3. Rollback: remove the field and the host count; item 1 stands alone as the answer to the panel's finding.


## D109: A late tick is counted by the host, never by the scheduler; the host advances its schedule one tick at a time and, after a long stall, skips the missed ticks and records how many (2026-12-14)
**Status**: accepted (user-adjudicated one by one, adjudication 2 of 7 of the panel follow-up: A-prime with the user's choice of skip-and-record). Corrects the ownership of D84 item 3; D83 stands unchanged. The user asked how this is done on bare metal and on FreeRTOS, and the answer added the algorithm to the ruling.
**Context**: D84 item 3 says "ticks the host emits late are counted as missed deadlines, not replayed into extra activations". It sits in a ruling about the scheduler, and D84 item 6 lists only task counters as scheduler state. But D83 item 1 forbids the scheduler any time comparison or clock call, so to the scheduler an on-time tick and a late tick are the same event: one call. The counter has no owner who could implement it. D83 item 3 already gives the host the clock and the job of pacing ticks, and D83 item 6 left "what happens when a tick arrives late" open. On the committed bare-metal port the main program runs a fixed number of passes and has no tick loop at all (`ports/arm-cm/none/gnu/main.c:37-52`); the FreeRTOS port is a README. So the algorithm is ruled here for the first time, for both.
**Ruling**: THE HOST COUNTS LATE TICKS AND OWNS THE TICK SCHEDULE. THE SCHEDULER STILL READS NO CLOCK.
1. **D84 item 3 is re-owned**: the late-tick count is a HOST counter. The scheduler is not told whether a tick was late and keeps no such count. D84's rule that a late tick is not replayed stands.
2. **The host keeps a scheduled time, not a delay.** Each tick has a scheduled start. After emitting a tick the host advances the scheduled start by exactly one tick length, taken from the shim clock through `plat_now_us()` as D83 item 3 rules. It never advances it from "now", so one late tick does not make every later tick late.
3. **A late tick is counted** when the host reaches the scheduled start and finds the clock already past it by more than a tolerance. The tolerance is a host constant; its value is not ruled here.
4. **After a stall the host skips and records.** If the host finds that more than one tick has been missed, it emits ONE tick, moves the scheduled start to the next boundary at or after the now-current time, and adds the number of skipped ticks to a second host counter. It never emits several ticks in a row to catch up. The user chose this over advancing the schedule tick by tick, because "how many were missed" is the number an engineer wants.
5. **The same algorithm on every platform; only the wait differs.** Bare metal: the main loop polls `plat_now_us()` and compares it with the scheduled start. FreeRTOS: one high-priority host task sleeps for the remainder of the tick, then does the same comparison. Linux and SylixOS: the host sleeps until the boundary, then does the same comparison. No platform needs an interrupt for this, and the core gains nothing.
6. **The FreeRTOS host task, not a FreeRTOS software timer.** A software timer is dispatched by the OS's own timer task at a priority this runtime does not choose; a dedicated task runs at a priority the port sets. This is a choice for the port when it is written and is recorded as the default.
7. **Each port's host must implement items 2-4.** The evidence that a port did is `ports/<plat>/test_late_tick.c`: a shim clock is stepped past the scheduled start by one tick and by five, and the test asserts one late tick counted in the first case and four skipped in the second. The file does not exist for any port yet; it is owed with the first host that has a tick loop.
8. **On the current bare-metal clock these counts are not trustworthy.** The clock's reload value and wrap arithmetic disagree, so a read that straddles a wrap adds about 233 ms (D83 item 4, PIT-12). Until that is repaired, item 3 will over-count on bare metal. Recorded, not fixed here.
**Community baseline (lens 1)**: in the reference runtime the tick is produced by a dispatcher thread and a separate watchdog thread checks that the dispatcher is alive; both sit outside the scheduler (`.refinfo/openplc-runtime/core/src/plc_app/task_policy.h:17-20`, `utils/watchdog.c`, first-hand). QP/C takes its tick from a timer and keeps no late-tick count (first-hand by search of `src/qf/qf_time.c`). How FreeRTOS software timers behave when their command queue is full was not checked against FreeRTOS source, which is not in this repository.
**Long-term account (lens 2)**: keeping time in the host leaves the core with one input, the tick, and keeps it identical on every platform. The scheduled-start rule in item 2 is what makes D84's "not replayed" true by construction rather than by discipline. The cost is one counter pair per host and one test per port. The dependency on the bare-metal clock repair is the one thing that can make the bare-metal numbers wrong, and it is named in item 8 rather than left to be discovered.
**Impact**: no core code. Each host that paces ticks gains a scheduled start, two counters and the item 2-4 logic; `ports/freertos` gains this as its host shape when written. D84 item 3 is re-owned by item 1 here and D83 item 6's "a tick arrives late" is closed. Rollback: remove the host counters; the scheduler is unaffected either way.


## D110: A controller stop ends the tick at the faulting step; no other task runs after it, and the input snapshot is zeroed with the signal array (2026-12-14)
**Status**: accepted (user-adjudicated one by one, adjudication 3 of 7 of the panel follow-up: A). Completes D94 item 2 and closes the snapshot half of D93 item 9. D94, D86 and D32 stand unchanged.
**Context**: D94 item 2 says the scheduler "stops the controller on the tick it observes the fault", names the task and the code, and "every signal goes to zero". It does not say what happens to the rest of that tick. Under D93 several tasks can be inside one tick, so when one faults the others are either mid-pass or ready and waiting. Three things were undecided. (1) Whether the remaining tasks still run: they would write the live array AFTER it was zeroed (`src/vm.c:222` writes each output at once), so what the machine receives at the end of the tick would not be all zeros, which is the whole content of D86. (2) What the input snapshot does: D93 item 9 left "how the snapshot interacts with D86's zeroing on a stop" open, and nothing later decided it. (3) Whether a task may do tidy-up work before the stop. The reference runtime lets its tasks finish inside a grace period and zeroes outputs only after that (`.refinfo/openplc-runtime/core/src/plc_app/task_policy.h`, `PLC_OUTPUTS_OFF_SETTLE_MS` and `PLC_TASK_ABORT_TIMEOUT_MS`, first-hand). That needs a clock and a waiting state, and D83 forbids the core a clock. QP/C has no stop sequence at all (first-hand by search). A panel's correctness review raised this as its third finding.
**Ruling**: THE STOP IS IMMEDIATE, THE TICK ENDS THERE, AND NOTHING RUNS AFTER THE ZERO.
1. **The faulting step is the last step of the tick.** When a task faults, the scheduler marks the controller stopped on that step. No further task is dispatched in that tick, and a task that was preempted mid-pass is not resumed. There is no tidy-up pass; see item 6.
2. **Then every signal goes to zero** (D86, through the existing fill function). Because item 1 guarantees that nothing runs after it, the machine receives all zeros and nothing writes them back.
3. **The input snapshot is zeroed together with the signal array.** A snapshot left with pre-stop values would be read by any task that ran after a reload, against a zeroed output array. Zeroing both keeps D87's promise that a loaded image starts from the same values on every platform.
4. **The step boundary is where this happens, so no instruction is cut in two.** A task that is preempted by the stop is left with a partial output frame (D100 item 1 already lets a pause do that); the zero of item 2 overwrites that frame, so the partial frame never reaches the machine.
5. **The fault is recorded before the zero**, with the task and its code (D94 item 2). The ring write happens at the faulting step, so the record exists even though nothing else runs.
6. **Tidy-up work is not provided and is not ruled out.** A task that must move an actuator to a safe place before a stop has no way to do it under this entry. If that is ever needed it is an addition on top of item 1 -- one bounded pass after the fault and before the zero -- not a change to it. Recorded so that no reader takes item 1 for a complete answer to safe shutdown.
7. **What the host does with the physical outputs after the tick is the host's.** D105 item 3's output copy does not exist yet. When it does, it must copy the zeroed array and must not copy a frame from before the zero.
**Community baseline (lens 1)**: the reference runtime's grace-then-zero order is first-hand (`task_policy.h`, the two constants named in the Context); it reaches the same guarantee, zeros that stay zeros, by waiting rather than by stopping at once. QP/C's absence of a stop sequence is first-hand by search. How CODESYS and TwinCAT stop a running task was not found in this repository.
**Long-term account (lens 2)**: stopping at the faulting step gives one rule, a determinable stop instant, and a guarantee that needs no extra mechanism. The cost is item 6: no tidy-up pass exists, and a machine that needs one must get it as a later addition. Zeroing the snapshot in item 3 costs one fill and removes a state that would otherwise differ between a cold load and a reload.
**Impact**: no code today. `src/task.c` (unwritten) ends the tick on a fault before dispatching anything else, and the host zeroes the snapshot with the signal array. D94 item 2 is completed by items 1-2; D93 item 9's snapshot question is closed by item 3. No opcode, no contract change. Rollback: none needed while item 6 stays unbuilt.


## D111: While a task is paused it misses its releases and its events, and on resume it continues from the step where it stopped; a reload clears every breakpoint, pause flag and counter (2026-12-14)
**Status**: accepted (user-adjudicated one by one, adjudication 4 of 7 of the panel follow-up: A). Completes D89, D95 and D107; none of them is reversed.
**Context**: D89 says a paused task "does not start a new pass" and that the pause flag is cleared only by a resume. D95 item 1 says a release that finds the task paused increments the pause-skip count. D107 item 4 says an event that finds its task "already ready, or still running" is counted and discarded. Four situations had no ruling. (1) What a resumed task does next: D89 item 1 implies it re-enters the ready set, D84 item 1 says a task "waits for its next release", and no entry joins them. (2) An event that finds its task PAUSED: paused is neither ready nor running, so D107 item 4 does not reach it, and D95 item 1 assigns a pause-skip to a release without saying whether an event is a release. (3) What a reload does to debug state: the loader clears `pc`, `flags`, `err`, `halted`, `pause`, `bp_count` and the breakpoint table (`src/vm.c:143-151`, first-hand), and D94 item 2 makes a reload the only recovery, so every recovery silently drops the debugger's breakpoints with no ruling saying so. (4) Whether a paused task can preempt or be preempted. QP/C never pauses a single active object and queues every event until the object runs (first-hand, `src/qv/qv.c`); the reference runtime has no instruction-level debugger (first-hand by search). So this repository holds no precedent for pausing one task, and the choice is made on what a debugger needs.
**Ruling**: A PAUSED TASK IS OUT OF THE SCHEDULE UNTIL RESUMED. WHAT IT MISSES IS COUNTED AND GONE. RESUME CONTINUES; RELOAD CLEARS.
1. **A resumed task continues from the step where it stopped.** It does not restart its pass and does not wait for its next release. It re-enters the ready set at once, at its own priority (D92), and finishes the pass it was in. A task's progress is not lost across a pause, which is what single-stepping requires.
2. **A release that finds the task paused is counted in the pause-skip count and is gone** (D95 item 1, unchanged). It is not queued, and the task does not run an extra pass to make up for it after resume.
3. **An event that finds the task paused is counted in the event-discard count and is gone.** D107 item 4 is extended from "already ready, or still running" to "or paused". An event is not kept until resume. The cost is stated: a task that handles a once-only event misses it if the event arrives while the task is paused, so a breakpoint in such a task is a condition the debugger user must account for, as D89 item 4 already says for outputs.
4. **A paused task takes no part in scheduling.** It does not run, it cannot preempt, and it is not a target of preemption. Its state is exactly as it was at the step where it stopped, so no task can observe a half-finished step of a paused task; the partial OUTPUT frame D100 item 1 describes remains, because those outputs were written before the pause.
5. **A reload clears every breakpoint, the pause flag and every per-task counter.** This is what the loader already does for one context; it is now a rule and it extends to the counters of D84, D95 and this entry. A reload is a new run of a program, and breakpoints set against the previous run are not carried over. The debugger is told this in D37's terms, not given a way to keep them.
6. **Nothing new is stored.** No pending-event flag, no saved release. The only additions are two words in two existing rules and the sentence in item 5.
**Community baseline (lens 1)**: QP/C's queue-everything behaviour is first-hand (`src/qv/qv.c`) and is its normal execution model, not a debug feature. No in-repo reference pauses one task. How CODESYS and TwinCAT treat a paused task's missed cycles and events was not found in this repository.
**Long-term account (lens 2)**: one rule, "out of the schedule until resumed", answers all four questions and adds no state. The lasting cost is item 3: a paused task loses its events. If a later requirement needs an event to survive a pause, that is the pending-event flag this entry chose not to build, added on top of items 1 and 4 rather than in place of them. Item 5 removes a silent surprise, a recovery that drops breakpoints, by making it a stated rule.
**Impact**: no code today. `src/task.c` (unwritten) keeps a paused task out of the ready set and re-enters it on resume; D107 item 4's discard rule is widened by item 3; D95's counters are cleared on reload by item 5. No opcode, no contract change. Rollback: none needed; each item completes an existing ruling.


## D112: An event carries no data; it only makes its task ready, and the task reads what happened from the signal array (2026-12-14)
**Status**: accepted (user-adjudicated one by one, adjudication 5a of the panel follow-up: A). Completes D107 items 2 and 6; changes no mechanism.
**Context**: D107 makes an event the second way a task becomes ready, says that what raises an event "is the host's business and is not fixed here", and states the cost: an event's effect on inputs "is seen at the tick's snapshot". It never says whether an event carries a value. So an event-triggered task, whose purpose is to react to the thing that raised the event, had no ruled place to read that thing: a signal change that raised an event is not in the snapshot the task reads in that tick (D93 item 3), and a second event in the same tick is discarded (D107 item 4). The references divide by kind of system. QP/C's event is an object that carries data and is queued for one active object (`.refinfo/qpc/include/qequeue.h`, first-hand). 4diac/FORTE separates event connections from data connections: an event triggers, the data travels on its own connection (`docs/reference/4diac.md`, second-hand). CODESYS describes an event task as "triggered by interrupts or variable changes" and says nothing about a value travelling with the trigger (`docs/reference/codesys.md:222`, second-hand). This runtime is a PLC, and the PLC-shaped references keep the event as a trigger.
**Ruling**: AN EVENT IS A TRIGGER AND NOTHING ELSE. IT CARRIES NO VALUE.
1. **An event carries no data.** It has no payload, no slot and no queue. Its whole effect is item 2.
2. **An event makes its task ready.** Nothing else happens when it is raised.
3. **The task reads what happened from the signal array**, like every other task: from the tick's input snapshot (D93 item 3). A signal change that raised an event is therefore visible to the task no earlier than the next tick's snapshot. D107 item 6 already says so; this entry makes it the rule rather than a cost.
4. **What is lost is stated.** A signal that changes more than once inside one tick shows only its last value. An event task cannot see an intermediate value, and cannot tell how many times the signal changed. A program that needs every change needs a different mechanism, which does not exist and is not designed here.
5. **A message, an interrupt or any other thing that has no signal slot** must be put into a signal slot by the host before the task can read it. The host that raises such an event owns that copy. Nothing in the core knows where the value came from.
6. **No new state, no task-table field and no opcode.** D107's "event E was raised" input to the scheduler stays as it is: a name, not a value.
**Community baseline (lens 1)**: QP/C (first-hand), 4diac/FORTE and CODESYS (second-hand), as quoted in the Context. The CODESYS reading is an inference from "triggered by ... variable changes"; the profile does not state that no value travels. TwinCAT was not found.
**Long-term account (lens 2)**: one source of data for every task keeps the program's view simple: a task reads signals, whether a period or an event woke it. The lasting cost is item 4: intermediate values inside a tick are invisible to an event task. If a later requirement needs them, it is a queue per task, which is new mechanism and would be a new ruling, not a change to this one.
**Impact**: no code, no contract change. D107 items 2 and 6 are completed by items 1-3. `docs/architecture.md` and the runtime README gain one sentence each. Rollback: none needed.


**Correction to D112's Community baseline (2026-12-14, same day)**: the sentence "QP/C's event is an object that carries data and is queued for one active object (`.refinfo/qpc/include/qequeue.h`, first-hand)" was wrong in two ways and was written before the source was read. Read afterwards, first-hand: the event type is `QEvt` in `.refinfo/qpc/include/qp.h:118-123`, and it holds a signal number and three bookkeeping fields (`poolNum_`, `refCtr_`, `filler_`); it carries no user data of its own. A QP/C application that needs data with an event defines a larger struct with `QEvt` as its first member. The queue header `qequeue.h` does not define the event. So the accurate comparison is: QP/C lets an event be EXTENDED with data by the application, 4diac/FORTE and CODESYS keep the event as a trigger with the data on a separate path, and D112 chooses the second shape. The ruling is not affected; only this sentence is corrected.


## D113: An event-triggered task MUST declare its priority; an empty priority on an event task is a load error, because a task with no period has nothing to derive a priority from (2026-12-14)
**Status**: accepted (user-adjudicated one by one, adjudication 5b of the panel follow-up: A, after the community comparison was asked for and shown). Extends D92; the user asked for a default to be recommendable but never hidden, and that is item 3.
**Context**: D92 item 1 derives a task's priority from its period when the priority field is empty. D107 made the event-triggered task a task type, and an event task has no period, so D92's derivation has nothing to work on. D107 item 3 says priority alone orders ready tasks "by D92", and D107 item 7's list of undecided items does not include this one. Two independent correctness reviews of the panel raised it. The in-repo references answer it directly. OpenPLC keeps cyclic and interrupt (event) tasks in one task type, and `priority` is a required number on that type for both (`.refinfo/openplc-editor/src/middleware/shared/ports/types.ts:48-53`, first-hand). QP/C's start function takes the priority as a parameter the caller must pass (`.refinfo/qpc/include/qp.h:594-595`, first-hand). TwinCAT derives priority from the cycle for cyclic tasks and lets it be adjusted (`docs/reference/beckhoff.md:207`, second-hand). CODESYS's profile says that a high-priority task preempts a low one and does not say what priority an event task gets (`docs/reference/codesys.md:225`, second-hand). So the references that derive a priority derive it from a period, and the references whose tasks have no period require the priority to be stated.
**Ruling**: A TASK WITH NO PERIOD STATES ITS PRIORITY. THE LOADER REFUSES AN EVENT TASK WHOSE PRIORITY FIELD IS EMPTY.
1. **An event-triggered task MUST carry a priority in the task table.** No value is derived for it and no default is applied by the runtime.
2. **An empty priority field on an event task is a load error**, with its own error code, in the shape of D79 item 3's rules and D92 item 4's "reject, do not clamp". The message names the task and says that an event-triggered task needs a priority.
3. **The editor may suggest a starting value, but it must be written into the task table.** A suggestion that the user accepts becomes a visible number in the table, where it can be read and changed. The runtime never holds a hidden default for an event task. The user asked for exactly this: a value that can be recommended, never one that is silently assumed.
4. **Cyclic tasks are unchanged.** An empty priority on a cyclic task still means "derive from the period" (D92 item 1), and an override on any task still costs the rate-monotonic guarantee and is warned (D92 item 5).
5. **The rule in one sentence**: a task that has a period may leave its priority to be derived; a task that has no period must state it.
6. **Why no fixed default**: any single number is wrong for some program. A high default lets an unimportant background event task preempt urgent cyclic tasks; a low default puts a task that handles an urgent event behind every cyclic task. A default is also invisible, so a program whose order surprises its author gives no clue why.
**Community baseline (lens 1)**: OpenPLC's required `priority` and QP/C's mandatory start parameter are first-hand, paths in the Context. TwinCAT's period-derived default and CODESYS's silence are second-hand, paths in the Context. How CODESYS and TwinCAT prioritise an event task was not found in this repository, and nothing was checked online.
**Long-term account (lens 2)**: this choice is the reversible one. Adding a default later relaxes a check, and every image that loaded before still loads. Starting from a default and later requiring the field would refuse images that had loaded. The cost is one more thing for a new author to supply, paid for by a load-time message that names the task. The task-table byte layout is still open (D79 step 2), so the check costs nothing to add now.
**Impact**: no code today. The loader (D79 step 2) gains one rule with its own error code; the task table gains nothing beyond the priority field D92 already requires. D92 is extended, not changed. No opcode, no contract change. Rollback: remove the check and apply a default; images are unaffected because a stated priority stays valid.

## D114: A native function block has no time bound, by decision and not by omission; an outer watchdog is the debt this creates; and four mechanical corrections to earlier entries (2026-12-14)
**Status**: accepted (user-adjudicated one by one, adjudication 6 of the panel follow-up: A). Extends D106 item 7 and reconciles it with D18.
**Context**: D106 item 7 lets a native function block run inside a hard-real-time pass because it does not leave the runtime. No ruling bounds how long one may run, and the two bounds that exist cannot see inside one. The instruction bound is checked once per interpreted instruction (`src/sched.c:42-56`, first-hand), and a native block runs inside ONE instruction, so the count moves by one however long the block runs. The stuck rule of D108 judges a task only when its pass ends, and a block that never returns ends no pass. So the code D106 admits into a fast task is the one kind the runtime's bounds cannot reach. The references do not bound a single native unit either: the reference runtime has no per-block limit and its watchdog gives up on the whole process (`utils/watchdog.c:76`, `_exit(PLC_EXIT_WATCHDOG_FAULT)`, first-hand), QP/C states no handler time limit (first-hand by search of its README), and TwinCAT's profile says nothing about a per-module bound (second-hand). D18 separately says "nothing is promoted to native without a measured number", which reads against D106 item 5 until the two are told apart.
**Ruling**: THE ABSENCE OF A TIME BOUND ON A NATIVE BLOCK IS STATED, ITS CONSEQUENCE IS RECORDED AS A DEBT, AND FOUR EARLIER SENTENCES ARE CORRECTED.
1. **A native function block has no time bound.** The runtime does not measure, limit or interrupt one. This is a decision, recorded here so that it is not mistaken for an oversight.
2. **The consequence**: a native block that does not return stops its task, and through it the controller, with nothing in the runtime to detect or stop it. A native block is therefore admitted to a build only by code review (D106 item 6 already calls it trusted code). This is the same position the reference runtime takes for its compiled blocks.
3. **The debt**: an outer watchdog, outside the core, that stops or restarts the controller when the runtime stops making progress. The reference runtime has one; this runtime has none (the feature map already lists an independent watchdog as MISSING). **Unlock: the first port that drives real hardware**, the same unlock as the I/O image (D105 item 3), because a watchdog is hardware-specific.
4. **D18 and D106 are reconciled.** D18's rule governs turning a STANDARD function block into a native instruction: that needs a measurement. D106 governs a block a user writes in C: that needs review, not a measurement. Two gates for two kinds of native code, and neither contradicts the other.
5. **Not chosen**: a declared worst-case execution time per block (the number cannot be measured on this runtime yet and could not be checked at run time), and a host-side interrupt of a running block (it needs a timer interrupt per platform and can cut a block mid-write).
6. **Four corrections to earlier entries**, each a wrong sentence corrected, none a change of ruling:
   - **D103 item 4** said `task.c` "starts a pass through `odi_sched_run_pass`". That function resets the program counter at entry and loops to the end, so it cannot yield a slice; D93 item 5 already ruled the replacement. Corrected: `task.c` starts a pass through `odi_sched_pass_begin` and drives the step-limited loop of D93 item 5, reaching a task's context only through the port's switch.
   - **D103's Impact** said `ports/sylixos/` and `ports/zephyr/` each get a README. No ruling defines a Zephyr port; it was carried in by mistake. Corrected: the README is owed for `ports/sylixos/` only. Zephyr is not a port unless a later entry rules it one.
   - **D102 item 4 and D104 item 5** named their unlock as "the first measurement run of `src/task.c`", which names an event with no command and no artefact and waits on the file the measurement is meant to justify. Corrected: the unlock is a recorded run on the Linux host that reports, for the g001 and g003 goldens, the per-task maximum instruction count, the quantum N and the cycles per instruction, with the output kept under `tests/perf/`.
   - **D104's Context** said the loader enforces "nine load rules". The header defines ten load error codes: six numbered rules, three header checks, and one host-misuse code that is not a rule. Corrected: ten load error codes, of which six are numbered rules.
**Community baseline (lens 1)**: the three references in the Context, each with its calibre and path. How TwinCAT bounds a single C++ module was not found.
**Long-term account (lens 2)**: stating the absence of a bound costs nothing and stops a reader from believing a guarantee that was never made. The watchdog of item 3 is what turns an admitted risk into a bounded one, and it is placed where hardware knowledge exists. Item 4 removes an apparent contradiction between two rulings by naming the two kinds of native code. The four corrections in item 6 fix sentences that an implementer would otherwise copy.
**Impact**: no code. D106 item 7 is extended by items 1-4; D103 item 4 and its Impact, D102 item 4, D104 item 5 and D104's Context are corrected by item 6, with the original sentences left in place above. No opcode, no contract change. Rollback: the corrections stand on their own evidence; items 1-4 can be withdrawn by a later entry.

## D115: Four words get one meaning each -- tick, core, release and insertion order -- and the order of equal-priority tasks is the order of the task table (2026-12-14)
**Status**: accepted (user-adjudicated one by one, adjudication 7 of 7 of the panel follow-up: A). A definitions entry: it fixes vocabulary and adds one rule, the tie order of item 5. No earlier ruling is reversed.
**Context**: a panel's correctness review found four words used in two senses each, across rulings that are each correct on their own. **Tick** is a microsecond clock reading in D27 item 1 and in `include/opendiads_bc.h:41` ("Core tick (D27): microseconds, u32, monotonic"), and one call of the scheduler in D83 item 1 ("one call means one tick"). **Core** is the C runtime in D24 ("Core (`src/vm.c`, `sched.c`, `hal.c`)") and a CPU in D77 item 1 ("every core has its own ready set"). **Release** is a period elapsing in D84 and also an event being raised in D107 item 4. **Insertion order** is defined by D22 for the host event queue, which has an insertion counter; D92 item 6 and D107 item 3 borrow it as the tie-break among equal-priority tasks, but the tasks released in one tick are all released together and have no insertion order. D92 item 6 says only that the tie order "must be a stable order"; no ruling says what that order is. The ledger, `docs/architecture.md` and `docs/contracts/opendiads-bc.md` contain no glossary.
**Ruling**: EACH WORD HAS ONE MEANING. WHERE A SECOND THING NEEDS A NAME, IT GETS ITS OWN.
1. **Tick**: one call of the scheduler. The microsecond clock reading of D27 is a **clock reading**. A period is a whole number of ticks (D83 item 2), and the host paces ticks against clock readings (D83 item 3). The comment at `include/opendiads_bc.h:41` uses the old sense; it is a comment on a frozen header and is left as it is, with this entry as the reference.
2. **Core**: the C runtime, the code in `src/`. A processor's core is a **CPU core**. So D77 reads "every CPU core has its own ready set" and D24 reads "the core is strict C89". D78's "no core-to-core lock" is about CPU cores and D99's "no lock in the core" is about the runtime.
3. **Release**: either way a task becomes ready. A **period release** is a task's period elapsing (D83, D84); an **event release** is an event bound to the task being raised (D107). Where a rule covers both, it says "a release". D84's skip rule and D108's stuck count apply to a period release; D107 item 4's discard rule applies to an event release. They are not the same rule.
4. **Insertion order**: the order of the HOST EVENT QUEUE only, as D22 defines it, with its insertion counter. It is not used for tasks.
5. **Equal-priority tasks run in task-table order.** When two ready tasks have the same priority, the one that comes first in the task table runs first. This is the "stable order" D92 item 6 asked for and did not name. The task table's order is therefore part of a program's behaviour, and the loader must not reorder it. The order applies to both kinds of release: among equal-priority tasks, a task released by an event does not jump ahead of a task released by its period, or the reverse, except by table order.
6. **Where this applies**: new rulings use these meanings. Earlier rulings keep their text and are read through this entry.
**Community baseline (lens 1)**: none. The in-repo references hold no glossary to compare with, and how standards place their definitions was not checked in this repository; the choice to keep one copy of each definition, in the ledger, rests on the ledger being this project's only source of rulings.
**Long-term account (lens 2)**: one meaning per word removes the guesses a reader of `src/task.c` would otherwise make. Item 5 is the one new rule: it gives the tie-break a name and makes the task table's order meaningful, which costs nothing now because the table's byte layout is still open (D79 step 2) and would cost a format decision later. If a future requirement needs a different tie order, it changes item 5 and nothing else.
**Impact**: no code. `src/task.c` (unwritten) breaks ties by task-table order; the loader (D79 step 2) must preserve the table's order. D92 item 6 and D107 item 3 are completed by item 5; D27, D83, D24, D77, D78, D84, D99, D107 and D22 are unaffected in substance. No opcode, no contract change. `docs/architecture.md` gains a pointer to this entry in its scheduling section. Rollback: item 5 can be re-ruled alone.

**Correction to D97 (2026-12-14, after a second panel review)**: item 1 says SylixOS "reserves 0 because a real kernel thread lives there" and names the exception thread at 0, the tick thread at 10 and the interval timer at 20. That was read from `docs/reference/sylixos.md` section 3.1, which was wrong. The vendor header `.refinfo/libsylixos/SylixOS/kernel/include/k_priority.h` (decoded from GBK, first-hand) states the opposite: since SylixOS 3.6.0 priorities 0-9 "are reserved for user tasks with extreme real-time needs, and the operating system no longer uses them"; the exception, tick and interval-timer threads sit at 10, 20 and 30 (`LW_PRIO_T_EXCPT`, `LW_PRIO_T_TICK`, `LW_PRIO_T_ITIMER`). So SylixOS keeps the top of the range for the USER, exactly as D92 lets a task declare 0. The ruling of D97 stands; its reason in item 1 is replaced by this: D92 agrees with the vendor rather than differing from it. The reference note is corrected in the same change. A consequence for the SylixOS port (D103 item 5, D109 item 5): the host task that paces ticks should take a priority in 0-9.

## D116: A task is stuck only when it executes no instruction across ten of its own releases; a task that is running but keeps being preempted is starved, and starving is counted, never a stop (2026-12-14)
**Status**: accepted (user-adjudicated one by one, adjudication 1 of 8 of the second panel's follow-up: A, with the record-only rule proposed alongside it). Amends D108 item 3 and the counting half of D108 item 5; D108 items 1, 2, 4, 6 and 7 stand.
**Context**: D108 item 3 defined stuck as "a task has not finished one pass for ten consecutive releases of its own". A second panel's review found that this cannot tell a task that hangs from a task that never gets the processor. Under D93 a higher-priority task preempts a lower one at every quantum, so a healthy task at a low priority can still be inside its first pass at its tenth release; D108 item 3 then stops the controller for a fault of the schedule, not of the task. The reference runtime has the same rule and the same blind spot: it gives each task one operating-system thread at a fixed priority, so a low-priority thread is starved by a higher one just the same (`.refinfo/openplc-runtime/core/src/plc_app/plc_state_manager.cpp:1060-1067`, first-hand), and its count is also in releases. It is tolerable there because a stuck task only logs and exits; here it stops the machine. No in-repo reference separates the two cases. The core cannot measure time (D83 item 1), but it already keeps, per task, one count of the instructions executed since the pass began (D108 item 1), and that count distinguishes the two cases without a clock: a task that hangs stops increasing it, a task that is preempted keeps increasing it between preemptions.
**Ruling**: STUCK MEANS NO PROGRESS. STARVED MEANS PROGRESS WITHOUT A FINISHED PASS. ONE STOPS THE CONTROLLER; THE OTHER IS COUNTED.
1. **Stuck means: across ten consecutive period releases of its own, a task executed no instruction.** The host counts the releases as before, and reads the task's per-pass instruction count (D108 item 1) at each one. If the count has not increased since the previous release, the task made no progress. Ten consecutive releases with no progress is stuck, and the controller stops through the fault path of D94, naming the task.
2. **Starved means: a task has been released ten times or more without finishing its pass, and it IS still executing instructions.** This is a fault of the schedule, not of the task. It is RECORDED and the controller keeps running: the existing skipped-release count of D84 item 4 is the record, and no new counter is added.
3. **A starved task never becomes stuck by starving.** However many releases pass while it runs, a task that keeps increasing its instruction count is not stuck. It becomes stuck only if it stops making progress altogether, and item 1 then applies from the first release at which no progress is seen.
4. **The count used is the per-PASS count of D108 item 1, never the per-slice count of D93 item 1.** The per-slice count is reset at every dispatch and so falls to zero between two of a task's releases; read at a release it would show no progress for a task that is running. D108 item 1 says the per-pass count is cleared when the pass ends, which is what item 1 here needs.
5. **The host still counts; the core still reads no clock.** The core gains one readable value per task, the per-pass instruction count, and loses nothing. The host reads it at each release, where it already looks for a skip.
6. **Ten stays unmeasured**, as D108 item 6 says, and it now bounds two different things: the releases without progress that make a stop, and the releases without a finished pass that make a record. When D79 step 2 fixes the task table, both use the one field.
7. **A starved task is reported, and the report has the same reader as every other counter**: none yet (D95 item 5). This entry adds no new debt there; it adds one more reason the reader is owed.
**Community baseline (lens 1)**: the reference runtime's rule and its blind spot are first-hand (`plc_state_manager.cpp:1060-1067`, one thread per task; its stuck count is `stuck_ticks` in the same file). QP/C bounds neither case (first-hand by search). No in-repo reference distinguishes a starved task from a hung one, so the rule here is this project's own, built on a counter it already has.
**Long-term account (lens 2)**: the stop, which is the costliest action the runtime can take, is now reserved for a task that has actually stopped, and a schedule that starves a task is visible without stopping the machine. The rule costs one read per release on the host side. Going back to D108's single count is a deletion; going from D108's count to this one is this entry, so the reversible direction is the one taken. What remains open is what an operator should do about a starved task; that is a matter of priority assignment (D92), not of the scheduler.
**Impact**: no code today. `src/task.c` (unwritten) exposes each task's per-pass instruction count to the host; the host's stuck count compares it at each release. D108 item 3 is amended by items 1-3; the stuck-threshold field of D108 item 6 is shared as item 6 says. No opcode, no contract change. Rollback: restore D108 item 3; the skipped-release count of D84 stands either way.

## D117: The input snapshot is consistent within a tick, not within a pass; a pass that spans ticks reads each tick's snapshot, and a program that needs one input twice reads it once into a variable (2026-12-14)
**Status**: accepted (user-adjudicated one by one, adjudication 2 of 8 of the second panel's follow-up: B). Narrows D93 item 3 and closes the snapshot half of D93 item 9. D84, D110 and D116 stand.
**Context**: D93 item 3 promised that "a running pass therefore sees one consistent set of inputs for its whole duration, whatever other tasks do", and D93 item 9 left open "whether the snapshot is taken at tick start or at each task's dispatch". A second panel's review showed the promise cannot hold. The host copies a new snapshot at the start of every tick. Under D84 item 1 a preempted task "finishes its current pass" and is never restarted, and under D116 such a pass may span ten of the task's releases. So the second half of that pass reads a later snapshot than its first half. Nothing ruled which snapshot such a pass reads, and the promise in D93 item 3 was false for every preempted pass. Two repairs were possible. One keeps the promise by giving every running task its own copy of the snapshot it started on: 256 signals of 4 bytes, 1 KiB per running task (`.refinfo`-free, from `ports/arm-cm/none/gnu/plat.c:38-39`, first-hand), on a target with 20 KiB of SRAM, and it makes a long-preempted task act on inputs up to ten ticks old. The other keeps one snapshot and narrows the promise. The reference runtime copies physical inputs once per cycle into one image that every task reads (`.refinfo/openplc-runtime/core/src/plc_app/image_tables.cpp:120-122`, first-hand); it has no per-task copy, and because its tasks do not preempt one another it never meets this case.
**Ruling**: ONE SNAPSHOT PER TICK. IT IS CONSISTENT FOR A TICK, AND A PASS THAT SPANS TICKS READS EACH TICK'S SNAPSHOT.
1. **The promise is narrowed.** All tasks running in one tick read the same snapshot, the one the host copied at that tick's start. The snapshot is taken at tick start and not at each task's dispatch, which closes D93 item 9's question.
2. **A pass that spans more than one tick reads a different snapshot in each tick.** A task preempted in tick 1 and resumed in tick 2 reads tick 1's snapshot before the preemption and tick 2's snapshot after it. This is the price of one snapshot, and it is stated rather than hidden.
3. **A program that needs one input more than once in a pass reads it once, into a variable.** `SIG dir=0` copies a signal into a register. A program that reads a signal at the start of its pass and uses the register afterwards sees one value for the whole pass, whether or not it is preempted. This is the ruled answer to the lost guarantee, and it is a rule for programs rather than a mechanism in the runtime.
4. **Nothing new is stored.** No per-task snapshot, no copy at dispatch. The host still makes one copy per tick and the core still reads no clock.
5. **What a task WRITES is unchanged.** `SIG dir=1` writes the live array at once (D93 item 3), other tasks see a write at the next tick's snapshot (D93 item 4), and a task stopped between two writes leaves a partial frame (D100 item 1). This entry is about what a task READS.
6. **Not chosen**: one snapshot per running task, which keeps the old promise at 1 KiB per running task and at the cost of acting on old inputs; and forbidding a pass to span ticks, which would restart a preempted pass every tick and could stop a low-priority task from ever finishing.
**Community baseline (lens 1)**: the reference runtime's single per-cycle input image is first-hand (`image_tables.cpp:120-122`). QP/C has no input snapshot; data travels with events (first-hand by search of `src/qv/qv.c`). How CODESYS and TwinCAT treat inputs across a preemption was not found in this repository.
**Long-term account (lens 2)**: one snapshot keeps the memory cost at 1 KiB whatever the task count, which matters on the only steel target. The cost moves from the runtime to the program: a pass can observe an input change halfway through, which item 3 turns into a one-line programming rule. If a future target has memory to spare and a program genuinely needs a per-pass view, the per-task copy of item 6 is an addition on top of this entry, not a reversal: the host would copy at dispatch instead of at tick start. The frozen contract repeats the old promise (`docs/contracts/opendiads-bc.md`, the signal-concurrency paragraph); that text needs the maintainer's approval to change and is recorded here as owed.
**Impact**: no code. `src/task.c` (unwritten) and the host keep one snapshot per tick. D93 item 3's second and third sentences are narrowed by items 1-2; D93 item 9's snapshot question is closed by item 1. The contract sentence named above is owed a correction. No opcode change; the meaning of `SIG dir=0` is unchanged. Rollback: the per-task copy in item 6 is the alternative.

## D118: A forced signal keeps its forced value; a program's write to it is dropped and counted; the host sets and clears the force marks and the core only reads them (2026-12-14)
**Status**: accepted (user-adjudicated one by one, adjudication 3 of 8 of the second panel's follow-up: A). Completes D37 item 2 and narrows its closing sentence; D37's other layers stand.
**Context**: D37 rules forcing as a host write: "the host pins a signal to a value by writing the signal array in the between-passes load phase -- force wins over the physical input". It says the forced value beats the PHYSICAL INPUT and says nothing about the PROGRAM's own write. The committed core has no notion of forcing: the word appears nowhere in `src/` or `include/`, and `SIG dir=1` writes the live array unconditionally (`src/vm.c:222`, first-hand). So a forced value lives only until the program's next write to that signal, and the acceptance line that "a forced signal MUST win" (`docs/modules/runtime/source-layout.md`, forcing section) could not be met. Two panel members raised it independently. The references keep a forced value against the program: the reference runtime marks forced slots in a bitmap and drops every later write to a marked slot, so "the force wins 100% of the cycle" (`.refinfo/openplc-runtime/core/src/plc_app/journal_buffer.c:94-102`, first-hand); CODESYS keeps a forced variable until it is released (`docs/reference/codesys.md`, second-hand). Leaving the write to win, or re-pinning the value only at the next snapshot, would let a wrong value reach an output, which is what forcing exists to prevent.
**Ruling**: A FORCED SIGNAL HOLDS ITS FORCED VALUE UNTIL THE HOST RELEASES IT. THE PROGRAM CANNOT CHANGE IT.
1. **Each signal has a force mark.** A set mark means the signal is forced. The marks live in a block the host owns, sized one bit per signal slot (32 bytes for 256 slots), passed to the core beside the signal array. It is not a field of `odi_vm_ctx` and it is not in the image.
2. **The host sets and clears the marks and writes the forced value** at the start of the tick (D37 item 2, unchanged). The core never sets or clears a mark.
3. **A program's write to a forced signal is dropped.** `SIG dir=1` to a signal whose mark is set leaves the signal unchanged. The forced value therefore holds for the whole tick and for every later tick until the host clears the mark.
4. **Every dropped write is counted**, in one host-readable counter per controller. A dropped write is not a fault and never stops the controller. The counter is what makes a silent drop visible to the debugger user.
5. **A program's READ of a forced signal returns the forced value**, as it does today, because the signal holds that value.
6. **D37's closing sentence is narrowed**: "forcing is a host discipline, never contract surface" meant no FORCE opcode. That stands. The force marks are a host-owned block the core reads, in the same position as the signal array itself: an argument the host passes, not an instruction and not an image field.
7. **Cost, stated**: one load-and-test on each `SIG dir=1` in the interpreter, and 32 bytes on the reference target. The per-write cost is not measured.
8. **The audit of who forced what is still owed.** D100 item 5 records that D37's audit sentence has no implementation; this entry does not close it.
**Community baseline (lens 1)**: the reference runtime's forced-slot bitmap is first-hand (`journal_buffer.c:94-102`). CODESYS keeping a forced value until release is second-hand. That the IEC online services define forcing as holding a value until release is model knowledge of the standard, whose text is not in this repository. QP/C has no forcing (first-hand by search). TwinCAT was not found.
**Long-term account (lens 2)**: forcing becomes something a debugger user can rely on, which is the whole purpose of the feature. The core gains a read of a host-owned bit block, which keeps D24's "the core calls nothing platform-specific" and D37's "no FORCE opcode" intact at the cost of one more argument. A future per-signal safe value (D100 item 6) can use the same shape, a host-owned per-signal block the core reads, so this entry is a precedent for it rather than a special case. Reversing this entry would restore a force that the program silently overwrites.
**Impact**: no code today. The host gains a force-mark block and one dropped-write counter; `src/vm.c`'s `SIG dir=1` gains one test; the pass and task entry points gain one argument for the mark block. The loader is unchanged. D37 item 2 is completed by items 1-4 and its closing sentence narrowed by item 6. No opcode, no image-format change. Rollback: remove the argument and the test, which returns forcing to being overwritable.

## D119: Every controller stop is one stop: the four kinds take the D110 path, and a stop the host requests takes effect at the first step of the next tick (2026-12-14)
**Status**: accepted (user-adjudicated one by one, adjudication 4 of 8 of the second panel's follow-up: A). Generalises D110 from "a fault" to any stop; completes D108 item 3; adds the stop a host requests, which no entry ruled.
**Context**: Four things stop the controller, and only one of them had a complete rule. A task fault (D94 item 1: a context whose `err` is no longer `ODI_BC_OK`) and an exceeded instruction bound, which sets `ODI_BC_ERR_WATCHDOG` and so counts as a fault (D80), took the D110 path: the tick ends at the faulting step, nothing else runs, every signal and the input snapshot go to zero, and the fault is recorded before the zero. A stuck task (D108 item 3) was said to stop "through the D94 path", but D110 item 1 begins "When a task faults", and a stuck task is not faulted. So for a stuck stop nothing said whether the tick ends, whether the snapshot is zeroed, or whether other tasks may still write after the zero. A stop the host or an operator requests was named in no entry at all (a search of the ledger for "host-requested", "requested stop" and "stop request" finds nothing). A second panel's review raised both gaps. The reference runtime gives tasks a grace period to finish before it zeroes outputs and holds the zero for 500 ms (`.refinfo/openplc-runtime/core/src/plc_app/task_policy.h`, `PLC_OUTPUTS_OFF_SETTLE_MS`, first-hand). That needs a clock and a wait, and D83 forbids the core a clock.
**Ruling**: THERE IS ONE STOP, AND EVERY WAY OF REACHING IT TAKES THE SAME PATH.
1. **Four things stop the controller**: a task fault (D94), an exceeded instruction bound (D80), a stuck task (D108), and a stop the host requests (item 4). Each is a cause. The stop itself is one.
2. **The stop is D110's stop, whichever cause raised it.** It takes effect at the step where the scheduler observes the cause: that step is the last of the tick, no other task is dispatched, a preempted task is not resumed, every signal and the input snapshot then go to zero, and the cause is recorded before the zero. D110 items 1-5 apply to all four causes from this entry on.
3. **A stuck stop is therefore complete.** D108 item 3's "through the D94 path" now names the whole of item 2. The task that is stuck is named in the record, as a faulted task is.
4. **A stop the host requests is ruled for the first time.** The host asks for it between ticks, and it takes effect at the first step of the next tick. No task runs in that tick. The core performs the stop; the host decides when to ask. What the host does to ask is the host's, as D24 and D83 already make the host the owner of the tick.
5. **No grace period, and that is stated.** A host-requested stop does not let tasks finish their pass. D110 item 6 already records that a bounded tidy-up pass before the zero is an addition that may be made later; this entry does not make it.
6. **The hold time after the zero stays where D86 item 4 put it**: an implementation decision, to be taken when a port writes real outputs. The reference runtime holds 500 ms so that other threads can send the last frame; this host is single-threaded.
7. **A cause is recorded with a kind.** The record names which of the four causes stopped the controller, the task where there is one, and its code where there is one. The ring has one fault kind today (`ODI_RING_FAULT`, `include/opendiads_ring.h:24`, first-hand); a new kind for a stop without a fault is owed with the record's task id (D94 item 7, D95 item 5), and is not added here.
**Community baseline (lens 1)**: the reference runtime's grace-then-zero order and its 500 ms hold are first-hand (`task_policy.h`, the constant named in the Context). QP/C has no stop sequence (first-hand by search of `README.md`). How CODESYS and TwinCAT treat a running task on an operator's stop was not found in this repository.
**Long-term account (lens 2)**: one stop path means the guarantee "the machine receives all zeros and nothing writes them back" is stated once and holds four ways, and `src/task.c` implements it once. The cost is item 5: an operator's stop interrupts a running pass. That is the price of having no clock in the core, and the remedy, a bounded tidy-up pass, is already recorded as a later addition. Two stop paths would have needed a second implementation, a test for each, and a maximum wait that nothing measures.
**Impact**: no code today. `src/task.c` (unwritten) has one stop path and one more cause, a host request, arriving between ticks. D110 is generalised by items 1-2; D108 item 3 is completed by item 3; D86 item 4 is unchanged and restated by item 6. No opcode, no contract change. Rollback: restrict D110 to a fault again and leave the other three causes as they were, which reopens both gaps.

## D120: After a stop the runtime does not restart itself; a reload needs an explicit host request, and the stop's record survives the reload (2026-12-14)
**Status**: accepted (user-adjudicated one by one, adjudication 5 of 8 of the second panel's follow-up: A). Completes D32's and D94's "recovery is a re-load"; D111 item 5 stands.
**Context**: D32 says that resuming after a fault "requires the host to re-load/re-arm the image", and D94 item 2 that recovery "is a re-load, which is also the only thing that clears the latch". Neither says WHO may ask for that reload or whether anyone must acknowledge the stop first. A search of the ledger for "acknowledge", "operator confirm", "automatic reload" and "restart interlock" finds no entry. Meanwhile D111 item 5 makes a reload clear every breakpoint, the pause flag and every per-task counter, and the loader does the same for the fault itself: `odi_vm_load` sets `err` back to `ODI_BC_OK` (`src/vm.c:141-156`, first-hand). So the automatic loop D32 was written to avoid is one host call away, and after it nothing on the runtime side would show that a stop happened. The debug face is same-trust-domain (D100 item 4), so no rule stops a debugger from issuing that call. The reference runtime restarts from its watchdog but first writes a marker to a file, and on the next boot it starts in a safe mode that reports the error (`task_policy.h:50-55`, first-hand). A second panel's review raised this as a HIGH finding. One fact makes the remedy cheap: the loader never touches the diagnostic ring. The ring's storage is the host's (`include/opendiads_ring.h:8-10`, first-hand), and the word "ring" does not appear in the loader's body.
**Ruling**: THE RUNTIME NEVER RESTARTS ITSELF. A RELOAD IS AN EXPLICIT HOST ACT, AND IT DOES NOT ERASE WHY THE CONTROLLER STOPPED.
1. **After a stop the controller stays stopped.** The runtime performs no reload on its own, after any of the four causes of D119. It runs again only when the host loads an image.
2. **A reload after a stop requires an explicit request to the host.** The request comes from outside the runtime: a person, or a policy the host itself runs. The runtime does not distinguish between them and does not need to. Whether a given machine restarts by itself is therefore a property of that machine's host, not of the runtime.
3. **The stop's record survives the reload.** The diagnostic ring is not cleared by a load. The host MUST NOT clear the ring when it reloads after a stop; the cause recorded under D119 item 7, with the task and code where there is one, stays readable until the ring wraps or the host reads it. A host that clears the ring on reload loses the stop's record, which this item forbids.
4. **What the reload still clears is unchanged**: the error state, every breakpoint, the pause flag and the per-task counters (D111 item 5). Those describe the run that ended; the ring describes why it ended.
5. **Owed: a record that survives a power loss.** The ring is in memory. A stop followed by a power cycle loses its record. Keeping it needs a non-volatile store and is owed with the first port that drives real hardware, the same unlock as the outer watchdog (D114 item 3) and the I/O image (D105 item 3).
6. **A host with no way to request a reload leaves the controller stopped** until power is cycled. That is the intended consequence of item 1, stated here so it is not mistaken for a defect.
**Community baseline (lens 1)**: the reference runtime's marker file and safe-mode restart are first-hand (`task_policy.h:50-55`, `utils/watchdog.c:67`, where the marker is written). It restarts automatically and keeps the record; this runtime leaves the restart to the host and keeps the record. QP/C has no stop or restart sequence (first-hand by search). How CODESYS and TwinCAT gate a restart after a stop was not found in this repository.
**Long-term account (lens 2)**: one rule serves both kinds of machine. An unattended machine gets automatic restart from its host's policy, and a machine with people nearby gets a human request; the runtime treats both as "the host asked". Nothing in the runtime has to learn which kind it is. The cost is item 6 for a host that implements no request, and item 5 until a non-volatile record exists. Making the restart automatic later is a host change; making it manual after it was automatic is not, so this is the reversible direction.
**Impact**: no code today. The host gains the rule of item 3 and, per platform, a way to request a reload. The core is unchanged: it already restarts only on a load. D32 and D94 item 2 are completed by items 1-2; D111 item 5 is unchanged and scoped by item 4. No opcode, no contract change. Rollback: none needed; a host that reloads automatically is already allowed by item 2.

## D121: A task keeps ONE instruction count, per pass; the steps since its last dispatch are that count minus a remembered mark; and the instruction bound and the quantum live in the task table, where the loader can check them (2026-12-14)
**Status**: accepted (user-adjudicated one by one, adjudication 6 of 8 of the second panel's follow-up: B). Reconciles D93 item 1 with D108 item 1; completes D108 item 7; D116 item 4 stands.
**Context**: Two rulings each ask a task for "a count of instructions" and mean different counts. D93 item 1: "each task carries a count of instructions executed since it was last dispatched", used to decide when to look for a higher-priority task; it restarts at every dispatch. D108 item 1: "each task carries one count of the instructions it has executed since its pass began ... cleared when the pass ends", used for the instruction bound; it survives preemption. D108 never mentions D93's count, and D116 item 4 had to warn that the stuck rule must read the per-pass one and "never the per-slice count". So a reader of the two entries is told twice to keep a count and is not told there are two, and an implementer who keeps one gets one of two wrong behaviours: the per-dispatch count alone never reaches the bound, and the per-pass count alone gives the quantum nothing to count from. A second problem: D108 item 7 says "the loader rejects a bound that is not larger than the quantum N", but both numbers are "supplied by the caller" (D80 ruling, D93 item 6) and neither is in the image; a search of `docs/contracts/opendiads-bc.md` for either finds nothing. The loader cannot compare two numbers it never sees. A second panel's review raised both (S1, S7). No in-repo reference counts instructions at all: QP/C and the reference runtime bound by time or not at all (first-hand by search), and the Rust interpreter uses one step cap (`crates/opendiads-rte/src/lib.rs:141`, first-hand).
**Ruling**: ONE COUNT PER TASK. THE OTHER NUMBER IS A DIFFERENCE. BOTH LIMITS ARE IMAGE FIELDS.
1. **A task keeps one instruction count, the per-pass one of D108 item 1.** It is increased once per interpreted instruction the task executes, is not reset by preemption, and is cleared when the pass ends.
2. **The steps a task has executed since it was last dispatched are that count minus a mark.** When the scheduler dispatches a task it records the count's value at that moment; the steps since dispatch are the current count minus the mark. D93 item 1's count is this difference. There is no second counter to increase and no second counter to fall out of step.
3. **What D93 item 1 says still holds in substance.** The scheduler looks for a higher-priority task when the difference reaches the quantum N. Only the words "each task carries a count" change meaning: from a second counter to the difference of item 2.
4. **The instruction bound and the quantum N are fields of the task table.** The task table is part of the image (D79 item 1). A task therefore carries its bound and the build carries the quantum where the loader can read both.
5. **The loader checks that the bound is larger than the quantum N**, and rejects the image with its own error code when it is not. This is D108 item 7, made executable by item 4. The check runs in the loader's one pass over the task table (D79 item 3).
6. **D79's first step is unchanged.** Until the table's byte layout is fixed, `src/task.c` takes the table in memory (D79 item 5) and carries the two fields there; the loader check lands with step 2, when the loader learns to read the table.
7. **The stuck rule reads this same count**, as D116 item 4 already requires: the host compares the per-pass count at consecutive releases.
8. **Cost, stated**: one mark per task, written once per dispatch and read at each step boundary; no per-instruction cost beyond the single increase item 1 already needed.
**Community baseline (lens 1)**: none to compare with. No in-repo reference counts instructions; the Rust interpreter's single step cap is first-hand at the path in the Context.
**Long-term account (lens 2)**: one count is the only number that can be true or false, so a later rule about "how far a task has got" derives from it instead of adding a third counter. Putting the two limits in the image makes D108 item 7 checkable and makes a program state its own limits, which a compiler can then set per task. The byte layout of the task table is still open (D79 item 6), so the two fields cost nothing to add now and would cost a format change later.
**Impact**: no code today. `src/task.c` (unwritten) keeps one count and one mark per task; the in-memory task table of D79 step 1 gains two fields; the loader gains the check of item 5 with its own error code at step 2. D93 item 1 is re-read by items 2-3; D108 item 7 is completed by items 4-5. No opcode change. Rollback: a second counter restores the literal words of D93 item 1 and nothing else.

## D122: A task calls one or more programs in the order the task table lists them; one run through all of them is the task's pass, and every scheduling rule applies to the task, not to a program (2026-12-14)
**Status**: accepted (user-adjudicated one by one, adjudication 7 of 8 of the second panel's follow-up: A). Amends D76 item 4 and D79 item 3; D108 item 1, D116 and D121 stand and now read "task" as the whole of its programs.
**Context**: D76 item 4 assumed "each task owns one `odi_vm_ctx`", and D79 item 3 wrote of "every task's program segment" in the singular. One context holds one program (`include/opendiads_bc.h:137-138` carries one code segment, first-hand). So a task could run exactly one program, and no entry said that this was a deliberate difference from the IEC task model, in which a task calls several programs in order. The plan listed "one task calling several programs" as unbuilt work with no ruling. A second panel's review raised it as a HIGH finding. Two in-repo references bear on it: the OpenPLC editor links programs to tasks through an instance record of `{name, task, program}` (`.refinfo/openplc-editor/src/middleware/shared/ports/types.ts:55-59`, first-hand), so several programs can name one task; CODESYS "supports concurrent execution of multiple programs" (`docs/reference/codesys.md:144`, second-hand) and its profile does not say how many programs one task may call. TwinCAT was not found.
**Ruling**: A TASK IS A LIST OF PROGRAMS AND A SCHEDULE. ONE RUN THROUGH THE LIST IS ITS PASS.
1. **A task calls one or more programs, in the order the task table lists them.** The task table carries, per task, an ordered list of program references. A task with one program is the case D76 described.
2. **Each program keeps its own `odi_vm_ctx`**, with its own registers and its own program counter, as D23 already lets many contexts coexist. The runtime does not merge programs and does not share a context between them.
3. **The task runs its programs in order, one after the other, and that is one pass of the task.** The task's period, priority, readiness, preemption, instruction bound and stuck count all belong to the task as a whole. Running all of a task's programs once is what "the task finishes its pass" means in D84, D108, D111, D116 and D121.
4. **The instruction count and its dispatch mark are the task's, not a program's.** D121's one count per task keeps counting across the programs of the task. The bound of D108 therefore covers the whole pass, and a task made longer by its second program uses its bound faster; that is the author's choice to make when composing the task.
5. **Preemption may fall between any two interpreted instructions, including the last instruction of one program and the first of the next.** Nothing special happens at that seam: it is a step boundary like any other (D93 item 1).
6. **All the programs of a task, and of every task, share the one signal array** (D93, D117). Between two programs of one task there is a limit that follows from D117 and is stated here: a program reads its inputs from the per-tick snapshot, so within one pass the second program does NOT see what the first program wrote a moment earlier. It sees that value at the next tick's snapshot, exactly as a different task would.
7. **A fault in any program of a task is a fault of the task**, and D119's stop follows: the controller stops and the record names the task and, where the record has room, the program. Which program faulted is known to the scheduler, because it knows which context it was driving.
8. **Owed: a value passed between two programs of one task inside one pass.** Item 6 is not what a program author expects from the IEC task model, where a program sees what the previous program of its task wrote. Closing it needs either a per-task scratch area that reads do not take from the snapshot, or a rule that such values live elsewhere. It is not decided here and is owed before the task table's byte layout is fixed (D79 step 2).
9. **D79 item 3 is amended**: "every task's program segment exists" becomes "every program reference of every task names a segment that exists", with the same one error code for a missing segment.
**Community baseline (lens 1)**: OpenPLC's instance record is first-hand (`types.ts:55-59`); CODESYS is second-hand (`codesys.md:144`). That the IEC task model lets a task call several programs in order is model knowledge of the standard, whose text is not in this repository.
**Long-term account (lens 2)**: the task stays the unit of scheduling, so no rule about periods, priorities, preemption, stops or counters changes its subject; only the content of a pass grows. The cost is item 6 and item 8: programs within one task exchange values through the snapshot like strangers, and the fix is owed before the task-table layout closes. A task table that lists programs can express the one-program task unchanged, so nothing already written is invalidated.
**Impact**: no code today. The task table (D79 step 1, in memory) carries an ordered list of program references per task; `src/task.c` (unwritten) walks the list and drives each program's context in turn with the single per-task count of D121. D76 item 4 is amended by items 1-3; D79 item 3 by item 9. No opcode change. Rollback: limit the list to one entry, which restores D76 item 4's assumption and the gap it left.

## D123: A global variable is declared in a variable table that is part of the image; the loader checks it, the debugger reads names from it, and the core never touches it (2026-12-14)
**Status**: accepted (user-adjudicated one by one, adjudication 8 of 8 of the second panel's follow-up: A). Completes D33's "no signal table in the image" with a second table; rides D79's move to image format version 2.
**Context**: Programs exchange values through the signal array, and a signal is an 8-bit index with no name and no type (`docs/contracts/opendiads-bc.md:55`, "the image carries **no** signal table"; `include/opendiads_bc.h:136`, first-hand). No ruling says where a GLOBAL variable, one that several programs of a configuration share, is declared. A search of the ledger for "VAR_GLOBAL", "GVL" and "global declar" finds nothing; the two places that mention global variables do so as background. In practice the name-to-index mapping lives only in the compiler's symbol table, which D37 item 1 makes "the single source for variable access". Two consequences follow. The loader cannot check anything about variables, because it never sees them. And two programs compiled separately that assign different variables to the same index cannot be detected by anything: they overwrite each other's values silently. The ST compiler has no notion of a global at all (`crates/opendiads-st/src/ast.rs:83-85`, a program is one statement list, first-hand). A second panel's review raised this as a HIGH finding. The references keep a variable's declaration with the program: Beremiz has a variable table for global, local and directly addressed variables (`docs/reference/beremiz.md:665`, second-hand); CODESYS declares globals in a GVL that is part of the project (`docs/reference/codesys.md:117`, `:238`, second-hand).
**Ruling**: THE IMAGE CARRIES A VARIABLE TABLE. IT IS FOR THE LOADER AND THE DEBUGGER, NOT FOR THE CORE.
1. **The image carries a variable table**, added in image format version 2 together with the task table of D79. One version change carries both.
2. **The table has one row per global variable: name, type, and the signal index the variable occupies.** The row is what a declaration in the source says; the table is the set of declarations a configuration makes.
3. **The loader checks the table in the same pass as the code and the task table** (D79 item 1): a name is declared once; one signal index belongs to one variable; a type is one the image format supports; an index is below the signal count (D33). Each broken rule is a load error with its own error code, in the shape of D79 item 3.
4. **The check that matters most is the index**: two programs that put different variables on one index are refused at load. This is the failure that nothing could detect before, and the reason the table is in the image rather than in the compiler.
5. **The debugger reads variable names from the table.** D37 item 1's compiler symbol table becomes a second source for local variables, which are not in this table, and is no longer the only place a global's name exists.
6. **The core never reads the table.** `odi_vm_step` keeps addressing signals by index through the pointer the host passes. The loader reads the table once, at load, and the host may then leave it out of the runtime's memory. On the reference target the table therefore costs image space and no run-time RAM.
7. **What this entry does not decide**: whether local variables of a program enter any table (they are registers, D23, and have no signal index); whether the table also declares a per-signal safe value (D100 item 6) or a force default; the table's byte layout, which is D79 item 6's open work and now covers both tables.
8. **Two tables, one sentence to tell them apart.** D33's sentence stands and is read as written: the SIGNAL array is host-owned and is not in the image. What is new is the VARIABLE table, which names the slots of that array. The contract's wording predates this entry and should gain that distinction when the contract is next opened; that edit needs the maintainer's approval and is recorded here as owed.
**Community baseline (lens 1)**: Beremiz's variable table and CODESYS's GVL are second-hand, at the lines in the Context. How OpenPLC's runtime represents globals was not read; its editor's variable table is first-hand as a list of declarations only. That the IEC configuration model declares global variables at the configuration or resource level is model knowledge of the standard, whose text is not in this repository.
**Long-term account (lens 2)**: the image becomes able to describe itself, which is what lets the loader refuse a program that would silently corrupt another and lets a debugger name what it shows without a matching compiler database. The cost is paid once, in the version 2 format that D79 already requires, and the run-time cost is zero because the core does not read the table. A future per-signal safe value or force default has a place to live: a column in this table. Had the table stayed in the compiler, every tool that needed a variable's name would have needed the compiler's database, in the same version, at the same time.
**Impact**: no code today. Image format v2 gains a variable table beside the task table; the loader gains four rules with their own error codes (D79 step 2); the debugger's name lookup gains the table as its first source. The core, the opcode set and the ctx are unchanged. D33's sentence is completed by item 8; D37 item 1 is widened by item 5. The contract's "no signal table" sentence is owed a clarifying edit. Rollback: remove the table from the format and the four rules from the loader; the core never depended on either.

## D124: The bytecode contract's prose is brought to the rulings: the input promise reads per tick, the Signals row names the variable table, and the load rules owed with format v2 are listed (2026-12-14)
**Status**: accepted (user-adjudicated one by one, adjudication 9 of 10 of the follow-up: A). A documentation change to a frozen file, made with the maintainer's approval; no opcode, operand, header field, struct layout or error-code value changes.
**Context**: The contract `docs/contracts/opendiads-bc.md` is the frozen surface between the toolchain and the runtime. Three of its sentences had been left behind by the 2026-12-14 rulings. Its signal-concurrency paragraph said a pass "sees one consistent input set for its whole duration" (lines 69-74 before this entry), which D117 showed to be false for any preempted pass. Its Signals row said "the image carries **no** signal table" (line 55), still true of the signal array but liable to be read as denying the variable table D123 adds. And it listed no load rule beyond the six of version 1, while D79 item 3, D108 item 7, D113 item 2 and D123 item 3 each add one and each says it gets its own error code. D117 and D123 both recorded that the contract was owed an edit and needed the maintainer's approval to make it. The contract's own freeze rule (line 90) is about the ctx's field layout, which requires a ruling and a version bump; it says nothing about prose. The gate that reads the contract, `scripts/gate-p1-batches.sh`, counts only opcode-table rows, so a prose edit cannot turn it red.
**Ruling**: THE CONTRACT'S PROSE FOLLOWS THE RULINGS. ITS NORMATIVE TABLES ARE UNTOUCHED.
1. **The input promise now reads per tick.** The signal-concurrency paragraph is headed "amended by D93 and D117" and says that all tasks running in one tick see the same input set, that a pass spanning more than one tick reads a different snapshot in each, and that a program needing one input twice reads it once into a register.
2. **The Signals row keeps its sentence and gains the distinction.** The image still carries no signal TABLE, and the array stays host-owned. A parenthetical states that format v2 adds a VARIABLE table naming the array's slots (D123).
3. **A list of owed load rules follows the error-code table.** It is marked "not yet normative; no code is assigned". It names four rules with their source ruling and the table that will carry each: the task-table rules of D79 item 3, the event-task priority of D113 item 2, the bound-versus-quantum check of D108 item 7 and D121 item 5, and the variable-table rules of D123 item 3.
4. **What did not change**: the opcode table (seven rows), the instruction encoding, the header layout, the `odi_vm_ctx` field list, and every error-code value. The image format version is still 1; nothing in this entry moves it.
5. **The list of item 3 has no force until its rules have codes.** It records what the rulings owe so that the format v2 work starts from one place. A loader that implements none of them is still a conforming version 1 loader.
**Community baseline (lens 1)**: none. No in-repo reference documents how a frozen specification's prose is amended; the practice followed here, correcting a false statement at once and listing unfinished extensions separately from normative text, is general practice and was not verified against a source in this repository.
**Long-term account (lens 2)**: a contract that states a false guarantee teaches every new reader the wrong behaviour, and the cost grows with each reader; the correction is two sentences. Listing the owed rules beside the table they will join means the format v2 work begins with the rules and their sources in one place. Prose and normative text are kept apart in the file itself, so a reader can tell what binds from what is planned.
**Impact**: `docs/contracts/opendiads-bc.md` changes in three places: the Signals row, the signal-concurrency paragraph, and a new list after the error-code table's numeric note. No code, no gate. D117's and D123's owed contract edits are closed by this entry. Rollback: restore the three passages; the rulings they describe are unaffected.

## D125: The duties the rulings give the host are listed in one place, the host header, as a comment and not as core code (2026-12-14)
**Status**: accepted (user-adjudicated one by one, adjudication 1 of 4 of the third panel: A). The sub-repo change and the pin bump are committed.
**Context**: D93, D109, D116, D118, D120 and D86 each give the host a duty, and the third panel found that no file collected them. The shim header lists the four functions a platform supplies (`3rdparty/OpenDIADS-RTE/include/opendiads_plat.h:12-17`), but the host header carried one prototype and no duties (`include/opendiads_host.h:24` before this entry), so a new port had to find its obligations in six ledger entries. Three of them were assumed by rulings and stated nowhere, which the second panel had registered as plan item 4. A host that skips a duty gets no error: a skipped snapshot copy, for example, shows up only as a program that reads a changing input twice.
**Ruling**: THE HOST'S DUTIES ARE WRITTEN DOWN ONCE, IN THE HOST HEADER, AND THE CORE STILL DOES NONE OF THEM.
1. **Seven duties are listed as a comment in `opendiads_host.h`**, in the order a host meets them: load (a zeroed signal array and register block, D87 and D99 item 4); every tick, one input snapshot (D93 item 3, D117); every tick, the tick schedule and the late-tick count (D109); every tick, the force marks applied (D118 item 2); never a write to `ctx` between a load and the end of a pass (D93 addendum 1); on a stop, outputs held at zero with the hold time the port's (D86, D119 item 6); on a stop, no restart and a reload only on request (D120).
2. **It is a comment, not code.** No function, prototype or layout changes, and the seven duties keep their rulings as their source. A later ruling that moves a duty moves this list in the same change.
3. **The list has no gate.** A host that skips a duty is still not caught by any check. The gate for it is owed with `src/task.c`: the host-side half of the scheduler's release proof, `tests/test_task_release.c`, is where a missing snapshot copy or a missing force-mark pass would first be observable.
4. **Option C was rejected**: core functions that perform the duties would need new core code, a change to the frozen `odi_vm_ctx`, and the reversal of D109, which rules that the host owns the tick schedule because the core reads no clock.
**Community baseline (lens 1)**: QP/C states its caller-facing contract in one header (`docs/reference/qpc.md`, section 3, in-repo first-hand). No in-repo source documents a PLC runtime that lists its host's duties; this entry's shape follows the shim header's own existing list.
**Long-term account (lens 2)**: eleven port directories exist and two are built; the list is written once and each new port reads it. Keeping it a comment keeps the rulings as the single source, so the list cannot drift into a second specification.
**Impact**: sub-repo `014daa1` adds sixteen comment lines to `include/opendiads_host.h`; this repo bumps the pin to it (`2c532c2`). No code, no gate, no image format change. Rollback: revert the sub-repo commit and the pin bump; the rulings the list names are unaffected.
    **Correction note (2026-12-15, appended by the fourth panel's adjudication 4, option B; the
    text above is unchanged)**: duty 5 as first written, "never write ctx between a load and the
    end of a pass (D93 addendum 1)", forbade what D36, D95 item 4 and D118 item 2 require (the
    host writes pause and the breakpoint table while a pass is unfinished), and cited an addendum
    about the YIELD opcode ceiling. The header now states the rule by nature: the host never
    writes a task's EXECUTION STATE (pc, flags, reg, halted, err, the code and signal pointers)
    between a load and the end of its pass; the host's own CONTROL FACE (pause, bp, bp_count) is
    written by the host by design. Duty 6 gains D130's exception in the same edit. Evidence:
    sub-repo commit after 9848710; `bash check.sh` in the sub-repo observed ok=14 fail=0 on
    2026-12-15.

## D126: A reload keeps the force marks; a forced signal stays forced across a reload until the host releases it, and the audit of forced signals is owed (2026-12-14)
**Status**: accepted (user-adjudicated one by one, adjudication 2 of 4 of the third panel: A).
**Context**: D118 rules that a forced signal holds its value until the host clears its mark. D111 item 5 rules that a reload clears every breakpoint, the pause flag and every per-task counter, and names nothing else. Whether the force marks survive a reload was therefore unruled, and a host could have cleared them with the breakpoints. A forced output is often a safety measure: an operator forces a motor command to OFF to make a machine safe, and a reload that silently releases the force hands that output back to the program. The reference runtime keeps its forced-slot state in a journal that the dispatcher applies at its frame top (`.refinfo/openplc-runtime/core/src/plc_app/journal_buffer.c:94-102`, in-repo first-hand), separate from the program it runs.
**Ruling**: A RELOAD DOES NOT RELEASE A FORCE.
1. **The force marks are not among what a reload clears.** D111 item 5's list is complete as it stands, and this entry adds one sentence beside it: the force marks and the forced values survive a reload. The host keeps them because the host owns them (D118 item 2); the core never sets or clears a mark and is not told that a reload happened.
2. **A forced signal therefore stays forced across a reload**, until the host clears its mark. What the new program writes to it is dropped and counted as before (D118 items 3 and 4).
3. **The cost is named**: a force set days ago can outlive the program it was set against. Nothing today shows an operator which signals are forced; the counter of dropped writes (D118 item 4) is the only trace, and only a host that reads it sees one.
4. **The audit of forced signals is owed, with a trigger.** A host that offers forcing owes a list of the signals currently forced, shown wherever an operator sets a force. Unlock: the first host with a force face; it lands with the debug audit trail D100 item 5 already owes.
**Community baseline (lens 1)**: the reference runtime's forced-slot journal is in-repo first-hand (cited in the Context). CODESYS keeping a forced value until release is second-hand (`docs/reference/codesys.md`); how TwinCAT or S7 treat a force across a download was not found in this repository, and no online check was run for this entry.
**Long-term account (lens 2)**: an online change that keeps forces and one that drops them cannot both be right, so the choice has to be made before the first host with a force face is written. Keeping the force is the direction that costs nothing to reverse: a host may still clear the marks itself at reload, and D125's duty list lets it say so.
**Impact**: no code; the force marks are not built. `docs/architecture.md`'s Reload row and the runtime README gain the sentence; this ledger entry is the ruling. Rollback: a later entry may rule that a reload clears the marks, and no code changes either way.

## D127: The bare-metal clock counts SysTick interrupts, so it no longer depends on how often it is read; the vector table carries all sixteen Cortex-M3 entries; a clock proof runs as a gate leg (2026-12-14)
**Status**: accepted (user-adjudicated one by one, adjudication 3 of 4 of the third panel: C). The sub-repo change `e18a967`, the pin bump `89823fe` and the vendored regeneration are committed; the proof is `ports/arm-cm/none/gnu/run_clock.sh`, gate leg 6 of the sub-repo's `check.sh`.
**Context**: the bare-metal shim read a 24-bit SysTick counter inside `plat_now_us` and accumulated wraps on each read, so it could see one wrap per read; a read later than about 233 ms after the previous one lost time (D83 item 4), and its wrap arithmetic added a false 233 ms on a read that straddled a wrap (PIT-12). D109 item 8 records that the late-tick count is therefore untrustworthy on bare metal. The vector table in `start.c` had two entries, so a HardFault branched into `.text`. While proving the new clock, the steel runner's Renode reads were found to be 16 bits (`sysbus ReadWord` on this platform), which truncated every signal above 65535 silently; the goldens' small values had hidden it.
**Ruling**: A BARE-METAL CLOCK IS A TIMER INTERRUPT PLUS A COUNTER, NEVER AN ACCUMULATION OF READS.
1. **The clock is an interrupt.** SysTick reloads every millisecond and raises its exception; the handler increments a millisecond count, and `plat_now_us` returns that count scaled to microseconds plus the counter's fraction of the current millisecond, read twice around the count so an interrupt landing between the reads cannot tear it. Resolution is one microsecond; latency is one interrupt, which is the cost stated.
2. **A bare-metal port's clock MUST NOT depend on how often the clock is read.** D83 item 4's limit (read at least every 233 ms) is withdrawn for this port and becomes a rule for every bare-metal port: a clock that loses time when read rarely is a defect, not a documented limit.
3. **The vector table has all sixteen Cortex-M3 entries.** SysTick is entry 15, so the handler is reached; every other exception lands in a loop a debugger can see. The two-entry-table defect is closed.
4. **The proof is a firmware and a script.** `clock_main.c` reads the clock, waits for 1500 handler ticks (six times the old limit) without reading the clock, checks on every read in between that the clock lies inside the current tick's millisecond, reads the clock again and reports the elapsed time; `run_clock.sh` runs it under Renode and requires 1500 ticks, zero invariant violations and an elapsed time within 2 ms of 1500000 us. It is gate leg 6 of the sub-repo's `check.sh`, and it was observed red on a 1400-tick sabotage before it was trusted.
5. **Two facts about Renode are recorded**: `emulation RunFor` advances virtual time, which a wall-clock `sleep` does not (the guest runs about seventy times slower than the host while it spins); and `sysbus ReadWord` reads 16 bits on this platform, so `steel_run.resc` now reads the result window with `ReadDoubleWord`.
6. **Not changed**: the shim contract's four functions, the core, the Linux port, and D109's rule that the host owns the tick schedule. D109 item 8 is closed for this port.
**Community baseline (lens 1)**: a periodic timer interrupt driving a tick count is the common bare-metal shape; the in-repo reference notes for FreeRTOS and Zephyr describe their tick sources but neither was read for its clock code, and no online check was run for this entry.
**Long-term account (lens 2)**: every later bare-metal port inherits the rule of item 2 and the proof of item 4, so the 233 ms class of defect cannot return unnoticed. The resolution stays at one microsecond because the counter fraction is still read; a port that cannot afford the interrupt may say so and lose D109's counts, which D109 already names as its own consequence.
**Impact**: sub-repo `e18a967` rewrites `ports/arm-cm/none/gnu/plat.c`, completes `start.c`'s vector table, adds `clock_main.c` and `run_clock.sh`, adds leg 6 to `check.sh`, and changes `steel_run.resc` to 32-bit reads; the sub-repo gate is `ok=14 fail=0`. The steel behavioural run of g003 agrees on x86 and arm after the change. This repo bumps the pin and regenerates the vendored copy. Rollback: revert `e18a967`; the rulings D83 item 4 and D109 item 8 then apply again as written.

## D128: The performance measurement waits for `src/task.c`; Renode cannot supply it, because it does not emulate a target's speed (2026-12-14)
**Status**: accepted (user-adjudicated one by one, adjudication 4 of 4 of the third panel: A). A timing ruling: no file other than this ledger and its mirrors changes.
**Context**: D104 rules interpretation on the condition that the longest pass of the slowest task fits inside its period, and D114 owes a partitioning OS a per-task instruction bound. Both need one measurement: instructions per task per pass, the quantum N, and time per instruction on a target. D114 item 6 already sets the unlock (`src/task.c` exists; a recorded Linux-host run reports the three numbers for the g001 and g003 goldens, output under `tests/perf/`). The third panel measured the interpreter on the x86 host at -O2: 26 steps per pass at 2.27 ns per step for g001 and 5 steps at 2.53 ns for g003. That number cannot be scaled to a Cortex-M3 by a factor: the factor is the thing to be measured. Renode was considered as a way to measure now and rejected on first-hand grounds: in this session's D127 clock proof the guest ran about seventy times slower than wall time while it spun, and `emulation RunFor` advances virtual time, which is a count of simulated cycles, not a target's clock speed.
**Ruling**: THE MEASUREMENT IS REGISTERED, NOT MADE, AND IT IS NOT TO BE MADE IN RENODE.
1. **The unlock stays D114 item 6's.** The measurement is made when `src/task.c` exists, on the Linux host, with the output under `tests/perf/`; until then D104's condition is an assumption and is named as one wherever it is cited.
2. **Renode is not a speed measurement.** It executes instructions at the host's pace and reports virtual time as a cycle count; a pass timed under Renode says nothing about how long the same pass takes on a 72 MHz part. Renode stays what it is used for: behaviour, the D127 clock proof, and the cross-target goldens.
3. **What may be done before the unlock is an estimate, labelled as one.** Given a target part and a fastest task period, the x86 numbers and a stated cycles-per-instruction range give an order-of-magnitude answer; it is written as an estimate with its assumptions and never replaces item 1.
4. **Nothing else moves.** The four unmeasured numbers (the quantum, the stuck threshold, the late-tick tolerance and the instruction bound) still come from the one run, and D104's two exits stay as written.
**Community baseline (lens 1)**: Renode's own description, as this session used it, is an instruction-accurate simulator with virtual time; whether a cycle-accurate mode exists was not checked. General practice is to measure on the target or a cycle-accurate model before ruling on fitness; no online check was run for this entry.
**Long-term account (lens 2)**: refusing to measure in Renode now saves a number that would have been quoted later as if it meant something. The cost of waiting is bounded: `src/task.c` is the next code work, and its release proof is where the measurement is taken anyway.
**Impact**: `docs/architecture.md`'s Not-measured bullet and the plan's D104 and D102 rows gain one sentence each; no code, no gate. Rollback: none needed; the unlock is unchanged.

## D129: A release that finds a task paused is not counted toward stuck; a resume restarts the count; a task nobody resumes is never a stop (2026-12-15)
**Status**: accepted (user-adjudicated one by one, adjudication 1 of 15 of the fourth panel: A). Amends D116 item 1; D95 items 1 and 3 stand unchanged.
**Context**: D116 item 1 defines stuck as ten consecutive releases of a task's own with no instruction executed, and D95 item 3 says a pause is never a fault. Read together they contradict: a task held at a breakpoint executes no instruction at any of its releases, so a debug session that pauses for ten periods would stop the controller and zero every output through D94's path. No document mentioned the pair before this entry (`grep 'paused.*stuck'` over the ledger, the architecture document and the phase-1 plan returned nothing on 2026-12-15). The reference runtime has no instruction-level debugger (first-hand: no `breakpoint` mention under `.refinfo/openplc-runtime/core/src/plc_app`), so it cannot guide this case; CODESYS documents that a breakpoint halts only its own task while the others continue (`content.helpme-codesys.com`, the breakpoints page, verified 2026-12-15 by the panel's community lens), and no mainstream debugger forces a resume after a time.
**Ruling**: A PAUSED TASK MAKES NO PROGRESS AND IS NOT STUCK. THE STUCK COUNT RUNS ONLY WHILE THE TASK IS NOT PAUSED.
1. **A release that finds the task paused increments the pause-skip count of D95 item 1 and does not enter the stuck count.** The host's stuck count of D116 item 5 reads the per-pass instruction count at each release; at a release that finds `pause` set, the host reads nothing and counts nothing toward stuck.
2. **A resume restarts the stuck count at zero.** The first release after the resume is release one. Without this, a task paused for nine releases and resumed would stop the controller at its next release without having hung.
3. **A task that is paused and never resumed is never stuck and never stops the controller.** Its visibility is the pause-skip count of D95 item 1, which grows without bound while it is held. Whether a pause longer than some limit should force a resume is the separate ruling D95 item 6 leaves open, and this entry does not make it.
4. **The starved count of D116 item 2 is unchanged.** A task that is running and keeps being preempted is starved; a task that is paused is neither stuck nor starved.
5. **D116 item 1 is amended by items 1 and 2**: its sentence "across ten consecutive period releases of its own, a task executed no instruction" reads "across ten consecutive period releases of its own that do not find it paused, a task executed no instruction".
**Community baseline (lens 1)**: CODESYS halts only the task that hit a breakpoint and lets the others run (vendor document, verified by fetch); the reference runtime has no debugger and its stuck counter, cleared only on normal completion (`.refinfo/openplc-runtime/core/src/plc_app/plc_state_manager.cpp:1233`, first-hand), would count a held task straight to a stop, which D95 rejected. GDB's non-stop mode is model knowledge and is not cited.
**Long-term account (lens 2)**: this keeps the two questions of D95 separate for the life of the runtime: "did the program hang" and "is someone holding this task". The rule costs one flag test at each release on the host side. Reversing is deleting one sentence from D116 item 1; the alternative, counting a pause as stuck, would have folded the debugger into the fault path permanently.
**Impact**: no code today. `src/task.c` (unwritten) tests `pause` before it reads the per-pass instruction count at a release, and the resume path clears the host's stuck count for that task. `docs/architecture.md`'s scheduler table row "Stuck and starved" and the feature box gain the amendment; `status.md` names D129; the phase-1 plan registers the never-resumed task as a visible, non-stopping state with its unlock at D95 item 6. No opcode, no contract change, no gate. Rollback: restore D116 item 1's sentence.

## D130: At a controller stop a forced signal keeps its forced value; every other signal goes to zero; the force stays in force across the reload (2026-12-15)
**Status**: accepted (user-adjudicated one by one, adjudication 2 of 15 of the fourth panel: A). Completes D86 item 1 and D110 item 2 for forced signals; D118 item 2 and D126 item 2 stand unchanged.
**Context**: D86 item 1 and D110 item 2 send every signal to zero at a controller stop. D118 item 2 has the host write a forced signal's value at the start of every tick, and D126 item 2 keeps the force across a reload. Read together, the two halves disagree about one case: an output the operator forced ON stays energised through a stop under D118, or goes to zero under D86 and comes back energised at the first tick after a reload. Two lenses of the fourth panel (correctness and security) found the pair independently, and no entry mentions it (`grep 'forced.*stop|stop.*forced|zero.*force'` over the ledger returned nothing on 2026-12-15). D100 item 6 already says that zero is not a safe value for every signal; a force is the operator's statement of what a signal must be, and the stop is the moment that statement matters most. OpenPLC's reference runtime keeps a forced slot forced for the whole cycle (`.refinfo/openplc-runtime/core/src/plc_app/journal_buffer.c:94-102`, first-hand) but has no whole-controller zeroing rule, so it decides nothing here. How CODESYS and TwinCAT treat a force across a stop or a download was not verified: D126 item 1 records the same open question, and the panel's fetch of the CODESYS help was refused (HTTP 403) on 2026-12-15.
**Ruling**: A FORCE OUTRANKS THE STOP. THE STOP ZEROES WHAT NOBODY FORCED.
1. **At a controller stop, a signal with a force mark keeps its forced value; every signal without one goes to zero** through the fill function, as D86 item 1 rules for the rest.
2. **The forced value holds for the whole stop**, not only until the next tick: no tick runs while the controller is stopped, so the host does not re-apply it; the mark and the value simply stay as they were.
3. **A reload does not release the force** (D126 item 2, unchanged). At the first tick after the reload the host writes the forced value again, as it does at every tick start.
4. **Because the force survives the stop, the list of forced signals is a stop-time need, not a convenience.** D126 item 4 owes that list with the first host that offers forcing; this entry moves its trigger: a host that offers forcing owes the list as soon as it can stop, since an operator who sees a stopped machine must be able to see which outputs are still held by a force.
5. **D86 item 1 and D110 item 2 are amended by item 1**: "every signal goes to zero" reads "every signal without a force mark goes to zero".
**Community baseline (lens 1)**: the reference runtime's force wins for the whole cycle (first-hand, the file above); CODESYS and TwinCAT are unverified for this case (D126 item 1's open question, fetch refused). The rule is therefore this project's own, built on D118's meaning of a force.
**Long-term account (lens 2)**: the stop stays a defined state: every unforced signal is zero, and the forced ones are exactly the ones the host lists. The cost is one mark test per signal in the host's zeroing loop. Reversing is restoring D86's sentence; the rejected direction, zeroing a forced signal and reviving it after a reload, would have made the reload re-energise an output the operator may have forgotten, which D120's spirit forbids.
**Impact**: no core code today. The host's stop path zeroes the signal array except where a force mark is set (`opendiads_host.h` duty 6 gains the exception, a sub-repo comment change); `docs/architecture.md`'s rows "What zero means" and "A forced signal", and the feature box, gain the rule; `status.md` names D130; the phase-1 plan moves the force-list trigger to "any host that can stop". No opcode, no contract change, no gate. Rollback: restore D86 item 1 and D110 item 2.

## D131: The host reads the task table and each task's state through accessor functions the core supplies; a host never parses the image, and the core never calls back into a host (2026-12-15)
**Status**: accepted (user-adjudicated one by one, adjudication 3 of 15 of the fourth panel: A). Completes D116 item 5 and D125, which assign the host duties without naming where the host gets the data; adds a task to D79's work.
**Context**: Five rulings give the host work that needs data the host cannot reach. D83 item 2 and D109 item 2 pace ticks at the greatest common divisor of the task periods, which the host must therefore know per task. D108 item 5, D116 item 5 and D84 have the host count releases and compare each task's per-pass instruction count, which the host must be told at each release. D125 lists these as host duties; none names a function. The host API is one function, `host_run_image`, and `odi_vm_ctx` carries no task table pointer, task count or period; the task table is in the image (D79 item 1) and only the core's loader reads it. Two lenses of the fourth panel (correctness and portability) found the gap independently. The reference runtime's host reads its task objects' fields directly (`.refinfo/openplc-runtime/core/src/plc_app/plc_state_manager.cpp`, first-hand) because host and scheduler are one program; here they are not, and D24 keeps the direction core-wards.
**Ruling**: THE CORE TELLS THE HOST WHAT THE IMAGE SAYS ABOUT TASKS. THREE DIRECTIONS ARE FIXED.
1. **The core supplies accessor functions** for what the rulings give the host to do: the number of tasks in the loaded image; each task's period in ticks and its priority; each task's per-pass instruction count; whether a task is paused; and, per tick, which tasks the core released. The exact function list and names are designed with `src/task.c` (D79 step 1) and land with it.
2. **The accessors live in the public header set that already exists** (`include/opendiads_bc.h` owns the frozen structs and the load/step/breakpoint functions; `opendiads_host.h` and `opendiads_ring.h` are the host-facing and ring-facing faces that include it). D38's "one include header" rule is kept as written: every accessor declares in one of these headers, includes `opendiads_bc.h`, and nothing else; no fourth header is created for tasks.
3. **A host never parses the image's task table itself.** The image format stays a contract between the compiler and the loader alone (D33, D38). A host that needs task data calls an accessor.
4. **The core never calls back into a host** to announce a release, a tick or a stop. D24's direction stands: the host calls the core; the core calls no platform or host code. A host learns of a release by asking, at the point in its tick loop where D125 puts the question.
5. **Every accessor is append-only under D38** and enters the frozen ABI, the regenerated binding and the `abi_frozen` test when it lands. The duty list of D125 gains, per duty, the accessor that supplies its data; that edit is made with `task.c`, not before.
**Community baseline (lens 1)**: a library exposing read accessors to its host is the common shape (FreeRTOS's task-state query functions and Zephyr's `k_thread` accessors are model knowledge, not fetched this session); a host parsing a runtime's executable format is not a shape found in any in-repo reference. The reference runtime needs no accessor only because host and scheduler share one object model (first-hand, the file above).
**Long-term account (lens 2)**: the image format stays one contract with one reader; `task.c`'s internal layout can change without touching any host; and the price is a handful of functions that D38 will never allow to be removed. The rejected callback direction would have reversed D24's call direction and put a function pointer, which is state, into a core that forbids file-scope state (T-2). The rejected parse-it-yourself direction would have made every host a second loader with the loader's range checks to maintain.
**Impact**: no code today. `src/task.c` (unwritten) gains the design of the accessor set as part of D79 step 1; `docs/architecture.md`'s rows "Where the scheduler lives" and the host-duties paragraph name the direction; the runtime README's host-duties row names it; `status.md` names D131; the phase-1 plan's `task.c` row lists the accessors as part of the work. No opcode, no contract change until `task.c` lands. Rollback: delete the accessor declarations and rule item 3.

## D132: The instruction bound is checked at every step boundary; the quantum decision stays at the slice end; one per-step read serves both (2026-12-15)
**Status**: accepted (user-adjudicated one by one, adjudication 5 of 15 of the fourth panel: A). Completes D80, which names no check point; confirms D121 items 3 and 8 and the tick diagram's slice-end preemption.
**Context**: D80 bounds a pass by instruction count but never says where the count is compared with the bound. D121 item 8 has the per-dispatch mark read at each step boundary to form the quantum difference, while the tick diagram (`docs/architecture.md`, the slice lines) has the scheduler look for a higher-priority task ONLY at the end of a slice. An implementer who puts the bound test at the same point as the quantum test lets a task dispatched at bound minus one execute N more instructions before anyone looks: the real bound becomes bound plus N minus one, and N is unmeasured (D128). The correctness lens of the fourth panel found the pair. The interpreter already tests the pc range at every step (`src/vm.c:268-336`, first-hand), so one more comparison sits where comparisons already happen.
**Ruling**: THE BOUND IS A SAFETY CHECK AND RUNS EVERY STEP. THE QUANTUM IS A SCHEDULING KNOB AND DECIDES AT THE SLICE END.
1. **The per-pass instruction count is compared with the task's bound at every step boundary**, beside the fault, pause and breakpoint checks the tick diagram already lists there. Exceeding the bound stops the controller on that step through D80's error code and D94's path; the overshoot is zero instructions.
2. **The quantum decision is unchanged**: the difference of D121 item 2 is formed at each step boundary, and the scheduler looks for a higher-priority task only when it reaches N, at the slice end (D121 item 3, D93).
3. **One read serves both**: the per-step read of D121 item 8 feeds the difference for the quantum and the comparison for the bound. The cost is one comparison per step, stated here as D121 item 8 states its own.
4. **D80's guarantee keeps its words**: a pass terminates within its bound, not within its bound plus a slice.
**Community baseline (lens 1)**: per-instruction fuel checks in interpreters and per-slice scheduling decisions are the common combination (model knowledge; no specific project fetched this session). The in-repo reference runtime bounds by time, not count, and offers no check-point guidance.
**Long-term account (lens 2)**: the safety mechanism fires as soon as it can and the scheduling knob stays coarse; when N is measured (D128) the bound's guarantee does not move with it. The rejected slice-end bound would have made the guarantee depend on an unmeasured number; the rejected every-step preemption would have reversed D93's slice design.
**Impact**: no code today. `src/task.c` (unwritten) compares the count with the bound in its per-step loop; the tick diagram gains one line in the every-step list, the scheduler table's Instruction-bound row and the runtime README name the check point; `status.md` names D132. No opcode, no contract change, no gate. Rollback: move the comparison to the slice end and amend D80's guarantee to bound plus N minus one.

## D133: A timer's time is ticks, never a wall-clock timestamp; the scheduler keeps one tick count and the TIME conversion is a v2 spec item (2026-12-15)
**Status**: accepted (user-adjudicated one by one, adjudication 7 of 16 of the fourth panel: A). Amends D18's sentence "Time enters as a `ctx->now` timestamp written once per cycle by the scheduler"; D83 stands unchanged.
**Context**: D18 ruled TIMER/COUNTER/EDGE as VM native ops and let time enter through a `ctx->now` timestamp written once per cycle by the scheduler. D83, two days later, ruled that the scheduler counts ticks and never reads a clock, and the ctx has no `now` field (`include/opendiads_bc.h`, first-hand). The two cannot both stand: a timestamp per cycle forces every port to supply a wall clock the scheduler does not otherwise need, and five of the nine planned ports have no microsecond clock from their OS API alone (FreeRTOS, ThreadX, uC/OS-II, RT-Thread and a tick-only SylixOS shape; the FreeRTOS tick API was verified on the web by the panel's portability lens, the rest are model knowledge). A timer's resolution is one tick anyway: the host writes at most once per tick, and a period is a whole number of ticks (D83).
**Ruling**: THE TIMER COUNTS TICKS. NO WALL-CLOCK TIMESTAMP ENTERS THE CORE.
1. **The scheduler keeps one tick count**: a field the core increments each time it is given a tick. It is appended to `odi_vm_ctx`'s tail under D38 (append-only, with the instruction-count field of the D80/D108/D121 work), and the `abi_frozen` test and the regenerated binding gain it when it lands.
2. **TIMER (TON/TOF) and any future program-visible elapsed time derive from that count**: a TIME value and the tick length (a whole number of microseconds, kept where the task table keeps the period) convert one to the other; the conversion rule is a v2 spec item, not a ruling.
3. **The host supplies no timestamp and a port needs no microsecond clock for a timer.** What D27 still requires of a shim clock is the subject of the next adjudication of this panel; this entry removes the timer as a reason to require one.
4. **The tick count is a wrap-safe difference, not an absolute time**: compared as D27 item 2 compares its clock values; the 32-bit field wraps after about 49.7 days at a 1 ms tick, and a duration is always a difference, never a comparison of absolute counts.
5. **D18's timestamp sentence is replaced by items 1-2**; D18's opcodes, sub-codes and the rest of its ruling stand.
**Community baseline (lens 1)**: mainstream PLC runtimes drive TON/TOF from the task cycle count rather than from a free-running clock (model knowledge; no vendor document fetched this session). The in-repo reference runtime evaluates timers inside its tick-driven task loop (first-hand).
**Long-term account (lens 2)**: keeping the core in ticks makes the timer work on every port the architecture names, including the five RTOS ports with no microsecond API, and matches D83's single time concept. A wall clock, if a program ever needs one, arrives as a host-written signal slot, not as a core field. Reversing is restoring D18's sentence; the rejected timestamp direction would have forced a wall clock on ports that cannot supply one.
**Impact**: no code today. The `ctx` field lands with the D80 instruction-count field; `docs/architecture.md`'s TIME rows gain one row for the timer's time source, the runtime README names it; `status.md` names D133. No opcode until the v2 spec, no contract change now. Rollback: restore D18's sentence and drop the field.

## D134: The shim clock's unit is the platform tick, not microseconds; the shim declares its unit length and the host converts; the core still reads no clock (2026-12-15)
**Status**: accepted (user-adjudicated one by one, adjudication 8 of 16 of the fourth panel: A). Amends D27 item 1's "must supply a µs monotonic clock"; D27 item 2's wrap-safe comparison stands. The code change lands in the defect-fix batch with the D80 instruction-count field.
**Context**: D27 item 1 made a 32-bit microsecond monotonic clock one of the four shim functions ("all stock"). Since then the core stopped reading a clock (D83), the timer counts ticks (D133), and the remaining core consumer is the time budget in `src/sched.c` that D80's instruction bound replaces. The only consumer left is the shared host code: `ports/linux/host.c`, linked into the arm-cm firmware too, calls `plat_now_us` to pace ticks (D109). For the nine planned ports, five RTOS shims cannot supply microseconds from their OS API alone (FreeRTOS `xTaskGetTickCount`, ThreadX `tx_time_get`, uC/OS-II `OSTimeGet`, RT-Thread `rt_tick_get` count ticks; a tick-only SylixOS shape; the FreeRTOS tick API was verified on the web by the panel's portability lens, the rest are model knowledge), and the µs unit is misnamed on a 1 ms tick. D27's phrase "all stock" is false for those ports today (the fourth panel's portability lens checked this on 2026-12-15).
**Ruling**: ONE CLOCK, IN THE PLATFORM'S OWN TICK, WITH THE UNIT LENGTH DECLARED.
1. **The shim clock counts the platform's natural tick**, not microseconds: a monotonic unsigned counter (name to be fixed with the header edit; `plat_now_ticks` is the working name) plus the length of one count in microseconds as a shim-declared constant (a whole number: 1000 for a 1 ms OS tick, 1 for a port that already gives microseconds). Microsecond resolution is NOT required.
2. **A port whose counter is already microseconds conforms** by declaring a unit length of 1; the Linux and arm-cm shims need no new time source, only the declaration and the rename when the header changes.
3. **The host converts**: the scheduler tick length (D83 item 2, a whole number of microseconds) must be a whole multiple of the shim's unit length; the host advances its scheduled start by that many counts per tick (D109). A configuration whose tick length is finer than the shim's unit is refused by the host, not by the core.
4. **The core still reads no clock** (D83); with the D80 instruction bound in place of `sched.c`'s time budget, the shim clock is consumed by the host alone. The clock stays a mandatory shim function because the shared host code needs it on every port.
5. **D27 item 1 is amended by items 1-3**: its "must supply a µs monotonic clock" reads "must supply a monotonic clock in the platform's tick with its unit length declared"; D27 item 2's wrap-safe difference rule applies to the count as it applied to the microsecond value.
**Community baseline (lens 1)**: RTOS time APIs are tick-based by convention; microsecond timing, where needed, comes from a configured hardware timer at the board level, not from the kernel (FreeRTOS and Zephyr documentation read on the web by the portability lens on 2026-12-15, no repo command behind it; the other RTOSes are model knowledge). A thin port layer offering the OS tick is the common shape.
**Long-term account (lens 2)**: the whole system now has one time unit, the tick, from the shim up to the timer (D83, D133); every port the architecture names can meet the contract without extra hardware. Reversing is restoring the microsecond sentence; the rejected alternative, keeping a microsecond-named function that returns milliseconds, would have left the name lying and the portability cost unpaid.
**Impact**: `include/opendiads_plat.h` and `src/sched.c`'s use of the clock change when the defect-fix batch lands (`vmi`-free: the header comment, the function name, the unit constant, the arm-cm and linux shims, `host.c`'s conversion; `abi_frozen` untouched because the ctx does not carry the clock). Until then this ruling and its mirrors record the target. `docs/architecture.md`'s port row, the scheduler TIME rows, the runtime README and `source-layout.md`'s four-function list name the tick unit; the phase-1 plan carries the code change as owed; `status.md` names D134. No opcode, no ctx change from this entry. Rollback: restore D27 item 1's sentence.

## D135: OS-backed ports run one OS thread per IEC task and the OS preempts; bare metal keeps the D93 step-boundary pointer switch; eleven rulings amended (2026-12-15)
**Status**: accepted (user-adjudicated one by one, adjudication 9 of 16 of the fourth panel: B-prime). The panel recommended the single-thread shape A-prime and the user chose the mainstream one-thread-per-task shape; this entry records the choice and every amendment it needs. Amends D83, D93, D94, D97, D103 item 5, D110, D114, D115, D117, D121, D132 (items named below); D82 stands.
**Context**: D103 item 5 left the OS thread shape open. The fourth panel's first look favoured one OS thread hosting all IEC tasks, with `task.c` switching 40-byte `odi_vm_ctx` structs at step boundaries (the queue's adjudication 9, option A-prime). The user rejected that recommendation and asked for a full re-analysis against mainstream PLC runtimes. A second four-lens panel was convened on 2026-12-15 and reported: CODESYS maps IEC priorities to OS threads (`SCHED_FIFO` on Linux), TwinCAT schedules task threads from an interrupt, OpenPLC spawns one `SCHED_FIFO` pthread per IEC task and is Linux-only (`.refinfo/openplc-runtime/core/src/plc_app/plc_state_manager.cpp:4-6,431-439`; the three vendor pages were read during the panel). The panel also measured, on x86-64: a pointer swap 0.2-1 ns, a pthread switch 2002 ns, 8.5-17.8 KB RSS per Linux thread; and estimated on the Cortex-M3: 384 B-1.25 KB per OS-threaded task against 128 B, so 13-42 tasks in the 20 KB target against 125, and a PendSV-class switch 80-120 cycles. The panel also listed the conflicts: OS preemption lands mid-step or inside a native block (D93, D114), OS time slices are not N interpreted steps (D121, D132), OS priority numbering and round-robin do not match D92/D115 portably, and concurrent task threads need protection the core has none of (D78, D99). The user weighed the evidence and chose the mainstream shape. The cost is accepted and recorded here, not hidden: on the 20 KB target the task count drops by roughly 3-10x; scheduling behaviour now differs between OS ports and bare metal; the ports gain per-OS priority mappings. D134's clock, D133's tick time base, D131's accessors and D80's instruction bound are unchanged by the choice.
**Ruling**: ONE OS THREAD PER IEC TASK ON OS PORTS. THE OS SCHEDULER PREEMPTS. BARE METAL KEEPS D93.
1. **OS ports: one OS thread per IEC task.** Each IEC task runs its own interpreter loop in its own OS thread with its own `odi_vm_ctx` and register block. The port supplies the thread, its creation and wait/wake for the task's release, and the mapping from IEC priority to the OS's thread priority. The OS scheduler preempts between task threads.
2. **Bare metal keeps the shape of D93**: no OS, no threads; `task.c` switches task contexts at step boundaries by pointer swap. Both shapes preempt; the preemption point differs.
3. **Priority mapping (D92 stands; amends D115 item 5 for OS ports)**: IEC priority 0 is highest and maps to the OS's highest thread priority. Equal IEC priorities are given distinct OS priorities ordered by task-table index, so D115's task-table order holds as a static order and does not depend on the OS's round-robin. An OS with fewer priority levels than the 0-48 range gets a port-defined, documented collapse (FreeRTOS priority direction is inverted; ThreadX defaults to 32 levels); uC/OS-II's unique-priority requirement is met by the same rule.
4. **Release and time (amends D83 and D109 for OS ports)**: a task's period is timed by the OS (a per-task wait or a dispatcher thread), not by the host's global tick loop; the host-paced tick of D83/D109 remains the bare-metal shape. A tick stays the unit of a period. A timer's time base (D133) is the thread's tick count taken from the OS tick or a per-task counter; the count stays a wrap-safe difference, and no wall clock enters the core.
5. **Preemption point (amends D93 item 2 for OS ports)**: a task may be preempted between any two instructions, at an OS scheduling point, not only at a step boundary. The task's registers and ctx are thread-local, and a signal slot write is one 32-bit store, so a mid-step preemption cannot corrupt the task's own state.
6. **Input snapshot (amends D117 and D93 item 3 for OS ports)**: each task copies its own read-only input snapshot at its own release, the IEC per-task shape. The one-snapshot-per-tick shared by all tasks (D117) remains the bare-metal shape.
7. **Quantum and bound (amends D121 item 3 and D132 item 2 for OS ports)**: the quantum N steps is the bare-metal knob; on OS ports the OS preemption replaces it and the quantum is not used (its image field is ignored there). The instruction bound (D80, D108 item 1, D121 item 1, D132 item 1) stands unchanged: per task, per pass, checked at every interpreted step inside the task's own thread.
8. **Signals and protection (D78, D99)**: D78's single writing thread per slot is enforced across task threads. Per-task snapshots keep readers off the writers' path; force marks are applied before a task's release; any further protection comes from the port (D78). The core holds no lock.
9. **Fault and stop (amends D94 and D110 for OS ports)**: a task's fault sets one controller-wide stop flag; every other task thread observes it at its next interpreted step and stops. The host waits for every thread to confirm it stopped, then applies the zero fill of D86/D130 (a forced signal excepted, D130). The stop is therefore not instantaneous on OS ports: another task may execute further steps between the fault and its own observation. The controller still ends in the one stopped state of D110/D119, and the fault, its task and its code are recorded.
10. **Native blocks (amends D114 for OS ports)**: the OS scheduler may preempt a native block mid-execution, and another task may run. D114's rule that the runtime neither measures nor interrupts one stands literally; a native block is written to be safe when preempted, or the port raises the task's thread priority around the call; the choice is per port and goes in its README.
11. **One core (D82 stands)**: on a multi-core host the host pins every task thread to one core; lifting this restriction is a later ruling that brings D78's cross-core protection with it.
12. **D97's sentence "the runtime is not a thread" is narrowed**: on OS ports the runtime IS one OS thread per IEC task, and the 0-48 priority range is mapped by the port; D97's no-reserved-band argument no longer applies there.
13. **D103 item 5 is resolved**: its two shapes are now both used. Bare metal and single-threaded hosts use one execution context with an internal switch; OS ports use one OS thread per IEC task. D103 item 1 holds on bare metal; on OS ports the OS scheduler chooses the preemption order while the core's task table supplies periods, priorities and the instruction bound.
14. **What stands unchanged by this entry**: D38 (frozen ABI), D33 (load checks), D104 (interpretation), D105 (IEC alignment), D123 (variable table), D125 (host duties; the tick-pacing duty is the bare-metal shape), D127/D134 (clock), D129 (paused is never stuck), D130 (a force outranks the stop), D131 (host accessors), D133 (timer time is ticks), D80 (instruction bound).
**Community baseline (lens 1)**: CODESYS, TwinCAT and OpenPLC each use one OS thread per IEC task with OS preemption (the panel's community lens read the CODESYS task page, the TwinCAT infosys page and `.refinfo/openplc-runtime`; the last is in-repo first-hand). QP/C's QV is non-preemptive single-stack and QK is preemptive single-stack (`.refinfo/qpc/src/qv/qv.c:94-163`, `src/qk/qk.c:113-136,350-355`); the per-stack kernel is QXK. IEC 61131-3 leaves the preemption mechanism to the implementation (search excerpt, not the clause text).
**Long-term account (lens 2)**: this is the major threading decision of the runtime and it is made toward the mainstream, trading the single-thread shape's resource economy and cross-platform determinism for the OS scheduler's preemption and the familiarity of the mainstream model. Bare metal keeps D93, so the runtime now has two execution shapes with one core contract and one image; the cost is accepted with eyes open. Reversing means restoring the thirteen amendment sentences; the rejected A-prime would have kept the 125-task budget and the identical preemption point on every port.
**Impact**: no code today (`src/task.c` is unwritten). The `task.c` work (D79 step 1) now targets two shapes: the bare-metal pointer switch and the OS-thread-per-task port seam; the accessors of D131 and the stop path of D110 are designed for both. `docs/architecture.md`'s scheduling table, the OS-port subsection, the tick diagram note, the feature box and the runtime README name the two shapes; `status.md` names D135; the phase-1 plan carries the two-shape work. No opcode, no contract change. Rollback: restore the amended sentences; D93, D114, D115, D117, D121, D132 stand as written before this entry.

## D136: The frozen `odi_vm_ctx` layout is frozen per pointer width: a 32-bit table and a 64-bit table, chosen by `target_pointer_width`; cross-width FFI is out of scope (2026-12-15)
**Status**: accepted (user-adjudicated one by one, adjudication 10 of 16 of the fourth panel: A). Amends D38's "frozen layout" sentence by reference; the field order and the append-only rule stand.
**Context**: `odi_vm_ctx` carries three pointers (`reg`, `signal`, `code`) and `code_len` is a `u32` (`include/opendiads_bc.h:128-139`), so its size and offsets depend on pointer width. The Rust ABI test `crates/opendiads-rte-sys/tests/abi_frozen.rs:21` pinned one table, the 64-bit one: `FROZEN_CTX_SIZE = 56`, `signal` at 32, `code` at 40, `code_len` at 48. A probe by the fourth panel's portability lens (`gcc -m32` plus a constant table, 2026-12-15) showed the 32-bit layout: size 40, `signal` at 28, `code` at 32, `code_len` at 36. Any 32-bit target the eleven ports name (a Cortex-M3 host, 32-bit Linux, legacy 32-bit Windows) would red this test on its first `cargo test`, indistinguishable from a real ABI break. D38 says "frozen layout with append-only ABI" and never mentions pointer width. The C side already checks its own target with compile-time `sizeof` asserts in the header (quoted by the same lens).
**Ruling**: THE LAYOUT IS FROZEN PER POINTER WIDTH, NOT ACROSS IT.
1. **Two frozen tables**: one for 32-bit targets (ILP32: size 40, `signal` 28, `code` 32, `code_len` 36) and one for 64-bit targets (LP64 and LLP64: size 56, `signal` 32, `code` 40, `code_len` 48). The field order, the alignments and D38's append-only rule are unchanged.
2. **The ABI test selects the table by `target_pointer_width`** (a compile-time `cfg`), and asserts the alignment of the target it builds for. A future field is appended to BOTH tables in the same change.
3. **No cross-width FFI**: a host and a core compiled for different pointer widths are not a supported pair; the test asserts the layout of its own build only.
4. **D38's sentence is narrowed by item 1**: "frozen layout" means frozen for each pointer width; a change in either table is a minted decision plus a version bump, as before.
**Community baseline (lens 1)**: a C struct containing pointers has no single layout across ILP32 and LP64; binding generators emit per-target layouts and libraries document them per target triple (model knowledge). No C ABI claims one layout across pointer widths.
**Long-term account (lens 2)**: both the 32-bit ports and D38's guarantee survive; the price is two small tables that every append touches together. The rejected single-width option would have excluded the 32-bit ports or required a breaking struct rewrite for a problem that FFI never has (a host and core always share a width).
**Impact**: the change is in `crates/opendiads-rte-sys/tests/abi_frozen.rs` (test only; owed with the defect-fix batch, no production code touched). `docs/contracts/opendiads-bc.md`'s frozen-layout sentence, `source-layout.md`'s struct row and `status.md` name the per-width rule; the phase-1 plan carries the test change as owed. No header change, no C change. Rollback: collapse the two tables back to one and restore D38's sentence.

## D137: Image format v2 supports five scalar types (BOOL, INT, DINT, REAL, TIME), one type-code byte per variable, one 4-byte slot each; everything else is v3 (2026-12-15)
**Status**: accepted (user-adjudicated one by one, adjudication 11 of 16 of the fourth panel: A). Completes D123 item 3's "a type is one the image format supports", which named no list; D19 item 5 (typed bindings, REAL via banked registers, no runtime type checking) stands.
**Context**: D123 item 3 has the loader check that a variable's type is "one the image format supports", and no ruling ever wrote that set. The contract has one scalar today: `odi_signal` is `odi_i32` (`include/opendiads_bc.h:46`, first-hand) and every signal slot is 4 bytes (`docs/contracts/opendiads-bc.md:53-56`); the 16 registers are `i32` (line 66: "f32/f64 registers need a tagged or banked register file and are Phase 2"). D19 item 5 put REAL into v2 with typed bindings and no runtime type checking. The variable table (D123 item 2) has a type column and the v2 typed-op segment (0xC0-0xDF, contract line 148) needs a type code; without a list the v2 layout cannot be written and D123's load rule cannot be implemented. The fourth panel's feature-coverage lens raised this as a high finding on 2026-12-15.
**Ruling**: FIVE SCALAR TYPES IN v2, ONE BYTE OF TYPE CODE, ONE 4-BYTE SLOT EACH.
1. **The v2 type list is BOOL, INT (16-bit signed), DINT (32-bit signed), REAL (32-bit IEEE 754), TIME.** Each variable row of the variable table carries a 1-byte type code; the loader rejects a code outside this list with its own error code, in the shape of D123 item 3.
2. **Each type occupies one 4-byte signal slot.** BOOL is stored 0 or 1; INT is stored sign-extended into the 32-bit slot; DINT is the 32-bit integer of v1; REAL is an IEEE 754 binary32 bit pattern in the slot; TIME is the tick count of D133 in the slot. The signal array stays 256 slots of 4 bytes.
3. **No runtime type checking** (D19 item 5 stands): the loader checks the type code is in the list, and the interpreter performs no operand type check; the compiled image is trusted for arithmetic types.
4. **Everything else is v3, explicitly**: LREAL, STRING and WSTRING, DATE/TOD/DT, the bit-string types (BYTE/WORD/DWORD/LWORD), arrays, structures, enumerations and derived types are NOT in v2. A table holding any of them is refused at load under item 1. Unlock for a v3 type ruling: the first application whose data does not fit these five scalar types (a name, an array or a 64-bit value is needed and cannot be split across slots by the compiler).
5. **The type list is frozen for v2 as the opcode budget is**: adding a type opens a new image-format version, not a patch.
**Community baseline (lens 1)**: CODESYS, openPCS and Beremiz support the full IEC 61131-3 elementary types (model knowledge), but their variable storage is byte-addressed, not a fixed 4-byte slot; the slot width, not a preference, is what bounds this list. D55's stated stance is a machine-checked subset, not conformance.
**Long-term account (lens 2)**: the list matches the one-slot storage and the v2 six-item budget; it gives the variable table, the typed-op segment and the debugger a type code now, without freezing a representation for strings or 64-bit values that has not been designed. The rejected full-IEC list would have needed a new storage model and a representation nobody has verified; the rejected no-list option would leave D123 item 3 unenforceable.
**Impact**: no code today. The v2 spec writer (D79 step 2, D123) uses the list for the variable table's type column and the typed-op segment; `docs/contracts/opendiads-bc.md`'s load-rule row, `docs/architecture.md`'s Global-variables row, the runtime README, `source-layout.md` and `status.md` name the five types; the phase-1 plan carries the v3 list as deferred. No header change until the table lands. Rollback: drop the list and restore D123 item 3 to its undefined state.

## D138: At power-up the host loads the boot image (the last image loaded successfully) and starts it; the storage is the port's; D120's no-self-restart covers a stop within a power cycle (2026-12-15)
**Status**: accepted (user-adjudicated one by one, adjudication 12 of 16 of the fourth panel: A). Adds an eighth duty to D125; clarifies D120 item 1's scope against D120 item 6's "until power is cycled".
**Context**: D120 item 1 has the runtime run again only when the host loads an image, and item 6 leaves a host with no way to request a reload stopped "until power is cycled" without saying what a power cycle does. The bare-metal entry, `ports/arm-cm/none/gnu/main.c:23,40`, compiles its image in and runs a fixed `STEEL_PASSES` of two; after power-up a controller built from it would do nothing further. Mainstream controllers start their stored program at power-up: CODESYS's Creating a Boot Application page and the openPCS cold/hot-start pages were read during the fourth panel's community review on 2026-12-15 (search excerpts), and the runtime's own product expectation is the same. D90 (retained variables) and D120 item 5 (a stop record that survives power loss) both defer their non-volatile store to the same unlock: the first port that drives real hardware. The fourth panel's feature-coverage lens and its mainstream-gap lens each flagged the missing power-up rule independently (findings F1/I1 in the summary).
**Ruling**: POWER-UP IS A HELD HOST DUTY, NOT A CORE FEATURE.
1. **At power-up or reset the host loads the boot image and starts it**: the boot image is the last image that loaded successfully (the host keeps that record); the load is the ordinary `odi_vm_load` path with its zeroed signal array and zeroed register block (D87), and the run is the ordinary host loop.
2. **This is a host duty, added to D125**: the host header's comment lists it as duty 8. The core, the runtime API and the image format are unchanged; a boot image is just an image that loaded before.
3. **D120 item 1 is scoped**: it says the runtime does not restart itself after a STOP of one of the four causes of D119 within one power cycle, and reloads only on an explicit host request. A power-up is a new run, not a restart after a stop; whether the host starts it in RUN or holds it stopped is the host's policy (D120 item 2 already puts the policy with the host).
4. **The storage is the port's and is owed with the first port that drives real hardware**, the same unlock as D90 and D120 item 5: where the boot image lives (flash sector, file), how a load writes it, and protection against a torn write while it is being replaced. All three non-volatile items (boot image, retained variables, stop record) are ruled together at that unlock.
5. **One boot image per controller**: the host keeps one record; keeping two images and choosing between them is not ruled now.
**Community baseline (lens 1)**: CODESYS's boot application and openPCS's start modes restart the stored program at power-up (pages read during the panel's community review on 2026-12-15; search excerpts, not the full text). TwinCAT's boot project is model knowledge. Mainstream PLC behaviour is that the controller comes up running its stored application unless configured to stop; the default here is to load and start, with the RUN-or-STOP choice left to the host's policy.
**Long-term account (lens 2)**: the rule answers "what happens after power-up" without touching the core; the storage design it defers joins two already-owed non-volatile items and is designed once, for the first real hardware port. The rejected image-format option would have put a storage concept into the frozen execution contract; the rejected silence would let each port invent its own power-up behaviour.
**Impact**: no core code. The sub-repo's `include/opendiads_host.h` comment gains duty 8 (sub-repo commit and pin bump); `docs/architecture.md`'s "Restart after a stop" row and the runtime README's host-duty row name the eighth duty and the scope of D120 item 1; `docs/plans/rte-phase1/PLAN.md` carries the boot image among the owed non-volatile items; `status.md` names D138. No header change to the contract, no opcode. Rollback: delete duty 8 and restore D120 item 1's unqualified scope.

## D139: The latest value wins for every signal; the host finishes the bus image copy before the snapshot; the core defines no maximum input age (2026-12-15)
**Status**: accepted (user-adjudicated one by one, adjudication 13 of 16 of the fourth panel: A). Generalizes D112 item 4 from events to all signals; adds an ordering duty to the host; records that a maximum input age is not a core concept.
**Context**: A field bus refreshes its process image on its own cycle (PROFINET RT about 1 ms, EtherCAT 100 us-1 ms, Modbus polls 10-100 ms; the fourth panel's bus lens noted these timings and labelled them model knowledge). The runtime's snapshot is taken at tick start on bare metal (D117) or at each task's release on an OS port (D135), and the signal array holds i32 slots (D137). The ledger said what happens to a signal changing twice in one tick only inside an event entry (D112 item 4), and said nothing about the order between a bus write and the snapshot copy, nor about how old an input may be. The fourth panel's bus/peripheral lens raised both (finding J2, 2026-12-15).
**Ruling**: THE CORE KNOWS NO BUS CYCLE. THE LATEST VALUE WINS; THE HOST ORDERS THE COPY; FRESHNESS BELONGS TO THE PROTOCOL LAYER.
1. **Latest value wins for every signal**: a signal written more than once between two snapshot copies shows only its last value (D112 item 4 generalized from events to all signals). A bus faster than the tick or the task's release loses intermediate samples; that is stated, not a defect.
2. **Order is a host duty**: before taking a snapshot (at tick start on bare metal, at each task's release on an OS port, D117/D135), the host finishes copying the process image into the signal array for that tick or release. A snapshot never sees a half-refreshed image, because the copy completes before the snapshot begins. This joins the host's duty list in `opendiads_host.h` (owed with the next host-header edit).
3. **The core defines no maximum input age and no freshness counter**: an input's age equals the protocol layer's own refresh period, and the protocol layer declares that period in its port/persona README. A program that needs to know whether the bus is alive reads a heartbeat or status signal the protocol layer maintains in an ordinary slot; bus-error values and their record kind are the subject of the next adjudication.
4. **No freshness timestamp enters the signal slot**: the slot stays one 4-byte word (D137), and a signal write stays one atomic 32-bit store (D135 item 5 depends on it). A per-slot timestamp would double the signal array and the snapshot and break that assumption.
**Community baseline (lens 1)**: mainstream PLC runtimes refresh the input image at the start of each task, so intermediate changes inside a cycle are invisible (latest value wins); freshness is a protocol-layer or diagnostics concern, not a core one (model knowledge). The scanning semantics here match.
**Long-term account (lens 2)**: the 4-byte slot and the single atomic write survive; freshness stays with the layer that knows its refresh period. The rejected per-slot timestamp would have doubled the array and the snapshot for a question the protocol layer already answers; the rejected heartbeat-slot convention would have spent scarce slots (256 in the array) on a rule the protocol layer can keep itself.
**Impact**: no core code. `docs/architecture.md`'s input rows gain the latest-wins and ordering note; the runtime README's input-consistency rows and `source-layout.md` name it; the phase-1 plan carries the host ordering rule and the protocol-layer refresh declaration as owed (with `opendiads_host.h`'s next edit); `status.md` names D139. No contract change. Rollback: delete items 1-3 and restore D112 item 4's event-only scope.

## D140: A protocol persona reads the live array; one slot is atomic and a multi-slot frame is not; a coherent frame is the application's handshake (2026-12-15)
**Status**: accepted (user-adjudicated one by one, adjudication 14 of 16 of the fourth panel: A). Generalizes D100 item 1 from a paused task to every reader of the live array; registers the output-image commit boundary as owed with a named unlock.
**Context**: `SIG dir=1` writes the live signal array one slot at a time (`src/vm.c:219-223`, first-hand). D100 item 1 accepted that a task paused between two output writes leaves a partial frame; D135 has OS ports run one OS thread per IEC task with OS preemption, and on bare metal a bus persona or an interrupt can read the array at any time, so a reader of outputs can see one slot updated and a related slot not. A slot write is one 32-bit store (D135 item 5 relies on it), so one slot never tears; a value split across two slots or a group of related output slots is not atomic. The ledger said nothing about where a protocol persona reads outputs or who owns frame consistency; the fourth panel's bus/peripheral lens raised it (finding J3, 2026-12-15). Mainstream PLCs copy the whole output image to the I/O layer at the end of a task (model knowledge); this runtime writes outputs live.
**Ruling**: ONE SLOT IS ATOMIC. A FRAME IS NOT. THE PROGRAM HANDSHAKES IF IT NEEDS ONE.
1. **A protocol persona reads the live signal array**; there is no separate output image in the core. Each slot is a single 32-bit store, so a read of one slot yields the old or the new value, never a mix.
2. **A value spread over several slots, or a group of related outputs, is not atomic**: a reader can see one slot updated and another not. This is D100 item 1 (the partial frame) generalized from a paused task to any reader at any time.
3. **A coherent frame is the program's handshake**: a program that needs several output slots seen together writes the payload slots first and a stable/sequence flag slot last (and the reader checks the flag or reads twice); no lock and no core mechanism is added.
4. **An output image with a commit boundary is owed, not built**: a host that wants a coherent frame for a bus persona copies the live array to a second read-only image at a defined commit point (bare metal: tick end; OS ports: a per-task commit point that D135's threads allow). Unlock: the first real bus persona that must send a multi-slot frame. The cost is +1 KiB of RAM and one copy per refresh; it is not paid before it is needed.
5. **No lock enters the core** (D99): the handshake in item 3 lives in the program's slots; the commit copy in item 4 is made by the host (the single copier), never by the core.
**Community baseline (lens 1)**: mainstream PLC runtimes refresh an output image to the I/O at the end of a task and the bus reads that image (model knowledge), so a bus normally sees a whole task frame. This runtime keeps outputs live (D100 already accepted the partial frame); the handshake rule and the owed output image close that gap without a memory cost on the 20 KB target today.
**Long-term account (lens 2)**: the cheap, honest rule lands now; the upgrade path (host output image) is named with a trigger and a 1 KiB price, so the first bus persona that needs a frame gets it without reopening the principle. Rejected: adding a core sequence double-buffer (two more buffers and memory barriers for a problem the program's own flag solves) and copying the whole array every tick unconditionally (1 KiB on a 20 KB target before any bus exists).
**Impact**: no code today. `docs/architecture.md`'s output row and the runtime README's input/output rows name the per-slot atomicity and the handshake rule; `source-layout.md` names the owed output image; the phase-1 plan carries the output image as owed with its unlock; `status.md` names D140. No contract change, no opcode. Rollback: delete items 1-3 and restore D100 item 1's pause-only scope.

## D141: On a bus fault the protocol layer declares what a slot holds and keeps a status slot; a new append-only ring kind `ODI_RING_BUS` records the fault, written by the host (2026-12-15)
**Status**: accepted (user-adjudicated one by one, adjudication 15 of 16 of the fourth panel: A). Adds a fifth duty to the bus face (protocol persona); opens the ring enum for one new kind; leaves D119 item 7's stop-without-fault kind where it is.
**Context**: A slave dropping off a bus, a cable break or a CRC error is ordinary fieldbus life. The ledger ruled nothing about what value an affected input slot holds (zero reads as "temperature is 0" to the program, and D100 item 3 already says zero is a defined value, not a safe one), how the program learns the bus is down, or how an operator sees it: the ring has three kinds only (`PASS_BEGIN` 0x01, `PASS_END` 0x02, `FAULT` 0x03, `include/opendiads_ring.h:22-24`) and its header states the enum is append-only ("so a host reader can ignore kinds it does not know"). Mainstream devices carry substitute values and the controller reports a station failure (the Siemens ET200SP manual, read by the fourth panel's bus lens on 2026-12-15); an EtherCAT slave's SM watchdog drops its outputs itself. The fourth panel's bus/peripheral lens raised the gap (finding J4).
**Ruling**: THE PROTOCOL LAYER DECIDES THE VALUE; IT MUST ALSO MAKE THE FAULT VISIBLE.
1. **What a faulty bus writes into its input slots is the protocol layer's decision**, declared in its README with its reason: hold the last value, zero, or a configured substitute value. There is no single core default, because bus semantics differ (a slave with its own SM watchdog, a device with substitute values, a register poll).
2. **Every bus declares one status/heartbeat signal slot** through which a program can see that the bus is in fault. The slot is an ordinary slot (D137); the protocol layer owns it and declares it in its README.
3. **A new ring kind, `ODI_RING_BUS` (0x04), records a bus fault**: payload `a` = bus/slave identifier, `b` = protocol error code. The enum is append-only (header comment), so a reader that does not know the kind skips it. The HOST (or the protocol persona on its behalf) writes it; the ring's single-writer rule is per source: the scheduler writes pass/fault records, the host writes bus records.
4. **No core mechanism is added**: no new opcode, no new field in the ctx, no new signal semantics. Item 1-3 land with the first real bus persona; the ring macro lands in `opendiads_ring.h` then (sub-repo), not now.
5. **D119 item 7 stays owed**: its kind for a stop without a fault is a different record from `ODI_RING_BUS` and is not decided here.
**Community baseline (lens 1)**: fieldbus devices carry substitute values and the controller reports a station failure (Siemens ET200SP manual, search excerpt read by the panel's bus lens on 2026-12-15); EtherCAT slaves have an SM watchdog that drops outputs on their own (same panel). A protocol-layer-declared substitute plus a status slot matches that shape.
**Long-term account (lens 2)**: the policy sits with the layer that knows the bus's semantics, while the program (status slot) and the operator (ring kind) both get a visible signal. The rejected all-buses "hold last" or "zero" defaults would have imposed one machine-dependent choice on every protocol; D100 item 3 already rejects zero as a universal safe value.
**Impact**: no code today. `docs/architecture.md`'s rules table gains a "bus fault" row; the runtime README, `source-layout.md` and the phase-1 plan name D141; the plan carries the `ODI_RING_BUS` macro and the per-protocol README declarations as owed with the first bus persona; `status.md` names D141. No contract change, no opcode. Rollback: delete the row, the kind and items 1-2.

## D142: After a breakpoint hit and a resume the first step runs without a breakpoint check; the same address can fire again only when pc leaves and returns (2026-12-15)
**Status**: accepted (user-adjudicated one by one, adjudication 16 of 16 of the fourth panel: A). Completes D36 and D111 item 1; changes no breakpoint definition.
**Context**: `src/vm.c:288-297` tests `bp[i] == ctx->pc` BEFORE executing and, on a hit, sets `pause = 1` and returns with `pc` unchanged (`pc` advances only at `:302`). D111 item 1 has a resumed task continue from the step where it stopped, and D95 item 4 has the host clear `pause`. Clearing `pause` therefore leads to the next `odi_vm_step` matching the same breakpoint at the same `pc` again: the task never advances. A breakpoint on instruction 0 is the worst case: `sched.c:20` sets `pc = 0` at every pass start, so the task pauses again on every resume; with D129 (a paused task is never stuck) the controller keeps running and that task never runs again. The fourth panel's correctness lens found this (finding A5, 2026-12-15). Mainstream debuggers resume past the breakpoint (GDB, CODESYS, TwinCAT: model knowledge).
**Ruling**: RESUME EXECUTES AT LEAST ONE STEP BEFORE THE SAME BREAKPOINT CAN FIRE AGAIN.
1. **After a breakpoint hit and a resume, the first `odi_vm_step` executes the instruction at the current `pc` without checking the breakpoint table**; the check resumes on the following step.
2. **The same address can fire again only when `pc` leaves it and returns** (a loop iteration, a new pass starting at instruction 0). A breakpoint on instruction 0 therefore hits once per pass, not on every resume.
3. **Single step follows the same rule**: one `odi_vm_step` from a breakpointed pc executes that instruction and does not re-hit the breakpoint.
4. **The one-step skip needs one flag in the context** (a debug flag bit or a field appended under D38); the `task.c`/debug work chooses which and adds it, together with the D131 accessor set. No opcode, no image change.
5. **D36's breakpoint definition and D111 item 1 stand**: the hit condition is still `pc` equality before execution, and a resume still continues from the stopped step.
**Community baseline (lens 1)**: every interactive debugger continues past the current breakpoint by executing at least one instruction before that breakpoint can fire again (GDB, CODESYS, TwinCAT: model knowledge, not fetched this session). The rule matches that expectation.
**Long-term account (lens 2)**: the standard debugger rule is one flag; the alternative (post-execution hits) would shift what `pc` a hit reports, and a per-slot fired bit would change the frozen breakpoint table. Reversing is removing the flag and restoring the immediate re-hit.
**Impact**: no code today (`vm.c` change owed with `task.c`/debug work): the breakpoint check is skipped for the first step after a resume/step from a hit; `docs/architecture.md`'s Breakpoint row, the runtime README, `source-layout.md` and the phase-1 plan name the rule and the owed flag. No contract change, no opcode. Rollback: delete items 1-3.
## D143: OS ports synchronize shared state through port-provided atomics, barriers and short critical sections; the core never calls the OS (2026-12-15)
**Status**: accepted (user-adjudicated, adjudication 1 of the independent re-review queue: A-prime, after the user asked whether A was mainstream and the option was amended to include short critical sections beside atomic/barrier primitives). Complements D99, D103 and D135; D99 stands (no lock around the signal path beyond a single-word atomic).
**Context**: D135 rules one OS thread per IEC task and OS preemption, relies on a 32-bit signal-slot store being atomic and on a controller-wide stop flag being seen at another thread's next interpreted step, and leaves protection to the port while the core holds no lock. C89 has no threads and no memory model; plain reads and writes of `pause`, `halted`, `err`, force marks, signal slots, task state and ring cursors across threads are undefined behavior, not merely weak visibility. The first option (a per-field atomic load/store/barrier hook for every shared field) matches the port-seam idea but is not the literal shape mainstream RTOSes use; the user asked for a mainstream comparison and chose the amended shape: the port seam supplies both atomic word/barrier primitives and a short critical section, and each field uses the cheaper correct one.
**Ruling**:
1. **The port seam provides two primitives**: (a) atomic word load/store (plus any read-modify-write needed) and a memory barrier; and (b) entry/exit of a SHORT critical section (interrupt mask, spinlock or scheduler lock as the port sees fit). The core stays freestanding C89 and makes no OS call.
2. **Every cross-thread shared field has a declared owner and access rule in one table**, owed with the seam header. Control state (pause, controller-wide stop flag, error/halted latch, host accessors, task accounting) and ring writes take the short critical section by default. A single 32-bit signal slot uses the atomic word primitive: one slot is one atomic load or store (D140). A force check and the guarded write follow the declared rule so a forced slot cannot be overwritten between check and store; the representation is decided with the force ABI.
3. **Bare metal maps the seam to `volatile`/compiler barriers and an interrupt mask (or no-op where single-core discipline makes it correct); an OS port maps it to the OS's native critical section/atomic/interlocked API.** A critical section never spans a pass or a VM step and is never held across an OS wait.
4. **No shared field may be read or written outside the seam on an OS port**, and the core never calls an OS function. D135's thread shape and D99's no-lock signal path stand; this entry specifies the primitive that makes them defined.
5. **Owed**: the seam declaration in the port header (or a new seam header), the per-field table, the bare-metal and Linux mappings, and concurrent stop/pause/force/snapshot tests on an OS-port fixture.
**Community baseline**: mainstream embedded RTOSes expose short critical sections/interrupt masks plus atomic word operations (FreeRTOS critical sections, Zephyr `irq_lock`/`atomic_t`, ThreadX interrupt save/restore, uC/OS-II `OS_ENTER_CRITICAL`; model knowledge, not fetched this session). Per-field custom atomic hooks are a portable-runtime pattern rather than the typical RTOS shape; C11 atomics are common in user-space C but break the pure C89 core. A-prime follows the mainstream RTOS shape while keeping the core OS-free.
**Long-term account**: control state and ring benefit from the short critical section for multi-field consistency; the signal path stays lock-free at single-word granularity; a lock-free or multi-core target changes only the port's mapping, not the core. Rollback: replace the seam mapping with C11 atomics or a per-field hook layer; the core remains OS-free.
**Impact**: no code today. Documents updated: `docs/architecture.md` OS-backed ports section, `docs/contracts/opendiads-bc.md` machine-model row and signal-concurrency prose, `docs/modules/runtime/README.md` rulings table, `docs/modules/runtime/source-layout.md`, and the phase-1 plan's D143 row. No image/opcode change. Implementation is owed with `src/task.c`.
## D144: One shared diagnostic ring; every write and snapshot takes the port's short critical section; the scheduler, host and task threads may write (2026-12-15)
**Status**: accepted (user-adjudicated, adjudication 2 of the independent re-review queue: A). Amends D35's single-writer sentence; works with D143 and makes D141's host-written `ODI_RING_BUS` legal.
**Context**: D35 built the ring as one buffer with one writer between steps, no lock, and non-atomic `head`/`written`/`seq` updates. D141 later added host-written `ODI_RING_BUS`, and D135 gave OS ports one OS thread per IEC task, so the host, scheduler and task threads could all write the same ring at once. The re-review panel found the contradiction in the contract and the code. The user chose the shared-ring option over per-source rings and a dedicated writer.
**Ruling**:
1. **One shared ring per controller, with multiple producers.** The scheduler, the host (bus fault records, D141) and task threads may write. D35's sentence that the ring is written by one scheduler between steps is amended: it is one ring whose writes are serialized.
2. **Every ring write and every snapshot copy takes the port's short critical section (D143).** This covers the record payload and the ring cursor fields (`head`, `written`, `seq`) together, so a reader gets a consistent snapshot and all records share one global order. No caller writes or snapshots outside the seam. Wrap/retention rules remain for the ring-record adjudication.
3. **The critical section is held only for the ring operation** (record copy and cursor update, or snapshot copy). It never spans a pass, a VM step, an OS wait, a host callback, or another module's code. A port may not make the ring critical section a task-wide lock.
4. **Bare metal maps the critical section to an interrupt mask (or a declared no-op where single-core discipline makes it safe); an OS port maps it to its native short critical section.** The core still makes no OS call.
5. **Owed with `src/task.c`/the defect batch**: route ring writes (including the host bus path) and snapshots through the seam, and add a concurrent multi-writer/reader test on an OS-port fixture. No record layout or opcode change.
**Community baseline**: small single-core embedded log/trace rings commonly use one shared buffer with a short critical section; high-rate multi-core systems split per-producer/per-core rings (model knowledge, not fetched this session). The chosen shape fits the single-core target (D82) and D143.
**Long-term account**: one ring gives total order and lowest RAM now; if multi-core or high-rate trace makes contention real, split per core/producer later without changing the record format. Rollback: revert to single-scheduler-only writes and remove host ring writes (D141 would need revisiting), or split rings per source.
**Impact**: no code today. Documents updated: `docs/architecture.md` ring-threading gap and OS-port sync section, `docs/contracts/opendiads-bc.md` signal-concurrency sentence and machine-model row, runtime README, `source-layout.md`, and the phase-1 plan's D144 row. D141 stays as ruled; D35's single-writer sentence is amended by this entry.
## D145: Controller-wide control state lives in one host-owned control block pointed to by each program context; host accessors stay core functions (2026-12-15)
**Status**: accepted (user-adjudicated, adjudication 3 of the independent re-review queue: B). Appends to D38's policy; works with D118, D130, D131, D135 and D143.
**Context**: The rulings require host-owned force marks, a controller-wide stop request/flag and stop cause, a dropped-write count, and host task queries (D118, D130, D131, D135). None of them fits in the frozen `odi_vm_ctx` today, which holds only per-program pointers and execution state. Repeating controller-wide pointers in every program context (each program has its own ctx, D122) would duplicate shared state; passing a pointer through every step call would clutter the hot path and every task thread. The user chose one separate control block referenced from each context.
**Ruling**:
1. **One host-owned control block holds the controller-wide control state**: the force-mark storage (one mark per signal), the force dropped-write count, the controller-wide stop request/flag and stop cause, and any later controller-wide control field. Per-program execution state stays in the program's `odi_vm_ctx`.
2. **Each `odi_vm_ctx` gets one appended pointer to that control block** (the layout table and bindings are updated with the pointer-width layout under D136). Every program context of one controller points to the same control block. The pointer is appended, not inserted; D38's append-only rule stands.
3. **The host allocates, zero-initialises and owns the control block and the force-mark storage before load**, sets the pointer, and keeps them alive for the controller's lifetime. The core neither allocates nor frees them and never calls back into the host (D131). The exact struct name, fields and layout are owed with the header change.
4. **The control block carries its own size/version field** so controller-wide fields can later grow without changing the context pointer; the exact version/size handshake is decided with the ABI-version adjudication.
5. **Every cross-thread field in the control block follows D143**: its owner and access rule appears in the one field table; control state and counters take the short critical section, and the force check/write rule prevents a forced slot from being overwritten between check and store.
6. **The D131 host accessors remain core functions** (count, period, priority, instruction count, pause state, releases, etc.); they read core/task state and are not fields in the control block. The host still never parses the image and the core never calls back into the host.
7. **Owed with the header change/`src/task.c`**: the control-block struct, the host initialization/ownership contract, the field/access table, the layout table and binding update, and tests for force drop/count, stop cause/flag and the accessor set.
**Community baseline**: PLC runtimes and RTOS device interfaces commonly keep controller-wide run control and status in one shared control/status block or handle, while per-program contexts hold execution state (model knowledge, not fetched this session). The per-program context stays lean and shared state is not duplicated.
**Long-term account**: controller-wide additions (audit fields, stop detail, tick or bus status when shared) grow the control block rather than every program context; the block's own size/version field allows that without a context layout change per field. Rollback: move the fields directly into `odi_vm_ctx` (option A of the adjudication) or pass the block per call (option C).
**Impact**: no code today. Documents updated: `docs/architecture.md` context/control-block row and OS-port sync section, `docs/contracts/opendiads-bc.md` machine-model rows, runtime README, `source-layout.md`, and the phase-1 plan's D145 row. No image or opcode change.
## D146: OS-port priority mapping is lossless -- one distinct OS priority per task in IEC priority then task-table order; a port that cannot represent the image rejects it at load (2026-12-15)
**Status**: accepted (user-adjudicated, adjudication 4 of the independent re-review queue: A). Amends D135 item 3 (the collapse allowance); D92 and D115 stand.
**Context**: D135 item 3 maps IEC priority 0 (highest) to the OS's highest thread priority and gives equal IEC priorities distinct OS priorities ordered by the task table, but allowed a "collapse" when an OS had fewer priority levels than the 0-48 range. An OS may have far fewer usable levels than tasks (after reserved idle/system/timer levels), and some require a unique priority per task. Collapsing two IEC priorities onto one OS level lets the OS interleave them in arbitrary order, destroys the D115 order, and makes the same image schedule differently on two ports. The user chose the lossless option: reject rather than collapse.
**Ruling**:
1. **Every task in a loaded image gets its own distinct OS priority.** Mapping is strictly order-preserving: a higher IEC priority (smaller number) maps to a higher OS priority, and tasks with the same IEC priority map in task-table order. No two tasks share an OS priority. No same-level dispatcher or tie-break is added to the core.
2. **Each OS port declares its usable priority levels** (the set available after the OS's reserved system/idle/timer levels), the reserved levels, and the IEC-to-OS mapping rule. A port whose OS requires unique task priorities is supported by construction.
3. **The loader rejects an image the port cannot represent exactly** -- when the task count exceeds usable levels, or any collision/order change would be needed -- with a dedicated load error code (assigned with the error-zone adjudication). It never clamps, merges or silently reorders. The same image may therefore load on one port and be rejected on another; that port-capacity difference is documented, not a runtime surprise.
4. **Bare metal is unchanged** (priority 0-48, task-table order, D92/D115).
5. **Owed with `src/task.c`/v2 task table**: the usable-level declarations for the planned OS ports, the port mapping rule, the loader rule and error code, and tests for order-preserving mapping and the rejection case.
**Community baseline**: FreeRTOS configures its priority count (`configMAX_PRIORITIES`), ThreadX has a configurable default, and uC/OS-II requires unique priorities; PLC runtimes map configured task priorities onto OS levels and either validate/reject or document degradation rather than merging priorities invisibly (model knowledge, not fetched this session). Lossless validation matches the stricter embedded practice.
**Long-term account**: exact ordering across shapes is preserved and the port adapter stays thin; an explicit documented degraded mode for tiny OSes can be added later as its own ruling if a real target demands it. Rollback: restore D135 item 3's collapse allowance and add the in-level dispatcher.
**Impact**: no code today. Documents updated: `docs/architecture.md` OS-backed priority row and note, `docs/contracts/opendiads-bc.md` machine-model row, runtime README, `source-layout.md`, and the phase-1 plan's D146 row. No image/opcode change; a new load rule and error code are owed with v2.
## D147: At a slice end, ready equal-priority tasks rotate in cyclic task-table order; peers no longer starve each other into a false stuck (amends D115 item 5, D132's switch condition and D146's peer rule) (2026-12-15)
**Status**: accepted (user-adjudicated, adjudication 5 of the independent re-review queue: A). Amends D115 item 5, D132's slice-end switch condition and D146's rule for peers of equal IEC priority; D92, D116 and D129 stand.
**Context**: D115 item 5 orders equal-priority tasks by the task table, and D132 looked at a slice end only for a ready task of strictly higher priority. If equal-priority task A has a pass that spans ticks, task B never gets selected; after ten releases with no instruction executed, D116 classifies B as stuck and stops the controller -- a schedule starvation misdiagnosed as a hung program. The user chose round-robin rotation among equal-priority peers at slice boundaries. On OS ports, D146 gave every task a distinct OS priority ordered by the task table; two equal IEC priorities therefore also need a turn rule, or the same false-stuck happens there.
**Ruling**:
1. **At every slice end the scheduler considers ready tasks of equal priority too.** If no higher-priority task is ready, it selects the next ready task of the current priority in cyclic task-table order after the running task (wrapping to the first); if no other equal-priority task is ready, the running task continues. Task-table order still decides who runs first when the scheduler picks among unserved peers (D115 item 5 stands for initial and cyclic order).
2. **Rotation happens only at slice boundaries** (the same decision points as higher-priority preemption, at a step boundary under D93/D132), never mid-slice. Pass state is preserved across slices, so a pass may span ticks as D84/D117 already allow.
3. **OS ports apply the same turn rule to peers of one IEC priority.** Tasks of different IEC priorities keep D146's lossless strict order and never share an OS level. Tasks of the same IEC priority are peers and the port must give each a turn in cyclic task-table order (for example one OS level with the OS's time slicing, or cycling the OS priority inside the peer group); the mechanism is port-owned and owed with the port code.
4. **Stuck means real no progress (D116/D129):** a ready task delayed by a higher-priority task remains counted as starved per D116, not stopped; equal-priority peers now rotate, so a peer that still executes no instruction across ten of its own releases is genuinely stuck. Paused-task accounting (D129) is unchanged.
5. **Owed with `src/task.c`/ports**: the slice-end peer selection, the per-port peer-rotation mechanism, and tests for two equal-priority tasks with a spanning pass (no false stuck), cyclic order, and a genuine no-progress stuck case.
**Community baseline**: RTOSes commonly offer time slicing/round-robin among equal-priority ready tasks (FreeRTOS `configUSE_TIME_SLICING`, Zephyr time slicing, ThreadX round-robin; model knowledge, not fetched this session); the mainstream rule is higher priority preempts, equal priority rotates.
**Long-term account**: one rule across bare metal and OS ports removes a cross-shape divergence and prevents a liveness failure from looking like a program fault. Rollback: restore the strictly-higher-priority switch and add the D116 exemption for never-dispatched peers instead.
**Impact**: no code today. Documents updated: `docs/architecture.md` OS-backed priority row/note, equal-priority and preemption rows, tick diagram note and owed list; `docs/contracts/opendiads-bc.md` priority row; runtime README; `source-layout.md`; and the phase-1 plan's D147 row. No image/opcode change.
## D148: A stop/join deadline hands a non-stopping task thread to the port's outer watchdog/safe state; normal zero fill runs only after every thread has joined (2026-12-15)
**Status**: accepted (user-adjudicated, adjudication 6 of the independent re-review queue: A). Complements D110, D114, D119, D130 and D135.
**Context**: On an OS port a controller stop sets one stop flag; each task thread observes it at its next interpreted step, the host joins every thread, and then the normal zero fill runs (D110, D119, D130, D135). A native function block has no time bound by decision (D114), so a block that never returns keeps its task thread from ever reaching the next step; the join never completes and the zero fill never happens. The port may also raise the thread's priority around a native block (D135 item 10), which can starve other threads. Zeroing signals while an unjoined thread may still write them is a race, not a safe state. The user chose a bounded join deadline that hands off to an outer watchdog/safe state rather than killing threads or silently trying to zero.
**Ruling**:
1. **The stop path has a bounded join deadline.** The host waits for every task thread to observe the stop flag and leave execution up to that deadline. The deadline value and who sets it are port/host policy, declared with the port.
2. **Normal zero fill runs only after every thread has joined and stopped writing** (unforced signals zero, forced signals hold, D110/D130). The host never zero-fills while an unjoined thread can still write a signal.
3. **If the deadline expires, the controller stays stopped and the port's outer watchdog / safe-state action takes over**: cut outputs to the declared safe state or reset the controller at the port/hardware layer; record the join timeout with the task and cause; never restart automatically (D120). On a simulation/desktop port without a hardware watchdog, the timeout is recorded and the controller remains stopped; it must not claim outputs are safe.
4. **No thread is killed or suspended mid-code by the runtime.** A thread that does not return stays isolated by the outer safe-state action; C-state corruption is not treated as recoverable by the core.
5. **Priority boosting around a native block (D135 item 10) must not obstruct the deadline/watchdog path.** The outer watchdog/stop-join timer lives outside the task-thread priority domain; a port that cannot provide that separation may not claim hardware readiness for OS ports that link native blocks.
6. **Owed with the first real hardware port**: the outer watchdog/safe-state port contract, the join-deadline record fields (with the ring-record adjudication), and a test on an OS-port fixture that injects a non-returning native block and checks the timeout handoff and no concurrent zero fill. The outer watchdog remains required before an OS port drives real hardware outputs.
**Community baseline**: industrial controllers use an independent hardware watchdog or safety relay to de-energise outputs when software stops responding; RTOS practice avoids killing threads mid-C-code because of leaked locks and corrupted state (model knowledge, not fetched this session). The ruling splits normal software stop from the independent fail-safe layer.
**Long-term account**: normal stops stay deterministic and clean; a hung native block is contained by an independent safety layer instead of corrupting the stop path. Rollback: restore the unbounded join with D114's outer-watchdog debt only (unsafe for real outputs), or bar native blocks on OS ports (the rejected option B).
**Impact**: no code today. Documents updated: `docs/architecture.md` OS-backed stop/native rows and outer-watchdog open item, `docs/contracts/opendiads-bc.md` stop row, runtime README, `source-layout.md`, and the phase-1 plan's D148 row. No image or opcode change.
## D149: The core task layer owns all per-task counters; ports and hosts trigger release events and read counts through D131 core accessors; the host keeps tick scheduling and late-tick counts (2026-12-15)
**Status**: accepted (user-adjudicated, adjudication 7 of the independent re-review queue: A). Complements D84, D108, D109, D116, D121, D129, D131 and D135.
**Context**: The runtime counts many things per task: its own releases, releases skipped while busy, releases missed while paused, the stuck progress window, and per-pass instruction counts. On bare metal the host runs a tick loop and can count; on an OS port each task has its own timer/dispatcher thread and there is no host tick loop for tasks. D131 says the host queries the core for task data and released-task information, but that wording assumed the bare-metal host tick. Splitting counts between core, host and ports would create two books whose numbers drift; the user chose the core as the single owner of task counters, with ports/hosts only triggering release events.
**Ruling**:
1. **The core task layer (`src/task.c`) owns every per-task counter**: own releases, busy-skipped releases, pause-skipped releases, stuck/no-progress window, overrun/starvation counters and per-pass instruction count/dispatch mark. These are the single source of truth on every execution shape.
2. **Hosts and ports report releases to the core** through a core entry point (bare-metal host at tick pacing; an OS port's per-task timer/dispatcher at each task release). The core updates readiness and counters; it never calls an OS or host function (D76, D103, D143).
3. **The host keeps tick scheduling and late-tick/skipped-tick counts** (D109) as host-owned data; those are not per-task counters and do not move into the core.
4. **D131 accessors stay core functions** and now read the core-owned counters and task data (task count, period, priority, pause state, releases, busy skips, pause skips, instruction count, stuck state). The host never parses the image and the core never calls back. Accessors read under the D143 port seam; a grouped snapshot, if provided, is consistent within one short critical section; exact function names/layout are owed with the header.
5. **Counters and release updates follow the D143 field/owner table** (timers/task threads and host queries can run concurrently on an OS port).
6. **Owed with `src/task.c`/the control block**: counter fields, the release entry point, the D131 accessor functions, seam protection, and tests for cross-shape count consistency plus concurrent query/release on an OS-port fixture.
**Community baseline**: PLC task managers commonly hold task state, cycle/overrun counts and diagnostic counters centrally and expose a uniform status interface; an OS port does not publish a private counter dialect (model knowledge, not fetched this session).
**Long-term account**: one book gives identical diagnostics on bare metal and all OS ports, and a new port only supplies release timing and thread switching. Rollback: return to per-shape accounting (option B) or split safety counters from scheduling counters (option C).
**Impact**: no code today. Documents updated: `docs/architecture.md` task-counter paragraph and rules row, `docs/contracts/opendiads-bc.md` machine-model row, runtime README, `source-layout.md`, and the phase-1 plan's D149 row. No image or opcode change.
## D150: An event-triggered task reads the next input-image boundary snapshot after the change that raised its event; bare metal and OS ports use the same boundary (2026-12-15)
**Status**: accepted (user-adjudicated, adjudication 8 of the independent re-review queue: A). Amends D107/D112's tick wording into an explicit input-image boundary and aligns D135 item 6 for event tasks; D93, D117 and D139 stand.
**Context**: D107/D112 say an event makes a task ready and carries no data, and that a signal change that raised an event is not in the snapshot the task reads in that tick -- it is seen in the next tick's snapshot. D135 gives each OS task its own snapshot at release; if an OS event task copies the live array at wake after the change, it sees the triggering change in the same release while bare metal waits a snapshot. The user chose one boundary rule for both shapes. Online research (2026-12-15) found that CODESYS's Task object defines an Event task as starting on the rising edge of a Boolean global variable (and notes a rising edge can be missed if the scheduler sampling rate is too low), the CODESYS External Event Task page says the external message content is irrelevant to the trigger, and TwinCAT's Task tab documents a Separate input update/Pre-ticks that refresh inputs before the task starts execution (URLs in the Sources). No official source found states that an event task deliberately reads the previous tick's snapshot; mainstream task models tie input refresh to a task boundary. D150 chooses the stricter next-boundary rule so bare metal, OS ports and the simulator behave identically.
**Ruling**:
1. **An input-image boundary is a host-published snapshot point**: the host finishes its input/bus-image update (D139), takes the snapshot, and publishes the boundary. On bare metal the tick boundary is that point; an OS port provides the same logical boundary through its host/port mechanism.
2. **An event raised between boundaries is latched to the next boundary after the change that raised it.** The triggering change is not visible in the already-published snapshot; it appears in the next boundary's snapshot. The event-triggered task is released at that next boundary and reads that boundary's snapshot. This preserves D107/D112's "next tick snapshot" rule on bare metal and defines it for OS ports.
3. **OS-port per-task snapshots (D135) come from the boundary snapshot**: an event-triggered task is not released with an arbitrary live-array copy at wake; its release waits for the next input-image boundary and copies that boundary's snapshot. Cyclic OS tasks keep their per-task release snapshot rule (D135).
4. **Events carry no data (D112); events arriving while a task is ready, running or paused are counted and discarded (D107, D111); priority orders ready tasks (D107).** D150 changes only which snapshot an event-triggered release reads.
5. **Owed with `src/task.c`/ports**: the input-image boundary event-release path, and tests showing the triggering change is absent from the previous boundary snapshot, present in the next boundary snapshot, and identical across bare-metal and OS-port fixtures.
**Sources**:
- Repo: `.agents/memorys/decisions.md:3886` (D107 event ready), `:3963` (D112 no data; next snapshot), `:4361` (D139 bus copy before snapshot), `:4305` (D135 per-task snapshot), `docs/contracts/opendiads-bc.md:71-80` (signal concurrency), `docs/architecture.md` event/ready rows.
- Online, verified 2026-12-15: CODESYS Object: Task, https://content.helpme-codesys.com/en/CODESYS%20Development%20System/_cds_f_reference_task.html (Event type starts on rising edge of Boolean global variable; rising edge can be missed if scheduler sampling is too low); CODESYS External Event Task, https://content.helpme-codesys.com/en/CODESYS%20Control/_rtsl_extension_external_event_task.html (message content irrelevant to trigger); TwinCAT 3 Task tab, https://infosys.beckhoff.com/content/1033/tc3_system/5210416139.html (Separate input update / Pre-ticks refresh inputs before task execution).
**Community baseline**: mainstream PLC task models refresh/latch inputs at a task boundary and start an event task on the event edge; exact snapshot latency for event tasks is configuration/vendor dependent and not documented as a one-tick delay. D150 adopts a deterministic cross-shape boundary rule (stricter than the minimum vendor behavior) and records that difference honestly.
**Long-term account**: one boundary semantics keeps programs portable across bare metal, OS ports and the simulator and preserves scan-sampling determinism; an ultra-low-latency immediate-sampling mode, if ever needed, would be a separate explicit ruling.
**Impact**: no code today. Documents updated: `docs/architecture.md` OS-backed input-snapshot/event rows and owed list, `docs/contracts/opendiads-bc.md` signal-concurrency prose and machine-model row, runtime README, `source-layout.md`, and the phase-1 plan's D150 row. No image or opcode change.
## D151: One controller-wide tick count lives in the host-owned control block; the host/port tick authority advances it and every task and program reads the same value (amends D133 item 1) (2026-12-15)
**Status**: accepted (user-adjudicated, adjudication 9 of the independent re-review queue: B). Amends D133 item 1 (the tick field appended to `odi_vm_ctx`); D122, D143, D145 and D149 stand.
**Context**: D133 item 1 put the scheduler's tick count in each `odi_vm_ctx`'s tail. D122 gives each program its own context, so a task calling three programs would hold three copies; no rule said who increments all copies, and on an OS port per-task OS timers could give different tasks different time bases, making TIME values passed between tasks disagree. The user chose one controller-wide tick count in the host-owned control block (D145).
**Ruling**:
1. **There is one controller-wide tick count, stored in the host-owned control block (D145).** Every task and every program reads the same count. No `odi_vm_ctx` carries a tick field; D133 item 1's "appended to `odi_vm_ctx`" is amended to the control block, and the context layout/bindings do not gain a tick field.
2. **A single host/port tick authority advances it.** On bare metal the host's tick pacing (D109) advances it once per tick; on an OS port the host/port supplies one tick authority; per-task OS timers/dispatchers only release their task and are not separate time bases (D135). The tick length is a whole number of microseconds kept with the task table/port declaration (D133 item 2).
3. **The count is read and advanced through the D143 port seam** (atomic word/barrier or short critical section) so OS task threads and the tick authority see a consistent value.
4. **TIMER (TON/TOF) and future program-visible elapsed time derive from this controller count plus the tick length**; timer instances keep their own per-program start/elapsed state, not a copy of the time base. The TIME conversion remains a v2 spec item (D133).
5. **Owed with the control block/`src/task.c`/v2**: the tick field in the control block, the tick-authority increment interface, the seam mapping, and timer tests across multiple programs of one task and across tasks. No image or opcode change.
**Sources**:
- Repo: `.agents/memorys/decisions.md` D133 item 1 (tick field in ctx; amends D18), D122 (each program has its own ctx), D145 (control block), D149 (core task counters), D143 (port seam), `docs/architecture.md` `What a timer's time is`, `docs/contracts/opendiads-bc.md` time/context rows.
- Online, verified 2026-12-15: Beckhoff TwinCAT 3 Task tab, https://infosys.beckhoff.com/content/1033/tc3_system/5210416139.html — task cycle time is defined in ticks depending on the set TwinCAT Base Time (cycle ticks * base time), a controller-wide base time; CODESYS Object: Task, https://content.helpme-codesys.com/en/CODESYS%20Development%20System/_cds_f_reference_task.html — task cycle intervals use IEC 61131-3 TIME format; no official source found that stores a separate clock/count per program.
**Community baseline**: mainstream PLC runtimes expose a runtime-wide base time/system tick and express task cycles as multiples of it (TwinCAT Base Time verified online; CODESYS TIME intervals verified), rather than per-program clocks. D151 follows that shared-time-base shape and adds one explicit count in the control block.
**Long-term account**: one controller time base keeps TIME values comparable across tasks/programs, debugging and future bus timestamps consistent, and avoids replicating fields across program contexts. Rollback: per-task tick counts (option A) or per-program ctx copies with a sweep (option C).
**Impact**: no code today. Documents updated: `docs/architecture.md` time row and control-block note, `docs/contracts/opendiads-bc.md` time row, runtime README, `source-layout.md`, and the phase-1 plan's D151 row. No image/opcode change.
## D152: OS ports use per-task I/O semantics -- each task snapshots inputs at its release and writes live outputs; no default controller-wide frame (2026-12-15)
**Status**: accepted (user-adjudicated, adjudication 10 of the independent re-review queue: A). Complements D93, D117, D135, D139 and D140; D93/D117's bare-metal per-tick snapshot stands.
**Context**: On bare metal all tasks share the tick-start input snapshot (D93/D117). Under D135 an OS port copies one input snapshot per task at its release, so tasks released at different instants can see different bus samples; outputs are written live and a multi-slot frame is not atomic (D140). D135's per-task snapshots and D140's per-task commit points cannot produce a default controller-wide input/output frame. Online research (2026-12-15) found CODESYS ties I/O updates to the bus cycle task / task period with configurable variable update modes, and TwinCAT exchanges task inputs/outputs cyclically through explicit task-to-task data areas kept consistent by critical sections or explicit exchange; mainstream task-based PLCs do not give every OS thread a single implicit controller-wide frame. The user chose explicit per-task I/O semantics for OS ports.
**Ruling**:
1. **OS ports use per-task I/O semantics**: each task release copies the inputs current at that release (D135, after the host's bus copy per D139) and writes its outputs to the live array; outputs commit per task, not to a default controller-wide output frame.
2. **There is no default controller-wide input frame or output frame across OS tasks.** Tasks released at different times may see different bus samples; tasks may be in different passes; the host/port does not add a global tick barrier or a collect-all-outputs commit point.
3. **Cross-task and bus coherence is the application's handshake (D140)**: a program writes payload slots then a stable/sequence flag last; a protocol persona reads the live array or waits on the flag. A deployment that needs a controller-wide frame adds an explicit synchronization signal/handshake or a future explicit sync-group mode; it is not implicit.
4. **Bare metal is unchanged**: one input snapshot per tick shared by all tasks (D93/D117) and live outputs with the D140 handshake.
5. **The cross-shape difference is documented, not hidden**: an OS-port program that assumes all tasks see the same tick's input must add an explicit handshake/sync; bare-metal programs already behave that way. D139's host bus-copy-before-snapshot order stands per task release.
6. **Owed with `src/task.c`/ports**: per-task snapshot/release implementation, the explicit documentation warning, and tests showing OS tasks may observe different input ages while a handshake delivers a coherent application frame.
**Sources**:
- Repo: `.agents/memorys/decisions.md:4305` (D135 per-task snapshot), `:4361` (D139 bus copy before snapshot), `:4372` (D140 slot atomic/frame handshake/output image owed), `docs/contracts/opendiads-bc.md:71-84` (signal concurrency), `docs/architecture.md` OS-backed table and What a running task reads/writes rows.
- Online, verified 2026-12-15: CODESYS Bus cycle task, https://content.helpme-codesys.com/en/CODESYS%20Development%20System/_cds_buscycle_task.html (I/O update tied to the bus cycle task; Always update variables modes); TwinCAT Task tab, https://infosys.beckhoff.com/content/1033/tc3_system/5210416139.html (separate input update/Pre-ticks at task start); TwinCAT System Manager task data exchange search result: task inputs/outputs cyclically exchanged between tasks through data areas with consistency maintained by critical sections/explicit exchange.
**Community baseline**: mainstream PLCs use task-level I/O update boundaries and explicit task-to-task data exchange or handshakes, not an automatic global frame across every task thread (online findings above). D152 follows that task-level shape.
**Long-term account**: no global barrier keeps OS ports simple and low-latency; coherent controller frames are opt-in through handshake/sync. If a future bus persona or application class requires a controller-wide frame, add an explicit sync-group/frame mode as its own ruling rather than changing the default.
**Impact**: no code today. Documents updated: `docs/architecture.md` OS-backed I/O frame note and owed list, `docs/contracts/opendiads-bc.md` signal-concurrency prose and machine-model row, runtime README, `source-layout.md`, and the phase-1 plan's D152 row. No image or opcode change.
## D153: The host runs a fixed I/O order each cycle and at a stop -- bus input copy, force overlay, snapshot, tasks, output send; stop quiesces bus input/eject first, then joins, then zero/hold and one final write (2026-12-15)
**Status**: accepted (user-adjudicated, adjudication 11 of the independent re-review queue: A). Complements D37, D118, D125, D130, D139, D140, D141, D148 and D152.
**Context**: Several rulings touched the bus/force/stop path without ordering them: D139 copies the bus image before the snapshot, D37/D118 say a force wins over physical input and program writes, D130 says a stop zeroes unforced signals and holds forced ones, and D141 lets the host write a bus-fault ring record. Nothing said which comes first, and nothing stopped the bus input copier/output egress after a controller stop, so a bus thread could overwrite a zeroed input or retransmit a pre-stop output frame. Online research (2026-12-15) confirms mainstream PLC force behavior: input forces overwrite the actual value before user code; output forces overwrite the calculated value at the end of the cycle (Beckhoff TwinCAT Command Force values); at STOP, forced outputs keep their forcing value and outputs are adjusted for forcing before being written to physical outputs (Schneider Controller States and Output Behavior). The user chose a fixed host-owned order.
**Ruling**:
1. **Per-cycle order, host-owned**: (a) the host finishes copying the bus/protocol input image into the signal array (D139, latest value wins); (b) the host applies the host-owned force marks and forced values over the input slots (force wins over bus/physical input, D37/D118); (c) the host takes the input snapshot and publishes the input-image boundary (D150); (d) tasks run and write live outputs; (e) bus egress proceeds under D140/D152 (single-slot atomic, coherent frame via handshake or explicit sync). No protocol persona copies inputs over the forced slots after step (b).
2. **Stop order, host-owned**: (a) the host quiesces the bus input copier and output egress first -- finish or abort in-flight copy/send, and forbid further input-slot writes and normal output frames; (b) stop/join all task threads per D148; (c) zero every unforced signal and hold every forced signal (D130), and the port output layer writes/holds that final state once; (d) after that only status/fault records are allowed (e.g., D141's bus-fault record); no normal bus egress and no input-slot write may occur while stopped or reloading.
3. **Who does what**: the host owns these ordering duties (D125); a port/protocol persona must expose a quiesce point for its input copy and output egress and must honor it; the core never calls the bus or OS.
4. **Forced outputs across the stop** keep the forced value (D130) and are part of the final write/hold; stopped unforced outputs stay zero; zero remains a defined value, not a proven safe one (D100).
5. **Owed with `opendiads_host.h`/first real bus persona**: add these orderings to the host duty list, define the persona quiesce hooks, and test (i) a forced input is not overwritten by a later bus copy, (ii) after a stop no bus input write or normal output frame occurs and the final output write reflects unforced-zero/forced-hold, (iii) bus-fault status records still work.
**Sources**:
- Repo: `.agents/memorys/decisions.md` D37/D118 (force wins; host-owned marks), D130 (stop zero/hold), D125 (host duties), D139 (`:4361`, bus copy before snapshot), D140 (`:4372`, handshake/output image), D141 (`:4387`, host bus-fault record), D148 (stop/join deadline), `include/opendiads_host.h` eight duties, `docs/contracts/opendiads-bc.md` signal-concurrency prose, `docs/architecture.md` bus/stop rows.
- Online, verified 2026-12-15: Beckhoff TwinCAT 3 Command Force values, https://infosys.beckhoff.com/content/1033/tc3_plc_intro/2531616395.html (input force before user code; output force at end of cycle; variable may be temporarily overwritten during code); Schneider Electric Controller States and Output Behavior, https://product-help.schneider-electric.com/Machine%20Expert/V2.1/en/m262prg/m262prg/D-SE-0002679.html (Update I/O while in stop; forced outputs keep forcing value in STOPPED; outputs adjusted for forcing before writing physical outputs).
**Community baseline**: mainstream PLCs apply force values in the input path before user code and in the output path before physical write, hold forced outputs in stop, and make stop I/O update behavior explicit (online sources above). D153 fixes that order on the host and closes the post-stop bus-write/egress hole.
**Long-term account**: a single ordered host pipeline keeps force/snapshot/stop semantics testable and prevents protocol personas from racing the stop path; personas only expose quiesce hooks. Rollback: no practical rollback without reopening D130/D37 or delegating ordering to each persona (rejected option C).
**Impact**: no code today. Documents updated: `docs/architecture.md` bus/stop ordering paragraph and owed list, `docs/contracts/opendiads-bc.md` signal-concurrency prose and machine-model row, runtime README, `source-layout.md`, and the phase-1 plan's D153 row. No image or opcode change.
## D154: The standard multi-slot frame handshake is an odd/even sequence slot (seqlock) ordered through the D143 port seam; single writer per frame, reader double-checks and retries (2026-12-15)
**Status**: accepted (user-adjudicated, adjudication 12 of the independent re-review queue: A). Completes D140's handshake sentence; uses D143's atomic/barrier and short-critical-section primitives.
**Context**: D140 says a 32-bit signal slot is atomic but a multi-slot frame is not, and leaves coherence to a program handshake flag written last. A boolean flag can be left stale, be reordered before the payload by compiler/CPU, or suffer ABA when the writer produces two frames between a reader's checks. Online research (2026-12-15) found the standard seqlock pattern (LWN lockless patterns; seqlock design notes): the writer makes a sequence counter odd before writing data and even after; the reader reads the counter, copies the data, re-reads the counter, and accepts only if both reads are equal and even, with explicit ordering barriers. Fieldbus cyclic handshakes (TwinCAT Cyclic Channel Interface; Mitsubishi FL-net handshake example) use toggle/ack bits for strict lock-step exchange, which blocks the writer on a slow reader and does not keep latest-value semantics. The user chose the sequence-counter handshake as the standard.
**Ruling**:
1. **A coherent multi-slot frame carries one 32-bit sequence slot (seqlock) beside its payload slots.** The writer is unique per frame; if several producers can write one frame they serialize among themselves through the D143 short critical section. The frame's sequence slot counts sequence updates of that frame.
2. **Writer rule**: increment the sequence slot to an ODD value before writing payload slots, write every payload slot, then increment it to an EVEN value after all payload stores. The odd/even transitions and every payload store are ordered by the D143 port seam (atomic word/barrier or short critical section); a plain store order that the compiler or CPU may reorder is not allowed.
3. **Reader rule**: read the sequence slot and require an EVEN value; copy the payload slots; re-read the sequence slot and accept only if it is EVEN and equal to the first read. Otherwise discard the copy and retry within a declared retry/timeout budget; a persona must define what it does on exhaustion (skip frame, hold last good, or report). The writer never waits for readers (latest value; no ack required by default).
4. **ABA bound**: the 32-bit sequence wraps after 2^32 sequence increments; an ABA false accept requires exactly 2^32 increments between the reader's two sequence reads. That bound is documented with the protocol; a frame that cannot tolerate it may use two sequence slots for a 64-bit counter under the same rules. Wrap comparison is equality of two reads within the same reader pass, not ordering across passes.
5. **Strict lock-step handshake (toggle/ack, option B) is not the default**; a future bus persona that requires it asks for a separate mode. The host output-image service (option C) stays the owed D140 item, triggered by the first real bus persona that needs a multi-slot frame; it does not replace this default program handshake.
6. **Owed with the first multi-slot persona/library**: a documented frame layout/template (a later helper function block may wrap it), tests for writer-in-progress, two consecutive frames (ABA/wrap boundary), reader retry/timeout, and persona quiesce interaction (D153).
**Sources**:
- Repo: `.agents/memorys/decisions.md:4372` (D140 slot atomic/frame not; handshake/output image), D143 (port atomic/barrier and short critical section), D139/D152 (I/O semantics), D153 (stop/bus order), `docs/contracts/opendiads-bc.md` signal concurrency and output frame prose, `docs/architecture.md` What a running task writes.
- Online, verified 2026-12-15: LWN *Lockless patterns: relaxed access and partial memory barriers*, https://lwn.net/Articles/846700 (sequence counter protocol; writer odd-even; reader double-read; ordering needed on both sides); seqlock design references (sequence even stable / odd in progress); Beckhoff TwinCAT Cyclic Channel Interface, https://infosys.beckhoff.com/content/1033/tcnci/471326475.html (cyclic handshake sequence); Mitsubishi FL-net handshake search result (handshake bit/ack for data larger than 32 bits). Option B is verified as a real fieldbus pattern, but it is lock-step and not chosen as default.
**Community baseline**: seqlock/sequence counters are the standard lock-free pattern for one writer, many readers, latest value; cyclic fieldbus handshake bits are common where strict acknowledgement is required. D154 adopts the non-blocking sequence counter for program frames and keeps toggle/ack as an explicit per-bus mode if needed.
**Long-term account**: one standard sequence handshake gives coherent multi-slot frames without locks in the signal path and without relying on compiler ordering; a helper function block can hide the template later. Rollback: use toggle/ack (option B) or a host output image (option C) for a specific bus, as separate rulings.
**Impact**: no code today. Documents updated: `docs/architecture.md` multi-slot handshake paragraph and owed list, `docs/contracts/opendiads-bc.md` signal-concurrency prose and machine-model row, runtime README, `source-layout.md`, and the phase-1 plan's D154 row. No image or opcode change.
## D155: Each bus persona declares its status/heartbeat slot layout; one central bus manifest allocates the slots with load-time checks, and the persona README declares refresh period/stale rule (2026-12-15)
**Status**: accepted (user-adjudicated, adjudication 13 of the independent re-review queue: A). Completes D141's status slot and D139's protocol-declared refresh period.
**Context**: D141 keeps one status/heartbeat slot per bus and lets the protocol layer declare fault slot values, but a multi-drop bus faults per slave, one slot cannot name the failed slave, signal slots are scarce (256 at 8-bit indices, D137), and nothing owns slot allocation or staleness (D139 leaves max input age to the protocol without a persona README). Online research (2026-12-15) found mainstream fieldbus practice exposes both an aggregate bus status and per-node diagnostics: Beckhoff DeviceNet gives each node one diagnostic input byte, CANopen gives each node a node-state input variable, EtherCAT reports a per-slave WorkingCounter, PROFIBUS has per-slave standard diagnostics, and TwinCAT's GetFBusStatus reports aggregate bus status. The user chose a persona-declared layout with a central slot manifest.
**Ruling**:
1. **Each bus persona declares its status layout** in its README/manifest: at least one bus status/heartbeat word per bus (a 32-bit heartbeat counter plus bus running/fault state bits), and optionally per-slave/group status words (a bitmap, an enum or an error code per declared group/slave). The persona states each word's meaning and bit encoding. The host/protocol layer writes these status slots; the program only reads them. Detailed per-slave fault records remain the host-written `ODI_RING_BUS` (D141).
2. **The heartbeat increments on each successful refresh** (u32 wrap allowed; consumers detect change, not absolute ordering). The persona README declares the refresh period, heartbeat encoding, stale threshold/condition and the fault/substitute input values (D139/D141); the core still defines no maximum input age.
3. **One central bus/device manifest allocates all bus status slot indices**. The loader checks that status slots are unique, do not overlap other status slots or other declared variables, stay within `signal_count`, and have a consistent writer/direction declaration; an image with a conflicting or out-of-range status slot is rejected at load (its own load rule/error code with v2). No persona allocates an index implicitly.
4. **Slot budget is explicit**: a persona that would need more slots than the declared budget/256 limit must group slaves into bitmap words or be rejected/moved to a different version; the manifest states the slot count per bus.
5. **Owed with the v2 bus/device manifest and first real persona**: manifest schema, slot-allocation/loader rules and error codes, each persona's bit encoding and refresh/stale declaration, and tests for duplicate/overlap/out-of-range status slots, heartbeat wrap/change, stale threshold, fault value/substitute and ring record.
**Sources**:
- Repo: `.agents/memorys/decisions.md:4387` (D141 status/heartbeat slot, protocol fault values, host `ODI_RING_BUS`), `:4361` (D139 no core max age, protocol declares refresh period), `:4334` (D137 8-bit indices/256 slots/4-byte slot), `docs/contracts/opendiads-bc.md:230-238` (v2 load rules), `docs/architecture.md` bus fault row.
- Online, verified 2026-12-15: Beckhoff BK52x0/LC5200 DeviceNet, https://infosys.beckhoff.com/content/1033/tcsystemmanager/1089901067.html (diagnostic input byte per DeviceNet node); Beckhoff FC510x CANopen Box Diagnosis, https://infosys.beckhoff.com/content/1033/tcsystemmanager/1088678923.html (node-state input variable per CANopen node); Beckhoff GetFBusStatus, https://infosys.beckhoff.com/content/1033/tcplclibsystembc/12260621067.html (aggregate fieldbus status); EtherCAT/PROFIBUS search results (per-slave WorkingCounter/diagnostic telegram).
**Community baseline**: mainstream fieldbus diagnostics expose aggregate bus health plus per-node/per-slave diagnostics, either mapped into process input data or read through a diagnostic interface (online sources above). D155 maps the aggregate heartbeat/status and optional per-slave/group words into explicit slots, with detailed faults in the ring.
**Long-term account**: declared layouts plus a central manifest scale from small single-slave buses to multi-slave networks without silently burning slots or colliding; the core keeps no max-age policy and stays protocol-neutral. Rollback: one aggregate word per bus only (option B) or one slot per slave (option C).
**Impact**: no code today. Documents updated: `docs/architecture.md` bus fault row and owed list, `docs/contracts/opendiads-bc.md` machine-model row, runtime README, `source-layout.md`, and the phase-1 plan's D155 row. No image or opcode change.
## D156: The diagnostic ring record becomes a fixed-length versioned v2 record (about 32 bytes) with a wide sequence, task id, tick index, kind, error domain and two payload words; overwrite-oldest, newest-window snapshots (2026-12-15)
**Status**: accepted (user-adjudicated, adjudication 14 of the independent re-review queue: A). Completes D141/D144's ring record and retention items and D119's missing record fields.
**Context**: The current ring record is 16 bytes with seq/kind/a/b (seq is u32 with 0 meaning unwritten, wraps to 0 after 2^32 writes and discards post-wrap records). It has no task id, no tick index, no error-domain distinction between VM fault codes and bus protocol error codes, cannot carry all fields D141 needs, and its snapshot starts at the oldest record so a small `max` hides the newest fault; `dropped` counts total writes past capacity, not per-window loss. Online research (2026-12-15) found embedded/kernel trace ring buffers commonly use overwrite-oldest to keep the newest failure, and MCAP (the planned export format, D50) records carry sequence/timestamp/channel/schema; the user chose a fixed, versioned wider record and overwrite-oldest.
**Ruling**:
1. **Ring record v2 is fixed-length and versioned** (target 32 bytes; exact byte layout fixed with the ring v2 header/spec). Required fields: a 64-bit monotonic sequence (never zero-reserved; practical no wrap), task id, tick index, record kind, error-domain/status byte, and two 32-bit kind-specific payload words. All existing kinds (PASS_BEGIN/PASS_END/FAULT, D141 `ODI_RING_BUS` 0x04 and D119's stop-without-fault kind) map onto these fields; VM fault and bus error codes are distinguished by the error-domain field. Exact per-kind field meanings are documented with the record spec.
2. **Retention is overwrite-oldest**: when the ring is full, the oldest record is overwritten; the newest records survive. The ring keeps an overwrite-loss counter for records lost by overwrite; a reader uses the 64-bit sequence to detect gaps between snapshots and keeps its own last-processed sequence.
3. **Snapshot returns the NEWEST window in chronological order** up to `max` records (not the oldest), and reports how many older stored records were truncated because `max` was smaller than the stored window, in addition to the overwrite-loss count. `dropped` semantics are defined by these two counts, not by total writes past capacity.
4. **Memory budget is explicit**: 32-byte records mean capacity × 32 bytes (double the old 16-byte record); the host/config states the chosen capacity and the resulting RAM cost.
5. **All readers and exporters migrate together**: Rust diag reader/FFI, `.odiag` decoder and any stored logs gain a v2 record version; old 16-byte records are rejected or explicitly version-migrated, never silently decoded as v2. MCAP export maps these fields to its message sequence/timestamp/channel/schema.
6. **Owed with the ring/header work**: ring v2 byte layout and version constant/header, overwrite-oldest write path, newest-window snapshot with truncation/overwrite counts, 64-bit sequence, per-kind field mapping, reader/FFI/log migration, and tests for task/tick fields, wrap/seq, overwrite oldest, newest-window truncation and gap detection.
**Sources**:
- Repo: `3rdparty/OpenDIADS-RTE/include/opendiads_ring.h:22-38` (16-byte record, seq 0 reserved), `src/ring.c:49-64,81-95` (write/seq wrap/snapshot oldest/max truncation/dropped), `.agents/memorys/decisions.md` D141 (bus record a/b = bus/slave+error code), D119 (stop record kind owed), D144 (shared ring/short critical section), D50 (MCAP export), `docs/architecture.md` ring rows.
- Online, verified 2026-12-15: MCAP specification, https://mcap.dev/spec (records carry sequence, timestamp, channel/schema; append-only sequence of records); Linux/kernel trace ring buffer references (AsahiLinux Linux kernel trace ring_buffer.c and search results) and embedded trace/robot-log references confirm overwrite-oldest ring buffers keep the latest data; diagnostics/logging often count lost records when overwriting.
**Community baseline**: compact embedded diagnostic rings typically use fixed-size records and overwrite-oldest; file/interchange logging formats such as MCAP carry explicit sequence/time/channel fields and are mapped at export. D156 picks fixed 32-byte versioned records in the ring and leaves schema variability to the MCAP export layer.
**Long-term account**: fixed v2 records keep parsing/FFI simple and storage predictable on small targets; later new kinds use the kind + error-domain + two payload words or a v3 record layout with a version check; MCAP export remains the extensible interchange format. Rollback: variable-length TLV records (option B) or side tables (option C).
**Impact**: no code today. Documents updated: `docs/architecture.md` diagnostic-ring record row and owed list, `docs/contracts/opendiads-bc.md` ring row, runtime README, `source-layout.md`, and the phase-1 plan's D156 row. No image or opcode change; record layout/version is an ABI/mirror update with the ring work.
## D157: Every exported ABI struct starts with u32 struct_size + u32 abi_version; every entry API validates them and applies prefix compatibility; the frozen context layout is bumped once (2026-12-15)
**Status**: accepted (user-adjudicated, adjudication 15 of the independent re-review queue: A). Amends D38's frozen context layout and D136's size table by a deliberate ABI version bump; D145's control block uses the same header.
**Context**: D38 allows appending fields to exported structs, and D136 freezes `odi_vm_ctx` at 40 bytes (32-bit) / 56 bytes (64-bit), but the struct has no size/version field and `ODI_BC_VERSION` versions only the image file. A new library writing an appended tail field into an old caller's smaller allocation overflows memory; an old library handed a newer larger struct misreads it. Online research (2026-12-15) confirms the classic C ABI handshake: a leading `struct_size` field (often with a version) set by the caller, checked at every entry point; the new library treats fields beyond an old size as absent, and an old library refuses an unknown larger size. A plain version number is weaker because it cannot detect a caller whose buffer is smaller than the layout expects. The user chose the leading header on every exported struct.
**Ruling**:
1. **Every exported ABI struct starts with a fixed header at offsets 0 and 4: `u32 struct_size` and `u32 abi_version`.** This applies to `odi_vm_ctx`, the D145 control block, and any later public struct passed across the host/core/FFI boundary. The caller initializes both fields (struct_size = sizeof its struct, abi_version = header constant) before passing the struct. A zero/missing/unknown value is rejected, never treated as defaults.
2. **Every entry API that accepts an exported struct checks the header before accessing fields**: reject a version it does not know; reject size below the minimum or above the maximum it knows; for a known older size, interpret only the prefix and treat missing appended optional fields as absent/defaults; if a required field is missing, reject with an explicit ABI error (dedicated error code). An old library rejects an unknown larger size rather than reading an unknown tail.
3. **The frozen context layout is bumped once now**: adding the 8-byte header at offset 0 shifts the existing fields and changes the per-width sizes from 40 to 48 bytes (32-bit; signal@36, code@40, code_len@44) and from 56 to 64 bytes (64-bit; signal@40, code@48, code_len@56). D136's tables, `abi_frozen`, Rust bindings and C compile-time size/offset asserts are regenerated to the new header; future fields append after the header and existing tail under the same check rules.
4. **Appending an optional field does not require a new API symbol**; the library can accept older sizes and use defaults for absent optional fields. A required new field or changed existing layout raises `abi_version` and is rejected by older libraries; cross-width FFI remains out of scope (D136).
5. **The control block's own size/version field promised by D145 is this same standard header** (struct_size/abi_version at offsets 0/4), not a private variant.
6. **Owed with the header change/`src/task.c`**: define the header macros/error code, update every public struct and entry API check, regenerate bindings and layout assert tests for both pointer widths, and add mismatch tests (zero header, too-small size, unknown version, larger unknown size, old-size prefix compatibility).
**Sources**:
- Repo: `.agents/memorys/decisions.md` D38 (append-only; reorder/removal needs minted decision + version bump), D136 (layout frozen per width; 40/56 bytes; C-side asserts claimed), `3rdparty/OpenDIADS-RTE/include/opendiads_bc.h:11-12,127-139` (ctx fields, no header), `crates/opendiads-rte-sys/src/bindings.rs` (64-bit layout asserts), D145 (control block own size/version field); `docs/modules/runtime/source-layout.md` section 2, contract/architecture context-layout rows.
- Online, verified 2026-12-15: Stack Overflow *How does sizeof(struct) help provide ABI compatibility?*, https://stackoverflow.com/questions/25947997/how-does-sizeofstruct-help-provide-abi-compatibility (leading size field initialized by caller; new library ignores fields beyond old size; old library can reject newer larger size; size detects caller buffer smaller than layout, plain version does not); LiteRT/OS ABI guideline search results (uint32_t struct_size or version as first field; new members appended only; existing members never change type).
**Community baseline**: mainstream extensible C ABIs (OS/Win32-style versioned structs, LiteRT C API, many open-source C libraries) place a `struct_size` (and often version) first, require caller initialization, and validate at entry; append-only tail fields remain compatible under an older size. D157 adopts that standard pattern.
**Long-term account**: one header makes every future field append safe across host/library/FFI skew and gives a clear rejection path instead of silent memory corruption; the one-time context layout bump (48/64 bytes) is cheaper now than after task.c and bindings multiply. Rollback: pass size/version as explicit API parameters (option B) or use a library version check only (option C, not safe for size).
**Impact**: no code today. Documents updated: `docs/architecture.md` context-layout row and owed list, `docs/contracts/opendiads-bc.md` context-layout/journal row, runtime README, `source-layout.md`, and the phase-1 plan's D157 row. No image or opcode change; the context ABI layout/version bump and binding regeneration are owed with the header change.
## D158: Image-format v2 load rules get dedicated categorized 8-bit error-code zones; existing v1/runtime codes are never renumbered (2026-12-15)
**Status**: accepted (user-adjudicated, adjudication 16 of the independent re-review queue: A). Extends D47/D124's error table; keeps the existing 0x80-0x89 load and 0xA1-0xAF runtime codes unchanged.
**Context**: The current error table uses 0x80-0x89 for v1 load/header errors (free 0x8A-0x8F: six codes) and 0xA1-0xA4 for runtime faults. The v2 task/variable-table load rules (D79/D108/D113/D123/D137) require one error code per rule: program segment exists, task core exists, no signal written from two cores, event task priority present, bound larger than quantum, variable name unique, one signal index per variable, supported type, plus D146 lossless OS priority capacity and D155 bus status-slot conflicts. Sharing one code per rule class would lose the per-rule error detail the rulings promise; renumbering existing codes would break headers/bindings/logs. Online research (2026-12-15) on API error-code practice and POSIX/Linux errno ranges shows stable numeric spaces with separate categories/ranges and reserved future slots; existing numbers are appended, not reused. The user chose categorized 8-bit zones.
**Ruling**:
1. **Existing codes stay byte-for-byte unchanged**: 0x80-0x89 v1 load/header, 0xA1-0xAF runtime faults (0xA5-0xAF spare runtime). 0x8A-0x8F remain v1-load spare, not reused for v2.
2. **Dedicated v2/load/API zones are declared now in the contract table**:
   - 0x90-0x9F: v2 task-table load errors (one code per task-table rule: program segment exists, core exists, no cross-core signal write, event priority present, bound larger than quantum, lossless OS priority mapping capacity D146, and spare slots);
   - 0xB0-0xBF: variable-table / bus-manifest load errors (variable name unique, index-to-one-variable, supported type D137, bus status-slot duplicate/overlap/out-of-range/direction D155, spare);
   - 0xC0-0xCF: exported-ABI / host-API header errors (struct_size/abi_version validation D157, host misuse);
   - 0xD0-0xEF: reserved for future load/configuration categories; 0xF0-0xFF: reserved for future system/port errors.
   Each rule uses its own explicit identifier in the header and contract table; no shared generic LOAD_V2 code substitutes for per-rule codes.
3. **No overlap**: the contract table is the single source; the header derives the identifiers and static checks ensure zones do not overlap; bindings/readers treat unknown codes within a zone as that zone's unknown/forward-compatible code, not as a different zone.
4. **Error codes remain one byte (`odi_u8`) in the current ABI**; widening to a structured 16-bit code is a separate future ruling if the zones exhaust, not done silently.
5. **Owed with the v2 spec/header**: fill each rule's identifier in its zone, add the per-zone table and forward-compatible unknown-code handling, update bindings/contract tests, and add negative tests for every new load rule (task table, variable/bus manifest, ABI header).
**Sources**:
- Repo: `docs/contracts/opendiads-bc.md:208-223` (current 0x80-0x89/0xA1-0xA4 table), `:230-238` (v2 owed rules one error code each), `.agents/memorys/decisions.md` D79/D108/D113/D123/D137 (task/variable rules), D146 (lossless priority rejection), D155 (status slot conflicts), D157 (ABI checks), D47/D124 (error table authority).
- Online, verified 2026-12-15: API error-code practices (distinct stable codes, ranges/namespaces, reserved future codes; WSO2/API error-handling guides and Gamblehub API error-code guide search results); Linux errno range references (https://man7.org/linux/man-pages/man3/errno.3.html, https://new.chromium.org/chromium-os/developer-library/reference/linux-constants/errnos) show stable numeric error spaces with categories/reserved regions rather than recycling numbers.
**Community baseline**: maintained C/OS/API error spaces keep old numeric values fixed, assign new codes per rule in dedicated ranges, and reserve ranges for future categories (online references above). D158 applies that to the one-byte error enum without renumbering.
**Long-term account**: categorized zones give each v2 rule a precise code and leave spare room without breaking existing readers/logs; if 8-bit space is eventually exhausted, a structured wider code is its own ABI-bump decision. Rollback: generic code + detail selector (option C) or widened 16-bit code (option B).
**Impact**: no code today. Documents updated: `docs/contracts/opendiads-bc.md` error table/zone prose, `docs/architecture.md` owed list, runtime README, `source-layout.md`, and the phase-1 plan's D158 row. No image/opcode change; headers/bindings/v2 rules update owed.
## D159: A code segment is limited to 65535 instructions (262140 code bytes); the loader rejects larger segments and overflowing header arithmetic; pc u16 and jump targets stay (2026-12-15)
**Status**: accepted (user-adjudicated, adjudication 17 of the independent re-review queue: A). Amends D29/loader rule for the 16-bit pc; uses one of D158's spare v1 load error codes; D136/D157 layout unchanged (pc stays u16).
**Context**: `odi_vm_ctx.pc` and jump targets are 16-bit (0..65535 instructions), but `code_len` is 32-bit and the loader accepted any 4-multiple segment with no instruction-count cap. An image above 65536 instructions loaded and `pc = (u16)(pc+1)` wrapped from 65535 to 0, defeating the range check; `ODI_BC_HDR_LEN + seg_len` could also overflow u32 before checksum walking. Online research (2026-12-15) shows PLC program capacities at the 64K instruction-word level (Do-more H2 ladder capacity 65,536 instruction words, bounded by program memory); generic VM practice aligns pointer width with code-size limits and rejects oversized code at load. The user chose to cap the segment rather than widen pc/jump encoding now.
**Ruling**:
1. **Maximum code segment is 65535 instructions (65535 × 4 = 262140 code bytes).** The loader rejects any image whose segment instruction count exceeds 65535 (or whose total/header arithmetic overflows) with a dedicated v1 load error code from the D158 spare zone 0x8A-0x8F (identifier assigned with the header, e.g., LOAD_SIZE); the exact code table update is owed.
2. **`pc` stays `odi_u16` and jump targets stay 16-bit**; the existing jump-target load rule (`target < code_len/4`) plus this instruction cap make every reachable pc representable. The increment path must compute the next pc without wrapping (out-of-range next fetch fault/halt behavior per existing contract); load the cap check before any checksum walk.
3. **Boundary behavior**: up to 65535 instructions loads; the last executable instruction index is inside the valid range and must not wrap; 65536 instructions is rejected. Add loader negative/positive tests for 65535/65536 instructions and for `header + seg_len` overflow.
4. **Do not silently truncate or clamp**; no partial image executes. A future program needing more than 65535 instructions requires a new image/instruction/pointer version (widening pc/jump or segmentation) as its own ruling, not a change here.
5. **Owed with loader/header/contract tests**: cap rule, error code identifier in 0x8A-0x8F, overflow-safe arithmetic before checksum, pc-increment non-wrap, tests at both boundaries and overflow.
**Sources**:
- Repo: `3rdparty/OpenDIADS-RTE/include/opendiads_bc.h:129,138` (`u16 pc`, `u32 code_len`), `include/opendiads_bc.h:92-93` (JMP/JZ target 16-bit), `src/vm.c:76-81` (loader length checks, `ODI_BC_HDR_LEN + seg_len`), `src/vm.c:283,302` (range check and `(odi_u16)(pc+1)` wrap), `docs/contracts/opendiads-bc.md:42-43` (code_len rule, no cap), D158 spare v1 load zone 0x8A-0x8F.
- Online, verified 2026-12-15: PLC program-capacity references (Do-more H2 specifications/Industrial Monitor Direct search result: 65,536 instruction words ladder capacity, code-block count up to memory limit; PLC memory estimation guide); generic VM/bytecode search results (pc width must match code length limit; validate code length at load; avoid wrapping instruction pointer).
**Community baseline**: PLC controllers commonly publish program capacity around 64K instruction words (Do-more H2 65,536 instruction words verified in search results); matching the 16-bit pc limit to a 65535-instruction cap is consistent with that scale. Exact internal VM implementations are vendor-private (model knowledge beyond capacity figures).
**Long-term account**: a hard, tested load limit removes the wrap/oversize exploit and keeps the 4-byte instruction format and context layout stable now; if a real program needs more, a v2 instruction/pointer version can widen pc/jump targets or add segments without breaking shipped 16-bit images. Rollback: widen pc/jump targets (option B) or segment tables (option C).
**Impact**: no code today. Documents updated: `docs/contracts/opendiads-bc.md` code_len rule/prose, `docs/architecture.md` row/open item, runtime README, `source-layout.md`, and the phase-1 plan's D159 row. No image version/opcode change.
## D160: Image format v2 adds a read-only 32-bit constant table and a load-constant-by-index instruction; wide DINT/TIME literals go through it, v1 stays i16-limited (2026-12-15)
**Status**: accepted (user-adjudicated, adjudication 18 of the independent re-review queue: A). Extends the v2 image/opcode work; keeps fixed 4-byte instructions and D159's 16-bit pc/jump model.
**Context**: `LOAD`/`CMP` immediates are i16 and the ST v1 subset rejects literals outside -32768..32767, yet the contract's T#5s -> 5_000_000 example and D137's 4-byte DINT/TIME slots need 32-bit constants. Online research (2026-12-15) found PLC language references treat whole-number literals as 32-bit DINT by default (Rusty PLC search fragment) and generic bytecode designs commonly keep fixed-size instructions by loading wide constants from a constant table/pool by index; 8-byte immediate instructions break the fixed instruction/pc model, while arithmetic synthesis burns registers/code. The user chose the v2 constant table.
**Ruling**:
1. **Image format v2 carries a read-only 32-bit constant table** (constant pool) in a defined section/segment with length, offset, alignment and entry count; entries hold exact 32-bit patterns usable as DINT, TIME tick values, and future REAL bit patterns. The loader validates the table bounds/alignment/index references; malformed/overflow/out-of-range constants use a dedicated load error code from a D158 v2 zone.
2. **The VM gains a load-constant-by-index instruction** (`LOADK r, idx` using a 16-bit index into the table; exact opcode assignment is owed with the v2 opcode spec) and a register-operand compare path (or equivalent) so a wide literal can be compared without an i16 immediate. Every instruction stays 4 bytes; pc and jump targets stay 16-bit and D159's cap is unchanged.
3. **The compiler emits constants beyond the i16 immediate range through the pool**: the literal value goes into the constant table (reused/deduplicated as the compiler chooses) and the code references its index; DINT/TIME examples such as T#5s -> 5_000_000 now have a legal encoding. Constants fitting i16 may continue using the immediate form.
4. **v1 remains unchanged and i16-limited**: `docs/contracts/st-subset-v1.md`'s compile error for wider literals stands until the v2 compiler/image ships; no hidden v1 opcode/format change.
5. **Owed with the v2 format/spec**: constant-table layout/offset/alignment fields, `LOADK` and register-compare opcode numbers (D30 family segment), loader rules/error codes, assembler/disassembler support, compiler constant-pool emission, FFI/binding updates and tests for boundary constants (min/max i32, i16 boundaries, TIME 5_000_000, REAL bit pattern, bad index/truncated pool).
**Sources**:
- Repo: `3rdparty/OpenDIADS-RTE/include/opendiads_bc.h:88-91` (i16 LOAD/CMP immediates), `docs/contracts/st-subset-v1.md:60-61,175` (i16 literal rule), `docs/contracts/opendiads-bc.md:118-120,137-140` (`T#5s -> 5_000_000`, i16 encoding), `.agents/memorys/decisions.md` D137 (v2 DINT/REAL/TIME 4-byte slots), D19/v2 constant-table item, D159 (fixed code cap/pc), D158 (v2 error zones).
- Online, verified 2026-12-15: Rusty PLC language reference search fragment (whole-number literal defaults to 32-bit DINT; larger becomes LINT); IEC 61131-3 DINT/TIME type ranges; bytecode design references (constant pool/table indexing to load wide constants while keeping fixed instruction size).
**Community baseline**: PLC compilers accept full 32-bit DINT literals; bytecode VMs typically load wide constants from a constant pool rather than widening every instruction (search/verified fragments above; vendor internal encodings are not public, model knowledge beyond that). D160 follows that shape inside the v2 image.
**Long-term account**: a constant table preserves the fixed 4-byte instruction model and 16-bit pc/jump limits while giving exact 32-bit constants for DINT/TIME and later REAL; repeated wide constants are compact. Rollback: 8-byte long-immediate instructions (option B) or compiler-side arithmetic synthesis (option C).
**Impact**: no code today. Documents updated: `docs/contracts/opendiads-bc.md` constant-table/constant row, `docs/architecture.md` owed list and opcode/format note, runtime README, `source-layout.md`, and the phase-1 plan's D160 row. No v1 image/opcode change; v2 format/opcode additions and loader/compiler work owed.
## D161: TIME is IEC signed 32-bit milliseconds (±24.8 days); v2 also admits 64-bit LTIME nanoseconds (two adjacent 4-byte slots/8-byte type), amending D137's single-slot five-type list (2026-12-15)
**Status**: accepted (user-adjudicated, adjudication 19 of the independent re-review queue: A-prime, after the user asked whether milliseconds were enough for high-precision/high-speed control and the option was amended to add LTIME to v2). Amends D137's type list/slot rule; clarifies D133 conversion; D134/D151 microsecond tick length stands.
**Context**: D137 gives v2 five scalar types each in one 4-byte slot, including TIME; D133 leaves TIME conversion to v2; D134/D151 make the scheduler tick length a declared whole-microsecond platform tick. IEC 61131-3 TIME is a signed 32-bit millisecond count (±24.8 days), while high-resolution control uses 64-bit LTIME nanoseconds (±292 years). Online research (2026-12-15) verified this split (IronPLC/Beckhoff TIME/LTIME pages and search snippets: TIME 32-bit signed ms, range ±24.8 days, out-of-range literal is a compile error; LTIME 64-bit ns). A 32-bit microsecond TIME would have only ±35.8 minutes range; the user challenged that milliseconds cannot express sub-millisecond presets and chose to keep standard TIME ms and bring 64-bit LTIME into v2 now.
**Ruling**:
1. **TIME is the IEC signed 32-bit millisecond value in its 4-byte slot**: range −2^31..2^31−1 ms (about ±24.8 days); `T#5s` is `5000` (the old `5_000_000` microsecond example is superseded); an out-of-range TIME literal is a compile error, never truncated; TIME arithmetic wraps as signed 32-bit two's complement like DINT.
2. **LTIME is added to the v2 type list as the signed 64-bit nanosecond type** (about ±292 years), amending D137: v2 types are BOOL, INT, DINT, REAL, TIME (each one 4-byte slot) plus LTIME occupying **two adjacent 4-byte slots / an 8-byte typed variable**. The variable table marks the type with its type code; the loader validates that the LTIME pair is in range and does not overlap another variable or status slot (D158 error zone); exact base-index alignment, byte order and slot-reserve rules are fixed in the v2 spec. No LREAL/STRING/etc. are added; those stay v3.
3. **LTIME constants** use two adjacent 32-bit entries in the v2 constant table (D160) or an explicitly defined 64-bit entry; the v2 spec fixes alignment/order and loader checks. A `LOADK`/companion load path handles the two words (or a defined 64-bit load); exact opcode encoding is owed with the v2 opcode spec.
4. **Tick length stays the declared whole-microsecond platform tick (D134, D151)**; tasks may run on microsecond-level ticks. For TIME timers, compare preset `ms × 1000 µs` against `elapsed_ticks × tick_us` using overflow-safe arithmetic; fire at the first tick where elapsed >= preset (never early; if tick_us > preset, fire on the first tick; resolution is at most one tick). For LTIME timers/elapsed, convert via `ticks × tick_us × 1000 ns` with overflow-safe/wider arithmetic under the same not-early rule. Converting elapsed ticks back to TIME uses millisecond truncation and is documented; no wall clock enters the core.
5. **Owed with v2 spec/compiler/debugger/bindings**: type codes and 2-slot LTIME layout, variable/slot loader checks, 64-bit constant encoding, LTIME opcodes/arithmetic/conversions, timer conversion helpers, and tests for TIME/LTIME min/max, T#5s=5000, overflow/wrap, sub-ms preset vs tick rounding/no early fire, two-slot overlap rejection.
**Sources**:
- Repo: `.agents/memorys/decisions.md` D137 (five types/one 4-byte slot each), D133 (timer time ticks/TIME conversion v2), D134/D151 (declared microsecond tick length/unique controller tick count), D160 (v2 constant table), D26 (signed 32-bit wrap baseline), `docs/contracts/opendiads-bc.md:115-121,157` (old µs/T#5s example to be superseded), `docs/modules/hal/iec-type-system-design.md:92,117,171` (donor TIME S32 ms/LTIME S64 ns note).
- Online, verified 2026-12-15: IronPLC TIME/LTIME reference (https://ironplc.com/reference/language/data-types/elementary/ltime.html; TIME range ±24.8 days, out-of-range literal error P2039, LTIME 64-bit nanoseconds); Beckhoff TwinCAT TIME/LTIME (https://infosys.beckhoff.com/content/1033/tc3_plc_intro/12189021579.html); search snippets confirming IEC TIME 32-bit signed ms and LTIME 64-bit ns.
**Community baseline**: IEC 61131-3 and mainstream PLCs store TIME as signed 32-bit milliseconds (±24.8 days) and provide LTIME as 64-bit nanoseconds for high-resolution timing (online verification above). High-speed control uses microsecond task periods plus LTIME/tick counters, not a 32-bit microsecond TIME (whose range is only ±35.8 minutes).
**Long-term account**: keeping standard TIME ms preserves IEC/cross-PLC compatibility and the 4-byte slot; adding LTIME 64-bit ns in v2 gives high-speed control a standard type now, while tick length at microseconds supports fast task periods. Rollback: defer LTIME to v3 and use DINT/tick counters (option A), or 32-bit microsecond TIME (option B, range too small), or a non-standard 64-bit TIME (option C).
**Impact**: no code today. Documents updated: `docs/contracts/opendiads-bc.md` time semantics/type rows, `docs/architecture.md` types/global-variable rows and owed list, runtime README, `source-layout.md`, and the phase-1 plan's D161 row. No image/opcode change; v2 type/slot/opcode/constant/compiler work owed.
## D162: v2 REAL is IEEE 754 binary32 in the existing 4-byte slot/32-bit register with explicit typed opcodes; IEEE arithmetic/NaN/Inf/compare rules and IEC 60559 conversions (2026-12-15)
**Status**: accepted (user-adjudicated, adjudication 20 of the independent re-review queue: A). Completes D137's REAL slot; uses D160 constant bits and D158 runtime error zone; no runtime type tags (D137 stands).
**Context**: D137 puts REAL in a 4-byte v2 slot but defines no arithmetic, NaN/Inf/div-by-zero, comparison, or conversion rules and leaves where REAL lives open (the old contract note mentioned banked/tagged registers). Online research (2026-12-15) verified IEC 61131-3 REAL/LREAL follow IEC 60559 (IEEE 754): REAL is 32-bit single precision (~±3.4e38, ~7 digits); float-to-integer conversion rounds per IEC 60559 nearest-even; explicit conversions are recommended and implicit float-to-int should not be relied on (plccode.ai structured-text conversion; IEC 60559 references). The user chose standard IEEE 754 binary32 semantics in the existing slots/registers with explicit typed opcodes.
**Ruling**:
1. **A REAL value is the IEEE 754 binary32 bit pattern stored in one 4-byte signal/variable slot or one existing 32-bit register**; no separate bank or runtime type tag is added (D137 stands: no runtime type checking). The compiler emits explicit typed opcodes; the loader/v2 spec checks operands as far as the format allows; the variable table type tells compiler/debugger how to display the bits.
2. **REAL arithmetic** (`+`, `-`, `*`, `/`) uses IEEE 754 binary32 round-to-nearest-even, with IEEE NaN/Infinity propagation; division by zero and invalid operations produce the IEEE result (±Inf/quiet NaN), not an automatic controller stop. REAL comparisons follow IEEE 754 ordered/unordered rules (ordered comparisons with NaN are false; `<>`/not-equal is true for NaN).
3. **Conversions are explicit typed instructions**: INT/DINT/BOOL→REAL is exact when representable, otherwise nearest-even; REAL→INT/DINT rounds per IEC 60559 nearest-even, and NaN or an out-of-range result raises a dedicated v2 runtime error code (allocated in the D158 runtime spare zone 0xA5-0xAF, e.g., REAL_RANGE; exact identifier with header) without silently truncating or wrapping.
4. **No implicit float/integer coercion in the VM**: a program must use the conversion opcodes; the compiler may never reinterpret a REAL bit pattern as an integer operation or vice versa without an explicit typed opcode/conversion.
5. **C89 implementation path**: the core remains freestanding C89; binary32 operations are provided by a platform/port float facility or a small built-in soft-float implementation (chosen/owed with v2), with NaN/Inf/rounding behavior matching IEEE 754; no platform-specific FPU assumption leaks into the contract. REAL constants use the D160 32-bit constant-table bit pattern.
6. **Owed with v2 spec/compiler/header**: typed REAL/compare/conversion opcode definitions and family-segment assignment (D30), exact conversion error code in 0xA5-0xAF, soft-float/platform path, debugger display, tests for rounding/NaN/Inf/div-zero/compare/conversions/out-of-range conversion and constant bits.
**Sources**:
- Repo: `.agents/memorys/decisions.md` D137 (REAL 4-byte slot/no runtime type checking), D19 and `docs/contracts/opendiads-bc.md:66-69` (old banked/tagged register note), D160 (constant table bit patterns), D158 (runtime error zone 0xA1-0xAF), D161 (64-bit type pattern), D26 (integer wrap/div-zero baseline).
- Online, verified 2026-12-15: plccode.ai Structured Text type conversion, https://plccode.ai/structured-text-type-conversion (REAL 32-bit IEEE 754 SP ±3.402823E+38 ~7 digits; REAL→integer rounds IEC 60559 nearest-even; widening rules; explicit conversion advice); IEC 61131-3 type references/search snippets (REAL/LREAL conform to IEC 60559/IEEE 754; DINT/default 32-bit literal context from earlier TIME research).
**Community baseline**: IEC 61131-3 and mainstream PLCs define REAL as IEEE 754 binary32 (IEC 60559) with standard NaN/Inf/rounding and nearest-even float-to-integer conversion (online references above); D162 adopts that standard instead of a custom trapping float or a tagged register file.
**Long-term account**: standard binary32 bits in 4-byte slots keeps the context layout/register file (D157) unchanged and lets LREAL later follow the D161 two-slot pattern; explicit typed conversion opcodes keep type errors at compile time without runtime tags. Rollback: safety-trapping float (option B) or tagged/banked registers (option C).
**Impact**: no code today. Documents updated: `docs/contracts/opendiads-bc.md` REAL row and runtime error table, `docs/architecture.md` types/owed list, runtime README, `source-layout.md`, and the phase-1 plan's D162 row. No v1 image/opcode change; v2 typed ops/soft-float/header work owed.
## D163: v2 structural limits come from field widths; each port declares its own capacity (tasks/programs/constants/ring) and a RAM budget table; the loader rejects over-capacity images (2026-12-15)
**Status**: accepted (user-adjudicated, adjudication 21 of the independent re-review queue: B). Complements D135/D137/D140/D156/D157/D161; leaves the 256-signal cap in place until v3.
**Context**: The task count is currently unbounded, signal slots are capped at 256 by 8-bit indices, each OS task needs a context (48/64 bytes, D157), thread stack and a 1KB input snapshot (D135), an output image (D140 owed) adds about 1KB, ring records are now about 32 bytes (D156) and the 20KB target-board estimate omitted the per-task snapshot and fixed buffers. Online research (2026-12-15) found PLC vendors publish per-model I/O/address-area and program/task capacity limits and separate program/data memory budgets rather than one global number. The user chose per-port declared capacities plus a published RAM budget table and loader rejection.
**Ruling**:
1. **v2 image fields carry explicit counts with defined widths** (task count, program count, constant count, variable count, etc.; structural maxima come from those field widths and are fixed in the v2 spec). There is no single global hard task cap across all ports.
2. **Each port declares its actual capacity** in its README/config: maximum tasks, maximum programs per task, maximum constants, ring capacity/default, and signal-count limit; core/local arrays are sized from that port configuration (or host-provided buffers of the declared size). The 256-signal (8-bit index) cap remains for v2; widening waits for v3.
3. **The loader checks every image count against the port's declared capacity** and rejects an over-capacity image with a dedicated load error code in a D158 zone (capacity/v2 table); it never truncates or silently drops tasks/programs/constants.
4. **Every port publishes a RAM budget table** with the fixed and per-item costs: signal array (256×4B = 1KB), control block, optional output image (~1KB), per task (context 48/64B, OS thread stack, input snapshot ~1KB), per program context, ring capacity×32B, port buffers. The 20KB target-board task count is recalculated from this table and documented, not left as the old unqualified estimate.
5. **Tools/compiler know the target port capacity** (or at least the image counts and structural bounds) and may warn/reject; a flat generic image that exceeds a small port's capacity is a load-time rejection, not a runtime failure.
6. **Owed with v2 spec/ports/host**: field widths/structural maxima, per-port capacity declarations and RAM budget tables (especially 20KB MCU and Linux), capacity error code(s), core/port buffer sizing, loader checks, and tests for at-capacity/over-capacity images on two different port profiles.
**Sources**:
- Repo: `.agents/memorys/decisions.md` D135 (1KB per-task snapshot), D137 (256 signals/8-bit index), D140 (output image ~1KB owed), D145 (control block), D156 (~32B ring record), D157 (48/64B ctx), D149 (per-task counters), `docs/plans/rte-phase1/PLAN.md` (unbounded task count; 20KB target measurements D128), independent review resource findings (20KB estimate omitted snapshot/fixed buffers).
- Online, verified 2026-12-15: PLC specification/Industrial Monitor Direct search results — per-model I/O/address-area capacity (e.g., 2,048 analog points for a model) and per-model program/data memory limits; PLC memory-estimation guidance separates program/data/cycle resources; no single universal task-count number across vendor models.
**Community baseline**: mainstream PLCs publish capacity per controller model (I/O address area, program/data memory, task limits) and expect the project/program to fit that model, rather than imposing one global cap on every model (search results above; vendor internal scheduling details are model knowledge). D163 follows that model.
**Long-term account**: field-width structural caps + per-port capacity declarations scale from 20KB MCU to Linux without an arbitrary global number; publishing the RAM budget table makes task/snapshot/ring costs visible and testable. When signal slots need widening or more tasks on a small board, v3 changes the field width/cap in one place. Rollback: global fixed caps (option A) or no limits (option C).
**Impact**: no code today. Documents updated: `docs/architecture.md` capacity/RAM bullet and owed list, `docs/contracts/opendiads-bc.md` machine-model row, runtime README, `source-layout.md`, and the phase-1 plan's D163 row. No v1 image/opcode change; v2 port declarations/budget tables/loader checks owed.
## D164: Image format v2 reserves an extensible type/extension mechanism now -- partitioned type codes, an extension-area descriptor in the header, variable-type references and reserved opcode families; unknown tags/types are rejected (2026-12-15)
**Status**: accepted (user-adjudicated, adjudication 22 of the independent re-review queue: A). Keeps v2 base layout/fields stable for future v3 features; no new type is required now.
**Context**: v2 fixes one-byte type codes (six used: BOOL/INT/DINT/REAL/TIME/LTIME) and fixed variable-table rows, while STRING/arrays/structures/dates/LREAL are deferred to v3. Without a reserved extension path, v3 would have to redefine the image header, variable row and data area, breaking format/tools/logs again. Online research (2026-12-15) found extensible binary formats reserve numeric ranges and carry tagged/length-delimited extension records, with unknown enum/type values handled by explicit rules (Protocol Buffers enum/forward-compatibility guidance; Oracle Coherence PIF binary user-type format); D30 already reserves opcode version moat/family segments. The user chose to reserve the extension mechanism in v2 now.
**Ruling**:
1. **Type-code byte partitions**: 0x00-0x7F standard scalar types (currently BOOL, INT, DINT, REAL, TIME, LTIME; rest untouched); 0x80-0xEF future standard structured/extension types (strings, arrays, structures, dates, LREAL, etc.); 0xF0-0xFF vendor/private types. Unassigned codes are rejected by a loader that does not know them; no silent reinterpretation.
2. **Image header carries an extension-area descriptor** (tag + offset + length, or a fixed reserved header field that references an extension table): extension records are tagged and length-delimited, checked for bounds/overlap/duplicate tags by the loader (D158 error zone). A loader that does not recognize an extension tag rejects the image explicitly; it never ignores or guesses. Base v2 images with no extension area work unchanged.
3. **Variable-table rows keep their base layout** and may reference an extension type descriptor through the type code/extension entry; future variable-length/structured layouts live in extension records, not by changing base row offsets. Existing scalar rows/fields stay stable.
4. **Reserved opcode families** stay under D30's version moat/family segments: reserve family/segment IDs for future typed/structured operations; unknown opcodes remain load errors (no silent skip). No new opcodes are allocated by this entry.
5. **No extension is mandatory now**; the section can be empty/absent in v2 images. Every extension record is versioned/tagged; tags are never reused for a different meaning.
6. **Owed with v2 spec/header/loader**: type-code partition table and identifiers, extension-area header fields/table format/tag registry, bounds/overlap/unknown handling rules and D158 error codes, loader negative tests (unknown type code, unknown tag, bad/duplicate/overlapping extension), and base-image compatibility tests.
**Sources**:
- Repo: `.agents/memorys/decisions.md` D30 (opcode version moat/family segments), D137 (v2 five types/type code; v3 rest), D161 (LTIME type code/slot pattern), D123 (variable table row layout), D160 (constant table), D158 (v2 error zones), initial review finding (v2 fixed slots/indices lack forward-compatible encoding; v3 would force whole-format break).
- Online, verified 2026-12-15: Protocol Buffers Enum Behavior docs, https://protobuf.dev/programming-guides/enum (unknown enum values/forward compatibility rules; first enum value _UNSPECIFIED guidance) and Forward-Compatible Enums guide, https://apiguide.dev/guides/forward-compatible-enums; Oracle Coherence PIF Binary Format for User Types, https://docs.oracle.com/en/middleware/fusion-middleware/coherence/14.1.2/develop-applications/pif-pof-binary-format.html (tagged/length-delimited user-type encoding with type identifiers/versioning).
**Community baseline**: extensible binary formats commonly reserve ranges and use tagged/length-delimited extensions with explicit unknown-value handling (search references above); a minimal-versioned format (option B) or range-reservation-only (option C) is also seen in very small embedded formats but pays a larger format break later.
**Long-term account**: future STRING/arrays/structs/LREAL can arrive as extension records + new type codes without changing base v2 header offsets/variable rows; old loaders explicitly reject what they do not know (safety over silent tolerance). Rollback: freeze v2 and define v3 as a separate whole format (option B) or only reserve numbers without an extension area (option C).
**Impact**: no code today. Documents updated: `docs/contracts/opendiads-bc.md` extension row/header prose, `docs/architecture.md` format-extension row and owed list, runtime README, `source-layout.md`, and the phase-1 plan's D164 row. No v1 image/opcode change; v2 spec/header/loader extension work owed.
## D165: Online change is a host-orchestrated warm update, not a v2 core guarantee; v2 reserves only the safe-boundary swap and declared-state-preserve hooks, with incompatible layout rejected and fallback to full reload (2026-12-15)
**Status**: accepted (user-adjudicated, adjudication 23 of the independent re-review queue: C). Clarifies D17's L4a gap; uses D164 extension mechanism and D145 control block as future hooks; does not claim scenario-1 "without losing a cycle" yet.
**Context**: Product scenario 1 asks for hot swap without losing a cycle, D17 excludes online change only on MCU/L4b, and reload currently clears breakpoints/pause/counters and restarts from a zeroed load (D87/D111/D120/D126). Online research (2026-12-15) found mainstream online change (CODESYS Performing an Online Change; TwinCAT Online Change references) is a constrained toolchain+runtime protocol: variable values are retained, some edits prevent online change and require a full download, fast online change covers minor changes, and state machines are restarted when states/regions change. It is not just replacing bytes. The user chose a minimal host-orchestrated warm-update contract with core hooks, implementation deferred to L4a.
**Ruling**:
1. **The v2 core does not promise "online change without losing a cycle".** That full capability is a host/toolchain orchestration feature for L4a; the core provides only the minimal safe hooks below. Until the L4a host implements diff/orchestration, the scripted update is stop + full reload.
2. **Core hook: switch to a new image/program image only at a declared safe boundary** (tick/pass/step boundary as the v2 spec defines) in one operation; the host/tool decides when the boundary is safe and handles output freeze/handoff/zero-cycle behavior if it claims it.
3. **Declared-state preservation**: a warm update may preserve ONLY an explicitly declared state set -- signal slots (subject to force marks, D130), host-owned force marks, and variables explicitly marked retained/declared for preservation (when retained variables exist); program/task internal loop/temporary state resets by default. Unlisted state is never assumed preserved.
4. **Layout compatibility check**: the core/loader rejects an online switch when the task table, variable table, type/slot layout, or code/constant table compatibility cannot be verified as compatible (with a D158 zone error); the host falls back to stop + full reload. It never silently reinterprets/migrates variables.
5. **Hooks are reserved in v2 format/control block through D164's extension mechanism and D145's control block** (version/state descriptor/switch request); the exact API/image metadata is owed with L4a; no full diff/symbol mapping/transaction engine is put in the core, and no source-level migration is promised.
6. **Owed with L4a/host/tool**: safe-boundary swap API, state-preserve declaration format, compatibility-check rules, output freeze/handoff and zero-cycle orchestration, fallback full-reload path, failure rollback, tests for compatible warm swap, incompatible-layout rejection/fallback, preserved vs reset state, and retained/force behavior.
**Sources**:
- Repo: `docs/plans/product-roadmap/PLAN.md:70` (scenario 1 hot swap without losing a cycle), `docs/architecture.md` online-change row/D17 boundary, `.agents/memorys/decisions.md` D17 (L4b/MCU exclusion), D87/D111/D120/D126 (reload/zeroing/force/restart semantics), D145 (control block), D158 (error zones), D164 (extension mechanism), `docs/plans/rte-phase1/PLAN.md` (no online-change row yet).
- Online, verified 2026-12-15: CODESYS Performing an Online Change, https://content.helpme-codesys.com/en/CODESYS%20Development%20System/_cds_performing_an_online_change.html and search snippets (online change retains values; some edits/actions prevent online change and require download; fast online change for minor changes; statecharts restarted when states/regions change); Beckhoff/TwinCAT online change and "What prevents an online change?" search results (values retained; certain edits prevent it or restart state).
**Community baseline**: mainstream PLC online change is a compiler/tool metadata + runtime-constrained transaction: values retained, structural edits blocked or fall back to download, stateful objects may restart (online sources above). D165 matches that split by keeping hard diff/orchestration in the toolchain and a minimal safe-swap/state-preserve contract in the core.
**Long-term account**: v2 keeps a reserved lightweight warm-update hook without baking a full hot-swap transaction into the core; L4a host/Studio can implement diff/orchestration and claim zero-cycle behavior when it actually tests it. Rollback: declare online change fully out of scope for v2 core (option A) or design the full contract now (option B).
**Impact**: no code today. Documents updated: `docs/architecture.md` online-update row/owed list, `docs/contracts/opendiads-bc.md` machine-model row, runtime README, `source-layout.md`, and the phase-1 plan's D165 row. No v1 image/opcode change.
## D166: v2 task table reserves the multi-core contract and core-id field (one task bound to one core, one scheduler per core), but the implementation accepts core 0 only today; non-zero is rejected and future core enablement keeps the base layout (2026-12-15)
**Status**: accepted (user-adjudicated, adjudication 24 of the independent re-review queue: C). Clarifies D77/D79/D82/D102/D135 before the v2 task table freezes.
**Context**: D82 implements one core only and the loader rejects tasks with a core other than 0; D77/D78/D79 already define config-time core binding, one scheduler per core, one writing core per signal and a task-table core field; D102 puts partitioning/isolation in the OS; D135 pins OS task threads to one core; no real multi-core or partitioning OS target exists yet (SylixOS is README-only). Online research (2026-12-15) found mainstream PLCs assign tasks/task groups to CPU cores in configuration and isolate real-time cores: CODESYS Task Groups assign task groups to specific processor cores; TwinCAT isolates real-time cores and assigns tasks to them. The user chose to reserve the complete multi-core contract/field in v2 while implementing/validating core 0 only today.
**Ruling**:
1. **v2 task table keeps a core-id field** and the semantics: one task is bound to one CPU core at configuration time; one scheduler per core runs that core's tasks; tasks never migrate cores at runtime (D77/D79).
2. **Today's implementation and loader validate core 0 only**: a task with any non-zero core id is rejected at load with a dedicated load error code from a D158 zone (or the existing core load rule), not silently mapped to 0. Core 0 is the only implemented/validated value; no multi-core runtime is claimed.
3. **The future multi-core shape is reserved in the contract/documentation**: per-core task table/counters/contexts, per-core scheduling/clock/tick rules (D149/D151), per-core or serialized ring rules (D144/D143), cross-core signal writes default forbidden unless a port protection pair is declared (D78), start/stop/fault coordination and thread pinning supplied by the port/OS (D102/D135/D148), partitioning/isolation owned by the OS. Enabling cores >0 requires a real target/OS port and the corresponding port implementation/tests; it does not change the base v2 task-table field layout.
4. **Future extensions** (if a multi-core port needs extra descriptors) use D164's extension mechanism; no new task-table field is inserted before the base core-id field; old images with core 0 continue to load unchanged.
5. **Owed with `src/task.c`/v2 task table**: core-id field layout/validation rule and error code, core-0-positive/non-zero-negative tests, the documented future multi-core contract and port responsibilities; real multi-core implementation deferred to a real multi-core/partitioning target.
**Sources**:
- Repo: `.agents/memorys/decisions.md` D77 (task bound to core/config-time, one scheduler per core), D78 (one writing core per signal, port protection), D79 (task table core field/load rule), D82 (only core 0; non-zero rejected), D102 (partitioning is the OS's), D135 (OS threads pinned to one core), D143/D144 (sync/ring), D148 (stop/join), D149/D151 (core-owned counters/controller tick count), D158 (error zones), D164 (extension mechanism); `docs/architecture.md` cores row; `docs/contracts/opendiads-bc.md` task-table rules.
- Online, verified 2026-12-15: CODESYS Task Groups, https://content.helpme-codesys.com/en/CODESYS%20Development%20System/_cds_obj_task_config_task_groups.html (task groups assigned to specific CPU cores in multicore); Beckhoff TwinCAT multi-core/isolated-core search results (isolated real-time cores; tasks assigned to real-time cores; Windows vs isolated core behavior).
**Community baseline**: mainstream PLCs make core assignment explicit at configuration time (task groups/tasks to CPU cores) and leave real-time core isolation/partitioning to the OS/platform (online sources above). D166 reserves that shape without claiming implementation before a target exists.
**Long-term account**: the v2 task-table core field/binding semantics do not need to be redesigned when a multi-core port arrives; enabling cores is a port/OS implementation plus validation/testing, with D164 available for any extra descriptions. Rollback: declare v2 single-core only and redesign later (option A) or build full multi-core now (option B).
**Impact**: no code today. Documents updated: `docs/architecture.md` multi-core reservation row/owed list, `docs/contracts/opendiads-bc.md` machine-model row, runtime README, `source-layout.md`, and the phase-1 plan's D166 row. No v1 image/opcode change; task-table core-id layout/validation tests owed.
## D167: Real hardware requires a signed boot container verified by the port/bootloader with a hardware root of trust, anti-rollback and dual-slot fallback; failed boot stays stopped in a safe state with no auto-retry and a recorded failure (2026-12-15)
**Status**: accepted (user-adjudicated, adjudication 25 of the independent re-review queue: A). Completes D138's boot image storage/trust and D100's adversary boundary; core stays C89 without crypto/OS calls.
**Context**: D138 loads a stored boot image at power-up and lets the port own storage, with only torn-write protection mentioned; the image checksum is FNV-1a, explicitly non-adversarial (D100); an attacker who edits flash and recomputes FNV could execute arbitrary bytecode. Online research (2026-12-15) found IEC 62443-4-2 FR3 System Integrity requires verifying firmware/software/configuration integrity before use, blocking execution on failure, authenticating/verifying updates and providing rollback to a known-good state, anchored in a hardware root of trust (OTP public-key hash, secure element, or TPM); PLC secure-boot/dual-bank secure update references confirm signed images and A/B fallback. The user chose the hardware-rooted signed boot container requirement now.
**Ruling**:
1. **Real hardware boots only from a signed boot container** carrying the bytecode image plus a version/anti-rollback counter and a digital signature. The port/bootloader verifies the signature and integrity before the host loads the image, using a public-key hash anchored in the hardware root of trust (OTP/secure element/TPM as the target provides). The C89 core keeps FNV-1a only for accidental corruption; it performs no cryptography and calls no OS (D100, D103/D143).
2. **Updates are authenticated and integrity-verified before being applied; anti-rollback rejects an image below the stored minimum version.** Updates write the inactive slot, verify it, and switch only after success; a failed update leaves the previous verified slot intact (A/B dual slot / last-good fallback).
3. **Boot failure safe behavior**: if there is no valid boot image, signature/integrity/anti-rollback verification fails, or the loader rejects the image, the controller stays STOPPED; unforced outputs go to the port's safe state (zero per D130; forced state only if force persistence is ruled/present, next adjudication), no automatic retry loop or silent execution of an unverified image; the failure is recorded (persistent if the port supports it) and only an explicit person/service recovery loads another image. A verified last-good fallback may start only if the port's declared fallback policy says so and the old image still passes verification.
4. **Unsigned development mode**: simulation/bench builds may explicitly allow unsigned images only with a visible non-production flag/mode; such images are never accepted by a real-hardware production configuration.
5. **Key/signing ownership**: the signing tool, key storage/rotation and public-key-hash provisioning belong to the host/toolchain and port/device provisioning; key management/rotation policy is required before production, not embedded in the core.
6. **Owed with first real hardware port/contract**: boot-container format/wrapper (may use the D164 extension mechanism), signature algorithm/key provisioning, anti-rollback storage/dual-slot layout, boot-failure record, recovery procedure, and negative tests (tampered signature/hash, downgraded version, corrupt/torn slot, failed update fallback, no valid image, unsigned production rejection).
**Sources**:
- Repo: `.agents/memorys/decisions.md` D138 (power-up boot image, storage port's, torn-write owed), D100 (FNV non-adversarial; auth deferred until transport), D120 (no self-restart after stop), D130 (stop safe state), D148 (stop/join timeout outer safe state), D164 (extension mechanism), D145 (control block); `docs/contracts/opendiads-bc.md:44-45` (FNV checksum not security).
- Online, verified 2026-12-15: IEC 62443-4-2 FR3 System Integrity summaries (secure boot/integrity verification before use, block execution on failure, authenticated updates, rollback to known-good, hardware root of trust/OTP/TPM; wolfSSL/IEC 62443 secure-boot notes); Merobix *What Is Secure Boot on a PLC?*, https://www.merobix.com/blog/what-is-secure-boot-plc; IRIS CORAL secure firmware updates, https://iriscoral.com/en/insights/secure-firmware-updates; dual-bank/signed-app search results.
**Community baseline**: industrial security guidance (IEC 62443-4-2 FR3) and PLC secure-boot practice require a hardware-anchored chain of trust, signed/verified updates with rollback, and refusing execution on verification failure (online sources above). D167 adopts that at the port/bootloader boundary while keeping the C89 core small.
**Long-term account**: boot trust is a port/hardware responsibility and the bytecode core remains crypto-free; anti-rollback/dual-slot protect updates/power loss; simulation stays convenient through an explicit non-production unsigned mode. Rollback: defer crypto/dual-slot to first hardware (option B) or software-only signing (option C, not a true hardware root of trust).
**Impact**: no code today. Documents updated: `docs/architecture.md` secure-boot/boot-failure row and owed list, `docs/contracts/opendiads-bc.md` boot-integrity row, runtime README, `source-layout.md`, and the phase-1 plan's D167 row. No v1 image/opcode change; boot container/port/key work owed.
## D168: Force marks and forced values are cleared by a power cycle/power loss; only a reload within the same power cycle keeps them (D126/D130 stand); no persistent force storage (2026-12-15)
**Status**: accepted (user-adjudicated, adjudication 26 of the independent re-review queue: A). Complements D118/D126/D130/D153/D167 and clarifies D167's boot-failure safe state at power-up.
**Context**: D126 keeps force marks across reload and D130 holds forced outputs through a stop, but no ruling said whether a power cycle/power loss preserves them. D167's boot-failure safe state mentioned forced state only if force persistence is ruled/present. Online research (2026-12-15) found vendor behavior mixed: some PLC force tables live in volatile RAM and are cleared by any restart/power cycle/firmware update/STOP-RUN/download (reapply needed); others retain force until explicitly released; some retain only force entries with an Initial Force value. For an unattended restart, automatically re-energising a previously forced output is hazardous. The user chose that force does not survive a power cycle.
**Ruling**:
1. **Power cycle/power loss clears all force marks and forced values.** At power-up the host has no force marks (force persistence is not implemented by v2 and no port storage is required for forces); after the verified boot image loads, signals follow D87/D138/D167 (unforced outputs loaded zero/safe state), with no automatic force restoration.
2. **A reload within the same power cycle keeps the host-owned force marks and forced values** (D126) and a controller stop holds forced outputs per D130; those rules stand unchanged because no power loss occurred.
3. **Host/tool behavior**: after detecting a controller power cycle/restart, the host/tool clears its force UI/state and requires the operator/service to reapply any desired force explicitly; it must not silently re-push old force marks. Force operations remain auditable (D37/D118 owed).
4. **No persistent force storage** is designed for v2; a future need for fixed substitute/fallback values after power loss must be a formal retained/fallback configuration value with its own ruling, not debug forcing.
5. **Owed with host/port/diagnostics/tests**: power-cycle clears force (including a boot with no force), stop/reload within one power cycle preserves force (D126/D130), host UI clears stale force state, and boot failure safe state uses no force at power-up (D167).
**Sources**:
- Repo: `.agents/memorys/decisions.md` D118 (host-owned force marks/dropped writes), D126 (reload keeps force marks), D130 (stop keeps forced value and reload keeps force), D153 (force overlay order), D167 (boot safe state at power-up), D87 (load zeroes signals), D138 (power-up boot image), D120 (no auto-restart after stop), D37/D100 (force audit/auth owed); `docs/architecture.md` forced-signal row; runtime README Forcing/reload row.
- Online, verified 2026-12-15: PLC forcing documentation/search results are mixed: some controllers store force tables in volatile RAM and clear all forces on power cycle/restart/firmware update/STOP-RUN/download (must reapply); some retain force in CPU across power cycles until explicit release; some retain only forced tags with an Initial Force value across Stop-to-Run/power cycle, while runtime transfer retains values. No uniform industry standard; safety practice favours not auto-restoring forced outputs unattended.
**Community baseline**: PLC vendors differ on force persistence across power cycles (online search above: volatile/cleared-on-restart vs retained-in-CPU vs initial-force-only). D168 chooses the volatile/cleared-on-power-cycle behaviour for unattended safety and keeps D126's same-power-cycle reload retention.
**Long-term account**: forces remain a temporary maintenance/debug state; power-up is always clean unless a formal retained/fallback configuration is intentionally introduced. Rollback: persist forces in NVRAM (option B) or opt-in persistent force entries (option C).
**Impact**: no code today. Documents updated: `docs/architecture.md` force-persistence row and owed list, `docs/contracts/opendiads-bc.md` machine-model row, runtime README, `source-layout.md`, and the phase-1 plan's D168 row. No v1 image/opcode change; host/tool/tests owed.
## D169: v2 manifest declares optional per-signal safe values (default 0) and optional output-readback slots; the host applies safe values in the D153 stop/boot-failure order and the port writes/reads them; the core stays safety-agnostic (2026-12-15)
**Status**: accepted (user-adjudicated, adjudication 27 of the independent re-review queue: A). Completes D130/D153's safe-value gap at the v2 declaration point; uses D155 central slot allocation/D158 error zones.
**Context**: D130/D153 stop unforced signals to 0 and write/hold the final state via the port, but 0 is defined not proven safe (D100/D114): some actuators need a non-zero safe value (active-low, brake hold). There is no field for per-signal safe values and no model for output readback; the plan noted per-signal fail-safe value + read-back needs a v2 declaration site. Online research (2026-12-15) found safety I/O modules use configurable substitute/safe values on passivation (digital outputs typically 0/FALSE, per-channel/module configurable), and readback diagnostics (e.g., output/OSSD readback) to detect mismatch; safety logic lives in the I/O/module layer, not the interpreter core. The user chose manifest declarations executed by the host/port.
**Ruling**:
1. **Each signal may declare an optional safe value in the v2 variable/IO/bus manifest**; default is 0 (D130). The value is a 4-byte slot bit pattern interpreted by the signal's type (BOOL/INT/DINT/REAL/TIME/LTIME via the type rules); the loader validates type compatibility/range and rejects malformed values (D158 error zone). A declared safe value is applied to that signal when it is not forced.
2. **Each signal may declare an optional output-readback slot/reference** (central slot manifest allocation per D155); the loader checks duplicate/overlap/range/direction exactly like status slots. The port collects the physical output readback into that input/status slot (or a diagnostic record/ring where no program-visible slot is needed); a program reads it as an ordinary input and decides mismatch handling; the core does not poll or interpret readback.
3. **Applying safe values is the host/port path (D153)**: at controller stop, boot-failure safe state and any declared safe-state transition, the host writes each unforced signal's declared safe value (or 0 when none) in the D130/D153 order, forced signals keep forced values (D130; power cycle clears force D168), and the port writes/holds the final state once. D130's default-zero semantics remain for undeclared signals.
4. **The core remains safety-agnostic**: `task.c`/VM read/write signal slots and know nothing about safe values/readback; no safety certification or physical safety loop is claimed by this mechanism. Real safety functions still require certified hardware/safety layer/OS as applicable.
5. **Owed with v2 manifest/loader/host/port**: safe-value/readback schema and type rules, central slot allocation/error codes, D153 host application and port write/readback hooks, docs updating D130/D153 to "declared safe value or 0", and tests (default 0, non-zero safe value typed incl. REAL/TIME/LTIME bits, bad type/range rejection, readback slot duplicate/overlap/out-of-range, stop and boot-failure application, forced-hold precedence).
**Sources**:
- Repo: `.agents/memorys/decisions.md` D130 (stop forced-hold/unforced-zero), D153 (host I/O/stop order and one final port write), D87/D167/D168 (boot/failure/power-cycle semantics), D137/D161/D162 (v2 types/slot interpretation), D155 (central slot manifest/status slots), D158 (v2 load error zones), D100/D114 (zero defined not safe, 0 may be unsafe for some actuators), D123 (variable table); `docs/contracts/opendiads-bc.md` variable types/stop rows; PLAN per-signal fail-safe/read-back owed item.
- Online, verified 2026-12-15: Siemens TIA Portal/ET 200pro fail-safe module documentation/search snippets (on passivation, fail-safe outputs replace process values with substitute values/safe state; digital outputs go to 0/de-energised; default safety Boolean I/O safe value FALSE; diagnostics/readback); safety drive/I-O diagnostic references (output readback/OSSD pulse readback detects static signals as I/O error). Safety values/readback are handled in the safety I/O/module layer.
**Community baseline**: safety I/O modules commonly support per-channel/module substitute/safe values (default 0/FALSE, configurable) and output readback diagnostics, implemented at the module/host layer rather than the PLC interpreter (online references above).
**Long-term account**: default-zero behavior stays compatible; non-zero safe values and readback become explicit v2 declarations/manifest entries with central allocation, so safety-related projects do not rely on hidden port mappings. Safety certification remains a separate hardware/OS/safety-layer matter. Rollback: core-side safe-value application (option B) or keep zero-only with port-private mapping (option C).
**Impact**: no code today. Documents updated: `docs/architecture.md` safe-value/readback row and owed list, `docs/contracts/opendiads-bc.md` machine-model row, runtime README, `source-layout.md`, and the phase-1 plan's D169 row. No v1 image/opcode change; v2 manifest/loader/host/port work owed.
## D170: D104 target fitness needs on-target worst-case measurement with coverage and margin; the Linux host run is throughput reference only; formal static WCET waits for a safety-certification phase (2026-12-15)
**Status**: accepted (user-adjudicated, adjudication 28 of 28 of the independent re-review queue: A). Amends D128's role for the Linux measurement; D104 stands as the condition.
**Context**: D104 rules interpretation fit only if the slowest task's longest pass fits its period on the target processor, needing target cycles-per-instruction. D128 scheduled a Linux host run of the g001/g003 goldens once `task.c` exists, while admitting x86 numbers cannot be scaled to a Cortex-M3 (cache, pipeline, flash wait states, interrupts). PLAN listed the host run as the cycles-per-instruction unlock, `tests/perf/` does not exist, and an average ns/step excludes DIV, breakpoint scanning, per-step bound/quantum/stop checks, task switches, interrupt entry and soft-float. Online research (2026-12-15) found measurement-based WCET cannot by itself guarantee the worst case (hybrid/static analysis exists for that; Dagstuhl WCET 2010 hybrid measurement paper; LDRA/TBwcet dynamic WCET tools; ROB-320 timing/WCET material). The user chose on-target measurement with coverage and margin as the fitness evidence, with formal static analysis deferred to certification.
**Ruling**:
1. **The Linux host run measures throughput/relative performance only** and is labelled as such; it is not D104 evidence and not a cycles-per-instruction figure for the target (D128 amended).
2. **D104's condition is judged by on-target worst-case measurement**: a reproducible fixture (e.g., Cortex-M3 DWT cycle counter or a port cycle counter) with output kept under `tests/perf/`, measuring whole-pass and per-opcode worst paths including DIV, breakpoint-enabled paths, per-step bound/quantum/stop checks, task dispatch/switch, interrupt entry/exit, and soft-float/platform float paths where used.
3. **Coverage and margin**: the measurement must exercise declared worst-case cases (longest loops/branches for each opcode, maximum breakpoints, worst scheduling/interrupt combinations) repeatedly under load where practical, and add a documented safety margin; the result is reported as a measured upper bound plus margin, never as a formal WCET proof. Until that run exists and meets the period with margin, D104's condition is marked unproven.
4. **Formal/static WCET analysis is deferred to a safety-certification phase** (tooling/model/licence decision there); the on-target measurement plus margin is the engineering acceptance for v2.
5. **Owed with `src/task.c`/ports/plan**: build the reproducible `tests/perf/` harness and target-counter port hook, define the case matrix (opcodes/DIV/breakpoints/scheduler/interrupt/float), margin rule and reporting format, and update D104/D128 rows/PLAN/D128 docs so the host run is labelled throughput-only.
**Sources**:
- Repo: `.agents/memorys/decisions.md` D104 (target fitness condition/target CPI), D128 (host g001/g003 run and its own scaling caveat; `tests/perf/`), D102 (time bound owed to a partitioning OS), D121/D132 (per-step bound/quantum checks), D143 (port atomics/critical sections), D114 (native blocks unbounded), D162 (REAL/soft-float path); `docs/plans/rte-phase1/PLAN.md` D104/D128/`tests/perf/` rows; independent review findings F13-4/F13-5 (host measurement cannot prove target WCET; average ns/step omits DIV/breakpoints/scheduler/interrupt overhead).
- Online, verified 2026-12-15: Dagstuhl OASIcs WCET 2010 *Hybrid measurement-based WCET analysis at the source level using object-level traces*, https://drops.dagstuhl.de/storage/01oasics/oasics-vol015-wcet2010/OASIcs.WCET.2010.54/OASIcs.WCET.2010.54.pdf (measurement alone cannot guarantee worst case; hybrid/static needed); LDRA/TBwcet dynamic WCET measurement references (timing complete algorithms on a running system under load); ROB-320 timing/measurement/WCET lesson, https://hsmuniversity.org/ca/course/rob-320-embedded-and-real-time-systems/lesson-2-timing-measurement-and-worst-case-execution-time.
**Community baseline**: real-time engineering separates throughput from WCET; measurement-based WCET needs on-target runs, coverage of worst paths and margin, while certified systems add static/hybrid analysis (online references above). D170 follows that split.
**Long-term account**: on-target measured bounds plus margin give a defensible v2 engineering acceptance without costly tooling now; a certification phase can add static analysis and tighten the margin. Rollback: use host estimates with a scaling factor (option B) or require static WCET tooling now (option C).
**Impact**: no code today. Documents updated: `docs/architecture.md` measurement row/owed list, `docs/contracts/opendiads-bc.md` machine-model row (if applicable), runtime README, `source-layout.md`, and the phase-1 plan's D170 row. No v1 image/opcode change.

## D171: D143-D170 implementation starts with one minimal settled-ABI authority alignment; each later ruling syncs header, bindings, contract and layout evidence in the same slice (2026-12-15)
**Status**: accepted (user-adjudicated, adjudication 1 of 29 of the second independent review queue: A). A process/ABI-governance ruling; it does not change v1 runtime behavior.
**Context**: T-3 (`docs/contracts/opendiads-bc.md:3-9`) makes `opendiads_bc.h` the authority and says the contract is corrected whenever they disagree, but D143-D170 amended the contract while the header, bindings and `abi_frozen` layout assertions remain v1 (old ctx layout, no leading `struct_size`/`abi_version`, no declared error zones). Many v2 fields are still undecided (D147/D152/D153 OS shape, 64-bit type representation, REAL opcodes, extensions), so freezing the whole v2 header now would encode guesses; leaving the header stale keeps the authority chain broken.
**Ruling**:
1. **One minimal authority alignment is the first implementation step for D143-D170** (after explicit code-change approval): it updates only settled ABI pieces - the leading `u32 struct_size` + `u32 abi_version` header (D157), the frozen 48/64-byte `odi_vm_ctx` layout (D136/D157), existing v1 error codes plus ruled zone declarations where already fixed, the 32-bit and 64-bit layout assertions, regenerated bindings and the vendored C copy/pin chain. No unsettled v2 field or guessed error identifier is added.
2. **Stale normative sentences already settled by existing rulings are cleared in the same alignment change** as mechanical fixes, not new decisions: D130/D169 stop safe-value/forced-hold prose, D23 register-file pointer wording, D162 REAL wording (no tagged/banked Phase-2 claim), D160 register-compare wording, D28 atomic-pass remnants, and the IEC compiler count (five IEC compilers + G-code).
3. **Thereafter each accepted ruling that touches ABI/header/contract/tests lands its header change, regenerated bindings, contract amendment and layout/behavior evidence in the same slice**; the contract is never left ahead of an authoritative header across shipped code slices.
4. **Until the minimal alignment lands, no D143-D170 implementation slice that depends on the ABI/header shape starts.** Documentation and planning work continues; the alignment itself is owed and is listed in the phase-1 plan.
5. **No second source and no speculative v2 freeze**: decisions/docs are the working ruling record until the alignment; the header becomes the authority again for every landed slice; unsettled v2 items stay out of the header until adjudicated.
**Sources**:
- Repo: `.agents/memorys/decisions.md` D38 (frozen readable ctx/append-only), D136/D157 (per-width layout and leading header), D87/D99 (zeroed register/signal load), contract `docs/contracts/opendiads-bc.md:3-9` (T-3 header-win), `docs/architecture.md:45,:695`, `3rdparty/OpenDIADS-RTE/include/opendiads_bc.h:127-140`, `crates/opendiads-rte-sys/tests/abi_frozen.rs:19-61`, `docs/plans/rte-phase1/PLAN.md` D170/abi_frozen rows.
- Online, verified 2026-12-15: Linux kernel stable ABI files are documented in the same tree as reviewed code (`docs.kernel.org/admin-guide/abi-stable-files.html`); LLVM libc ABI policy ties stability promises to linkage model and keeps layout freedom explicit (`libc.llvm.org/abi_policy.html`).
**Community baseline**: ABI-stable C libraries keep public headers, generated bindings and layout checks evolving in the same change and validate size/version fields at the boundary; projects without a stability promise keep layout freedom. Evidence caliber: two online docs verified 2026-12-15; generic cross-project pattern from model knowledge (not individually web-verified).
**Long-term account**: A minimal settled-ABI alignment restores one source of truth quickly and lets every later decision carry its own header/binding/evidence slice, so unsettled semantics never get welded into the ABI. Rollback: the alignment is a small, reviewable change whose layout assertions make drift visible; option B (big-bang full v2 freeze) would encode guesses, option C (keep header stale) leaves the drift risk permanently.
**Impact**: no code today. Documents updated: `docs/architecture.md` revision note + Open bullet, `docs/contracts/opendiads-bc.md` implementation-order note, `docs/modules/runtime/README.md` row, `docs/modules/runtime/source-layout.md` note, and the phase-1 plan D171 row/owed entry. Owed with explicit implementation approval: the minimal alignment change (headers, bindings, 32/64 layout assertions, vendored copy/pin chain) and the mechanical stale-sentence cleanups.

## D172: OS-port equal-IEC-priority peers share one OS priority level and rotate by OS time slicing; different IEC priorities stay lossless; cyclic task-table order remains bare-metal-only (2026-12-15)
**Status**: accepted (user-adjudicated, adjudication 2 of 29 of the second independent review queue: B). Amends D146 item 1 and D147 items 1/3/5 for OS ports; D146's lossless order between different IEC priorities, D115 item 5 and D147's cyclic task-table order for bare metal stand.
**Context**: D135 makes each IEC task an OS thread and lets the OS preempt, with no VM step quantum N; D146 then required every task to have a distinct OS priority with no shared level; D147 required equal-IEC-priority peers to rotate in cyclic task-table order at slice boundaries, while its item 3 already allowed "one OS level with time slicing or cycling the OS priority inside the peer group". An OS thread has no core-visible slice boundary, and deterministic cyclic task-table order on OS ports would need a port timer that changes running-thread priorities or a forced per-N-step thread handoff. The user chose the mainstream OS time-slicing shape: peers share one OS priority level and let the OS rotate them.
**Ruling**:
1. **Different IEC priorities keep D146's lossless mapping**: each distinct IEC priority maps to a distinct OS priority level in strict IEC priority order, with no collapse between different priorities; a port that cannot represent the image exactly rejects it at load with a dedicated load error.
2. **Equal IEC priority tasks are peers and share one OS priority level**; the OS's own time slicing / round-robin gives each ready peer a turn. D146 item 1's blanket "every task gets its own distinct OS priority, no two share" is amended for equal-IEC-priority peers; D147 item 3's OS-port cyclic task-table order requirement is withdrawn.
3. **OS-port peer order is OS-defined, not deterministic cyclic task-table order**; ports document their OS time-slicing configuration/turn quantum and guarantee that ready peers get turns (no starvation, no false stuck). A port whose OS cannot time-slice a shared level must either provide a declared equivalent peer round-robin mechanism at that shared level or reject an image containing equal-IEC-priority peers with a dedicated load error; it must never silently starve a peer.
4. **Bare metal is unchanged**: equal-priority ready peers rotate in cyclic task-table order at slice ends (D115, D147); no false stuck (D147 item 4). Stuck still means genuine no progress across ten of its own releases (D116/D129 stand).
5. **Owed with OS ports/task table/loader**: port declarations for OS time slicing and peer support, the load error code for a port that rejects equal-priority peers, OS-fixture tests for peer fairness and no false stuck, documented OS-defined order, and the living-document wording updates. No image/opcode change.
**Sources**:
- Repo: `.agents/memorys/decisions.md` D135 (one OS thread per task, OS preempts, quantum N not used), D146 (lossless distinct OS priority), D147 (peer rotation and item 3's examples); `docs/architecture.md:547-563,:665-671`; `docs/contracts/opendiads-bc.md:82,:89`; `docs/modules/runtime/README.md:96-97`; `docs/modules/runtime/source-layout.md:292-299`.
- Online, verified 2026-12-15 (search snippets, full page not opened): FreeRTOS provides `configUSE_TIME_SLICING` and time-slices equal-priority tasks (`docs.freertos.org` Scheduling/Customization docs). Zephyr/ThreadX equal-priority time slicing and PLC OS-thread mappings are model knowledge plus the D135/D147 in-repo records (not newly fetched).
**Community baseline**: RTOSes commonly time-slice equal-priority ready tasks at one priority level (FreeRTOS `configUSE_TIME_SLICING`; Zephyr/ThreadX round-robin in model knowledge); strict task-table cyclic order among equal-priority OS threads is not a mainstream guarantee. D172 chooses the mainstream shared-level OS time slicing and keeps deterministic cyclic order only for the bare-metal core scheduler. Evidence caliber: FreeRTOS online search snippets verified 2026-12-15; other RTOS facts from model knowledge/D135-D147 records, not individually fetched.
**Long-term account**: B keeps OS ports thin and aligned with D135's "OS decides switching"; it locks in OS-defined peer order rather than deterministic cyclic order, so if a future project demands task-table order on an OS port it needs a new ruling or per-port exception. Bare-metal determinism remains. Reversal cost is low for ports (remove a shared-level declaration and add a turn mechanism) but requires an explicit amendment. A (port-timer priority cycling) or C (per-N-step thread handoff) would put a second scheduler inside OS threads and grow with every new RTOS port and with v3+ multi-core per-core schedulers. v1 has no `src/task.c` yet; v2 OS ports and v2 task table carry the declarations/load rule; future multi-core keeps the per-core scheduler model (D166) and OS-owned scheduling.
**Impact**: no code today. Documents updated: `docs/architecture.md` OS-backed priority rows and Open owed list, `docs/contracts/opendiads-bc.md` OS priority mapping row, runtime README rows, `source-layout.md` priority note, and the phase-1 plan D172 rows. Owed with explicit implementation approval: port time-slicing/peer declarations, loader rejection error code, OS-fixture fairness/no-false-stuck tests.

## D173: The core-port synchronization seam is a dedicated header `opendiads_sync.h`; core may call only this seam, and a normative field-access table must precede its use (2026-12-15)
**Status**: accepted (user-adjudicated, adjudication 3 of 29 of the second independent review queue: A). Amends D24's blanket "the core calls nothing from the port" and D38's single-header wording by naming one narrow core-port exception; D143's synchronization semantics stand.
**Context**: D143 requires OS-port synchronization through port-supplied atomic word, barrier and short critical-section primitives, while D24 and `include/opendiads_plat.h:3,19` say the core calls nothing in the port and never includes its header; `src/vm.c:220,222` still accesses `ctx->signal[...]` directly. Without an explicit seam header and field-access table, the core cannot call synchronization primitives without violating D24, and each field's access rule is guesswork. The user chose an explicit seam interface over inline macros or moving all synchronization into an external wrapper.
**Ruling**:
1. **The core-port synchronization seam is the header `opendiads_sync.h`**, supplied by each port and included/called only by the core. It exposes a minimal freestanding C89 surface: 32-bit atomic load/store (plus any needed atomic read-modify-write), memory barrier, and short critical-section enter/exit. It contains no OS types and no OS includes.
2. **D24's "core calls nothing from the port" has exactly this one exception**: the core may include `opendiads_sync.h` and call its seam primitives. The core still never includes `opendiads_plat.h` and never calls an OS; the public consumer face remains `opendiads_bc.h`; `opendiads_sync.h` is the sanctioned internal core-port header (D38's one-public-header rule stands for public consumers).
3. **A normative field-access table is part of the contract/header before any core code uses the seam**: every shared field (context control fields, control block fields, ring metadata/records, per-task counters, tick count, signal slots, force marks) is classified task-private, atomic-word, or short-critical-section, with its owner and accessor rule. The table also states the call sites in `vm.c`/`task.c`/`ring.c`; `vm.c` signal-slot accesses go through the atomic word seam (D140/D143), and no critical section spans a pass or a VM step (D143 stands).
4. **Ports implement the seam in their own code**: bare metal maps it to volatile/compiler barriers and interrupt masking; an OS port maps it to native atomic/critical-section APIs. A fake seam implementation is required for core tests so single-thread semantics stay testable without an OS.
5. **Owed with explicit code approval**: `opendiads_sync.h`; the field-access table in contract/header; bare-metal/Linux port seam mappings; core call-site changes in `vm.c`/`task.c`/`ring.c`; fake-seam and OS-fixture concurrent stop/pause/force/snapshot tests; D24/D38/plat.h wording updates. No image/opcode change.
**Sources**:
- Repo: `.agents/memorys/decisions.md` D24 (core calls nothing into port), D38 (public header authority), D99 (signal lock discipline), D140 (slot atomicity/handshake), D143 (seam primitives and field categories), D145/D154 (control block/seqlock use seam); `include/opendiads_plat.h:3,19`; `src/vm.c:220,222`; `docs/architecture.md:583-594`; `docs/contracts/opendiads-bc.md:70,:118-121`.
- Community practice: RTOS/HAL port layers commonly supply a thin port header for critical sections/atomics (FreeRTOS `portmacro.h` critical-section macros; HAL `atomic_*`/`critical_*` functions; Linux `READ_ONCE/WRITE_ONCE/acquire` helpers). Evidence caliber: model knowledge, not newly web-verified for this adjudication; the D135 in-repo RTOS survey is a first-hand record. The in-repo conflict anchors above are direct evidence.
**Long-term account**: An explicit seam header gives the core one narrow, testable dependency and a single field table that v2 OS ports, diagnostics and later multi-core ports can implement; every access is reviewable and mockable. Rollback: replace the seam calls with macros or fold them into a wrapper, which is a per-port mechanical change but loses the uniform interface. Inline macros (option B) reduce call overhead but multiply per-port macro drift and are harder to type-check under C89; an external wrapper (option C) cannot intercept VM-internal signal accesses without changing D140/D152 live-output semantics and requiring a redesign. Overhead of seam calls on the VM hot path must be included in D170 worst-case measurement; the seam API should allow per-port static inline implementations where the compiler supports them.
**Impact**: no code today. Documents updated: `docs/architecture.md` stack header list, D143 seam section, revision note and Open owed list; `docs/contracts/opendiads-bc.md` thread-synchronization row and signal-concurrency note; `docs/modules/runtime/README.md` OS-port synchronization row; `docs/modules/runtime/source-layout.md` D173 note; `docs/plans/rte-phase1/PLAN.md` D143 amendment note and D173 rows.

## D174: The host I/O cycle is the controller tick boundary with no task barrier; each tick publishes one input boundary, OS tasks snapshot the latest published boundary at release, and host egress reads live outputs at tick end (2026-12-15)
**Status**: accepted (user-adjudicated, adjudication 4 of 29 of the second independent review queue: C). Clarifies and amends D152/D153/D150 for OS-backed ports; D151's single controller tick count is the cycle coordinate; D153's stop order and bare-metal within-tick order stand.
**Context**: D153 fixes the host per-cycle order (bus input copy -> force overlay -> snapshot/boundary -> tasks -> egress) and the stop order, but D152/D135 make OS tasks independent OS threads released by per-task timers with per-task input snapshots and no global tick barrier. Treating D153's "cycle" as a barrier that waits for all tasks would contradict D152/D135 and block long passes; leaving the cycle undefined leaves the host copy/egress racing task releases and makes event/readback/tick-index timing ambiguous. The user chose the controller-tick boundary without a task barrier.
**Ruling**:
1. **One controller cycle on an OS (asynchronous) port is one controller tick boundary** (D151), advanced by the single host/port tick authority; no separate I/O cycle clock is introduced. Per-task OS timers only release tasks and are not a second time base.
2. **Host per-tick I/O step**: at each controller tick boundary the host performs (a) bus/protocol input image copy (the port/persona declares its refresh cadence relative to the tick: every tick or every N ticks), (b) force overlay over forced input slots (D37/D118), (c) publish one atomic input-boundary snapshot tagged with the tick index (D150), and (e) bus egress at tick end from the live output array (D140/D152; multi-slot coherent frames use D140 handshake/D154 seqlock). Step (d), tasks running and writing live outputs, occurs asynchronously during the tick under OS scheduling; the host does not wait for tasks and applies **no global task barrier** (D152 stands).
3. **Task input snapshot**: an OS task released by its timer copies its per-task input snapshot from the **latest published tick input boundary** at release -- D152's "inputs current at its release" means the latest published boundary, never a live array mid-copy; a release racing the tick's input copy uses the previous published boundary. Event-triggered tasks read the next input-image boundary after the change that raised the event (D150). The boundary publication and task snapshot copy use double buffering or the D143/D173 seam so no task sees a half-copied input generation; the tick index is available for diagnostics.
4. **Output egress may see a partial frame**: because tasks are not awaited, tick-end egress reads the live output array possibly while a pass is unfinished; a multi-slot frame may therefore be partial (D100). Programs/protocols needing a coherent frame use the D140 program handshake or D154 seqlock, not an assumption that all tasks finished in the tick.
5. **Bare metal keeps D153's complete within-tick order** (host copy -> force -> snapshot -> tasks -> egress). **The D153 stop order is unchanged on every shape**: quiesce bus input copy/egress -> stop/join (D148) -> unforced safe/zero and forced hold (D130/D169) with one final port write -> only status/fault records afterward; no normal egress or input-slot write while stopped.
6. **Tick width/wrap, OS timer-to-tick release mapping/drift and late-tick reporting details remain owed** with D151/`src/task.c` (a later adjudication item); D174 fixes the meaning of the cycle and the I/O boundary, not those numeric rules.
7. **Owed with explicit code approval**: OS host tick I/O loop, atomic input-boundary publication/double buffer via the seam, port/persona declarations for tick source and bus refresh cadence, docs updates, and tests (fake tick verifying host order/boundary visibility/egress/partial-frame/stop order on a single-thread fixture and an OS-port fixture). No image/opcode change.
**Sources**:
- Repo: `.agents/memorys/decisions.md` D93/D117 (tick snapshot model), D100 (partial frame), D135 (OS thread per task, OS preemption), D140 (slot atomicity/handshake), D148 (join/safe stop), D150 (input-image boundary/event snapshot), D151 (one controller tick count), D152 (per-task I/O, no global barrier), D153 (host I/O and stop order), D169 (safe values), D173 (sync seam header); `docs/architecture.md:619-633`; `docs/contracts/opendiads-bc.md:75,:84-85`.
- Online, verified 2026-12-15 (search snippets, full pages not opened): CODESYS Bus Cycle Task documentation (`https://content.helpme-codesys.com/en/CODESYS%20EtherCAT/_ecat_buscycle_task.html`: bus messages normally sent in the configured bus cycle task, shortest-cycle task default, preemptable by higher-priority tasks); TwinCAT 3 Task tab documentation (`https://infosys.beckhoff.com/content/1033/tc3_system/5210416139.html`: Separate input update / Pre-ticks refresh inputs before task execution starts); OpenPLC runtime architecture article (`https://zread.ai/Autonomy-Logic/openplc-runtime/11-real-time-scan-cycle-execution`, third-party source, weaker caliber: scan thread copies inputs/outputs under a lock, concurrent request waits or reads a snapshot). No public official mainstream example found (2026-12-15 search) for a global "wait for all tasks before egress" barrier as a default; tick-pinned host I/O is a repository-specific synthesis over D151, not a verbatim mainstream product rule.
**Community baseline**: Mainstream PLC/RTOS products assign I/O exchange to a designated bus-cycle task and/or allow per-task input refresh before task execution; long tasks do not hold a global output barrier. Evidence caliber: CODESYS/TwinCAT official help via 2026-12-15 search snippets; OpenPLC via third-party article snippet; lack-of-example rows and exact tick-pinned boundary are model knowledge/repo-specific, labelled as such.
**Long-term account**: D174 gives D150 boundary, D151 tick, D152 per-task snapshots, D156 tick-indexed records and D169 readback/safe application one shared time coordinate without adding a barrier; the cost is up to one tick of input latency and explicit port/persona bus-refresh declarations. Bare-metal complete-cycle semantics remain unchanged. v1 has no OS task scheduler yet; v2 OS ports implement the host tick I/O step; v3+ multi-core keeps one tick authority per scheduler/controller boundary (D151/D166) and will need the per-core tick relation when multi-core enables. Reversal to free-running host I/O (option A) would require removing tick-boundary publication and losing the shared time coordinate; a global barrier (option B) would require re-amending D135/D152 and would regress long-task/latency behavior.
**Impact**: no code today. Documents updated: `docs/architecture.md` revision note, OS-backed input snapshot row, host I/O ordering and OS per-task I/O paragraphs, Open owed bullet; `docs/contracts/opendiads-bc.md` OS-port I/O frame scope, host I/O/stop order and event boundary rows; `docs/modules/runtime/README.md` host I/O/input consistency rows; `docs/modules/runtime/source-layout.md` D174 note; `docs/plans/rte-phase1/PLAN.md` D152/D153 amendment notes and D174 rows.

## D175: 64-bit values are pure C89 two-word types (two u32 fields, low word first, 4-byte alignment) with core helper functions; no long long or stdint extension in header/core (2026-12-15)
**Status**: accepted (user-adjudicated, adjudication 5 of 29 of the second independent review queue: A). Amends the type-representation assumptions of D156/D160/D161; no v1 image, opcode or runtime behavior change.
**Context**: D156 requires a 64-bit ring sequence and D161 requires signed 64-bit LTIME nanoseconds, while `include/opendiads_bc.h` defines only 8/16/32-bit fixed-width types. C89 has no `long long` and no normative `<stdint.h>`; the repo's strict gate (`gcc -std=c89 -pedantic -Wall -Wextra -Werror`) rejects `long long` as non-ISO-C90, and compiler-native 64-bit types vary in size/alignment across targets. The user chose pure C89 two-word types plus helpers over compiler extensions (option B) or a hybrid ABI/native-fast-path split (option C).
**Ruling**:
1. **`odi_u64` and `odi_i64` are pure C89 two-word types**: two `odi_u32` fields, `lo` first then `hi` (low word first, little-endian word semantics), total size 8 bytes with 4-byte alignment, declared in `opendiads_bc.h` with compile-time assertions on size and field offsets. No `long long`, no `<stdint.h>`, and no compiler extension is used in the header or core.
2. **Core supplies a small explicit 64-bit helper API**: construction from two `odi_u32` words, unsigned and signed add/subtract, comparison, shift/bitwise operations as needed by v2, conversion to/from `odi_u32`, and LTIME/TIME conversion helpers as needed. Helpers use unsigned intermediates and explicit two's-complement wrap for signed `odi_i64`; no C native 64-bit operator or compiler signed-overflow reliance appears in the core.
3. **Serialized/ABI layouts fix low word then high word**: wherever a 64-bit value appears in an image, ring record or typed variable, it is stored as two 32-bit words with `lo` first then `hi` (little-endian bytes). D156's ring sequence uses `odi_u64`; D161's LTIME occupies two adjacent 4-byte slots with `lo` at the lower signal index and `hi` at the next index; D160's 64-bit constants use two adjacent 32-bit constant-table entries `lo` then `hi` (or an equivalent declared 8-byte entry with the same field order), loader-validated.
4. **Representation is not atomicity**: a two-word 64-bit value is never assumed to be one atomic word. Coherent cross-thread access to shared 64-bit values follows the D143/D173 seam/short critical section or the D154 handshake; this ruling fixes representation only and the LTIME pair-coherence rule is still owed under the queued finding.
5. **The strict C89 gate stays unchanged**: no compiler-extension waiver is added; the helper API and type definitions compile under the existing strict command on supported targets, with cross-target layout assertions proving 8-byte size/4-byte alignment and low/high ordering.
6. **Owed with explicit code approval**: `odi_u64`/`odi_i64` declarations and static assertions; helper API + implementations + boundary tests (carry/borrow, signed compare, shifts, min/max, conversion, LTIME/TIME arithmetic); regenerated Rust bindings; contract/architecture/README/plan updates; ring/LTIME/constant-table layout tests. No v1 image/opcode change.
**Sources**:
- Repo: `.agents/memorys/decisions.md` D156 (64-bit ring sequence), D160 (32-bit constant table / wide constants), D161 (signed 64-bit LTIME in two 4-byte slots), D143/D173 (sync seam), D154 (seqlock); `3rdparty/OpenDIADS-RTE/include/opendiads_bc.h:27-44` (only 8/16/32-bit types); local strict-gate test on 2026-12-15: `gcc -std=c89 -pedantic -Wall -Wextra -Werror` rejects `long long` with `ISO C90 does not support 'long long'`.
- Online, verified 2026-12-15 (search snippets, full pages not opened): Linux KernelNewbies `InternalKernelDataTypes` (`https://kernelnewbies.org/InternalKernelDataTypes`: kernel uses `typedef __u64 u64; typedef __s64 s64;` and explicit `aligned_u64` alignment); Stack Overflow `Inconveniences of using uint64_t` (`https://stackoverflow.com/questions/64702944/inconveniences-of-using-uint64-t`: community discussion that small embedded compilers need not provide exact `uint64_t`; compiler macros are used). No public official mainstream example found for a two-u32-word 64-bit type as a standard convention (2026-12-15 search) -- that part is model knowledge/portable fallback practice, not a mainstream official rule.
**Community baseline**: mainstream kernel/RTOS code uses compiler-provided 64-bit types with explicit typedef/alignment (Linux `__u64`/`u64`) and treats exact `uint64_t` as not universally guaranteed on small compilers; pure two-word software 64-bit is a portability fallback rather than the mainstream default. D175 chooses portability and deterministic C89 layout over compiler-native convenience. Evidence caliber: two online search snippets verified 2026-12-15; local strict-gate test is first-hand; two-word prevalence is model knowledge/absence of official examples.
**Long-term account**: A keeps the strict C89 baseline and makes every 64-bit serialized layout deterministic across compilers/targets, at the cost of helper code and tests; later optimization can live inside the helpers without changing the ABI. B ties v2 to compiler extensions and weakens GJB/MISRA/C90 auditability; C adds two implementations and dual-path test burden before any measured need. v1 does not use 64-bit values; v2 LTIME/ring/constant table consume this ruling; v3+ multi-core/portability keeps the same ABI.
**Impact**: no code today. Documents updated: `docs/architecture.md` revision note, Types row and Open owed bullet; `docs/contracts/opendiads-bc.md` section 2 types note, variable-types row, wide-constants/ring rows; `docs/modules/runtime/README.md` 64-bit type row; `docs/modules/runtime/source-layout.md` D175 note; `docs/plans/rte-phase1/PLAN.md` D156/D161 notes and D175 rows.

## D176: D157 struct_size/abi_version applies only to pointer-passed public ABI structs, with an exact (abi_version, struct_size) compatibility table; serialized and embedded structures are excluded (2026-12-15)
**Status**: accepted (user-adjudicated, adjudication 6 of 29 of the second independent review queue: A). Clarifies D157's "every exported ABI struct" scope and its "prefix compatible" wording; D38/D136 stand; no v1 behavior or image change.
**Context**: D157 requires u32 struct_size@0 + u32 abi_version@4 on every exported ABI struct and says validation is "prefix compatible", while also saying unknown/too-small/too-large sizes are rejected. That left two gaps: (1) does "every exported ABI struct" include serialized/storage and embedded types such as `odi_ring_record`, `odi_ring`, ring arrays, `odi_u64`/`odi_i64` (which D156 already versions as a record format and D175 as fixed value types)? (2) what does a library do when a caller passes a newer/larger struct -- accept and ignore the tail (forward compatibility) or reject? The user chose a strict exact-pair table confined to public entry-API structs.
**Ruling**:
1. **Scope**: D157's leading `u32 struct_size` + `u32 abi_version` applies only to public ABI structs passed by pointer into exported entry APIs (e.g. `odi_vm_ctx`, the controller control block, future public host/port API option/request structs). It does **not** apply to serialized/storage/embedded/helper structures: `odi_ring_record`, `odi_ring`, ring storage arrays, `odi_u64`/`odi_i64` (fixed value types, D175), plain arrays, callbacks, or internal structs. Serialized records keep their own format version (D156 ring v2); if a public API struct embeds a record/value, the parent's header versions the parent and the embedded bytes follow the embedded format's own rules.
2. **Exact-pair compatibility table is normative**: for each public API struct the library publishes the exact set of `(abi_version, struct_size)` pairs it accepts. A newer library accepts all previously published exact pairs in its table (backward compatibility for old callers): for a known smaller pair it reads the known prefix, absent **optional** fields take documented defaults, and a missing **required** field is rejected. Any pair not in the table -- unknown version, too small, larger than any listed pair for that version, misaligned/odd size -- is rejected with a dedicated ABI error from the D158 0xC0-0xCF zone. Tail bytes beyond a listed pair are never interpreted and are never silently accepted as a future struct.
3. **"Prefix compatible" means backward only**: a newer library reading an older exact pair is supported; an older library receiving a newer larger struct is rejected (no forward compatibility guarantee). Header validation runs at every entry point before any field beyond the header is read; caller initializes `struct_size = sizeof(its struct)` and `abi_version` to the compile-time version; rejection must leave output state unmodified/ctx unarmed (D157).
4. **Adding fields**: each new published layout gets its own exact `(abi_version, struct_size)` entry in the table; changing field order/type/meaning mints a new pair/version, and additive optional tail fields are allowed only through a documented new table entry (the table records optional/required/default semantics). No implicit same-version larger-struct acceptance is added.
5. **Owed with explicit code approval**: contract/header row wording, the per-struct exact compatibility table, validation helpers/error codes, 32-bit and 64-bit layout/compatibility tests for each pair, regenerated bindings, and the ring/serialized-format boundary note (D156/D175). No image/opcode change; no change to D157 header offsets or the 48/64-byte ctx layout.
**Sources**:
- Repo: `.agents/memorys/decisions.md` D38 (frozen readable ctx/append-only), D136 (per-width layout), D157 (leading header and prefix wording), D158 (ABI error zone), D156 (ring record format), D175 (fixed 64-bit value types); `docs/architecture.md:730`; `docs/contracts/opendiads-bc.md:80`; `3rdparty/OpenDIADS-RTE/include/opendiads_bc.h:127`; `3rdparty/OpenDIADS-RTE/include/opendiads_ring.h:27,41`; `crates/opendiads-rte-sys/tests/abi_frozen.rs:19-61`.
- Online, verified 2026-12-15 (search snippets, full pages not opened): antfarm C ABI 2 design doc (`https://github.com/nriddick/antfarm/blob/main/docs/design/c-abi-2.md`: `struct_size` and `abi_version` as first two words; ABI 2 accepts version 1 with ABI 1 size and version 2 with ABI 2 size; ABI 1 rejects any size but its own -- a community design doc, not a standard); Linux perf_event_open man page (`https://man.archlinux.org/man/perf_event_open.2.en`: `perf_event_attr.size` documented for forward/backward compatibility, set to `sizeof(struct perf_event_attr)`); Vulkan pNext/sType guide (`https://docs.vulkan.org/guide/latest/pnext_and_stype.html`: `sType` identifies struct type, `pNext` chains extension structs -- an alternative extensibility pattern). No official mainstream unified rule was found for accepting larger tails or splitting state/option classes (2026-12-15 search); those rows are model knowledge.
**Community baseline**: exact-pair size/version tables appear in community C ABI designs (antfarm), while mainstream system APIs use a size field (Linux perf_event_attr) or type-tagged extension chains (Vulkan). D176 chooses the strict exact-pair table and narrow scope because silently ignoring an unknown tail is a safety risk in this runtime and serialized formats already have their own versions. Evidence caliber: three online search snippets verified 2026-12-15; antfarm is community-grade; repository anchors first-hand; absence of a unified official rule is model knowledge.
**Long-term account**: A keeps state structs exact and serialized formats independent (ring v2/LTIME/constants unchanged), at the cost of maintaining explicit table entries/bindings on each ABI addition. B would allow old libraries to accept newer tail fields but introduces silent-ignore risk and contradicts D157's reject-too-large sentence. C (state strict / options forward-compatible) can be introduced later for a specific option struct by adding a documented rule without changing A's state-struct guarantee. v1 has one ctx struct; v2 adds control block/option structs and the table; v3+ multi-core/ports extend the table, not the mechanism.
**Impact**: no code today. Documents updated: `docs/architecture.md` revision note, Context layout row and Open owed bullet; `docs/contracts/opendiads-bc.md` Context layout row; `docs/modules/runtime/README.md` Context layout row; `docs/modules/runtime/source-layout.md` D176 note; `docs/plans/rte-phase1/PLAN.md` D157 amendment note and D176 rows.

## D177: Task/controller control state uses packed atomic control words for fast-path step checks plus short critical sections for multi-field transitions; no per-step lock (2026-12-15)
**Status**: accepted (user-adjudicated, adjudication 7 of 29 of the second independent review queue: A). Completes D143/D173's access protocol for pause/stop/error-halt control fields; D89/D95/D110/D119/D142 semantics stand; D145 control block, D157/D176 ABI table and D143's "critical section never spans a pass or VM step" stand.
**Context**: D143 puts pause, controller-wide stop flag, error/halted latch, host accessors and task accounting under the short critical section, while `src/vm.c:280` reads `ctx->halted`/`ctx->pause` directly each step and `src/sched.c:23` clears pause directly; the controller stop flag lives in the D145 control block and is not in the ctx at all. Taking a critical section around every VM step would be expensive (and D143 forbids a section spanning a VM step), while raw reads/writes are data races under C89/OS threads. The user chose packed atomic control words for the fast path with short sections only for multi-field transitions.
**Ruling**:
1. **Per-task packed atomic control/status word**: each task has one 32-bit atomic word via `opendiads_sync.h` (D173) carrying flag bits such as pause request, halted, fault-latched, breakpoint hit/resume-skip (D142), etc. Exact bit numbers/names and ownership are fixed in the D173 field-access table before code uses them. Each bit has one owner for each transition (host-owned request/clear bits; task-owned status bits; where both must touch a bit, atomic RMW/CAS under the seam with the rule documented): a bit is never written by two parties without an atomic read-modify-write or the short critical section.
2. **Controller-wide stop word**: the host/port tick authority owns a 32-bit atomic stop/request word in the D145 control block; task threads read it via the seam. Stop cause/status detail is published under the short critical section (see item 4), never as a multi-field naked write.
3. **Per-step fast path**: before each VM instruction/task step boundary, the task performs atomic loads of its own control word and the controller stop word through `opendiads_sync.h`. If no stop/pause/fault/breakpoint bit requires action, it executes the instruction without entering the critical section. If a relevant bit is set, it enters the short critical section once to snapshot the consistent control state/cause/err, decides pause/stop/route, and exits before executing or stopping. The critical section never spans a VM instruction, a pass or a dispatch slice (D143 stands).
4. **Multi-field transitions under short critical section**: fault publication (err + halted/fault-latched + stop cause), stop-cause/status updates, breakpoint table/count updates and host accessor reads/writes use the port short critical section (or an atomic word where the field table says single-word) under D143/D173. Publication order is: write detail fields, memory barrier, set atomic status bit (release); reader loads status bit, barrier, then reads detail under the section (acquire) so a set bit never exposes a torn cause/err pair. VM-private state (regs, pc, flags, code/signal pointers) stays task-private and lock-free; single 32-bit signal slots use the atomic word (D140/D143).
5. **ABI/layout**: the per-task control word is a new field in a new exact `(abi_version, struct_size)` layout pair registered per D176; existing v1 ctx layout pairs remain unchanged/accepted. The controller stop word lives in the D145 control block under D176's header/table. Field names/offsets/bit allocation land in the D173 field table and header before implementation.
6. **Owed with explicit code approval**: header/field-table control-word and stop-word definitions; new ABI layout pair + regenerated bindings/layout tests; `vm.c`/`task.c`/`sched.c`/accessor call-site changes; fake-seam atomic tests plus OS-fixture concurrent stop/pause/resume/fault/breakpoint tests; per-step atomic-read overhead included in D170 worst-case measurement. No v1 image/opcode change.
**Sources**:
- Repo: `.agents/memorys/decisions.md` D89/D95/D110/D119/D142 (pause/breakpoint/stop semantics), D140 (slot atomicity), D143 (seam/short critical section), D145 (control block), D149/D151 (counters/tick reads via seam), D157/D173/D176 (header/seam/ABI table); `docs/architecture.md:594-612`; `docs/contracts/opendiads-bc.md:82`; `src/vm.c:280`; `src/sched.c:23`; `include/opendiads_plat.h:3,19`.
- Online, verified 2026-12-15 (search snippets, full pages not opened): Zephyr Atomic Services APIs (`https://docs.zephyrproject.org/apidoc/latest/group__atomic__apis.html`: `atomic_t`/`atomic_val_t` and atomic set/or/clear/inc operations); cppreference `<stdatomic.h>` C11 header (`https://en.cppreference.com/w/c/header/stdatomic`: `atomic_bool` and standard atomic operations); Linux kernel memory barriers documentation (`https://www.kernel.org/doc/html/latest/core-api/wrappers/memory-barriers.html`: `READ_ONCE()`/`WRITE_ONCE()` for single accesses and barriers for ordering). No official mainstream example found for per-instruction critical-section entry or command-mailbox defaults (2026-12-15 search); those parts are model knowledge.
**Community baseline**: RTOS/embedded code commonly uses atomic flags/words for stop/pause/status requests and short critical sections for multi-field state, with barriers for publication ordering; per-step locking and command mailboxes are not mainstream defaults. Evidence caliber: three online search snippets verified 2026-12-15; repository anchors first-hand; absence of per-step-lock/mailbox official precedent is model knowledge.
**Long-term account**: A keeps the hot path lock-free (two atomic loads per step) while making multi-field state safe, and fits v2 OS ports/D145 control block/D149 counters/D151 tick; the per-step atomic-read cost is accepted and measured under D170. B (critical section every step) would impose a permanent per-instruction lock cost and likely fail D170; C (command mailbox) would add more structures/ordering rules than the current control set needs, though it could be introduced later if control commands grow. Multi-core can give each core its own stop/control words via the same pattern.
**Impact**: no code today. Documents updated: `docs/architecture.md` revision note, Shared-state synchronization section and Open owed bullet; `docs/contracts/opendiads-bc.md` Thread synchronization row; `docs/modules/runtime/README.md` OS-port synchronization row (D177 added); `docs/modules/runtime/source-layout.md` D177 note; `docs/plans/rte-phase1/PLAN.md` D143 amendment note and D177 rows.

## D178: Force filtering stays in the core write path: SIG writes test the atomic force-mask word in the control block, drop and count forced writes, while the host maintains forced values at input boundary, egress and stop (2026-12-15)
**Status**: accepted (user-adjudicated, adjudication 8 of 29 of the second independent review queue: A). Affirms D118/D145's core-reads-marks/dropped-count rule and fills D153's missing output force overlay; D130/D153/D169 stop handling, D173/D176/D177 seam/ABI/control-word rules stand.
**Context**: D118 says the host owns one force mark per signal, a program write to a marked signal is dropped and counted, and the core only reads the marks; D145 puts force marks and dropped-write count in the host-owned control block with a per-ctx pointer; D153's host I/O order only overlays forced input slots before the snapshot and has no output force step; `src/vm.c:220-222` writes `ctx->signal[...]` directly without checking marks or counting. Mainstream PLCs (Siemens/TwinCAT/CODESYS) commonly apply forcing at process-image boundaries, but that would amend D118 and leave transient program writes in the live array. The user chose core-side per-write filtering plus host-maintained forced values.
**Ruling**:
1. **Core-side force filter on every `SIG dir=1` write**: the D145 control block stores a 256-bit force-mark bitmap (eight 32-bit atomic words or equivalent D176 field layout, covering the v2 256-signal cap) and forced values plus the dropped-write count. Before a `SIG dir=1` write, the VM/task write path atomically loads the force-mask word for that signal through `opendiads_sync.h` (D173/D177): if the bit is set, the write is discarded (not written to the live array) and the dropped-write count is incremented atomically or under the short critical section; if clear, the live array slot is written through the single-word atomic primitive (D140/D143). The write is never a fault.
2. **Host maintains forced values at every boundary**: the host applies forced values (owned by the host in the control block) to **all** forced slots, both inputs and outputs, before the input-boundary snapshot and again before bus egress and the stop final write (D153/D174 order: bus input copy -> force overlay over all forced slots -> snapshot/boundary -> tasks -> egress). The host writes a forced value, issues a release barrier, then sets its force mark bit; the VM therefore never drops a write while the slot lacks the forced value. On release, the host clears the mark bit (release) and the slot keeps its current value until a program/bus write overwrites it. At stop, forced slots keep their forced values (D130/D168).
3. **Dropped-write count semantics**: every attempted `SIG dir=1` write to a marked signal increments the count by one, including repeated writes in one pass (precise D118 semantics); the count lives in the D145 control block, is updated with the seam's atomic/short-section rule, and its width/overflow rule (wrap or saturate) is fixed in the D173 field table before implementation. This count is not the bus-fault count or the starved count.
4. **Ordering and visibility**: share the D177 publication rule -- forced value and mark are published under the seam with release/acquire ordering; the VM reads the mark per write (so a mark change takes effect on the next matching write); task reads still come from the snapshot (D93/D117/D174), never from the live array. Other ticks/snapshots see host-overlaid forced values; direct debugger live-array reads may see only the forced value because the core drops all program writes to marked slots.
5. **ABI/layout**: force-mask words, forced values and dropped-write count are fields of the D145 control block under its D176 exact `(abi_version, struct_size)` pair; the per-ctx pointer to the control block follows the D176 table. New fields are registered in the D173 field-access table (ownership, width, atomic/short-section, overflow rule); existing v1 layout pairs stay unchanged.
6. **Owed with explicit code approval**: control-block field layout/ABI pair, force mask helper/bit allocation, VM/task write-path call sites, host input/output/stop overlays, exact-count tests (including repeated writes and mark set/clear), visibility tests across snapshots/egress/stop, audit-log hook owed under D37/D100, and per-SIG-write atomic-read overhead in D170 worst-case measurement. No v1 image/opcode change.
**Sources**:
- Repo: `.agents/memorys/decisions.md` D37 (force audit owed), D100 (trust/audit), D118 (host force mark/dropped count/core reads marks), D130 (stop holds forced), D140 (slot atomicity), D143/D145/D173/D177 (seam/control block/control words), D153/D174 (host I/O order), D168 (power-cycle force clear), D169 (safe values), D176 (ABI table); `docs/architecture.md:645-658,:761`; `docs/contracts/opendiads-bc.md:84,:90`; `src/vm.c:220-222`.
- Online, verified 2026-12-15 (search snippets, full pages not opened): Siemens TIA Portal S7-1200 force table (`https://docs.tia.siemens.cloud/r/simatic_s7_1200_manual_collection_enus_20/online-and-diagnostic-tools/monitoring-and-modifying-values-in-the-cpu/forcing-values-in-the-cpu/using-the-force-table`: forced value applied to input process image before user program and output process image before outputs written; program writes to physical output overwritten by force value); TwinCAT `Forcing and Writing Variables Values` (`https://infosys.beckhoff.com/content/1033/tc3_plc_intro/2527602315.html?id=494443402436376356`: forcing vs writing; writing sets once and can be overwritten, forced variables marked); CODESYS `Forcing and Writing of Variables` (`https://content.helpme-codesys.com/en/CODESYS%20Development%20System/_cds_forcing_values.html`: separate write/force commands and forced marker -- title/snippet only). No official mainstream example found for per-write drop-and-count semantics (2026-12-15 search); that part is D118/repo-specific.
**Community baseline**: Mainstream PLCs apply force at process-image boundaries (inputs before program, outputs before physical output); TwinCAT/CODESYS distinguish forcing from one-shot writing. That is closer to option B; D178 keeps the stricter core-side per-write drop/count because D118/D145 already require it and it prevents transient unforced values from ever appearing in the shared array. Evidence caliber: three vendor help pages via 2026-12-15 search snippets (not full pages); per-write-drop model is repo-specific/model knowledge.
**Long-term account**: A preserves exact D118 semantics and makes every reader (tasks, debugger, bus, snapshots) see only the forced value; the cost is one atomic mask-word load per `SIG dir=1` write (count update only on hits), included in D170. B would match Siemens/TwinCAT process-image overlay and remove VM overhead but amend D118 and expose transient writes; C (task-local mask snapshot) reduces the hot-path load but introduces force-change latency and OS-port refresh-boundary rules. v1 has no force implementation; v2 control-block fields/ABI pair carry this; v3+ >256 signals would extend the mask layout with a new ABI pair.
**Impact**: no code today. Documents updated: `docs/architecture.md` revision note, Host I/O ordering paragraph, A forced signal row, Shared-state synchronization paragraph and Open owed bullet; `docs/contracts/opendiads-bc.md` Control block row, new Force filtering row and Host I/O order row; `docs/modules/runtime/README.md` Forcing row and Host I/O row; `docs/modules/runtime/source-layout.md` D178 note; `docs/plans/rte-phase1/PLAN.md` D118/D153 amendment notes and D178 rows.

## D179: On a join-timeout stop the host performs no safe-value fill or final port write; the port outer watchdog/safe-state hook owns outputs, host records the timeout and holds runtime memory (2026-12-15)
**Status**: accepted (user-adjudicated, adjudication 9 of 29 of the second independent review queue: A). Clarifies the timeout branch of D148/D153/D169; D153's normal joined-stop order stands; D120/D167 no-auto-restart/boot-safety stand; D114's outer watchdog remains required before real outputs.
**Context**: D148 says a join-deadline timeout leaves the controller stopped and hands off to the port outer watchdog/safe state, with normal zero fill only after every task thread has joined; D153/D169 say the stop path writes unforced safe values/zeros, holds forced values and performs one final port write with optional readback. If a task thread is still running at the deadline, the host writing signals/outputs races that thread and can be overwritten or tear a frame; "safe value written" would be unprovable. The user chose the timeout path that delegates outputs to the port safety hook and writes nothing from the host.
**Ruling**:
1. **Normal stop branch (all task threads joined before the deadline)**: D153/D169 apply unchanged: quiesce bus input copy and egress -> stop/join -> write unforced declared safe value or zero (forced hold, D130) -> port writes/holds final state once, optional readback -> only status/fault records afterward. D153's stop order remains.
2. **Join-timeout branch (any task thread not joined by the deadline)**: the host stops waiting and performs **no** normal safe-value fill, no unforced zero fill, no forced final write, no final port write and no readback collection -- because the unjoined thread may still write signals/outputs. The host marks the controller stopped, records a dedicated join-timeout cause in the stopped-controller status/stop-cause and diagnostic record before invoking the hook, and invokes the port's outer watchdog/safe-state hook. The port/hardware brings outputs to its documented safe state independently (watchdog reset, output-enable deassertion, hardware safe outputs, etc.). That state is port/hardware-defined; D169's per-signal safe values are not claimed to have been applied on this branch.
3. **Runtime memory lifetime**: after timeout the host must not free, reuse, unmap or overwrite the runtime image, signal array, control block, per-task contexts/stacks or register blocks while unjoined threads may still access them; hold all runtime allocations until the port watchdog reset/process exit/power cycle or confirmed safe-state reset. No normal reload or auto-restart occurs (D120/D167); explicit recovery only after the port confirms the safe state/reset.
4. **Port obligation**: an OS port that drives real outputs must implement the outer watchdog/safe-state hook and declare its timeout-to-safe-state time bound and what its safe state does to physical outputs; a port without that capability must not claim real-output support (D148). Simulation/test ports record stopped/timeout and must not claim physical safe outputs. The hook interface and a dedicated timeout status/error code (D158 zone assignment, one identifier per rule) are owed with the header/port code.
5. **Bus and records**: the bus was already quiesced before stop/join (D153 step a), so it stays quiesced even on timeout; after the timeout record only status/fault/diagnostic records are allowed, no normal bus egress or input-slot writes. A stop record/persistence that survives reset/power loss remains owed (D119 item 7/D120 item 5/D167).
6. **Owed with explicit code approval**: port hook interface/declaration, join-timeout cause/error code, stuck-thread fixture proving no host final write/safe value occurs and the hook is invoked, memory-lifetime/teardown tests, record/ring tests, and port timeout-bound declarations. No image/opcode change; no v1 runtime behavior change today.
**Sources**:
- Repo: `.agents/memorys/decisions.md` D94/D110 (one stop path), D114 (outer watchdog owed), D119/D120 (stop records/no auto restart), D130 (forced hold), D148 (join deadline/outer watchdog, no thread kill), D153/D169 (host stop order/safe values/final write), D167 (boot failure safe state), D178 (force filter); `docs/architecture.md:669-673,:889-893`; `docs/contracts/opendiads-bc.md:86,:91,:104`.
- Online, verified 2026-12-15 (search snippets, full pages not opened): POSIX `pthread_timedjoin_np` man page (`https://man7.org/linux/man-pages/man3/pthread_timedjoin_np.3.html`: join-with-timeout returns ETIMEDOUT if the thread has not terminated; the thread may still be alive); Zephyr thread APIs (`https://docs.zephyrproject.org/latest/doxygen/html/group__thread__apis.html`: `k_thread_join(thread, k_timeout_t timeout)` waits for thread exit with timeout; `k_thread_abort` is a separate termination API); EDN `Program sequence monitoring using watchdog timers` (`https://edn.com/program-sequence-monitoring-using-watchdog-timers`) and NXP `MWCT101xS Safety Manual` (`https://www.nxp.com/docs/en/reference-manual/MWCT101XSFSM.pdf`) snippets on safe state and watchdog timeout/reset (industry article/vendor manual, not IEC 61508 standard text; standard not opened). No official mainstream example found for host software writing safe values while a target thread may still run (2026-12-15 search); that is model knowledge.
**Community baseline**: RTOS join-with-timeout APIs return an error and leave the thread alive; fail-safe systems rely on watchdog/reset or hardware safe-state paths for outputs when software cannot guarantee quiescence. Evidence caliber: POSIX/Zephyr official docs snippets verified 2026-12-15; EDN/NXP industry/vendor snippets; no official per-signal software write during unjoined thread found.
**Long-term account**: A makes the timeout branch safe by construction (no concurrent host writes) and gives ports a clear safety boundary; ports must implement a real watchdog/safe-state hook and declare its time bound, while simulation ports stay explicitly non-safety. B would leave racy writes with unprovable output state; C's isolation + safe-value path can be added later for a port that can prove output-writer isolation without killing threads. v1 has no OS task threads; v2 OS ports carry the hook/declarations; v3+ multi-core/hardware safety paths reuse the same boundary.
**Impact**: no code today. Documents updated: `docs/architecture.md` revision note, Host I/O ordering stop branch, Open owed bullet; `docs/contracts/opendiads-bc.md` Stop join deadline row, Host I/O and stop order row, Per-signal safe value/readback row; `docs/modules/runtime/README.md` Per-signal safe value row + stop rows; `docs/modules/runtime/source-layout.md` D179 note; `docs/plans/rte-phase1/PLAN.md` D148/D153 notes and D179 rows.

## D180: The controller tick count is 64-bit odi_u64 in the control block; single tick authority advances it and all readers copy it under the short critical section; OS timers only report releases stamped with the current tick (2026-12-15)
**Status**: accepted (user-adjudicated, adjudication 10 of 29 of the second independent review queue: A). Completes D151/D133 for tick width, read consistency and OS timer-release mapping; D174's tick-boundary cycle, D172's OS-peer time slicing, D135's per-task timers and D143/D173/D177 seam/control rules stand; D161 TIME/LTIME conversion overflow/negative rules remain for the next adjudication.
**Context**: D151 places one controller-wide tick count in the host-owned control block advanced by a single host/port tick authority; D135/D172 have OS per-task timers release tasks without being a second time base; D133 makes timer time ticks; D143/D173 require shared access via the seam/short section; D175 defines `odi_u64` as a pure C89 two-word type. Undecided: tick width/wrap (~49.7 days for u32 at 1 ms), how a two-word tick is read consistently across threads, and how OS timer releases map to tick values/order. The user chose 64-bit `odi_u64` with short-critical-section reads.
**Ruling**:
1. **Tick representation**: the controller-wide tick count is an `odi_u64` (D175 two-word type, low word then high word) in the D145 control block. It starts at 0 at controller boot/start; an image reload does not reset the controller tick count (it is the host-owned controller timebase; per-task counters/breakpoints/pause clear per D111); power cycle/controller reset starts at 0. It is monotonic; practical service life never wraps (2^64 ticks).
2. **Single authority**: exactly one host/port tick authority advances the tick count by +1 per declared tick boundary (D109/D134 tick length whole microseconds; D151 single authority). No other code or OS per-task timer modifies the tick count; late-tick policy/replay remains D109 (never replay ticks). The increment executes under the port short critical section (D143/D173), or an equivalent atomic update of both words with the same seam rule.
3. **Read consistency**: every reader (task/timer TON/TOF or program-visible elapsed accessor, release reporter, diagnostic/ring stamp, host accessor) copies the 64-bit tick under the same short critical section through `opendiads_sync.h`, returning one consistent `{lo, hi}` pair; no torn low/high read. No tick field is appended to `odi_vm_ctx` (D151). A critical section around a tick copy never spans a VM step or pass (D143).
4. **OS per-task timer release mapping**: OS per-task timers only release tasks; each release report is stamped with the current tick value read at report time under the short section. Periods/deadlines are whole ticks in the task table; a release that arrives late/early relative to its expected tick is handled by the existing late/skip/starved/stuck accounting (D84/D109/D116/D149); releases sharing the same tick are ordered by IEC priority then task-table order (D115/D107), never by OS thread start order; no missed releases are replayed/caught up (D84). OS timer period configuration/rounding relative to the tick length is declared by the port; the core tick count remains the only program-visible timebase, and OS timer drift is visible as late/skip counts rather than a second clock.
5. **Tick length and conversion boundary**: tick length remains the declared whole-microsecond platform tick (D134); the time conversion details (TIME/LTIME ms/ns conversion, negative values, overflow rules) are not changed here and are adjudicated under the next timer-arithmetic item.
6. **ABI/layout**: the `odi_u64` tick field and tick accessor belong to the D145 control block under its D176 exact `(abi_version, struct_size)` pair; the D173 field table records the field offset, short-section read/increment rule and accessor API. Existing v1 layout pairs stay unchanged. Owed with explicit code approval: control-block field/accessor/tick-authority API, release report API with tick stamp, fake-seam and OS-fixture tests for monotonic increment, concurrent reads, same-tick release ordering, late/skip counts and reload continuity, and D170 short-section overhead measurement. No v1 image/opcode change.
**Sources**:
- Repo: `.agents/memorys/decisions.md` D83/D84/D107/D109 (ticks/late/skip), D111 (reload counters), D115 (equal-priority/table order), D133/D134 (timer time/tick length), D135/D172 (OS timers/peers), D143/D145/D173/D177 (seam/short section/control block), D151/D174 (single tick/cycle boundary), D161 (TIME/LTIME), D175 (`odi_u64`), D176 (ABI table); `docs/architecture.md:731-735`; `docs/contracts/opendiads-bc.md:89`; `docs/modules/runtime/README.md:94`.
- Online, verified 2026-12-15 (search snippets, full pages not opened): Zephyr Clock APIs (`https://docs.zephyrproject.org/latest/doxygen/html/group__clock__apis.html`: `k_uptime_ticks()` returns `int64_t` elapsed ticks); Linux `jiffies.h` (`https://raw.githubusercontent.com/torvalds/linux/v5.15/include/linux/jiffies.h`: `jiffies_64`, `time_after64`/`time_before64` wrap-safe compare) and timekeeping docs (`https://docs.kernel.org/timers/timekeeping.html`); FreeRTOS community forum `Timeouts and TickType_t wrap` (`https://forums.freertos.org/t/timeouts-and-ticktype-t-wrap/11392`) and `FreeRTOS.h` (`https://github.com/FreeRTOS/FreeRTOS-Kernel/blob/main/include/FreeRTOS.h`) on 32-bit tick wrap concerns (forum is community source). No official mainstream example found for a 64-bit seqlock tick-read protocol (2026-12-15 search); that is model knowledge.
**Community baseline**: RTOS/kernel timekeeping commonly uses 64-bit uptime ticks (Zephyr `k_uptime_ticks` int64_t; Linux `jiffies_64` with wrap-safe compare macros), while 32-bit tick types bring wrap caveats (FreeRTOS community discussion). D180 follows the 64-bit uptime direction and combines it with the project's existing short-critical-section seam rather than a new seqlock protocol. Evidence caliber: Zephyr/Linux official docs/source snippets and FreeRTOS community snippets verified 2026-12-15; seqlock absence and cross-OS timer drift details are model knowledge.
**Long-term account**: A eliminates tick wrap for a controller's service life, keeps absolute tick indexes useful in diagnostics/records, and gives one provable snapshot to every reader; the cost is a short critical section per tick read (measured under D170), and if profiling shows contention the helper can later switch to a lock-free read without changing the stored u64 or ABI pair. B's 32-bit wrap would constrain TIME/LTIME ranges and log correlation; C's lock-free seqlock would depend on unresolved D154 retry/ABA rules. v1 has no task.c yet; v2 OS ports/control block and D156 records consume D180; v3+ multi-core/per-core tick authorities can use the same u64+section rule per core/controller.
**Impact**: no code today. Documents updated: `docs/architecture.md` revision note, What a timer's time is row, Shared-state synchronization tick note and Open owed bullet; `docs/contracts/opendiads-bc.md` Control block and Tick count rows; `docs/modules/runtime/README.md` How the scheduler tells time row; `docs/modules/runtime/source-layout.md` D180 note; `docs/plans/rte-phase1/PLAN.md` D151 amendment note and D180 rows.

## D181: TIME and LTIME are unsigned durations (TIME u32 milliseconds, LTIME u64 nanoseconds) matching CODESYS/TwinCAT; arithmetic wraps modulo, literals out of range are compile errors, timers compare with 64-bit tick/tick_us helpers firing the first tick at or after preset, never early (2026-12-15)
**Status**: accepted (user-adjudicated, adjudication 11 of 29 of the second independent review queue: B). Amends D161's signed representation and clarifies the D133/D151/D161/D180 timer arithmetic/conversion rules; D137's type list/slots, D160 constant representation, D175 64-bit word layout and D180 tick rules stand; D26 wrap/div-zero semantics stand.
**Context**: D161 made TIME signed 32-bit milliseconds (±24.8 days) and LTIME signed 64-bit nanoseconds on the basis of earlier search snippets; a fresh 2026-12-15 check of CODESYS/Lenze and Beckhoff TwinCAT help files says TIME is internally UDINT/DWORD (32-bit unsigned milliseconds, 0..~49.7 days) and LTIME is ULINT/LWORD (64-bit unsigned nanoseconds). Signed values also leave negative presets, negative durations and sign-compare corner cases undefined in the timer rules, while the old "overflow-safe" timer formula had no concrete width/algorithm. The user chose unsigned durations with explicit 64-bit helper arithmetic.
**Ruling**:
1. **Durations are unsigned**: TIME is an unsigned 32-bit millisecond value in its 4-byte slot (0..2^32-1 ms, about 49.71 days); LTIME is an unsigned 64-bit nanosecond value in two adjacent 4-byte slots (0..2^64-1 ns, about 584.5 years; lo/hi per D175); type codes and slot/constant layouts stay as D137/D160/D175. `T#5s = 5000`; a literal below 0 or above the type's maximum is a compile error, never truncated; no negative TIME/LTIME value exists at runtime.
2. **Arithmetic**: TIME add/subtract/multiply wrap modulo 2^32 and LTIME add/subtract/multiply wrap modulo 2^64 using the D175 `odi_u64` helpers (unsigned two's-complement-free wrap); subtraction underflow wraps modulo type width and is documented (programs compare before subtracting when they need a range check); integer division truncates toward zero and division by zero faults with the existing integer divide-by-zero code (D26); TIME/LTIME arithmetic is not a new checked/saturating mode.
3. **Timer comparison (no overflow, never early)**: `tick_us` is the declared whole-microsecond tick length, must be non-zero (load/config rejection if zero). For a TIME preset `pt_ms`, compute threshold ticks `ceil((pt_ms * 1000) / tick_us)` with `odi_u64` helpers (the numerator and denominator fit u64; if the quotient would exceed u64, saturate/threshold is unreachable within odi_u64 ticks); for an LTIME preset `pt_ns`, compute `ceil(pt_ns / (tick_us * 1000))` with `odi_u64` helpers (tick_ns fits u64; quotient fits u64). A timer fires on the first tick where `elapsed_ticks >= threshold`, never earlier than the preset, resolution at most one tick; preset 0 fires on the first evaluated tick. `elapsed_ticks` is the D180 64-bit tick count difference, so timers are independent of TIME/LTIME display wrap.
4. **Elapsed output conversion**: elapsed ticks converted to TIME/LTIME use 64-bit helpers with overflow-safe arithmetic and yield the low 32/64 bits of the exact integer conversion (TIME: floor(elapsed_ticks * tick_us / 1000) ms low 32 bits; LTIME: floor(elapsed_ticks * tick_us * 1000) ns low 64 bits); output wrap after ~49.7 days (TIME) / ~584 years (LTIME) does not affect timer firing because comparison uses `elapsed_ticks >= threshold`, not the converted output.
5. **Living docs supersede D161's signed wording** (ledger entry stays append-only): D161's "signed 32-bit milliseconds" and "signed 64-bit nanoseconds" are replaced by unsigned u32 ms/u64 ns; other D161 items (type list, LTIME two slots, two 32-bit constant entries/defined 64-bit entry, tick length, never-early rule) stand. D180 tick count is `odi_u64`; program-visible TIME/LTIME are u32/u64.
6. **Owed with explicit code approval**: compiler literal range check (reject negative/too-large), TIME/LTIME arithmetic opcode semantics/helpers/tests for wrap/underflow/div-zero, timer threshold ceil helpers/tests for tick_us > preset / non-integer ratios / zero tick_us rejection / first-tick-not-early, elapsed conversion truncation/wrap tests, updated TYPE tables/bindings/debugger docs. No v1 image/opcode change; v2 type semantics updated.
**Sources**:
- Repo: `.agents/memorys/decisions.md` D26 (integer wrap/div-zero), D133/D134/D151/D180 (tick time/length/64-bit tick), D137 (type list), D160 (constant table), D161 (superseded signed wording), D175 (`odi_u64` helper/layout); `docs/contracts/opendiads-bc.md:96,:183-195`; `docs/architecture.md:790,:948`; `docs/modules/runtime/README.md:59,:71`.
- Online, verified 2026-12-15 (search snippets, full pages not opened): CODESYS/Lenze Data type TIME/LTIME (`https://docs.lenze.com/en-en/codesys-development-system-en/-cds-datatype-time.html`: TIME internally DWORD/UDINT with millisecond resolution; LTIME LWORD/ULINT with nanosecond resolution); TwinCAT 3 TIME/LTIME (`https://infosys.beckhoff.com/content/1033/tc3_plc_intro/12189021579.html`: TIME internally UDINT 32-bit ms; LTIME internally ULINT 64-bit ns); Linux jiffies (`https://raw.githubusercontent.com/torvalds/linux/v5.15/include/linux/jiffies.h`: jiffies_64/time_after64) and Zephyr clock APIs (`https://docs.zephyrproject.org/latest/doxygen/html/group__clock__apis.html`: k_uptime_ticks int64_t) for 64-bit/wrap-safe tick comparisons. The IEC 61131-3 standard text was not opened; D161's earlier signed snippets are superseded by the two official vendor help snippets above.
**Community baseline**: CODESYS and TwinCAT both define TIME as unsigned 32-bit milliseconds and LTIME as unsigned 64-bit nanoseconds; 64-bit/wrap-safe tick comparisons are mainstream in kernel/RTOS timekeeping. Evidence caliber: two vendor official help pages and two kernel/RTOS docs/source snippets verified 2026-12-15 (snippets only); IEC standard not opened; model knowledge for generic fixed-width helper implementation.
**Long-term account**: B removes all negative-duration/preset branches and doubles TIME's positive range to ~49.7 days while matching CODESYS/TwinCAT; timer thresholds are computed with D175 u64 helpers, so overflow/early-fire bugs disappear by construction. Option A would keep a signed representation that mainstream tools do not use and require extra range-fault rules; C's checked/saturating arithmetic would diverge from both D161 and vendor wrap semantics. v1 has no TIME/LTIME instructions; v2 compiler/VM/debugger consume the unsigned rules; v3+ keeps the same 32/64-bit unsigned slots.
**Impact**: no code today. Documents updated: `docs/architecture.md` revision note, Types row, Open owed bullet; `docs/contracts/opendiads-bc.md` Variable types row, Time semantics amendment paragraph; `docs/modules/runtime/README.md` Global variables and TIME and LTIME rows; `docs/modules/runtime/source-layout.md` D181 note; `docs/plans/rte-phase1/PLAN.md` D161 amendment note and D181 rows.

## D182: Shared LTIME values are read/written as two-slot pairs under the D143/D173 short critical section; D169 safe values and readback for LTIME are 8-byte lo/hi pairs validated by the loader (2026-12-15)
**Status**: accepted (user-adjudicated, adjudication 12 of 29 of the second independent review queue: A). Clarifies shared access and D169 safe-value/readback semantics for the two-slot 64-bit LTIME type; D161/D175 layout, D154 bus handshake, D143/D173 seam, D178 force filter and D179 timeout branch stand; no v1 image/opcode change.
**Context**: D161/D175 define LTIME as two adjacent 4-byte slots (`lo` at lower index, `hi` next) in the signal array; D143/D173 only make one 32-bit signal slot atomic, so a runtime read/write of both words can tear across tasks/host/debugger/bus. D169 declares an optional 4-byte safe value and readback slot per signal, which cannot hold a coherent 8-byte LTIME; applying only one word would leave a half-safe 64-bit value. The user chose short-critical-section pair access plus 8-byte paired safe values/readback (option A) over a per-LTIME seqlock guard slot (B) or forbidding shared LTIME (C).
**Ruling**:
1. **Shared LTIME access is a two-word pair under the short critical section**: every read/write of a shared LTIME signal in the runtime signal array -- VM LTIME signal load/store opcodes, host input-boundary snapshot copy, force overlay/forced-value maintenance, normal joined-stop safe-value write, readback collection, debugger read/write -- copies or writes both 32-bit words under the D143/D173 short critical section through `opendiads_sync.h`, returning one coherent `{lo, hi}` pair (no torn low/high). Task-private/local LTIME values (registers/temporaries) need no lock; single 32-bit signals stay atomic-word accesses (D140/D143). The critical section covers only the pair operation, never a VM step or pass (D143).
2. **External bus/port transfer**: a 64-bit LTIME crossing a bus/port uses the D154 odd/even sequence handshake or an explicit protocol that guarantees coherence; the host/port must not transmit/accept lo/hi without that guarantee. The signal-array slot layout remains two adjacent 4-byte slots (`lo` lower index, `hi` next; D161/D175); no extra sequence slot is added in v2.
3. **8-byte safe value for LTIME**: D169's safe value for an LTIME variable is a pair of 4-byte words (`lo` then `hi`, little-endian low word first per D175/D181), declared as one paired safe value in the v2 variable/IO/bus manifest (two paired entries or one 8-byte field whose schema is fixed in the v2 spec). Default is the zero pair `{0,0}`; the loader validates both words are present/paired, the variable type is LTIME, and the pair's slot/range rules. A single 4-byte safe value for an LTIME variable is rejected at load with a D158-zone error code (no half-safe value).
4. **8-byte readback pair**: LTIME output readback uses a declared pair of adjacent/paired 4-byte readback slots (or paired readback reference) allocated and checked by the central manifest like status slots; the host/port collects both words under the same short-section/snapshot rule so the returned pair is coherent; the program reads readback as a normal LTIME input under the same pair rule. A single 4-byte readback reference for an LTIME variable is rejected at load.
5. **Stop/force/readback ordering**: at a normal joined stop or boot-failure safe state (D153/D169), the host writes both safe-value words inside one short critical section (task-coherent); forced LTIME values are maintained in both slots by the host under the same section (core force filter remains D178); egress/readback uses the coherent pair. On the join-timeout branch (D179) the host performs no safe-value/final write; the port watchdog/safe-state hook owns outputs as ruled there.
6. **ABI/manifest/loader**: variable/readback/status tables gain optional paired-safe-value and paired-readback declarations; the loader checks pairing/type/slot allocation/range/overlap and emits dedicated D158-zone load errors; exact schema bytes/error identifiers are owed with the v2 manifest/loader work. The runtime signal pair layout stays D161/D175; existing v1 layout pairs are unchanged.
7. **Owed with explicit code approval**: coherent LTIME signal access helper under the seam; VM LTIME opcode/signal callsites; host snapshot/force/stop/readback callsites; manifest/loader paired-safe-value/paired-readback rules and error codes; fake-seam and OS-fixture tearing tests (concurrent lo/hi writer/reader), 8-byte safe-value/readback roundtrip and single-word rejection tests; LTIME lock-cost in D170 measurement. No v1 image/opcode change.
**Sources**:
- Repo: `.agents/memorys/decisions.md` D140 (slot atomicity), D143/D173 (seam/short section), D153/D169/D179 (stop/safe value/readback), D154 (multi-slot handshake), D161/D175/D181 (LTIME layout/unsigned ns), D176 (ABI table), D178 (force filter); `docs/architecture.md:790` (Types row) and per-signal safe-value row; `docs/contracts/opendiads-bc.md:96,:104`; `docs/modules/runtime/README.md:71,:80`.
- Online, verified 2026-12-15 (search snippets, full pages not opened): Linux kernel seqlock documentation (`https://www.kernel.org/doc/html/latest/locking/seqlock.html`: explicitly says `jiffies_64` is protected by a seqlock on 32-bit systems where a 64-bit read is non-atomic); cppreference `atomic_is_lock_free` (`https://en.cppreference.com/c/atomic/atomic_is_lock_free`: whether an atomic type is lock-free depends on the platform, 64-bit atomics are not guaranteed on 32-bit targets); Zephyr Atomic Services API (`https://docs.zephyrproject.org/apidoc/latest/group__atomic__apis.html`) and Linux memory barriers (`https://www.kernel.org/doc/html/latest/core-api/wrappers/memory-barriers.html`) snippets on single-word atomics/barriers vs multi-field critical sections. No official mainstream example found for a unified 8-byte per-variable safe-value manifest schema (2026-12-15 search); that part is model knowledge.
**Community baseline**: 32-bit systems protect non-atomic 64-bit reads with seqlocks or locks (Linux `jiffies_64` seqlock; stdatomic lock-free depends on platform); multi-field state uses locks/critical sections. D182 keeps the existing runtime short-critical-section seam for shared LTIME and extends safe values/readback to explicit 8-byte pairs rather than adding a seqlock guard slot now. Evidence caliber: Linux/cppreference/Zephyr snippets verified 2026-12-15; 8-byte safe-value schema absence is model knowledge.
**Long-term account**: A keeps the D161 two-slot layout and slot budget unchanged and gives runtime coherence with the existing seam; cost is a short critical section per shared LTIME access (measured in D170) and an 8-byte pair schema in the manifest/loader. B would add a third guard slot per shared LTIME and depend on unresolved D154 retry/ABA rules; C would withdraw shared LTIME support the v2 type list already promises. If profiling later shows LTIME access contention, the pair helper can be upgraded internally without changing the slot layout or the 8-byte safe-value schema. v1 has no LTIME; v2 manifest/loader/VM consume D182; v3+ multi-core follows the same per-core/serialized section rule.
**Impact**: no code today. Documents updated: `docs/architecture.md` revision note, Types row, Per-signal safe value/readback row and Open owed bullet; `docs/contracts/opendiads-bc.md` Variable types row, Per-signal safe value/readback row and signal-concurrency note; `docs/modules/runtime/README.md` TIME/LTIME row and Per-signal safe value/readback row; `docs/modules/runtime/source-layout.md` D182 note; `docs/plans/rte-phase1/PLAN.md` D161/D169 notes and D182 rows.

## D183: REAL uses fixed IEEE 754 binary32 semantics with round-to-nearest-even, no traps, canonical qNaN, explicit typed opcodes, and a pure C89 soft-float reference; hardware FPU ports must be bit-identical and save/restore context (2026-12-15)
**Status**: accepted (user-adjudicated, adjudication 13 of 29 of the second independent review queue: A). Completes D162's semantics/implementation rules; D30 typed opcode segment, D160 constant bits, D158 error `ODI_BC_ERR_REAL_RANGE` (0xA5), D175 helpers and R-5 cross-target goldens stand; no v1 image/opcode change.
**Context**: D162 fixes REAL as an IEEE 754 binary32 bit pattern in a 4-byte slot/32-bit register with explicit typed opcodes, IEEE arithmetic/NaN/Inf/div-zero/compare, IEC 60559 conversions and REAL-to-int range error; it leaves opcode/encoding, NaN policy, rounding/fenv, subnormals, compiler flags and hardware-FPU consistency undefined. Fixed round-to-nearest-even, no traps and a pure C89 soft-float reference give one bit-exact result on simulator/target (R-5); hardware FPU may accelerate only when it matches bit for bit. The user chose this deterministic-reference option over a full IEEE/fenv environment (B) or loose per-port NaN/subnormal semantics (C).
**Ruling**:
1. **Storage and copy semantics**: REAL is a 32-bit IEEE binary32 bit pattern in one 4-byte slot/register (D162); load/store/MOV/SIG/constant moves (D160 bits) preserve the raw bit pattern; no runtime tags/banks or implicit coercion. Non-arithmetic copies preserve NaN payload/sign bits; arithmetic results that are NaN use the canonical positive quiet NaN bit pattern `0x7FC00000`.
2. **Arithmetic/rounding/no-trap**: fixed round-to-nearest-even only (no configurable rounding mode, no exception flags/traps, no fenv dependency); subnormals are supported (no flush-to-zero/denormals-are-zero); signed zeros are preserved; +,-,*,/ follow IEEE binary32: overflow -> signed Inf; invalid operations (0/0, Inf-Inf, Inf*0, NaN-producing cases) -> canonical qNaN `0x7FC00000`; signaling NaN operands are treated as qNaN without trapping; finite nonzero divided by +/-0 yields signed Inf, 0/0 yields qNaN -- REAL division by zero is **not** `ODI_BC_ERR_DIV_ZERO` (that code remains for integer DIV, D26).
3. **Comparisons**: IEEE ordered comparisons EQ/LT/LE/GT/GE return false if either operand is NaN; NE returns true if either operand is NaN; +0 equals -0; NaN comparisons never trap. The comparison result encoding (flag bits or boolean destination) is assigned in the v2 opcode spec before implementation. All NaN bit patterns count as unordered regardless of payload/sign.
4. **Conversions**: INT/DINT/BOOL<->REAL are explicit typed opcodes. INT/DINT -> REAL rounds to nearest-even; BOOL<->REAL maps FALSE/TRUE to 0.0/1.0 (REAL zero including -0 -> FALSE, any nonzero finite -> TRUE, NaN -> `ODI_BC_ERR_REAL_RANGE`); REAL -> INT/DINT rounds to nearest-even per IEC 60559 and raises `ODI_BC_ERR_REAL_RANGE` (0xA5, D158) for NaN or out-of-range/Inf results, leaving no partial destination write. REAL constants are 32-bit bit patterns via D160.
5. **Opcodes**: explicit REAL opcodes live in D30's typed/constants family 0xC0-0xDF (exact opcode numbers/encodings assigned in the v2 opcode spec; must cover REAL load/constant-to-register bits, ADD/SUB/MUL/DIV, EQ/NE/LT/LE/GT/GE, and INT/DINT/BOOL conversions); no implicit conversion/tagging or legacy 7-opcode v1 change.
6. **Reference implementation and FPU ports**: the core supplies a pure C89 integer bit-manipulation soft-float reference implementation of binary32 (does not rely on host `float`/`double` semantics or compiler runtime rounding); it is normative for bit-exact results. A port may use a hardware FPU path only if it is bit-identical for every defined input/result (including canonical NaN, subnormals, signed zeros, rounding ties, overflow/underflow/div-zero, comparisons/conversions); it must run round-to-nearest-even with no FTZ/DAZ/FMA contraction, and must save/restore FPU control state and registers per task on OS ports and bare-metal multi-task contexts (initialized at task start) or use soft-float. Any host-float build path must disable fast-math/reassociation/FMA contraction (`-ffp-contract=off` etc.) and is verified against the reference vectors.
7. **Owed with explicit code approval**: v2 opcode IDs/encodings and comparison result encoding; pure C89 soft-float library and bit-exact test vectors covering NaN payload/signaling/canonicalization, +/-Inf, +/-0, subnormals, round-to-nearest-even ties, overflow/underflow, REAL div-by-zero, all comparisons, REAL<->INT/DINT/BOOL bounds/A5; FPU port bit-identical conformance/mode-reset/context-switch tests; compiler-flag check; D170 soft-float performance measurement. No v1 image/opcode change.
**Sources**:
- Repo: `.agents/memorys/decisions.md` D26 (integer DIV-fault/wrap), D30 (typed opcode segment), D160 (constant table bits), D162 (REAL base ruling), D175 (`odi_u64` helpers), D158 (`ODI_BC_ERR_REAL_RANGE`), R-5 cross-target goldens; `docs/architecture.md:796`; `docs/contracts/opendiads-bc.md:97`; `docs/modules/runtime/README.md:73`.
- Online, verified 2026-12-15 (search snippets, full pages not opened): GCC Optimize Options (`https://gcc.gnu.org/onlinedocs/gcc/Optimize-Options.html`: `-ffp-contract=off` disables contraction, `-ffast-math` enables non-IEEE transforms) and GCC Floating point implementation (`https://gcc.gnu.org/onlinedocs/gcc/Floating-point-implementation.html`: default assumes round-to-nearest-even / FENV_ACCESS OFF; `-frounding-math` needed for rounding changes); IEEE 754-2019 comparison predicates (`https://grouper.ieee.org/groups/msc/ANSI_IEEE-Std-754-2019/background/predicates.txt`: ordered comparisons false with NaN, NE true); GNU libc Infinity and NaN (`https://www.gnu.org/software/libc/manual/html_node/Infinity-and-NaN.html`: sNaN invalid operation produces qNaN); Zephyr Floating Point APIs/Kconfig snippets (`https://docs.zephyrproject.org/latest/doxygen/html/group__float__apis.html`: Floating point Soft ABI / software floating-point options). No official mainstream example found for canonicalizing all arithmetic NaNs to one fixed qNaN bit pattern (2026-12-15 search); that choice is repo-specific/model knowledge.
**Community baseline**: compilers need explicit no-contraction/no-fast-math settings to keep IEEE results; IEEE ordered comparisons are false for NaN and NE is true; sNaN operations produce qNaN; embedded RTOSes offer software-float/hardware-FPU configurations. D183 fixes round-to-nearest-even/no-trap/canonical qNaN and uses a pure C89 soft-float reference so all targets remain bit-identical. Evidence caliber: GCC/IEEE background/GNU/Zephyr snippets verified 2026-12-15; canonical-NaN policy absence is model knowledge.
**Long-term account**: A guarantees bit-exact REAL on Linux host, simulator and MCU (R-5) and makes NaN/overflow/conversion tests deterministic; cost is a portable soft-float library (code size/speed, measured in D170) and FPU port verification/context-save obligations. B would require fenv/exception-state emulation in C89 and allow cross-port NaN payload differences; C would accept hardware-variance and weaken cross-target goldens. v1 has no REAL; v2 compiler/VM/debugger/ports implement D183; v3+ new FPUs must pass the same bit-identical conformance or use the reference soft-float.
**Impact**: no code today. Documents updated: `docs/architecture.md` revision note, Types row and Open owed bullet; `docs/contracts/opendiads-bc.md` REAL semantics row; `docs/modules/runtime/README.md` REAL semantics row; `docs/modules/runtime/source-layout.md` D183 note; `docs/plans/rte-phase1/PLAN.md` D162 amendment note and D183 rows.

## D184: v2 images use a whole-image FNV-1a checksum (image_sum) covering header, code, constant table, variable/task tables and extension records; v1 keeps code_sum; the constant-table descriptor, LOADK shape and bounds are fixed (2026-12-15)
**Status**: accepted (user-adjudicated, adjudication 14 of 29 of the second independent review queue: B). Completes D160's constant-table layout/opcode/capacity and fixes v2 accidental-corruption coverage; D33's v1 code_sum semantics stay; D158 error zones, D159 cap, D163 capacity, D164 extensions, D167 secure boot, D175/D181/D183 constant value types and D175/D180 helpers stand; no v1 image/opcode change.
**Context**: D160 requires a v2 read-only 32-bit constant table loaded by `LOADK r, idx16` plus a register compare path, but leaves header fields, alignment/overlap checks, capacity and opcode encoding open; D33's FNV `code_sum` covers only the code segment, so corrupted constants/task/variable/extension sections go unnoticed on non-signed images. The user chose one whole-image v2 checksum over per-table checksums (A) or reusing `code_sum` with version-dependent coverage (C).
**Ruling**:
1. **v2 whole-image checksum**: the v2 image header carries `image_sum` (u32, FNV-1a 32 with the D33 basis `2166136261`/prime `16777619` unless the v2 header spec fixes a stronger accidental-corruption algorithm) computed over a byte range defined in the v2 header spec that covers **all image bytes from the header through the end of the image** -- header fields, code, constant table, variable/task tables and extension records -- with the `image_sum` field bytes themselves excluded/treated as a fixed placeholder during calculation. The loader verifies `image_sum` before decoding any section; mismatch is rejected with a dedicated v2 load-error identifier in the D158 load zone (not reusing the v1 code-sum error). All bytes must be section-accounted/within bounds; v1 images keep the D33 `code_sum` over code segment only. FNV remains accidental-corruption detection; adversarial authentication stays D167's signed boot container.
2. **Constant table descriptor**: the v2 header carries `const_off u32`, `const_len u32`, `const_count u32` (little-endian; exact offsets fixed in the v2 header spec). Loader checks: alignment 4; `const_len == const_count * 4` using overflow-safe D175 `odi_u64` arithmetic; table entirely within the image; no overlap with header/code/variable/task/extension areas; `const_count <= 65536` (the `idx16` reachable range 0..65535); each port may declare a lower actual constant capacity (D163) and the loader rejects images over it with a D158-zone error. Constant entries are read-only 32-bit little-endian words holding raw bit patterns (DINT/TIME-unsigned/REAL bits; LTIME uses two adjacent entries low word then high word per D175/D182); no runtime write path.
3. **LOADK shape and bounds**: `LOADK` is a 4-byte instruction: opcode byte + destination register byte + `idx16` little-endian immediate; the numeric opcode ID is allocated in D30's typed/constants segment 0xC0-0xDF in the v2 opcode spec (together with D183 REAL opcodes), encoding shape fixed as above; loader checks destination register <16 and index < const_count (and both entries for a 64-bit LTIME pair load, with pair alignment/order rules fixed in the v2 spec); runtime trusts the validated image (D33). The D160 register compare path and 4-byte instruction/pc-16-bit/D159 cap rules stand; LTIME 64-bit constants load as two 32-bit words (two LOADK or a defined pair-load form) low then high; no implicit conversion/tagging.
4. **Integrity vs capacity**: whole-image checksum covers extension records too (D164); the loader verifies checksum before extension/variable/task parsing and then applies descriptor/capacity rules; error identifiers for whole-image checksum, constant-table format/bounds/overlap/alignment/capacity, LOADK index/register bounds and LTIME pair violations are each distinct per D158 (one identifier per rule); exact byte values assigned with the v2 error table.
5. **Owed with explicit code approval**: v2 header offsets/version constant/`image_sum` placeholder definition; constant descriptor + loader bounds/overlap/alignment/capacity checks; LOADK numeric ID/encoder/loader checks; compiler constant-pool generation and LTIME pair loading; tests corrupting each section/constant/extension byte for checksum rejection, 65536 accept/65537 reject, offset/len/count overflow/alignment/overlap rejection, LOADK register/index out-of-range load errors, LTIME low/high load order, v1 code_sum regression. No v1 image/opcode change.
**Sources**:
- Repo: `.agents/memorys/decisions.md` D33 (FNV code_sum), D137/D158 (type/error zones), D159 (code cap), D160 (constant table/LOADK), D163 (port capacity), D164 (extensions), D167 (secure boot signing), D175/D181/D182/D183 (64-bit/unsigned TIME/REAL/constant representation), D180 (u64 tick helpers); `docs/contracts/opendiads-bc.md:41-60,:81`; `docs/architecture.md:953-960`; `docs/modules/runtime/README.md:70`.
- Online, verified 2026-12-15 (search snippets, full pages not opened): MCUboot image format design (`https://docs.mcuboot.com/design.html`: SHA256 hash in the protected TLV covers the image header and body; not the whole-file hash); JVM class-file spec (`https://docs.oracle.com/javase/specs/jvms/se25/html/jvms-4.html#jvms-4.4`: `constant_pool_count` and valid index range/type checks); WebAssembly core module spec (`https://webassembly.github.io/spec/core/syntax/modules.html`: data segments/module decoding validation). No official mainstream PLC example found for a per-bytecode constant-table checksum field (2026-12-15 search); that absence is model knowledge.
**Community baseline**: firmware image formats hash header+body (MCUboot protected TLV SHA256) for integrity/signing; bytecode loaders validate constant-pool indices/counts/types (JVM); D184 combines a whole-image accidental-corruption checksum for v2 with constant-table descriptor/index/register/capacity validation. Evidence caliber: MCUboot/JVM/Wasm docs snippets verified 2026-12-15; PLC bytecode constant-pool checksum absence is model knowledge.
**Long-term account**: B covers constants, task/variable tables and future D164 extension records with one v2 checksum, so adding sections does not multiply checksum fields; constant table layout/LOADK shape is now fixed for v2/v3 compiler/VM/bindings. v1 images remain exactly D33. A would protect only constants now and accumulate per-table checksums; C would make one field mean two things across versions and mix error diagnostics. The whole-image FNV is not cryptographic; D167's signature remains the authenticity layer. v1 has no constants; v2 images/compiler/loader consume D184; v3+ new sections are automatically covered.
**Impact**: no code today. Documents updated: `docs/architecture.md` revision note, D129-D170 owed paragraph and Open owed bullet; `docs/contracts/opendiads-bc.md` section 3 v2 image note and Wide constants row; `docs/modules/runtime/README.md` Wide constants row; `docs/modules/runtime/source-layout.md` D184 note; `docs/plans/rte-phase1/PLAN.md` D160 amendment note and D184 rows.

## D185: The 32-bit odd/even seqlock stays the default and is completed with init, barrier, single-logical-writer, retry-budget/failure and per-frame ABA-bound rules; frames that cannot prove the bound use the optional 64-bit sequence or toggle/ack (2026-12-15)
**Status**: accepted (user-adjudicated, adjudication 15 of 29 of the second independent review queue: A). Completes D154's handshake protocol; D140 slot atomicity/application handshake, D143/D173 seam/barriers, D155 bus status, D163 capacity, D175 64-bit helpers and D178 force filter stand; no default slot addition or image/opcode change.
**Context**: D154 defines a 32-bit odd/even sequence slot (writer odd -> payload -> even; reader double-checks an even sequence and retries within a declared budget), single writer per frame, optional 64-bit via two slots, toggle/ack explicit per-bus. It leaves initialization order, release/acquire barriers, multiple-producer serialization scope, retry-exhaustion result, writer-preemption behavior and the 32-bit wrap/ABA bound (2^31 complete updates) unspecified. The user chose to keep the 32-bit default and pin down those rules (option B: 64-bit default; option C: in-process lock).
**Ruling**:
1. **Initialization/reinitialization**: payload is initialized first (zero or defined initial content), then a barrier, then the sequence slot is written to an even stable value (initial 0 or another documented even value), then barrier; the frame is exposed to readers only after this order. Reset/reinitialization repeats payload -> barrier -> even sequence. Readers must not access a frame before initialization completes.
2. **Memory ordering**: use D143/D173 seam barriers/atomic word operations, not plain volatile assumptions. Writer: acquire exclusive logical writer; store odd sequence (release/barrier); write every payload word; barrier; store even sequence (release). Reader: load sequence (acquire); if odd, retry; barrier; copy every payload word into local storage; barrier; load sequence (acquire) again; accept only if the even value equals the first load, otherwise retry within budget. Writers never wait for readers; writer update sections must be short and non-blocking (no long computation/native call inside the seqlock update).
3. **Single logical writer**: at most one logical writer per frame at a time. Multiple producers must serialize the **entire** update (odd -> all payload writes -> even) under one D143 short critical section or one host lock; two seqlock writers must never interleave/produce lost updates. A nested seqlock update is not allowed.
4. **Reader retry budget and failure**: each frame/port/persona declares a finite retry budget (number fixed in the port/persona or manifest before implementation); when exhausted, the reader returns an explicit "frame unavailable/stale" result to its caller (caller may use its last-known-good copy or skip), never spins unboundedly and never blocks the writer. Writer preemption by a higher-priority task/OS is a documented cause of reader retries/exhaustion; the writer update section stays short. Tests cover retry exhaustion.
5. **ABA/wrap bound**: the 32-bit sequence advances by 2 per complete update and wraps after 2^31 complete updates. Each frame/port/persona declares its maximum update rate and worst-case reader copy duration (or an equivalent proof) establishing that fewer than 2^31 complete updates can occur between a reader's first and second sequence load. A frame that cannot prove this (very high update rate, long copy, unknown bus) must use D154's optional 64-bit sequence (two 32-bit slots per D175 helpers, with coherent read/write rules) or the explicit toggle/ack per-bus mode; silent use of an unproved 32-bit bound is not allowed.
6. **Default/optional modes**: 32-bit odd/even seqlock stays the default; optional 64-bit sequence/toggle-ack requires slot allocation/manifest checks (D155/D163) and its own reader/writer rules. The D140 program handshake remains allowed for application-level multi-slot frames; the host output image remains D140 owed with the first real multi-slot bus persona.
7. **Owed with explicit code approval**: port/persona/manifest declarations (initial even value, retry budget, update-rate/copy-time/ABA-proof, writer serialization lock, barrier mapping); seqlock helper/API; tests for uninitialized/reinitialized frame, writer preemption + retry exhaustion result, multiple-producer serialization, barrier ordering on fake seam, simulated ABA boundary, optional 64-bit/toggle-ack paths; D170 overhead measurement. No v1/v2 default slot change; no image/opcode change.
**Sources**:
- Repo: `.agents/memorys/decisions.md` D140 (slot atomicity/application handshake), D143/D173 (seam/barriers), D154 (base seqlock ruling), D155/D163 (bus status/capacity), D170 (measurement), D175 (64-bit helpers); `docs/architecture.md:678-684`; `docs/contracts/opendiads-bc.md:106`; `docs/modules/runtime/README.md:89`; `docs/plans/rte-phase1/PLAN.md:243`.
- Online, verified 2026-12-15 (search snippets, full pages not opened): Linux kernel seqlock documentation (`https://www.kernel.org/doc/html/latest/locking/seqlock.html`: sequence counters/sequential locks; writer side is not preemption-safe and a preempted writer may block readers until it continues; writer critical sections should be short); DPDK RTE Seqlock API/source (`https://doc.dpdk.org/api/structrte__seqlock__t.html`, `https://doc.dpdk.org/api/rte__seqlock_8h_source.html`: multiple writers supported with writer-writer spinlock serialization; sequence checks for readers); cppreference memory_order (`https://en.cppreference.com/w/c/atomic/memory_order`: store-release/load-acquire synchronizes-with and acquire ordering). No official mainstream example found for a per-frame 2^31-update ABA numeric proof declaration (2026-12-15 search); that rule is model knowledge/repo-specific.
**Community baseline**: Seqlocks use sequence counters with reader retry; Linux warns writer preemption blocks readers and asks for short writer sections; DPDK serializes multiple writers with an extra lock; release/acquire ordering is the standard publication discipline. D185 adopts those practices for the 32-bit default and makes the ABA bound an explicit per-frame declaration, with 64-bit/toggle-ack as escape hatches. Evidence caliber: Linux/DPDK/cppreference snippets verified 2026-12-15; per-frame ABA declaration absence is model knowledge.
**Long-term account**: A keeps the 32-bit default slot cost/bus bandwidth and adds proof obligations per frame; common low-rate frames are safe and testable, high-rate/long-copy frames can upgrade individually via D154's optional 64-bit sequence or toggle/ack without changing other frames. B would add 4 bytes per frame and 64-bit sequence read/write coherence complexity on 32-bit MCUs; C would make in-process locking simple but long copies hold the short critical section and writer waits for readers, contrary to D154's real-time goal. v1 has no multi-slot frames; v2 first bus persona and D155/D163 manifest consume D185; v3+ higher-rate/multi-core frames use the proof declaration or optional wider sequence.
**Impact**: no code today. Documents updated: `docs/architecture.md` revision note, multi-slot handshake paragraph and Open owed bullet; `docs/contracts/opendiads-bc.md` Multi-slot frame handshake row; `docs/modules/runtime/README.md` Output frame consistency row; `docs/modules/runtime/source-layout.md` D185 note; `docs/plans/rte-phase1/PLAN.md` D154 amendment note and D185 rows.

## D186: Ring v2 records are fixed 32-byte self-describing records with exact field layout, per-record version/size, ring descriptor version, and explicit overwrite/truncation/per-reader-gap loss accounting (2026-12-15)
**Status**: accepted (user-adjudicated, adjudication 16 of 29 of the second independent review queue: A). Completes D156's record/loss/migration contract; D144 ring threading, D141 kind BUS, D50 MCAP/log, D158 error zones, D163 capacity, D170 measurement, D175/D180 field types and D184 image checksum stand; ring API/format changes are v2-storage changes, not image/opcode changes.
**Context**: D156 defines a fixed-length versioned ~32-byte ring record (64-bit sequence, task id, tick index, kind, error-domain/status, two 32-bit payloads), overwrite-oldest, chronological newest-window snapshot with truncation/overwrite-loss counts and version-based reader/FFI/log migration. It leaves the actual version/size bytes, field widths/offsets/alignment, loss-count meaning (single vs multi-reader "unconsumed") and the v1 16-byte adapter open. The user chose a self-describing fixed 32-byte v2 record with explicit loss formulas (A) over descriptor-only versioning (B) or variable-length TLV records (C).
**Ruling**:
1. **Exact v2 record layout (32 bytes, little-endian, 4-byte alignment, no implicit padding)**: bytes 0-3 `seq_lo` u32, 4-7 `seq_hi` u32 (combined `odi_u64` sequence, monotonic from 1 per D175); 8-11 `tick_lo` u32, 12-15 `tick_hi` u32 (`odi_u64` controller tick, D180); 16-17 `task_id` u16 (0 = host/controller/no task, 1.. task identifier per v2 spec); 18 `kind` u8; 19 `error_domain` u8; 20 `status` u8; 21 `version` u8 = 0x02; 22-23 `record_size` u16 LE = 32; 24-27 `payload_a` u32; 28-31 `payload_b` u32. Unused/reserved status bits are zero on write; static assertions verify size/field offsets; v1's 16-byte record is not this layout.
2. **Ring descriptor and storage**: `odi_ring` carries `format_version = 2` and `record_size = 32` (set by `odi_ring_init`), records pointer, capacity, head, `written` and `overwritten`; storage cost is capacity x 32 bytes (D163). Each record also carries its own version/size so a detached snapshot/FFI buffer/log/MCAP export can identify the format without the live descriptor; unknown version/size is rejected/skipped with an explicit format error, never reinterpreted.
3. **Loss/truncation accounting**: `written` is total records written since init; `overwritten` is total records evicted by overwrite-oldest after capacity is full (monotonic, capacity evictions -- not a single-consumer "unconsumed" count). Record sequences are 1..written; window size = min(written, capacity); when window > 0, surviving oldest_seq = written - window + 1 and newest_seq = written. Snapshot takes the D144 short critical section, copies up to `max` records oldest-to-newest from the surviving window, and returns metadata: returned count, window oldest_seq, window newest_seq, `truncated` (surviving-window records omitted because of `max`), and `overwritten`. Multiple readers keep their own last_seq; a reader's lost count is the sequence gap from its last_seq to the window's oldest surviving seq (for last_seq+1 < oldest_seq, lost = oldest_seq - last_seq - 1), never a shared "unconsumed" counter. Truncation (buffer too small), overwrite (global eviction) and per-reader gap are distinct quantities.
4. **Versions/kinds/migration**: readers dispatch on `(version, record_size)`: v2 (2,32) parses this layout; v1 (old 16-byte seq u32 layout) is handled by an adapter converting to v2 fields (seq widened, tick=0, task_id=0, domain/status=0, kind/payload map per v1); unknown version/size is rejected/skipped with an explicit format error. Kind values are append-only: existing PASS_BEGIN 0x01, PASS_END 0x02, FAULT 0x03, BUS 0x04 (D141), and the stop-without-fault kind owed from D119 are assigned in the v2 kind/domain/status table fixed in contract/header before implementation; unknown kinds are passed through/ignored by layer, never reinterpreted; each kind's two payload words are fixed in that table; fields unused by a kind are zero.
5. **Writer/API**: `odi_ring_write` v2 takes kind, task_id, tick, error_domain, status, payload_a/b, assigns next seq, increments `overwritten` when it evicts a stored record, fills version/size and zeroes unused fields; writes and snapshots use the D144 short critical section (global order); capacity 0 is a disabled/empty ring. External log/FFI/MCAP adapters use the version/size per record (D50 mapping) and preserve seq gaps/lost counts.
6. **Owed with explicit code approval**: header struct/constants/layout assertions, ring descriptor/API/snapshot metadata struct, kind/error_domain/status tables, v1-to-v2 adapter, Rust reader/FFI/.odiag/MCAP exporters migration, and tests for exact layout/offsets/LE/version/size, overwrite-oldest/newest-window chronology/max truncation, overwrite/written/lost-gap formulas, unknown version/size rejection, v1 adapter, concurrent multi-writer/snapshot via the seam, and MCAP field mapping; D170 overhead measurement. No image/opcode change.
**Sources**:
- Repo: `.agents/memorys/decisions.md` D50 (log/MCAP), D119 (stop-without-fault kind), D141 (BUS kind 0x04), D144 (shared ring critical section), D156 (base ring v2 ruling), D158 (error zones), D163 (ring capacity/RAM), D170 (measurement), D175/D180 (u64 seq/tick), `3rdparty/OpenDIADS-RTE/include/opendiads_ring.h:27,41,56-59`, `3rdparty/OpenDIADS-RTE/src/ring.c:42-65,67-98`; `docs/contracts/opendiads-bc.md:108`; `docs/architecture.md:824,:909`; `docs/modules/runtime/README.md:67`.
- Online, verified 2026-12-15 (search snippets, full pages not opened): Linux perf ring buffer documentation (`https://www.kernel.org/doc/html/latest/userspace-api/perf_ring_buffer.html`) and perf_event_open man page (`https://man7.org/linux/man-pages/man2/perf_event_open.2.html`: PERF_RECORD_LOST record/lost counts); LTTng concepts manpage mirror (`https://carta.tech/man/lttng-concepts/7.md`: event record loss modes count/discard); MCAP format specification (`https://mcap.dev/spec`: record/schema/channel definitions for log records). No official mainstream PLC example found for a fixed 32-byte self-describing ring record with per-record version/size plus per-reader seq-gap loss accounting (2026-12-15 search); that combination is repo-specific/model knowledge.
**Community baseline**: kernel/perf ring buffers keep explicit lost-record counts/records; LTTng exposes loss modes/counters; MCAP defines versioned record/schema structures. D186 fixes a self-describing 32-byte record and discloses global overwrite, snapshot truncation and per-reader sequence-gap loss separately. Evidence caliber: Linux/LTTng/MCAP snippets verified 2026-12-15; exact record packing/accounting combination is model knowledge/repo-specific.
**Long-term account**: A keeps D156's fixed 32-byte capacity/RAM model (capacity x 32B) and gives every detached snapshot/log/FFI/MCAP record its own version/size, so v1->v2 adapters and future v3 records can coexist/reject cleanly; 64-bit seq/tick avoid wrap in service life (D175/D180). B would shrink record bytes slightly but require every export to carry an outer version header; C's variable-length records would force byte-based capacity/scanning/size validation and rewrite D156/D163 budgets. v1 ring has 16-byte records and remains readable only through the adapter; v2 ring/FFI/diag/MCAP consume D186; v3+ multi-core/multi-writer rings use the same shared-seam rule and could add a v3 record version if needed.
**Impact**: no code today. Documents updated: `docs/architecture.md` revision note, Diagnostic ring record row, ring-v2 Open bullet and Open owed bullet; `docs/contracts/opendiads-bc.md` Diagnostic ring record v2 row; `docs/modules/runtime/README.md` Diagnostic ring record v2 row; `docs/modules/runtime/source-layout.md` D186 note; `docs/plans/rte-phase1/PLAN.md` D156 amendment note and D186 rows.

## D187: Error codes stay one byte in D158 zones; 0x8A is ODI_BC_ERR_LOAD_SIZE for D159, 0xA2 canonical name becomes ODI_BC_ERR_INSN_BOUND with legacy ODI_BC_ERR_WATCHDOG alias, and every ruled v2/port rule gets a unique identifier/value in its zone before implementation (2026-12-15)
**Status**: accepted (user-adjudicated, adjudication 17 of 29 of the second independent review queue: A). Completes D158/D159 naming/identifier debt; D47/D158 existing numeric values stand; D80/D159/D160/D163/D164/D167/D176/D179/D182/D184 rules gain concrete per-rule codes; no v1 image/opcode change.
**Context**: D158 defines one-byte error-code zones (0x80-0x89 v1 load, 0xA1-0xAF runtime, 0x90-0x9F task load, 0xB0-0xBF variable/bus load, 0xC0-0xCF API/ABI, 0xD0-0xEF and 0xF0-0xFF reserved) and says one identifier per rule, but D159 refers to spare codes 0x8A-0x8F without assigning one, many ruled v2/port rules have no identifier, and 0xA2 is still named `ODI_BC_ERR_WATCHDOG` even though D80 replaced the time watchdog with an instruction bound. The user chose to complete the one-byte table in D158 zones now rather than defer codes per slice (B) or widen error values (C).
**Ruling**:
1. **One byte and D158 zones stay**; every rule has one explicit identifier and value, no shared generic v2/API code; reserved/unassigned values are never emitted by the core; loader/readers treat unknown in-zone codes forward-compatibly (not as success). Identifier spelling is `ODI_BC_ERR_<CATEGORY>_<RULE>`, values are frozen once published and never reused; deprecated names remain only as aliases of the same value.
2. **0x8A is assigned `ODI_BC_ERR_LOAD_SIZE`** for D159: code segment over 65535 instructions (262140 bytes) and overflowing header/length arithmetic; 0x8B-0x8F remain reserved. Contract section 3's "0x8A-0x8F spare" text is corrected to name 0x8A and leave 0x8B-0x8F reserved.
3. **0xA2's canonical name is `ODI_BC_ERR_INSN_BOUND`** (D80 instruction-count pass bound); the header keeps `#define ODI_BC_ERR_WATCHDOG ODI_BC_ERR_INSN_BOUND` (same numeric 0xA2) as a source-compatible legacy alias; docs, tests and regenerated bindings use the canonical name; the D27 time-watchdog meaning is retired.
4. **Complete per-rule allocation before implementation** (contract table + header macros + bindings in the same v2 header change, before any rule emits a code):
   - 0x90-0x9F task-table load: program/code-segment reference (D79), CPU core-id/core-0-only (D82/D166), cross-core signal-write rule (D78), event-task priority missing (D113), instruction-bound <= quantum (D121), OS priority level capacity/collision (D146), plus port peer-support rejection (D172) if a load rule is chosen for it; each rule its own code, spares reserved.
   - 0xB0-0xBF variable/bus load: variable name unique/index unique/type supported (D123/D137), LTIME pair range/alignment/overlap (D161/D182), manifest variable bounds/capacity (D163), 8-byte LTIME safe-value/readback pairing and single-word rejection (D182), bus status-slot duplicate/overlap/range/direction (D155), port capacity limits (D163); each its own code.
   - 0xC0-0xCF ABI/API: struct_size/abi_version unknown/too-small/too-large/misaligned (D157/D176), null/misuse argument, invalid API request each its own identifier.
   - 0xD0-0xEF reserved load/config category: constants/extension/whole-image rules may take codes here or in existing load zones by explicit contract assignment -- D160/D184 constant-table format/bounds/overlap/alignment/capacity and LOADK reg/index bounds/LTIME pair, D184 image_sum mismatch, D164 extension tag/type/record bounds/duplicate/unknown, D163 over-capacity -- each rule distinct, never a shared generic code.
   - 0xF0-0xFF system/port: join-timeout stop cause/error (D148/D179), boot/signed-container verification/anti-rollback/fallback failure reported to the host by the port (D167), zero/invalid tick_us (D181) and D172 unsupported-peer rejection if port-level; one identifier per rule.
5. **Tests/verification**: table uniqueness test (no duplicate identifier/value, one row per rule), contract/header/binding match, negative tests per new code; loader/VM return the assigned code for each rejected case, not a neighboring code.
6. **Owed with explicit code approval**: contract error-table rewrite, `opendiads_bc.h` macros (0x8A, canonical 0xA2 + alias, all new identifiers), regenerated bindings, negative tests for each assigned code and unknown in-zone handling. No numeric value of existing v1/v2 codes changes; no image/opcode change.
**Sources**:
- Repo: `.agents/memorys/decisions.md` D26/D27 (integer div-zero/time watchdog retirement), D47/D158 (error taxonomy/zones), D80/D159 (instruction bound/code cap), D121/D146/D155/D157/D160/D163/D164/D167/D172/D176/D179/D182/D184 (rules needing codes); `3rdparty/OpenDIADS-RTE/include/opendiads_bc.h:104-120`; `docs/contracts/opendiads-bc.md:54-58,:299-327`; `docs/modules/runtime/README.md:68`.
- Online, verified 2026-12-15 (search snippets, full pages not opened): Microsoft HRESULT facility/severity documentation (`https://learn.microsoft.com/en-us/windows/win32/api/winerror/nf-winerror-hresult_facility`, `https://learn.microsoft.com/en-us/shows/inside/hresult`: severity bit, 11-bit facility, 16-bit code); gRPC status codes guide (`https://grpc.io/docs/guides/status-codes/`: canonical status code enum with defined semantics). No official mainstream PLC bytecode error-code table example found (2026-12-15 search); model knowledge for `ODI_BC_ERR_*` naming pattern.
**Community baseline**: Structured error systems use stable numeric ranges/facilities with one defined code per condition (HRESULT severity/facility/code fields; gRPC canonical status enum). D187 keeps the compact one-byte D158 zones and adds one stable identifier per rule, an alias for the renamed instruction-bound code, and a fixed 0x8A code instead of widening values. Evidence caliber: Microsoft/gRPC official docs snippets verified 2026-12-15; one-byte/naming policy is repo-specific/model knowledge.
**Long-term account**: A keeps the one-byte ABI and turns D158's promise into an executable table, so v2 loaders/VM/ports have stable negative-test codes; future rules take spare slots in their zone or a new minted zone/version if exhausted. B leaves docs referencing undefined codes and invites per-implementation drift; C widens every API/binding/log/ring error-domain path for little gain at current scale. D187's canonical `ODI_BC_ERR_INSN_BOUND` plus legacy alias preserves old bindings while making new code/tests speak the D80 meaning. v1 values unchanged; v2 header/loader/ports consume the completed table; v3+ new categories allocate explicit zones/values by ruling.
**Impact**: no code today. Documents updated: `docs/architecture.md` revision note and Open owed bullet; `docs/contracts/opendiads-bc.md` section 3 0x8A correction, error table 0x8A/0xA2 rows and D158 paragraph; `docs/modules/runtime/README.md` error-code zones row; `docs/modules/runtime/source-layout.md` D187 note; `docs/plans/rte-phase1/PLAN.md` D158/D159 notes and D187 rows.

## D188: v2 extension mechanism is a strict TLV section: standard type codes 0x01-0x06 fixed, header extension descriptor validated under image_sum, fixed tag/length record rules with unknown and undeclared-vendor extensions rejected (2026-12-15)
**Status**: accepted (user-adjudicated, adjudication 18 of 29 of the second independent review queue: A). Completes D164; D30 opcode families, D137/D161/D175/D181/D183 type layouts, D158/D187 error codes, D163 capacity, D184 image_sum and D165/D166 hook reservations stand; no v1 image/opcode change.
**Context**: D164 reserves type-code partitions (0x00-0x7F scalar, 0x80-0xEF structured/extension, 0xF0-0xFF vendor), an image-header extension-area descriptor, tagged/length-delimited extension records rejected-if-unknown and variable rows referencing extension descriptors, but leaves the six scalar type codes, descriptor fields, record header layout/order/limits and the vendor-partition-vs-unknown-rejected tension undefined. The user chose a strict fixed TLV extension section with a port/build vendor allow-list (A) over a critical-bit skippable TLV (B) or deferring the mechanism to the first concrete extension (C).
**Ruling**:
1. **Type codes**: 0x00 reserved; 0x01 BOOL; 0x02 INT; 0x03 DINT; 0x04 REAL; 0x05 TIME; 0x06 LTIME (still two adjacent 4-byte slots per D161/D182); 0x07-0x7F reserved for future standard scalars; 0x80-0xEF future standard structured/extension types; 0xF0-0xFF vendor types. Type codes are one byte in variable/extension descriptor rows; one type code maps to one layout/type.
2. **Header extension descriptor**: v2 header carries `ext_off u32`, `ext_len u32`, `ext_count u32` (little-endian; exact offsets fixed in the v2 header spec). Validation mirrors the constant table: 4-byte alignment, overflow-safe arithmetic via D175 helpers, inside image bounds, no overlap with header/code/constant/variable/task tables, record count/sum of record lengths == descriptor values, and all extension bytes are included in D184's `image_sum` (which is verified before parsing). `ext_count == 0` requires `ext_len == 0` (absent); nonzero extension requires a valid descriptor. Extension bytes are read-only/immutable.
3. **Record format**: records are consecutive, start 4-byte aligned, sorted strictly ascending by tag, unique tags; fixed 8-byte header: `tag u16 LE` @0, `flags u8`@2 (reserved, must be 0 in v2: no skip/optional bit), `reserved u8`@3 (must be 0), `length u32 LE`@4 = total record bytes including header (>=8 and multiple of 4; payload is bytes 8..length, schema-defined/zero-padded as its schema requires); tag 0 reserved/rejected. Loader validates header/flags/reserved/length/alignment/bounds/order/uniqueness/no trailing bytes; violations use dedicated D158/D187 zone codes. Unknown tag or unsupported tag/version is rejected, never skipped/ignored; v2 defines no optional-skip flag.
4. **Vendor/standard acceptance**: standard 0x80-0xEF extension types/records are accepted only when the loader/version implements their schema/validator; otherwise reject. Vendor types (0xF0-0xFF) and vendor extension tags are accepted only when the loaded build/port explicitly declares support for that vendor tag/type in its capability/extension registry (with a validator); undeclared vendor extension/type is rejected at load -- never silently ignored. D165/D166/other future descriptors use this section only after their schema/tags are ruled and registered.
5. **Variable references/structure**: a base variable row whose type code is in 0x80-0xEF/0xF0-0xFF must reference a valid extension type descriptor (by descriptor/tag/version per extension schema); loader checks the descriptor exists, is well-formed, its type code is recognized/implemented by this loader/port, and its slot layout fits/does not overlap (range/alignment/overlap checks). Unimplemented/unknown structured/vendor variable types reject the image. Extension payload/variables contain self-contained bytes or relative offsets bounded within the extension/variable area -- no absolute pointers/host addresses; D30 reserved/unknown opcode families still reject; core never executes an unknown structured opcode.
6. **Limits**: extension bytes/record count are bounded by image size and the port's declared capacity (D163); loader rejects over-capacity with a D187-zone code; parsing uses overflow-safe bounds (D175), no heap, no runtime mutation. Exact vendor registry/config API, descriptor schema/tag allocation and per-rule error identifiers are owed with the v2 header/extension spec.
7. **Owed with explicit code approval**: header descriptor/type-code constants; extension record parser/validator; vendor/port registry/config API; variable type reference/descriptor checks; D187 error identifiers; tests for descriptor bounds/alignment/overflow/overlap/count mismatch, duplicate/unsorted tags, flags/reserved nonzero, length <8/not multiple 4/out-of-bounds, unknown standard/vendor tag/type rejection, declared-vendor acceptance, missing/unknown extension variable type, image_sum corruption, port capacity limits; D165/D166 descriptor schemas when ruled. No v1 image/opcode change.
**Sources**:
- Repo: `.agents/memorys/decisions.md` D30 (opcode families), D123/D137 (variable table/types), D158/D187 (error zones/identifiers), D160 (constant descriptor precedent), D163 (capacity), D164 (extension base ruling), D165/D166 (hook reservations), D175/D181/D182/D183 (64-bit/time/REAL layouts), D184 (image_sum whole-image coverage); `docs/contracts/opendiads-bc.md:81,:96,:297-330`; `docs/architecture.md:702,:824`; `docs/modules/runtime/README.md:74`.
- Online, verified 2026-12-15 (search snippets, full pages not opened): Protocol Buffers encoding guide (`https://protobuf.dev/programming-guides/encoding`: field tag `(field_number << 3) | wire_type` and wire types); CBOR RFC 8949 (`https://www.rfc-editor.org/rfc/rfc8949.html`: major types, additional info/length encoding, tags, well-formed/malformed handling); ASN.1 tags quick reference (`https://www.oss.com/asn1/resources/asn1-made-simple/asn1-quick-reference/asn1-tags.html`) and Microsoft ASN.1 syntax/encoding introduction (`https://learn.microsoft.com/en-us/windows/win32/seccertenroll/about-introduction-to-asn-1-syntax-and-encoding`). No official PLC bytecode extension-section standard example found (2026-12-15 search); exact strict TLV/vendor-allow-list combination is model knowledge/repo-specific.
**Community baseline**: Wire formats use explicit tag+length/type encoding with strict well-formedness checks (Protobuf field tags/wire types; CBOR major types/tags/well-formedness; ASN.1 TLV/extension insertion); unknown-field handling differs (Protobuf can preserve/ignore unknown fields; strict formats reject malformed/unknown as specified). D188 chooses strict rejection plus a declared vendor registry, matching D164 and the runtime's fail-closed loader stance. Evidence caliber: Protobuf/CBOR/ASN.1 official snippets verified 2026-12-15; PLC example absence and vendor-allow-list design are model knowledge.
**Long-term account**: A fixes type codes and strict TLV once, lets v2/v3 add standard structured types or declared vendor extensions without changing base variable rows/header descriptor shapes, and keeps the whole extension area under D184's image_sum; fail-closed unknown handling fits safety-oriented PLC behavior. B (critical-bit skip) would amend D164 and create skip/security surface; C (defer TLV) would leave D165/D166/D169 needing later header/version changes. v1 has no extension area; v2 header/loader/compiler consume D188; v3+ new structured/vendor types register schemas/tags and validators.
**Impact**: no code today. Documents updated: `docs/architecture.md` revision note, Format extension mechanism row and Open owed bullet; `docs/contracts/opendiads-bc.md` v2 image layout paragraph, Variable types row and Format extension mechanism row; `docs/modules/runtime/README.md` Format extension mechanism row; `docs/modules/runtime/source-layout.md` D188 note; `docs/plans/rte-phase1/PLAN.md` D164 amendment note and D188 rows.

## D189: Safe values and readback are trusted-manifest-only; boot failure before manifest validation uses port/hardware safe state; readback slots are dedicated write-protected input slots (not forceable) visible at the next input boundary (2026-12-15)
**Status**: accepted (user-adjudicated, adjudication 19 of 29 of the second independent review queue: A). Clarifies D169/D153/D167/D179/D182/D187 trust/timing/direction rules; D178 force filter, D130 forced-hold, D174 tick-boundary I/O and D182 8-byte LTIME pairs stand; no v1 image/opcode change.
**Context**: D169 lets the v2 manifest declare optional per-signal safe values (default 0) and optional output-readback slots/references, applied by the host at stop/boot-failure, with the port collecting readback into input/status slots/ring; D153/D179 distinguish normal joined stop from join-timeout watchdog handoff, D167 requires signed boot, D182 adds 8-byte LTIME pairs. Undefined: where safe values come from when boot verification/load fails before a trusted manifest exists, whether readback is a freely writable/forceable input, whether all safe values switch atomically, and when the program sees readback. The user chose trusted-manifest-only + dedicated unforceable readback slots visible at the next boundary (A) over a separate host-persisted safe-value config (B) or diagnostics-only readback (C).
**Ruling**:
1. **Trusted-manifest boundary**: per-signal safe values and readback declarations apply only when the image has passed D167 verification and load, and its manifest validation passed. The host applies manifest safe values for a normal joined stop (D153), a post-load runtime-fault stop (D130/D169), and a boot failure that occurs after the manifest was validated/loaded. If boot verification, anti-rollback, signature or image load fails **before** manifest validation, the host does not read or trust safe-value/readback data from that image; outputs go to the port/hardware default safe state (de-energized/fixed port-defined safe state, D167/D179 same safety boundary) and the failure cause is recorded; no manifest per-signal safe value is claimed in that branch.
2. **Safe-value application/atomicity**: normal joined stop order remains quiesce -> join -> write unforced declared safe values else zero with forced hold (D130), all under the D143/D173 short section for LTIME eight-byte pairs (D182) -> port final write/hold once (D153); a join-timeout stop performs no host fill/final write (D179). No claim of a controller-wide instantaneous atomic switch of every signal or every frame: a single 32-bit slot is atomic, a multi-slot frame is made coherent by the D154 handshake/port output commit, and the task layer is stopped/joined so runtime tasks cannot observe a half-applied safe set.
3. **Readback slots = dedicated input-direction status slots**: an output-readback slot/reference is a host/port-written, program-read-only input slot (not a writable variable slot); the central manifest allocates it and the loader checks type/range/duplicate/overlap with outputs, variables, status slots and LTIME pairs (an LTIME readback is an 8-byte `{lo,hi}` pair, D182). The program cannot write a readback slot; the loader rejects an output/variable/force declaration on a readback slot (readback slots are excluded from force marks/overlay and from safe-value targets -- a manifest entry trying to force/override a readback slot is rejected at load). The program reads the actual measured readback value as a normal read-only input.
4. **Readback timing**: while running, after each cycle's egress/final output write the host/port samples the actual output into the readback input slot/status/ring; the value is published at the next controller tick/input boundary (D174/D150), so the program sees the previous cycle's output readback in the next input snapshot -- never a same-tick feedback path. At a normal joined stop, after the port's final output write the port may collect readback into readback slots/status/ring as part of stop closing, followed only by status/fault records (D153); readback collection never alters outputs, force/safe values or the stop safe-state order. On the join-timeout branch (D179) or pre-manifest boot failure (item 1), host readback collection is not performed; the port/watchdog safe state owns outputs and status. Readback/mismatch status may be recorded in the ring/diagnostics (D50/D186); the mechanism remains not safety certification (D100/D114/D169).
5. **Validation/defaults**: safe-value default is zero of the type; loader validates value type/range, pair completeness and manifest slots (D187 zone error codes); forced value wins over safe value (D130/D178) and a forced slot is held; a readback slot cannot be forced or have a safe value; manifest schema fields, exact mismatch-status encoding and error identifiers are owed with the v2 manifest/loader spec.
6. **Owed with explicit code approval**: manifest schema fields for safe values/readback direction/pairing; loader checks/rejection rules and D187 identifiers; port readback sampling/collection hooks and next-boundary publication; host stop post-final-write readback collection/closing order; tests: untrusted/unsigned failed-boot image manifest safe value never applied, post-manifest boot failure uses manifest safe values, normal stop forced-hold/LTIME pair/port final write, readback direction/overlap/variable/force/safe rejection, next-boundary readback timing, stop readback after final write, no readback on D179 timeout, ring/status mapping. No v1 image/opcode change.
**Sources**:
- Repo: `.agents/memorys/decisions.md` D50/D100/D114 (diagnostics/not safety certification), D130 (forced hold), D143/D173 (seam), D150/D174 (input boundary/tick), D153/D169 (stop/readback), D154 (frame handshake), D167 (signed boot/boot-failure safe state), D178 (force filter), D179 (join-timeout no host fill), D182 (LTIME pairs), D186 (ring), D187 (error codes); `docs/architecture.md:800`; `docs/contracts/opendiads-bc.md:105`; `docs/modules/runtime/README.md:80`.
- Online, verified 2026-12-15 (search snippets, full pages not opened): Siemens fail-safe modules manual collection (`https://docs.tia.siemens.cloud/r/Fail_safe_modules_Manual_Collection_enUS_21`) and fail-safe digital outputs page (`https://docs.tia.siemens.cloud/r/fail_safe_modules_manual_collection_enus_21/device-specific-information/s7-1200-fail-safe-modules/s7-1200-g2-f-io/sm-1226-f-di-4x/f-dq-2x-2a-ppm/di-2x-24vdc/functions/fail-safe-functions/fail-safe-digital-outputs`: passivation/STOP sends substitute values 0 to fail-safe outputs, channels de-energized, assignment of substitute values not possible for that module; fail-safe DI provides fixed 0 on passivation); Siemens fail-safe manual collection `enUS_20` snippet on dark test disabling/readback of output channels; industry article `https://www.merobix.com/blog/what-is-analog-output-readback-and-fault-state` (output readback/fault state). No official mainstream PLC example found for trusting an unverified image's per-signal safe values on boot failure; per-module configurable vs fixed substitute values vary (model knowledge).
**Community baseline**: fail-safe modules commonly force outputs to fixed de-energized/0 safe values on passivation/STOP and use readback for diagnostics/dark tests; some modules allow configured substitute values, others do not. D189 keeps manifest safe values behind a verified/loaded trust boundary and uses port/hardware fixed safe state before that boundary; readback is a protected diagnostic/input path, not a forceable output or same-tick feedback. Evidence caliber: Siemens official manual snippets and an industry article snippet verified 2026-12-15; per-vendor variance/boot trust boundary is model knowledge/repo rule.
**Long-term account**: A gives one clear trust boundary (unverified image never supplies safe outputs) and a readback path that remains truthful (program/force cannot corrupt it, next-cycle visibility prevents same-tick feedback loops) while keeping D169's capability. B adds a second host-persisted safe-value store/trust chain now for a fine-grained boot-failure behavior no current target demands; C removes program-level readback control use and makes diagnostics ring-heavy. v1 has no manifest safe values/readback; v2 manifest/loader/ports implement D189; v3+ larger I/O/multi-core reuses the same direction/trust/timing rules and can add B later by separate ruling.
**Impact**: no code today. Documents updated: `docs/architecture.md` revision note, Per-signal safe value/readback row, stop/I-O wording and Open owed bullet; `docs/contracts/opendiads-bc.md` Per-signal safe value/readback row and Host I/O stop row; `docs/modules/runtime/README.md` Per-signal safe value/readback row; `docs/modules/runtime/source-layout.md` D189 note; `docs/plans/rte-phase1/PLAN.md` D169 amendment note and D189 rows.

## D190: The controller control block has a public fixed layout under D176 with a core accessor/mutator API in `opendiads_bc.h`; host initializes/owns it, all shared access goes through functions under the seam, and NULL/invalid headers are rejected (2026-12-15)
**Status**: accepted (user-adjudicated, adjudication 20 of 29 of the second independent review queue: A). Completes D131/D145's control-block/accessor contract; D143/D173 seam, D151/D180 tick, D163 capacity, D168 force persistence, D176 ABI pair table, D177 stop/control words, D178 force filter, D179 timeout lifetime, D182 pairs and D187 error identifiers stand; no v1 image/opcode change.
**Context**: D145 puts controller-wide force marks, dropped-write count, stop request/flag/cause and later tick in one host-owned control block pointed to by each program context; D131 says the host reads task data (count, periods, priorities, instruction count, pause/release state) through core accessors and never parses the image task table. D177/D178/D180/D182 add atomic stop/control words, 256-bit force mask/forced values, u64 tick and pair rules, while D176 requires pointer-passed public ABI structs to have exact struct_size/abi_version pairs. Field layout, accessor signatures/thread safety/lifecycle and NULL rules are open. The user chose a public fixed layout plus core accessor/mutator functions in the public header (A) over an opaque handle control block (B) or host direct field access with only task-data accessors (C).
**Ruling**:
1. **Public fixed control-block layout under D176**: the control block is a public pointer-passed ABI struct in `opendiads_bc.h` starting with `u32 struct_size`@0 + `u32 abi_version`@4 (D176 exact-pair table); fixed fields (exact offsets/widths/alignment recorded in the contract/header field table before code, with static size/offset assertions): `odi_u64 tick` (D180, 8 bytes, 4-byte aligned), controller stop/request atomic word u32 (D177), stop cause/status byte/word fields (D145/D179), dropped-write count u32 (D178), 256-bit force-mark bitmap as 8 x u32 atomic words (D178), forced values for the v2 256-signal cap (256 x 4-byte entries, 1KB; future >256 signals uses a new ABI pair), reserved/alignment bytes zero. Each program context appends the control-block pointer per D145/D176; existing v1 ctx layout pairs stay unchanged. D163's RAM budget table is updated to include the control block (roughly 1KB+header/fields).
2. **Core accessor/mutator API declared in `opendiads_bc.h`**: public C functions (no heap, no callbacks, no varargs; return `odi_u8` status/error codes including D187 identifiers; arguments = control-block pointer plus output/input values, task index 0..task_count-1 or defined task id) covering: control-block init/reset/validate (power-cycle/reset clears tick/force/stop/dropped; header validation); tick get and single-authority advance (D180); force mask/forced-value set/read/clear and dropped-write-count read (D178); controller stop request/status/cause set/read (D177/D179); D131 task data getters -- task count, per-task period, priority, instruction count, pause state, release/skip/starved/stuck counters and task identity -- sourced from the core's loaded task structures (host never parses image task-table bytes); host/port task-release reporting API (D149). Signatures/names/error returns fixed in the header/contract before implementation.
3. **Synchronization/thread safety**: every accessor/mutator performs its own D143/D173 synchronization per the field table (short critical section or atomic word; 64-bit tick/LTIME pairs consistent); short critical sections never span a VM step/pass; returned values are consistent snapshots at call time; host and task threads may call concurrently without caller-side locks; accessors never block beyond the short section and never call back into the host; output parameters are written only on success.
4. **Ownership/lifetime/NULL**: the host allocates and zeroes the control block, initializes the D176 header, and attaches it to every task context of one controller before starting; it must outlive the run/stop/same-power-cycle reload/join-timeout (D179: never free/reuse while unjoined threads may access it) until controller reset/power cycle/explicit teardown. Same-power-cycle reload keeps force marks (D168) and continues the controller tick (D180) while per-task counters clear (D111); power cycle/controller reset resets tick/force/dropped/stop via the init/reset API. One block per controller, no file-scope mutable state (T-2); multiple controllers use separate blocks/contexts. A NULL control block is allowed only in legacy v1 single-program mode that uses no v2 task/force/tick/accessor feature; any v2 feature/accessor with NULL, uninitialized or unsupported/misaligned `(abi_version,struct_size)` returns a D187 ABI/argument error and the core never dereferences NULL.
5. **ABI/header**: accessors and control-block layout are in the public consumer header `opendiads_bc.h` (D38/D176); Rust bindings regenerated for the control block + function signatures; existing v1 ABI values unchanged; control block remains host-owned (not serialized/embedded; D176 scope).
6. **Owed with explicit code approval**: contract field/offset table + static assertions; public prototypes/semantics/error returns; host init/attach/teardown callers and bindings; tests for layout/offset/alignment/header validation matrix (unknown/too-small/too-large/misaligned), tick/force/stop/counter accessors under fake seam/OS-fixture concurrency, NULL legacy v1 behavior, multiple controllers, reload/timeout lifetime, D163 RAM budget update and D170 call overhead. No v1 image/opcode change.
**Sources**:
- Repo: `.agents/memorys/decisions.md` D38 (public header), D111 (reload clears per-task state), D131 (host accessors/core never calls host), D143/D173 (seam), D145 (control block), D149 (counters/release reports), D151/D180 (tick), D163 (RAM budget), D168 (force reload/power-cycle), D176 (ABI exact-pair scope), D177 (control/stop words), D178 (force mask/values/dropped count), D179 (timeout lifetime), D182 (64-bit pair), D187 (error codes); T-2 no file-scope mutable state; `docs/architecture.md:697` (control block row), `docs/contracts/opendiads-bc.md:84` (control block row), `docs/modules/runtime/README.md:64`.
- Online, verified 2026-12-15 (search snippets, full pages not opened): FreeRTOS `vTaskGetInfo()` documentation (`https://docs.freertos.org/Documentation/02-Kernel/04-API-references/03-Task-utilities/02-vTaskGetInfo`: fills a caller-provided `TaskStatus_t`/array snapshot; example takes task-count snapshot before reading task states); Zephyr thread runtime stats API (`https://docs.zephyrproject.org/latest/doxygen/html/kernel_2thread_8h.html`: `k_thread_runtime_stats_get(thread, stats)` returns stats via caller struct with status code); opaque-handle C API article (`https://mercemay.com/articles/language-runtimes/ffi-and-interop/opaque-handles-and-ownership/`: typed opaque handles/explicit release/lifetime; community source, used as comparison only). No official mainstream PLC example found for a public fixed-layout controller control block with host-callable accessor/mutator functions (2026-12-15 search); model knowledge/repo-specific.
**Community baseline**: RTOS APIs expose task-state snapshots through caller-provided structures and status codes (`vTaskGetInfo`, `k_thread_runtime_stats_get`); handle designs favor opaque handles with explicit lifetime. D190 keeps a public fixed control-block layout (already ruled D145/D176) but routes shared reads/writes through core accessor/mutator functions so callers do not implement seam/atomic rules. Evidence caliber: FreeRTOS/Zephyr official docs snippets and one community article snippet verified 2026-12-15; PLC control-block API combination is model knowledge/repo-specific.
**Long-term account**: A keeps D145/D157/D176's public host-owned block and exposes all shared state through one validated API set, so host/ports/bindings share synchronization/lifetime/error semantics and v3+ multi-core controllers can hold separate blocks/APIs. B's opaque handle would encapsulate better but contradicts D145/D157/D176 and removes direct layout debugging/bindings; C's host direct atomic field access would scatter seam/ordering rules across every host/binding. Field/RAM growth uses new D176 exact pairs; API additions are append-only/versioned. v1 legacy mode with NULL block remains compatible; v2 tasks/force/tick/accessors consume D190.
**Impact**: no code today. Documents updated: `docs/architecture.md` revision note, Control block row and Open owed bullet; `docs/contracts/opendiads-bc.md` Control block row and Task counters note; `docs/modules/runtime/README.md` Control block row; `docs/modules/runtime/source-layout.md` D190 note; `docs/plans/rte-phase1/PLAN.md` D131/D145 notes and D190 rows.

## D191: High-privilege operations (force, variable write, pause/stop/restart, reload, warm update, boot update) sit behind a host/transport security gateway with authentication, least-privilege roles, replay/freshness protection and fail-closed audit; the core stays security-agnostic (2026-12-15)
**Status**: accepted (user-adjudicated, adjudication 21 of 29 of the second independent review queue: A). Upgrades D100 item 4's trust boundary and turns D37's audit promise into a v2 host/gateway deliverable; D44/D45/D50/D125/D165/D167/D168/D169/D190 stand; core remains no crypto/OS/accounts and no v1 image/opcode change.
**Context**: D100 declares the debug face same-trust-domain until a transport exists and D37 promises force/write audit but nothing implements it, while DAP endpoints, AMW/zenoh bridges, L4a host services and deployment/update tools already provide remote/cross-process faces; D165 warm update, D167 boot-container update, D168 force cleanup and pause/stop/reload requests can change control behavior or programs. D167/D169 keep the core security-agnostic (no crypto/OS, no user database). The user chose a host/transport security gateway with a core-side privileged-operation list (A) over building auth into the core (B) or keeping declarations only (C).
**Ruling**:
1. **Layering**: the core remains security-agnostic (no crypto, no OS calls, no user/account/session storage, no callbacks to host). Authentication, authorization, replay/freshness protection and audit live in the host/transport security gateway; the core exposes operations only through its D190 accessor/mutator API and treats callers as already authorized by the host/port boundary.
2. **Privileged operation list**: force mark/value set/clear (D118/D168), program variable write, pause/resume/single-step/breakpoint modification, host stop/restart requests (D119/D148), image reload, D165 warm update, D167 boot-container update/slot-switch trigger, and security/deployment configuration changes affecting execution are high-privilege writes. Read-only monitoring/log reads are a separate lower-privilege class whose auth requirement follows the deployment profile; the host security gateway groups all D190 calls by this classification (core API does not authenticate).
3. **Remote/cross-process gateway requirements**: every remote/cross-process entry -- DAP over TCP/WebSocket/network, AMW/zenoh signal bridge, L4a host services, deployment/update tools -- must authenticate the principal (token or mTLS/X.509 certificates/trusted channel; never plaintext credentials or hardcoded secrets), authorize by least-privilege roles (at least viewer/operator/engineer/admin, operation-to-role matrix declared in deployment config), protect message confidentiality/integrity via TLS/secure channel or equivalent, and provide replay/freshness protection (session/challenge/monotonic sequence/time window), session expiry/revocation and certificate/token trust-list rotation. Default-deny network exposure: an unauthenticated/plaintext remote control request is rejected; the `None`-equivalent security policy is disabled when a secure policy is available.
4. **Local trust/simulation modes**: same-process/stdio local debugging and embedded C API calls may use an explicit `local-trust` mode declared in deployment/platform profile; production hardware with D167 signed boot must not silently default to unauthenticated remote control. Unsigned/unauthenticated simulation mode is an explicit non-production flag (analogous to D167 unsigned simulation mode) and cannot be mistaken for production. deployment.yaml/platform.yaml declares the security profile (`simulation`/`local-trust`/`remote-secured`), DAP endpoint exposure/auth, remote-bridge auth/freshness settings, principals/roles and audit sink/policy.
5. **Audit (D37/D100 item 5)**: every high-privilege operation (allowed or denied) produces a structured, append-only/tamper-evident host audit record before/after execution with principal/role/session/source, action, target (controller/task/program/signal/force value and before/after value), time/tick, result and deny/failure reason; audit storage is separated from or correlated with the diagnostic ring/logs (D50/D186) and access-controlled. Remote high-privilege writes are fail-closed if the audit record cannot be written (a local simulation profile may declare an explicit exemption); secrets/credentials are never logged. D167 boot-update/slot-switch triggers go through the same gateway+audit while port/bootloader retains cryptographic verification.
6. **Contract/config**: the host security gateway interface/config schema, role/operation matrix, DAP/zenoh/L4a/deploy-tool integrations and audit-log implementation are specified and declared in the deployment/platform configuration; default profile denies remote control; no hardcoded secrets (C-security); denial/replay/audit-failure return explicit errors.
7. **Owed with explicit code/host approval**: security gateway interface and config schema; role/operation matrix; DAP/zenoh/AMW/L4a/deployment tool auth+audit integration; audit-log implementation (using the host audit design as reference); tests for unauthenticated/plaintext remote rejection, role denial, replay/freshness rejection, audit-failure fail-closed, denied-attempt auditing, simulation/profile gating, local-trust declaration, no-secret-in-logs and signed-boot interplay. No core/image/opcode change; host/L4/port work.
**Sources**:
- Repo: `.agents/memorys/decisions.md` D37/D100 (audit/trust boundary), D44/D45 (zenoh/plugin host faces), D50/D186 (logs/ring), D125 (host duties), D165/D167/D168/D169 (update/boot/force/security posture), D190 (control-block accessor API); `docs/architecture.md:493-495,:954-957`; `docs/modules/runtime/README.md` host duties row; `docs/contracts/opendiads-bc.md` machine-model host rows.
- Online, verified 2026-12-15 (search snippets, full pages not opened): IEC 62443 overview (`https://syc-se.iec.ch/deliveries/cybersecurity-guidelines/security-standards-and-best-practices/iec-62443`, `https://www.isa.org/standards-and-publications/isa-standards/isa-iec-62443-series-of-standards`: zones/conduits, security levels SL-C/SL-T/SL-A, access control); OPC UA security architecture/practical guidelines (`https://reference.opcfoundation.org/specs/OPC-10000-2/4`, `https://opcconnect.opcfoundation.org/2018/06/practical-security-guidelines-for-building-opc-ua-applications`: X.509 certificate/user auth, SecurityPolicy/UserTokenPolicy, `None` disabled when secure policy available, least privilege, certificate trust/revocation); Trusted Firmware ADAC (`https://tf-m.docs.trustedfirmware.org/en/latest/integration_guide/services/tfm_adac_integration_guide.html`: strong authentication restricts debug access to authorized entities, challenge-response/debug credentials, lifecycle-aware domains). No mainstream PLC bytecode-core example found for built-in user authentication (model knowledge).
**Community baseline**: Industrial security organizes zones/conduits/security levels/least privilege (IEC 62443); OPC UA uses secure channels, certificates, user tokens and disables `None` when possible; debug access uses strong authentication (ADAC). D191 puts these controls at the host/transport gateway while keeping the execution core security-agnostic. Evidence caliber: IEC SyC/ISA, OPC Foundation, Trusted Firmware snippets verified 2026-12-15; core-auth absence is model knowledge.
**Long-term account**: A keeps the C89 core small and portable, makes all high-privilege entry points share one auth/role/audit boundary, and lets v3+ cloud/multi-controller deployments map zones/conduits to gateways without touching the core ABI. B would add crypto/session state to the core and conflict with D167/D169/cross-port consistency. C leaves remote debug/force/update unauthenticated and D37 audit unsatisfied until productization, forcing API/config/audit retrofits later. Local-trust/simulation profiles remain explicit escape hatches for development/tests.
**Impact**: no code today. Documents updated: `docs/architecture.md` revision note, debug/auth box and trust-boundary Open item; `docs/contracts/opendiads-bc.md` Privileged operations/security gateway row; `docs/modules/runtime/README.md` Privileged operations/audit row; `docs/modules/runtime/source-layout.md` D191 note; `docs/plans/rte-phase1/PLAN.md` D37/D100 notes and D191 rows.

## D192: Runtime capacity is a public odi_runtime_caps struct (D176 exact pair) passed by the host to v2 load/init; each port publishes a measured RAM budget table; the loader enforces capacity and the host/deployment tool enforces the RAM budget (2026-12-15)
**Status**: accepted (user-adjudicated, adjudication 22 of 29 of the second independent review queue: A). Completes D163; D33 load parameter discipline, D79 task table, D135 OS thread footprint, D137/D161/D182 slot types, D146/D172 priority/peer capacity, D184 constants, D186 task id, D187 error identifiers, D190 control-block size and D173 seam stand; no v1 image/opcode change.
**Context**: D163 defines structural count widths, per-port actual capacities and a fixed+per-item RAM budget table with loader over-capacity rejection, but does not say how the port's capacity reaches the core loader (the core calls no port except D173's sync seam), leaves the count widths/structural maxima implicit, and uses guessed RAM figures (~1KB per-task stack) that conflict with measured OS thread footprints (D135: 8.5-17.8KB RSS/thread on Linux, 384B-1.25KB estimated on Cortex-M) and D190's ~1KB+ control block/forced values. The user chose a public caps struct passed by the host plus measured per-port RAM tables and two-level enforcement (A) over compile-in port headers/seam queries (B) or documentation-only/no loader check (C).
**Ruling**:
1. **Structural field widths/maxima fixed in contract/header**: task_count u16 (max 65535; port capacity lower), program_count u16, programs_per_task u16, variable_count u16 (v2 <=256 signal slots), signal slot count u16 (v2 max 256; LTIME counts as 2 slots per D161/D182), constant_count u32 with loader cap <=65536 (D184 idx16 range), extension_count u32 bounded by image/port, task/program IDs u16 (matches D186 task_id), priority range 0-48 (D92), ring capacity u32 declared by host/platform (not an image field). Exact field/offset table and static assertions land in contract/header before code.
2. **Public `odi_runtime_caps` struct under D176**: pointer-passed public ABI struct with leading `u32 struct_size`/`u32 abi_version` exact-pair table (unknown/too-small/too-large/misaligned rejected per D176); fields include max_tasks, max_programs_per_task, max_programs, max_variables, max_constants, max_extensions, max_signal_slots (<=256), max_ring_records, plus port capability declarations needed by load rules (usable OS priority levels and peer-support declaration for D146/D172; exact field names/types fixed in header/contract). The host obtains these values from the port/platform declaration (platform.yaml/port README/port-provided config) and passes a pointer to the v2 load/init API; the core never calls a port for caps (D24/D173). NULL caps are allowed only for legacy v1 load; v2 load with NULL/uninitialized/invalid caps returns a D187 ABI/argument error; caps values above structural maxima are rejected as invalid caps.
3. **Loader enforcement**: v2 load validates every task/program/variable/constant/extension/signal-slot count and pair/overlap (LTIME=2 slots) against both structural maxima and the passed caps; OS priority/peer capability rules (D146/D172) use the caps declarations; over-capacity images are rejected with distinct D187 zone identifiers before arming the ctx (ctx remains un-armed). Ring capacity (host-configured) is checked against max_ring_records by the host/port/ring init path or deployment check, not an image field. Errors distinguish structural format violations from port-capacity exceedance.
4. **Per-port measured RAM budget table**: every port publishes a fixed+per-item table in its README and architecture/platform docs with measured/derived numbers and their source (tool/target/compiler config): fixed core/runtime/static/control-block (D190 ~1KB+ forced values), optional output image, per program ctx (48/64B D157), per task (bare metal: ctx+snapshot+shared stack; OS port: ctx+snapshot+measured thread stack+TCB/TLS/FPU context), per signal slot 4B (LTIME 8B), per constant 4B, per extension byte, per ring record 32B (D186), per bus/protocol buffer. Guesses like ~1KB per task stack are removed; values must come from measured stack-usage/RAM tools or port declarations. The old "20KB board count" is replaced by an example formula recomputed from the table, not a hardcoded claim.
5. **Host/deployment RAM check**: the host/deployment tool reads platform.yaml (port total RAM/budget and caps), computes fixed + sum(per-item x image/host counts) including per-task stacks and control block, and rejects over-budget configurations before deployment with a separate host/budget error; this complements the loader's structural/capacity fail-fast. The core performs no allocation and only checks capacity; host/port allocates control block/ring/signals/stacks per the budget.
6. **256-signal cap, LTIME two-slot counting, v2 no heap** stand; caps must be <= structural maxima; a port may declare lower limits. Future >256 signals or new classes use a new ABI/image pair and updated tables.
7. **Owed with explicit code approval**: contract field/width + `odi_runtime_caps` layout/API v2 load parameter; header/static asserts/bindings; caps validation matrix; loader capacity checks + D187 identifiers; port RAM budget table template and actual numbers for bare-metal/Linux (future ports before claiming real outputs); platform.yaml budget checker; tests over-capacity per class/structural maxima/invalid caps pair/NULL legacy v1/caps>max, host budget calculation and D163 doc/20KB example replacement. No v1 image/opcode change.
**Sources**:
- Repo: `.agents/memorys/decisions.md` D33/D79 (load/task table), D92/D146/D172 (priority/peer capacity), D135 (measured OS thread footprints), D137/D161/D182 (slot types/LTIME two slots), D157/D176 (ABI pairs), D163 (base capacity/RAM ruling), D184 (constant count/idx16), D186 (task id), D187 (error IDs), D190 (control block size), D173 (seam); `docs/architecture.md:832`; `docs/contracts/opendiads-bc.md:117`; `docs/modules/runtime/README.md:74`; `docs/plans/rte-phase1/PLAN.md:252`.
- Online, verified 2026-12-15 (search snippets, full pages not opened): Zephyr Thread Stack APIs (`https://docs.zephyrproject.org/latest/doxygen/html/group__thread__stack__api.html`: K_THREAD_STACK_DEFINE/K_KERNEL_STACK_DEFINE static per-thread stack sizes); FreeRTOS Customization (`https://docs.freertos.org/Documentation/02-Kernel/03-Supported-devices/02-Customization/#configminimal_stack_size`: configMINIMAL_STACK_SIZE sizes only idle task; application tasks sized separately); IAR stack usage analysis (`https://www.iar.com/knowledge/learn/stack-usage-analysis`: create a linker-visible RAM budget before assigning stacks, include every stack and competing allocation); ESP-IDF Minimizing RAM Usage (`https://docs.espressif.com/projects/esp-idf/en/stable/esp32/api-guides/performance/ram-usage.html`: -fstack-usage and worst-case stack sizing). No official PLC bytecode-runtime example found for a host-passed runtime-caps struct plus per-port measured RAM tables (2026-12-15 search); that combination is repo-specific/model knowledge.
**Community baseline**: RTOS/toolchain practice sizes stacks per thread/port and requires a measured, linker-visible RAM budget including all stacks/allocations; static per-port stack/RAM declarations are normal. D192 formalizes those in one host-passed caps struct for loader checks and a measured per-port budget for deployment checks. Evidence caliber: Zephyr/FreeRTOS/ESP-IDF official docs and IAR article snippets verified 2026-12-15; PLC caps-struct combination absence is model knowledge.
**Long-term account**: A gives ports a single explicit capability surface (host-passed caps, structural maxima in contract) and moves platform-dependent RAM numbers (especially OS thread stacks) to measured per-port tables, letting bare-metal and OS ports share load/check rules without guessing; v3+ new ports/configs add caps/rows, not core changes. B would deepen core-port coupling and break D24/D173 layering/multi-config/simulator scenarios; C would retract D163's fail-fast loader protection and defer capacity failures to runtime. The 256-slot cap and LTIME two-slot accounting stay explicit, and future growth uses new pairs/versions.
**Impact**: no code today. Documents updated: `docs/architecture.md` revision note, Capacity and RAM budget row and Open owed bullet; `docs/contracts/opendiads-bc.md` Capacity and RAM budget row + Runtime caps row; `docs/modules/runtime/README.md` Capacity and RAM budget row; `docs/modules/runtime/source-layout.md` D192 note; `docs/plans/rte-phase1/PLAN.md` D163 amendment note and D192 rows.

## D193: The central bus/device manifest is versioned host/deployment configuration validated by a host validator that emits a compact slot/direction table passed to v2 load; heartbeat u32 wrap uses change/modulo-delta and stale thresholds use controller ticks; first refresh starts stale (2026-12-15)
**Status**: accepted (user-adjudicated, adjudication 23 of 29 of the second independent review queue: C). Completes D155; D24/D125 core protocol-agnostic, D40/D41/D44 deployment/platform config, D123/D163/D192 slot/capacity checks, D153/D174/D180 boundary/tick, D176 ABI pairs, D182 pair slots, D187 errors, D189 readback rules and D141 ring BUS stand; no image/opcode change (new v2 load parameter/table).
**Context**: D155 has each persona declare status/heartbeat layout and a central bus/device manifest allocate slots, with the loader checking uniqueness/no-overlap/range/direction and refresh/stale/fault fields, but the manifest is host/deployment configuration while the core loader never parses YAML/protocols; D155's "loader" has no defined layer. Putting the manifest in the image binds program images to deployment bus topology; putting it only in host config leaves raw `SIG` writes to read-only status slots unenforced by the core. Heartbeat u32 wrap and stale-threshold units/first-refresh state are also undefined. The user chose the hybrid: host manifest + validator emits a compact slot/direction table passed to v2 load (C).
**Ruling**:
1. **Manifest location/schema**: the central bus/device manifest is host/deployment configuration (deployment.yaml/platform.yaml or a referenced bus-manifest section/file), not part of the bytecode image. It has a versioned schema and fields: bus/device id, persona/protocol id, slot indices and direction, status/heartbeat and optional per-slave/group status slots, refresh period (whole microseconds or controller ticks), stale threshold (ticks or refresh periods), heartbeat encoding, fault/substitute values and `ODI_RING_BUS` record settings; unknown/malformed schema version is rejected by the host validator.
2. **Host validator + compact table**: a host-side validator/CLI (not the core) checks schema, uniqueness/no-overlap/range/direction, consistency with the image variable table, D192 caps (<=256 signal slots, LTIME=2 slots), D163 capacity, D189 readback/safe slot rules and status/readback non-forceability; it emits a compact resolved slot/direction table (pointer-passed public ABI struct/array under D176 with leading struct_size/abi_version exact pair) passed as an additional v2 load parameter alongside D192 caps. The core never parses YAML/protocol metadata; it only mechanically validates the table against the image/caps: entries in range, no overlap, valid direction/owner, and program `SIG` writes or variable-table writable mappings targeting read-only status/heartbeat slots are rejected at load with D187 zone errors (ctx stays un-armed). An absent/empty table (count 0) is allowed for images without buses. Host/protocol is the sole writer of status/heartbeat slots; the program reads them as normal inputs; force overlays/safe values/readback declarations are rejected on status slots.
3. **Publishing order**: the host/protocol writes status/heartbeat/input values during the bus input copy before the controller-tick input boundary snapshot (D153/D174); the program sees them in the next input snapshot; status/stale/fault updates are part of the host bus-copy step, not a task-side write; detailed per-slave faults use `ODI_RING_BUS` (D141/D186).
4. **Heartbeat/stale semantics**: the u32 heartbeat increments by +1 modulo 2^32 on each successful refresh and wraps naturally; liveness uses a value change or modulo-2^32 delta/successful-refresh sequence, never absolute equality of the counter. Before the first successful refresh a bus/status is stale/not-ready (not healthy); reset/reinit sets heartbeat to its declared initial value and stale state. A stale threshold is declared in controller ticks or refresh periods and evaluated against the D180 u64 controller tick delta (wrap-safe via D175 helpers): no successful refresh/change for the threshold sets bus state stale/fault bits, applies the persona-declared fault/substitute input behavior, and records/logs per persona; recovery on the next successful refresh clears stale/records recovery per persona declaration (default documented). Stale/fault state is host/protocol-owned; the core does not compute protocol heartbeat.
5. **Validation/errors**: host config/schema validation errors are reported by the host tool (with clear path/rule); core table errors use distinct D187 load-zone identifiers (table header/unknown version/misaligned/range/overlap/direction/read-only write); no shared generic code. Persona READMEs must declare refresh period, heartbeat encoding/wrap note, stale threshold, fault/substitute behavior and ring record layout; the manifest validator enforces the declared values.
6. **Owed with explicit code approval**: versioned manifest schema + validator/CLI + generation of the compact slot/direction table; D176 table struct/API load parameter; core table validation/program-write rejection + D187 identifiers; heartbeat u32 change/modulo-delta stale helper/host bus-copy integration; persona README templates; tests for schema uniqueness/overlap/range/direction/LTIME 2-slot/caps/status-write rejection/force-safe rejection, heartbeat wrap 0xFFFFFFFF->0, unchanged-counter stale, first-refresh stale, stale fault/substitute/ring logging, refresh-before-boundary snapshot, recovery, invalid schema/table errors. No v1 image/opcode change.
**Sources**:
- Repo: `.agents/memorys/decisions.md` D40/D41/D44 (yaml families), D24/D125 (core protocol-agnostic/personas), D123/D163/D192 (variable/slot/caps checks), D141/D186 (BUS ring), D153/D174/D180 (bus copy/tick boundary/tick count), D155 (base bus status ruling), D161/D182 (LTIME two slots), D176 (ABI table), D187 (errors), D189 (readback/safe slots); `docs/architecture.md:843-844`; `docs/contracts/opendiads-bc.md:112`; `docs/modules/runtime/README.md:66`.
- Online, verified 2026-12-15 (search snippets, full pages not opened): Beckhoff EtherCAT WcState/Working Counter (`https://infosys.beckhoff.com/content/1033/ethercatsystem/2469132171.html`, `https://infosys.beckhoff.com/content/1033/tcsystemmanager/1089009035.html`: WcState working counter and SM/PDI watchdog/state machine diagnostics); CANopen heartbeat/NMT (`https://canopen.readthedocs.io/en/stable/nmt.html`, `https://webhelp.kollmorgen.com/akd2g/english/content/AKD2G%20CANopen/CANopen_06_04_08%20Heartbeat.htm`: cyclic heartbeat producer/consumer timeout, monitoring starts after first heartbeat, node-guarding toggle bit, timeout margin over arbitration/scheduling); Siemens PROFINET watchdog time (`https://docs.tia.siemens.cloud/r/en-us/v21.1/editing-devices-and-networks/creating-configurations/configuring-profinet-io/configure-profinet-io/setting-the-watchdog-time`: configurable watchdog time, watchdog error diagnostic). No mainstream PLC bytecode-core example found for a host-validator-generated slot table passed to core load (2026-12-15 search); that hybrid is repo-specific/model knowledge.
**Community baseline**: fieldbus protocols use status/working-counter/heartbeat plus configurable watchdog timeouts and diagnostic status (EtherCAT WcState/watchdog, CANopen heartbeat consumer timeout starting after first heartbeat, PROFINET watchdog); bus configuration lives in engineering/deployment config and protocol stacks/drivers instantiate it. D193 keeps manifest/validator in host/deployment, passes only a compact mechanical slot/direction table to core load for runtime enforcement. Evidence caliber: Beckhoff/Siemens/CANopen doc snippets verified 2026-12-15; hybrid table design absence is model knowledge/repo-specific.
**Long-term account**: C keeps program images independent of deployment bus topology (changing buses/slots changes manifest/table, not image), keeps core protocol-agnostic, yet gives the loader runtime range/overlap/direction enforcement and rejects program writes to read-only status/heartbeat slots. A would bind images to buses and put protocol metadata in core; B would lose runtime direction enforcement. Heartbeat modulo-delta/first-stale/stale-tick rules scale to redundant/multi-bus/RTOS ports; v1 has no bus manifest; v2 first bus persona defines the schema/table; v3+ new buses extend schema/tables without image/core protocol changes.
**Impact**: no code today. Documents updated: `docs/architecture.md` revision note, Bus status slots row and Open owed bullet; `docs/contracts/opendiads-bc.md` Bus status slots row (manifest/host validator/table/heartbeat rules); `docs/modules/runtime/README.md` Bus status/heartbeat row; `docs/modules/runtime/source-layout.md` D193 note; `docs/plans/rte-phase1/PLAN.md` D155 amendment note and D193 rows.

## D194: Event-bound tasks use a single pending latch per task plus arrival/coalesced/discarded counters; events are consumed atomically at the input-image boundary, same-boundary period+event releases coalesce into one ready, and reload/stop/power-cycle clear the latch (2026-12-15)
**Status**: accepted (user-adjudicated, adjudication 24 of 29 of the second independent review queue: A). Completes D150/D107/D111/D112's event-latch/coalescing/clear semantics; D115 dispatch order, D143/D173 seam, D149/D190 counters/accessors, D174 tick boundary, D176 ABI pair, D177 control word and D163 memory stand; no v1 image/opcode change.
**Context**: D107/D112/D150 make an event a data-less trigger, discard events against ready/running/paused tasks, and latch between-boundary events to the next input-image boundary snapshot, but do not define the latch representation (bit/counter/queue), multiple events coalescing, same-boundary period+event release behavior, clear timing or boundary ordering. The user chose a single pending bit per event task with arrival/coalesced/discarded counters and atomic boundary consumption (A) over a bounded per-task event queue (B) or level/status-task mode replacing edge events (C).
**Ruling**:
1. **Event state**: an event-bound task has one `pending` bit plus three counters -- `events_raised`, `events_coalesced`, `events_discarded` (widths/overflow rules per the D173 field table; readable through D149/D190 accessors). The pending bit lives in the D177 per-task atomic control/status word reserved bit or a dedicated event-state field in a D176 exact-pair layout; exact placement is fixed in the contract/header field table before code. No event payload (D112) and no per-task event queue.
2. **Raise semantics**: raising an event for a task that is not ready/running/paused: if pending=0 set pending=1; if pending=1 leave it set and increment `events_coalesced`; `events_raised` increments on every valid raise. Raising while the task is ready/running/paused (including paused per D111) does not latch: increment `events_discarded`. All bit/counter updates use the D143/D173 seam atomic/short-section rule (D177); the host/port/core event-raise API validates the task id/index (D190 style) and returns an error when the controller is stopped/not loaded.
3. **Boundary consumption order**: at each controller tick/input-image boundary (bare-metal tick; OS port tick/input boundary D174): host performs bus input copy + force overlay and detects/collects events caused by that input update -> publishes the boundary snapshot (D150) -> atomically consumes pending for each event-bound task in task-table order: if the task is not ready/running/paused, clear pending and issue one event release (make it ready); if it is already ready/running/paused (including a period release due at this same boundary), clear pending and count the event release as discarded per D107. A period release and an event release at the same boundary produce ONE ready state (the task does not run twice); dispatch order remains priority then task-table order (D115). Pending is consumed/cleared whether accepted or discarded.
4. **Latch vs boundary timing**: an event raised from a change detected before the boundary snapshot is latched to that boundary (so the released event task reads a snapshot that contains the triggering change); an event raised after the boundary snapshot (host between ticks, an interrupt, or a task during the tick) latches to the next boundary. An event carries no data (D112); signals changing twice in one interval expose only their last value; the event task reads the current boundary snapshot, not a live copy.
5. **Lifecycle/clear**: reload clears the pending bit and all event counters (D111 new run); a paused task does not keep events, resume never replays them (D111); while the controller is stopped, raise requests are rejected/ignored and never latched (no task runs); power cycle/controller reset clears pending/counters; no event state survives a stop/reload across runs.
6. **Owed with explicit code approval**: pending bit/counter placement in the D176 layout/field table; event-raise API declarations and host/port/interrupt integration; boundary consumption implementation in `src/task.c`/host; counter widths/overflow/reset/accessors; tests for single short pulse, multiple pre-boundary events coalesced with counts, ready/running/paused discard counts, same-boundary period+event single release, snapshot containing trigger, post-boundary event next boundary, reload/stop/power-cycle clear, stopped raise rejection and D170 overhead. No v1 image/opcode change.
**Sources**:
- Repo: `.agents/memorys/decisions.md` D107/D111/D112 (events/ready/paused/discard/no data), D115 (dispatch order), D131/D149/D190 (counters/accessors), D143/D173 (seam), D150/D153/D174 (input boundary/bus copy/tick boundary), D163 (memory), D176/D177 (ABI/control word); `docs/architecture.md:800-801`; `docs/contracts/opendiads-bc.md:106`; `docs/modules/runtime/README.md:103-105`.
- Online, verified 2026-12-15 (search snippets, full pages not opened): CODESYS Object: Task (`https://content.helpme-codesys.com/en/CODESYS%20Development%20System/_cds_f_reference_task.html`: Event task starts on rising edge of Boolean global variable; rising edges can be missed if scheduler sampling is too low; Status task runs while variable TRUE and the task resets the variable, avoiding missed events); CODESYS External Event Task (`https://content.helpme-codesys.com/en/CODESYS%20Control/_rtsl_extension_external_event_task.html`: external event triggers task, message content irrelevant). No official mainstream PLC example found for a per-task pending-bit/arrival-coalesced-discard counter contract or a per-task event queue default (2026-12-15 search); queue/counter details are model knowledge/repo-specific.
**Community baseline**: mainstream PLC event tasks trigger on a Boolean/rising edge and discard/coalesce while busy; CODESYS explicitly notes short pulses can be missed by event tasks and offers a Status task held TRUE until reset as the no-miss alternative. D194 keeps data-less edge events with an internal 1-bit pending latch + explicit coalesced/discarded counters, leaving queues/counters to data logic (D18 counters/FIFO). Evidence caliber: CODESYS official help snippets verified 2026-12-15; pending/counter contract absence is model knowledge.
**Long-term account**: A gives bounded O(1) per-task event state, deterministic boundary semantics, and auditable coalesce/discard counters without queue RAM/overflow/wakeup complexities; applications needing every pulse use counters/FIFO/buffers (data plane), not event task queueing. B would add per-task queue depth/config/overflow policy and complicate D107 busy-discard/boundary rules; C would replace D107/D112/D150's edge-event model with level/status-task semantics and require producer/task handshakes everywhere. v1 has no event tasks; v2 task.c/OS ports implement D194; v3+ multi-core keeps the same per-task pending bit/boundary rule per core.
**Impact**: no code today. Documents updated: `docs/architecture.md` revision note, event rows and Open owed bullet; `docs/contracts/opendiads-bc.md` Event input boundary row (latch/counters/boundary/order/clear rules); `docs/modules/runtime/README.md` Event-triggered tasks/data/boundary rows; `docs/modules/runtime/source-layout.md` D194 note; `docs/plans/rte-phase1/PLAN.md` D150 amendment note and D194 rows.

## D195: Core-owned per-task counters are u32 saturating, updated under the seam with a release-report API and local step-delta publication; reload resets them, stop preserves them for post-mortem, and the host keeps tick schedule/late-tick counts (2026-12-15)
**Status**: accepted (user-adjudicated, adjudication 25 of 29 of the second independent review queue: A). Completes D149's counter ownership/reset/width/sync rules; D84/D95/D108/D111/D116/D121/D129 semantics, D143/D173 seam, D176 ABI pair, D177 control words, D187 errors, D190 accessors/control block and D194 event counters stand; no v1 image/opcode change.
**Context**: D149 says the core task layer owns all per-task counters (releases, busy/pause skips, stuck/no-progress, overrun/starvation, per-pass instruction count and dispatch mark), hosts/ports report releases, host reads via D131/D190 accessors under the seam, and host keeps tick schedule/late-tick counts; D190 adds the control-block/accessor API. Counter widths/overflow, release-report synchronization/order, per-step instruction-count update cost/visibility (especially OS ports with preemptive threads/no quantum), reload/stop/power-cycle reset scope and host-vs-core counter boundaries are undefined. The user chose u32 saturating counters with release-report API and local step-delta publication (A) over u64 every-step shared updates (B) or u32 wrapping counters (C).
**Ruling**:
1. **Core ownership and widths**: all per-task counters listed by D149 plus D194 event counters are core-owned `odi_u32` saturating counters (increment stops at 0xFFFFFFFF; no wrap, never silently resets): releases, busy skips, pause skips, stuck/no-progress release counter/window, overrun/starvation count, per-pass instruction count, dispatch mark, events_raised/events_coalesced/events_discarded (D194). A saturated value reads as 0xFFFFFFFF (saturation visible, no wrap); counters never decrease except reset-selected scope below. Counters live in core task state/control-block fields per D176/D177/D190 field table and are readable only through D190 accessors.
2. **Release report API and synchronization**: the host/port tick or task timer calls the core release-report function (D190 API) once per due release, with task-id/index validation; the function executes under the D143/D173 short section/atomic rule and atomically increments `releases`, applies D84 busy-skip, D95/D111 pause-skip, D116/D129 stuck/starved/overrun state and ready/pending updates, using the same lock/atomic order as dispatch/release decisions. Releases due at the same boundary are reported in priority then task-table order (D115/D172); duplicate/extra reports count as ordinary releases subject to busy/pause rules; reports while stopped/not loaded return a D187 error and do not change counters/state. The scheduler/dispatch decisions never race the report increments.
3. **Instruction count/dispatch mark and local delta publication**: the executing task's thread/context keeps the authoritative local per-pass instruction count and increments it per executed instruction without a shared lock; D80/D132 bound checks use this local count. To keep host accessors and D108/D116/D129 progress checks consistent without per-step shared writes, the task publishes its accumulated delta/absolute count into the shared core counter under the seam at every dispatch/slice boundary (bare metal D93/D121), at pass end, pause/fault/stop, at each controller tick boundary while running, and when a `publish-request` bit is set by the release-report/accessor path; a running task observes the request at its next step boundary and publishes before continuing. Accessors return the latest published snapshot (documented granularity: at most the current step/slice/native-block window unpublished; native blocks remain unbounded per D114). Dispatch writes the dispatch mark to the published count at dispatch; per-pass count/mark reset at pass boundary and on reset.
4. **Reset/lifecycle**: a reload resets all per-task counters, instruction count, dispatch mark, event counters and publish state via the core reset path (D111 new run), not via host direct writes; controller stop preserves the counters/marks for post-mortem access until reload (D119/D120/D190), while no new releases/instructions update them; power cycle/controller reset clears them with the control-block reset (D190/D168). Host tick schedule, late-tick and skipped-tick counts remain host-owned (D149/D109) and are not core task counters.
5. **Accessor snapshots**: D190 accessors/control-block fields return consistent published counters under the seam (atomic/short-section copy); saturation/max values and reset behavior are documented; task-index validation returns D187 errors; no heap/callback.
6. **Owed with explicit code approval**: exact counter field layout/types in D176/contract header; saturating increment helpers; release-report API and scheduler integration/order; local step-delta publish/publish-request protocol in `src/task.c`/OS-port step loop; reset/reload/stop/power-cycle hooks; accessors/bindings; tests counter saturation at UINT32_MAX, release busy/pause/stuck/starved/overrun counts and same-tick order, instruction count/mark/delta publication and publish-request latency, accessor snapshot, reload reset/stop preserve/power-cycle clear, stopped report rejection, duplicate reports, D170 per-step/publish overhead. No v1 image/opcode change.
**Sources**:
- Repo: `.agents/memorys/decisions.md` D80/D121/D132 (instruction bound/count/mark), D84/D95/D108/D111/D116/D129 (release/skip/pause/stuck/starved), D109/D149 (host tick counts/core counters), D114 (native block unbounded), D119/D120 (stop records/lifetime), D131/D190 (accessors/control block), D143/D173 (seam), D176/D177 (ABI/control words), D187 (errors), D194 (event counters); `docs/architecture.md` Task counters row; `docs/contracts/opendiads-bc.md` Task counters row; `docs/modules/runtime/README.md` Task counters row.
- Online, verified 2026-12-15 (search snippets, full pages not opened): FreeRTOS Run Time Statistics (`https://www.freertos.org/Documentation/02-Kernel/02-Kernel-features/08-Run-time-statistics`: `configGENERATE_RUN_TIME_STATS`, timer configuration for run-time counters); Zephyr thread runtime stats (`https://docs.zephyrproject.org/latest/doxygen/html/kernel_2thread_8h.html`: `CONFIG_SCHED_THREAD_USAGE`, `k_thread_runtime_stats_enable()`, `k_thread_runtime_stats_get()` snapshot into caller struct); Linux delay accounting/taskstats (`https://docs.kernel.org/accounting/delay-accounting.html`, `https://docs.kernel.org/accounting/taskstats-struct.html`: per-task cumulative counter fields/records). No mainstream PLC runtime example found for a local per-pass instruction count published by delta with a publish-request bit (2026-12-15 search); that protocol is repo-specific/model knowledge.
**Community baseline**: RTOS/kernel task statistics use per-task counters/snapshots (FreeRTOS run-time stats optionally enabled; Zephyr per-thread runtime stats with enable/reset/get; Linux per-task cumulative delay/taskstats counters). D195 chooses u32 saturating counters and local step-count delta publication to avoid per-instruction shared writes/lock cost while keeping accessor snapshots and release decisions consistent. Evidence caliber: FreeRTOS/Zephyr/Linux official docs snippets verified 2026-12-15; local-delta publish-request protocol absence is model knowledge/repo-specific.
**Long-term account**: A bounds per-step overhead to local increments plus periodic/publish-request seam updates, makes counter overflow unmistakable (saturation), and keeps release/scheduler state atomic under the seam; host tick counters stay separate. B (u64 counters updated every step under seam) removes wrap/overflow but adds lock/atomic cost on every interpreted instruction and 64-bit helper/copy cost, hurting D170; C (u32 wrapping) makes long-run counts ambiguous at ~49 days/1kHz and can look like regressions/zeros. v1 has no task.c; v2 task.c/OS ports implement D195; v3+ multi-core keeps per-core task counters and the same publish/accessor rules.
**Impact**: no code today. Documents updated: `docs/architecture.md` revision note, Task counters row and Open owed bullet; `docs/contracts/opendiads-bc.md` Task counters row; `docs/modules/runtime/README.md` Task counters row; `docs/modules/runtime/source-layout.md` D195 note; `docs/plans/rte-phase1/PLAN.md` D149 amendment note and D195 rows.

## D196: D104/D170 acceptance requires a declared target profile and worst-case case matrix, on-target cycle-counter measurement of each task's longest pass repeated at least 100 times, overhead accounting, and at least 20% margin against every task's period; formal WCET stays a separate certification phase (2026-12-15)
**Status**: accepted (user-adjudicated, adjudication 26 of 29 of the second independent review queue: A). Completes D170's acceptance procedure; D104 stands as the condition, D128's Linux host run is throughput/relative reference only, D175/D180 u64 wrap helpers and D187 identifiers stand; no v1 image/opcode change.
**Context**: D170 requires on-target worst-case measurement (DWT/port cycle counter, reproducible `tests/perf/` output) covering DIV, breakpoint paths, per-step checks, dispatch/switch, interrupt entry/exit and soft-float, with declared worst-case cases and a documented safety margin; no margin value, iteration count, overhead-accounting/wrap method, coverage-matrix format or per-task pass/fail rule exists, so D104's "fits its period" cannot be decided. The user chose a fixed 20% engineering margin with 100+ repetitions and per-task coverage/acceptance (A) over a dynamic statistical margin (B) or report-only no-gate (C).
**Ruling**:
1. **Target profile**: every measurement result is bound to a declared target profile: MCU/board, CPU clock, flash wait states/cache, compiler version and flags/optimization, floating-point path (hardware FPU or D185/D183 soft-float), RTOS or bare-metal environment, task table (periods/priorities/quantum/bound) and declared worst-case interrupt load/critical-section assumptions. Changing any profile element requires re-measurement.
2. **Worst-case case matrix**: `tests/perf/` declares, per task/program, the worst-case cases covering every opcode/worst branch/loop and DIV, maximum breakpoint-table (8) check path, per-step instruction-bound/quantum/stop checks, dispatch/switch, declared worst-case interrupt injection (entry/exit/nesting), REAL soft-float/conversion paths when REAL is used, and LTIME/SIG/constant/frame/diagnostic paths; the longest pass of each task is what is measured. Paths not covered are explicitly marked out-of-declaration; if the image can execute such a path the task cannot be declared fit.
3. **Measurement method**: use DWT_CYCCNT when implemented/enabled (check DWT_CTRL.NOCYCCNT/CYCCNTENA; optional free-running 32-bit counter) or a port-provided cycle counter; accumulate 32-bit wraps with D175/D180 `odi_u64` delta helpers so a wrap is never lost; timestamps bracket a complete task pass at pass boundaries including scheduler step checks/dispatch and declared interrupt entry/exit; each case runs at least 100 repetitions (more may be declared) and reports min/max/median/sample count; instrumentation/measurement overhead is calibrated on the same target or explicitly included as an upper bound. Results are stored under `tests/perf/` with commit identity, profile, case matrix, N, max cycles, converted time, margin and task period, and are reproducible by a script.
4. **Acceptance/margin**: convert max cycles to time with the profile clock (or a port-declared cycles-us factor); the task passes only if `max_worst_case_time * 1.20 <= task_period_time` -- at least 20% engineering safety margin (a project/safety case may declare a stricter margin, never lower). Every task must pass (no averaging/fastest-task masking); failure of any task means D104's condition is not met and requires optimization/native-instruction addition or task configuration change, not lowering the margin. Linux host g001/g003 runs are throughput/relative reference only (D128/D170); Renode supplies no target timing evidence; a port without DWT must provide a cycle counter or cannot claim v2 fitness.
5. **Boundary**: the measured upper bound + 20% margin is the v2 engineering acceptance; it is not formal WCET or safety certification (formal static/hybrid WCET analysis remains a separate certification phase under D170). The report/validator checks required fields (profile, commit, case matrix, N>=100, overhead method, max time, period, margin factor<=1.20, all tasks pass).
6. **Owed with explicit code approval**: `tests/perf/` harness/report schema/validator script; target profile definitions and per-task worst-case case matrix; interrupt injection and overhead calibration methods; wrap-safe cycle accumulation; port cycle-counter interface/availability declarations; D104 acceptance checklist and regression storage. No v1 image/opcode change.
**Sources**:
- Repo: `.agents/memorys/decisions.md` D104 (target fitness condition), D114 (native block no time bound), D128/D170 (host throughput reference, on-target measurement/coverage/margin), D175/D180 (u64 helpers/tick), D182/D183 (LTIME/REAL/soft-float paths), D187 (error IDs), `docs/architecture.md` Fitness evidence row and Not measured list; `docs/contracts/opendiads-bc.md` Fitness evidence row; `docs/modules/runtime/README.md` Fitness evidence row.
- Online, verified 2026-12-15 (search snippets, full pages not opened): ARMv7-M DWT cycle counter/control registers (`https://developer.arm.com/documentation/ddi0403/d/Debug-Architecture/ARMv7-M-Debug/The-Data-Watchpoint-and-Trace-unit/Cycle-Count-register--DWT-CYCCNT?lang=en`, `.../Control-register--DWT-CTRL?lang=en`: CYCCNT optional free-running 32-bit counter, DWT_CTRL.CYCCNTENA enable, NOCYCCNT if absent); Dagstuhl OASIcs WCET papers (`https://drops.dagstuhl.de/storage/01oasics/oasics-vol047_wcet2015/OASIcs.WCET.2015.65.pdf`, `https://drops.dagstuhl.de/storage/01oasics/oasics-vol015-wcet2010/OASIcs.WCET.2010.54.pdf`: measurement/hybrid WCET needs target runs, coverage and confidence/margin); Rapita WCET tools (`https://www.rapitasystems.com/wcet-tools`: WCET analysis tooling/reports). No official standard universal 20% margin value found (2026-12-15 search); IEC standards text not opened; 20% is a repo-chosen conservative engineering floor/model knowledge.
**Community baseline**: Cortex-M DWT CYCCNT is an optional 32-bit free-running cycle counter requiring presence/enable checks and wrap handling; measurement-based WCET needs on-target runs, explicit worst-path coverage and margin/confidence; certified timing adds static/hybrid analysis. D196 adopts a fixed 20% margin floor with 100+ repetitions and a per-task case matrix as the v2 engineering gate, reserving formal WCET for certification. Evidence caliber: ARM official docs and Dagstuhl/Rapita snippets verified 2026-12-15; 20% value is repo-specific/model knowledge.
**Long-term account**: A turns D170 into an executable, auditable gate (fixed floor, repeated max, per-task period check, field-validated report) and keeps the safety certification boundary clean; the 20% floor is conservative and can be replaced by a stricter safety-case margin later, while a statistical refinement (B) can layer on top once multi-target data exists without weakening the floor. B would require statistical modeling/review infrastructure before enough target data exists; C leaves D104/D170 un-gateable. v1 has no task.c; v2 task.c/ports/REAL/LTIME consume D196; v3+ new targets/multi-core/FPU repeat the profile/case matrix measurement.
**Impact**: no code today. Documents updated: `docs/architecture.md` revision note, Fitness evidence row, Not measured wording and Open owed bullet; `docs/contracts/opendiads-bc.md` Fitness evidence row; `docs/modules/runtime/README.md` Fitness evidence row; `docs/modules/runtime/source-layout.md` D196 note; `docs/plans/rte-phase1/PLAN.md` D170 amendment note and D196 rows.

## D197: Every controller reset restarts with no force state; only an explicit same-power-cycle image reload keeps force marks/values; ports provide reset cause and a boot token/epoch so host/tools clear stale force UI and require explicit reapply (2026-12-15)
**Status**: accepted (user-adjudicated, adjudication 27 of 29 of the second independent review queue: A). Extends D168's power-cycle boundary to all cold/reset paths; D126/D130 reload/stop force behavior, D167 boot safety, D190 control-block reset/accessors and D191 audit stand; no persistent force storage; no v1 image/opcode change.
**Context**: D168 clears force marks/values on power cycle/power loss, keeps them across a same-power-cycle reload, forbids persistent force storage and requires host/tool to clear stale force UI and demand explicit reapply; it leaves watchdog/software/hardware/brown-out/warm resets, retained-RAM residue and host reset detection (boot token/epoch/reset cause) undefined. Vendor behavior is mixed (Siemens force values live in CPU and stay active until explicitly cleared/transfer with memory card; CODESYS distinguishes Reset Warm/Cold/Origin and retain variables; TwinCAT retain data needs explicit VAR RETAIN/NOV-RAM). The user chose fail-safe: every controller reset clears force, only explicit reload keeps it, with port reset cause + boot token/epoch detection (A) over warm/watchdog resets retaining RAM force (B) or host/tool auto-replay (C).
**Ruling**:
1. **Reset classification**: a cold/reset path is any event that reinitializes the runtime/control block -- power-on/power loss, external/hardware reset, watchdog reset, software reset, brown-out reset, controller restart. On every cold/reset path the D190 control-block reset/init clears tick, force mask/forced values, dropped-write count and stop state, so the controller starts with no force. An explicit same-power-cycle image reload without control-block reset (D126/D168) is the only path that keeps force marks/values (and continuous tick; per-task counters clear per D111). A port whose RAM is retained/battery-backed/NOV-RAM must still clear/reinitialize force storage on the cold/reset path; no force mark/value may be restored from retained memory (D168 no persistent force storage; future retained/fallback configuration is a separate ruling, not force storage).
2. **Reset cause/boot token**: the D190 control block/accessors expose a port/init-provided `reset_cause` (power-on, external/hardware, watchdog, software, brown-out, unknown/other) and a `boot_token` or `boot_epoch` (non-persistent; unchanged across explicit reload, newly set/changed on every cold/reset path). If hardware cannot supply a unique token or distinguish warm reset from reload, the port treats the event as cold/reset and clears force (conservative). Exact field types/encoding/accessor names fixed in the D176 layout/field table before code.
3. **Host/tool stale-force handling**: on startup, reconnect or periodic query the host/tool compares the current boot_token/epoch and reset_cause from D190 accessors (and reads the actual force mask/values from the accessor); if a new boot/token change/mismatch/unknown is observed, it immediately discards cached force UI/lists/selections, shows that the controller reset and force was cleared, and requires the operator/tool to explicitly reapply force -- never automatically replay cached force. The UI displays actual accessor force mask/values, not stale cache. Explicit reapply goes through the D191 security gateway with authentication/role/audit.
4. **Audit/log**: the host/gateway audit (D191) records reset/reboot-induced force clearing, reset cause/token change and explicit force-reapply operations (principal/role/session/source, target signals/values, result) when a tool/gateway is connected; host logs reset detection/UI clear; no secrets logged.
5. **Forbidden auto-restore**: no core/port/host path restores cached force marks/values after a cold/reset (except the explicit same-power-cycle reload path); no persistent force storage in v2; boot safe state has no force (D167/D168); a port that cannot distinguish warm reset from reload clears force.
6. **Owed with explicit code approval**: D190 control-block/D190 accessor fields for reset_cause/boot_token/boot_epoch; port reset-cause/boot-token sources (hardware reset flags, RTC, random/nonce, boot counter; conservative fallback); host/tool (DAP/L4a/embedded host) detection/UI cleanup/explicit reapply/audit integration; tests for power-on/external/watchdog/software/brown-out resets clearing force, same-power-cycle reload keeping force/tick, retained-RAM residue cleared on reset, token unchanged across reload/changed on reset, host reconnect clearing UI and never auto-replaying, no-token conservative clear, audit records, explicit reapply permission. No v1 image/opcode change.
**Sources**:
- Repo: `.agents/memorys/decisions.md` D126/D130 (reload/stop force behavior), D167 (boot failure safe state), D168 (base force power-cycle ruling), D190 (control block/reset/accessors), D191 (audit/security gateway); `docs/architecture.md` Force persistence row; `docs/contracts/opendiads-bc.md` Force persistence/Control block rows; `docs/modules/runtime/README.md` Force persistence/Control block rows.
- Online, verified 2026-12-15 (search snippets, full pages not opened): Siemens TIA/STEP7 force table introduction/layout (`https://docs.tia.siemens.cloud/r/en-us/v21.1/testing-the-user-program/testing-with-the-force-table/introduction-for-testing-with-the-force-table`: force actions part of CPU program/config, remain active until cleared with STEP7; force values stored in CPU not force table; memory-card transfer carries forced elements); CODESYS/Lenze Reset Warm/Cold/Reset Application (`https://docs.lenze.com/en-en/codesys-development-system-en/-cds-cmd-reset-warm.html`, `.../-cds-cmd-reset-cold.html`, `.../-cds-reset-application.html`: reset commands distinguish retain/default/initial values; retain variables explicitly retained); TwinCAT Retain data (`https://infosys.beckhoff.com/content/1033/tc3_c/1072415243.html`, `https://infosys.beckhoff.com/content/1033/tc3_plc_intro/2528803467.html`: VAR RETAIN variables retained across ordered/spontaneous system restart via NOV-RAM/retain handler, explicit declaration). No universal vendor standard for force survival across watchdog/warm resets found (2026-12-15 search); model knowledge/D168 prior survey.
**Community baseline**: PLC vendors differ on force persistence and reset semantics: force values may live in CPU until explicitly cleared and even move with a memory card (Siemens), while warm/cold/origin resets and retain/persistent variables are explicit vendor concepts (CODESYS/TwinCAT). D197 chooses a fail-safe uniform boundary: any reset clears force, only explicit same-power-cycle reload keeps it, and host/ports expose reset cause + boot token to clear stale UI and demand explicit reapply. Evidence caliber: Siemens/CODESYS/TwinCAT official doc snippets verified 2026-12-15; no vendor consensus on force across warm resets is model knowledge/D168 survey.
**Long-term account**: A makes safety the default (no unexplained force after any reset/crash/watchdog) and gives host/tools a verifiable reset detection signal; retained RAM/NVRAM cannot silently resurrect force, while explicit reload preserves debugging convenience. B would keep force across watchdog/software resets and risk unexpected forced outputs/inputs after faults; C would auto-replay force against D168's explicit-reapply rule. v1 has no force/reset tokens; v2 control block/Host tools/ports implement D197; v3+ multi-controller/remote gateways query the same reset cause/boot token via D190/D191 and audit explicit reapply.
**Impact**: no code today. Documents updated: `docs/architecture.md` revision note, Force persistence row, Control block row/Open owed bullet; `docs/contracts/opendiads-bc.md` Force persistence and Control block rows; `docs/modules/runtime/README.md` Force persistence and Control block rows; `docs/modules/runtime/source-layout.md` D197 note; `docs/plans/rte-phase1/PLAN.md` D168 amendment note and D197 rows.

## D198: `odi_vm_ctx` stays a public frozen layout as a read-only execution-state view; all state mutation goes through core APIs with defensive entry validation, and callers own image/signal/register/control-block lifetime (2026-12-15)
**Status**: accepted (user-adjudicated, adjudication 28 of 29 of the second independent review queue: A). Clarifies D38/D23/D125/D136/D157's API surface/ownership; D179/D190/D191 lifetime/control/trust rules stand; no opaque handle introduced in v2; no v1 image/opcode change (malformed-input validation returns errors instead of UB).
**Context**: D38 freezes `odi_vm_ctx` as readable layout for debugger/FFI offset reads, D23 makes the register file a caller-provided pointer, D136/D157 freeze 48/64-byte layouts with struct_size/abi_version; D125 allowed the host to write the control face (pause/breakpoint table) directly. The public struct exposes all fields for writing, so a host can set bp_count>8, code_len past D159/not multiple of 4, or null/dangling reg/signal/code pointers; load only stores pointers and has no lifetime contract, while the Rust wrapper manually owns the image via a Box. The user chose a read-only public view plus API mutation/validation/lifetime contracts (A) over a fully opaque ctx (B) or two-tier view+opaque runtime handle (C).
**Ruling**:
1. **Field ownership/view**: `odi_vm_ctx` stays the public frozen-layout struct (D38/D136/D157/D176) as a **read-only execution-state view** for debugger/FFI/offset reads. The register file contents (`reg` pointee), `pc`, `flags`, `err`, `halted`, `code`, `code_len`, `signal`, breakpoint table/count are task execution state: the host/debugger may read them directly by frozen offset or through const/accessor APIs, but must not write them directly. All writes -- load/step/pass reset, breakpoint add/clear, pause/resume, scheduler/task state, control block/force/tick/stop, release reports, accessors -- go through core APIs; D125's host direct control-face writes are updated to call APIs (pause/breakpoint add/clear/pause state), with direct reads still allowed.
2. **Defensive validation**: every exported core entry API validates its arguments/state before dereferencing: non-null ctx/required pointers, D176 `(abi_version,struct_size)` exact pair (legacy v1 known pairs accepted), `bp_count <= 8`, `code_len` non-zero multiple of 4 within D159 cap and header-consistent, `pc < code_len/4` when loaded/stepping, code/signal/reg non-null where required, loaded/armed/stopped state as applicable, task/output index bounds and caps/header checks. Invalid input returns a D187 ABI/argument/load error with no dereference/out-of-bounds write; a rejected load leaves the ctx un-armed/no partial mutation (enforces D157 and closes the failed-load-armed debt). Error codes distinguish ABI/header misuse vs load/command misuse.
3. **Ownership/lifetime**: the caller owns the image byte buffer (`code`), the signal array, the 16-entry register block, the control block and task stacks; all must stay valid from load through run/stop/reload/join-timeout/teardown (D179 timeout must not free/reuse them while unjoined threads can access). The core allocates, frees and copies none of these (no heap, T-2); `odi_vm_load` stores pointers only; freeing/moving/overwriting them while a ctx or thread may access them is caller misuse; reload requires a fresh load; multiple VM instances may share a read-only image/signal/control block per D23 while each ctx keeps its own register block. Bindings must encode ownership/borrowing (Rust wrapper keeps owning image/regs/signals; C docs/contract state the lifetime rule).
4. **Const/read APIs and legacy writes**: read/inspection APIs accept `const odi_vm_ctx *`/const pointers; existing direct-field-write usage of execution state is forbidden/deprecated under the new contract and new tests must not mutate fields directly. Debugger reads by D38 frozen offsets or accessors remain supported. No opaque handle is introduced in v2; same-process malicious memory tampering is a trust-domain concern (D100/D191/OS permissions), not prevented by hiding struct fields, and is not the goal of this ruling.
5. **ABI/tests**: the frozen 48/64-byte layout/offsets/struct_size/abi_version and debugger offset reads stay unchanged; no image/opcode change. Tests cover invalid bp_count>8, code_len non-multiple/over-cap/header-mismatch/overflow, null reg/signal/code, unloaded/stopped/mismatched context, invalid/unsupported header pairs, rejected load not armed/no partial writes, const read/frozen-offset debug reads, lifetime/teardown/join-timeout hold, Rust wrapper ownership, D187 error identifiers.
6. **Owed with explicit code approval**: contract/header comments and field-access table classifying read-only vs API-mutated fields; defensive validation implementation across vm/sched/hal/breakpoint/accessor APIs and error codes; const annotations; bindings/docs/Rust lifetime docs; negative tests. No v1 image/opcode change.
**Sources**:
- Repo: `.agents/memorys/decisions.md` D23 (register pointer), D38/D136/D157/D176 (frozen readable ctx/header pairs), D100/D191 (trust boundary/security gateway), D125 (host duties/control face), D159 (code cap), D179 (timeout memory hold), D187 (error codes), D190 (control-block/accessor API); `3rdparty/OpenDIADS-RTE/include/opendiads_bc.h:127-140`; `3rdparty/OpenDIADS-RTE/src/vm.c` load/step validation paths; `crates/opendiads-rte/src/lib.rs` Vm ownership comments.
- Online, verified 2026-12-15 (search snippets, full pages not opened): OpenSSL migration guide (`https://docs.openssl.org/4.0/man7/ossl-guide-migration/#the-asn1_string-type-is-now-opaque`: public structs made opaque with getter/setter accessors); Rustonomicon FFI (`https://doc.rust-lang.org/nomicon/ffi.html`: raw/opaque pointers have unbounded lifetimes and can dangle after mutation/free; lifetime management required); C API opaque-handle article (`https://mercemay.com/articles/language-runtimes/ffi-and-interop/opaque-handles-and-ownership/`: typed handles/explicit ownership/release/thread ownership; community source). No official PLC bytecode-VM example found for a frozen readable context plus API-only mutation contract (2026-12-15 search); model knowledge/repo-specific.
**Community baseline**: libraries either hide public structs behind opaque handles/getters (OpenSSL) or expose fixed layouts for ABI/debug and require careful pointer/lifetime management at FFI boundaries (Rustonomicon/FFI guidance); opaque handles need explicit ownership/release rules. D198 keeps the frozen readable layout for debug/FFI (D38) and adds API-only mutation, defensive validation and explicit caller ownership/lifetime instead of a new opaque handle. Evidence caliber: OpenSSL/Rustonomicon official docs and one community article verified 2026-12-15; PLC VM combination is model knowledge/repo-specific.
**Long-term account**: A preserves D38/D157's frozen offset reads and ABI compatibility while removing common host misuse hazards (field writes/out-of-range counts/null pointers/failed-load armed) via validation/const/accessors/lifetime contract; a fully opaque ctx (B) or view+opaque handle (C) would break or duplicate the existing ABI/DAP/FFI surfaces for gains mostly against same-process trusted-host misuse, which D191's gateway/OS boundary already owns. If v3 needs internal layout evolution or multi-tenant isolation, an opaque handle can be added as a new versioned API later. v1 functions stay valid for correct callers; v2 accessors/control block consume D198; v3+ bindings express ownership/borrowing.
**Impact**: no code today. Documents updated: `docs/architecture.md` revision note, ctx/API Open bullet; `docs/contracts/opendiads-bc.md` API face/ABI paragraph and Runtime API ownership row; `docs/modules/runtime/README.md` Context layout/API rows; `docs/modules/runtime/source-layout.md` D198 note; `docs/plans/rte-phase1/PLAN.md` D38/D125 notes and D198 rows.

## D199: v2 warm update is a host-orchestrated whole-controller tick-boundary atomic swap with prepare/commit/abort, explicit state-preserve declarations and no mixed-version running (2026-12-15)
**Status**: accepted (user-adjudicated, adjudication 29 of 29 of the second independent review queue: A). Defines D165's minimal v2 warm-update hooks; D126/D130/D168/D197 force behavior, D143/D173 seam, D148/D179 join-timeout stop, D158/D187 errors, D164/D188 extension section, D167 boot/signature boundary, D174/D150 input boundary, D176 exact ABI pairs, D184 image_sum, D190 control block/D191 security gateway/D192 caps/D193 bus slot table stand; no v1 image/opcode change; full cycle-preserving online change remains a host/L4a feature, not a v2 core promise.
**Context**: D165 reserves only minimal hooks -- switch to a new image/program at a declared safe boundary, preserve only explicitly declared state (signals/force marks/declared retained vars; internals reset), reject incompatible task/variable/type layout with D158 error and fall back to stop+full reload, no diff/symbol migration in core -- but leaves the boundary, declaration format/scope, compatibility checks, failure/rollback atomicity and I/O behavior during switch undefined. Mainstream PLC online-change tooling (CODESYS Online Change: only changed application part re-downloaded, application initializations not executed because the machine retains state, full download stops/reinitializes; Siemens RUN-mode download immediately affects process operation with prerequisites/authorized-personnel warnings; TwinCAT 3 Online Change declines to full download after certain actions/edits) provides convenience but no uniform cross-vendor v2-core contract for mixed-version execution. The user chose a whole-controller tick-boundary atomic prepare/commit/abort state machine (A) over rolling per-task mixed-version switching (B) or dropping warm-update hooks entirely (C).
**Ruling**:
1. **State machine and scope**: v2 core exposes minimal warm-update hooks for a host/L4a-orchestrated **whole-controller** update with `prepare`, `commit` and `abort` phases. There is never a persistent mixed old/new version across tasks or programs: a commit switches the entire controller image/table set at one tick boundary. Core validates mechanical constraints and performs the single-point swap/preserve-copy; host/L4a owns orchestration, diff/symbol migration policy, scheduling/audit and retry/fallback decisions; core parses no symbols and does no diff/incremental compilation.
2. **Prepare while old image runs**: host/L4a submits the new image and state-preserve declaration through the D191 security gateway (authorization/audit). Before any switch, validation must pass: D167 signature/version for production boot/update trust, D184 whole-image `image_sum`, D188 TLV extensions, D192 capacities, D193 bus slot/direction table compatibility, D187 error mapping, and task/variable/type layout compatibility against the running image (task count/IDs/periods/priorities/core-id reservation, variable table names/types/slot widths/LTIME two-slot pairs/safe-value/readback rules, program-table/code bounds, preserve-declaration slots/types/indices). Any prepare failure -- validation, incompatible layout/declaration, auth/audit failure -- rejects the update with the old image/state untouched and continuing to run; host may fall back to stop+full reload. Prepare must not stop or mutate the running old tasks.
3. **Commit at one controller tick boundary**: after D191 authorization, commit starts at a controller tick/input boundary (D174). The host stops issuing new task releases for that boundary; in-flight tasks stop/quiesce at their safe step/pass boundary and an OS port joins/quiesces task threads within the D148 bounded deadline; bus copy/egress and ring/control access are quiesced so no task passes through the switch. Only when no task is mid-step and no egress/half-switch write is pending does the core swap the image/code/constants/variable/task tables, preserve state and image version/epoch in one short critical section (D173 seam). New-image scheduling starts at the next tick/input boundary; the commit boundary does not run a task pass, so this is a brief boundary pause, not a cycle-preserving guarantee (D165). The old image is retained for explicit rollback/diagnosis until replaced/cleared; no per-task or per-program switch.
4. **Preserve/reset declarations**: only explicitly declared state survives a commit: the signal array, force marks/values (same power cycle per D130/D168/D197), control-block tick/force/stop-state fields that apply, and declared retained signal slots passed in a versioned D176 public structure/extension validated by the loader (slot index/type/width/LTIME pair must exist and match in the new variable table; unknown/mismatched/overlapping/out-of-range/over-cap declarations rejected). All task/program internal execution state resets by default at commit: pc, registers, flags, err, halted, breakpoints, pause, per-task counters and event pending latch follow new-run reset semantics (D111/D194); mid-pass state is never migrated. Force overlay priority (D130/D178) and safe-value/readback rules (D169/D189) apply to the new layout; safe values/readback belong to stop/boot failure, not the warm switch itself. Retained/user variables beyond declared signal slots are a separate ruling, not implicitly preserved.
5. **Commit failure and rollback**: any failure before the atomic swap (quiesce/join deadline expiry, validation/auth failure, incompatible declaration/layout, abort request) aborts with the old image/state intact and logs the failed prepare/commit; if old task threads cannot stop within the D148 deadline, the join-timeout path (D148/D179) hands outputs to port watchdog/safe state and the update does not create a mixed running state. Commit itself is a single-point swap; if the new image later runs and faults, D94 normal stop/error handling applies and there is no automatic rollback or ping-pong. Rolling back is an explicit host operation (prepare/commit old image or stop+full reload) authorized/audited via D191, with the same validation/declaration rules.
6. **I/O and logging**: the host/bus quiesces or guarantees no egress/input write through the switch boundary; commit does not damage held forced outputs (D130/D178) or D189 readback slots, which follow the new manifest and input boundary; host records and D191 audit logs prepare/commit/abort/rollback with principal/role/session/source, old/new image version/checksum, preserve declarations, quiesce/join result and errors; no secrets logged; stop/failure safe-value/readback timing remains D153/D169/D179/D189.
7. **Owed with explicit code approval**: versioned prepare/commit/abort hooks and error IDs (D187) in the extension/control-block/API surfaces; layout-compatibility checker and preserve-declaration structure/extension format; quiesce barrier/join orchestration and swap implementation under the seam; image version/epoch fields; host/L4a update state machine/audit integration/rollback flow; tests for compatible commit preserving signals/force/declared slots and resetting internals, incompatible layout/declaration rejection with old image untouched, prepare/auth failure no mutation, quiesce/join timeout abort or D148/D179 stop path no mixed version, new-image fault no auto-rollback, explicit rollback, bus quiesce/input boundary/force/readback, audit and permissions. No v1 image/opcode change.
**Sources**:
- Repo: `.agents/memorys/decisions.md` D165 (base warm-update scope), D94 (task fault stops controller), D111/D194 (new-run/reset and event latch), D126/D130/D168/D197 (force/reload/reset), D143/D173 (seam), D148/D179 (join-timeout stop), D150/D174 (input boundary), D153/D169/D189 (stop/safe/readback), D158/D187 (error codes), D164/D188 (extension section), D167 (boot/signature), D176 (ABI pairs), D184 (image_sum), D190 (control block), D191 (security gateway/audit), D192 (caps), D193 (bus slot table); `docs/architecture.md` Online change/warm update row; `docs/contracts/opendiads-bc.md` Online change/warm update row; `docs/modules/runtime/README.md` Online change/warm update row.
- Online, verified 2026-12-15 (search snippets, full pages not opened): CODESYS Online Change (`https://content.helpme-codesys.com/en/CODESYS%20Development%20System/_cds_cmd_online_change.html`, Lenze mirror `https://docs.lenze.com/en-en/codesys-development-system-en/-cds-cmd-online-change.html`: only changed application part re-downloaded; application-specific initializations not executed because machine retains state; pointer variables retain last-cycle values and need per-cycle assignment; full download stops/reinitializes); Siemens TIA Portal S7-1200 changing program in RUN mode (`https://docs.tia.siemens.cloud/r/simatic_s7_1200_g2_manual_collection_enus_20/online-and-diagnostic-tools/downloading-in-run-mode/changing-your-program-in-run-mode`, `https://docs.tia.siemens.cloud/r/en-us/v21.1/using-online-and-diagnostics-functions/changing-the-device-configuration-online`: RUN-mode changes immediately affect process operation, prerequisites and authorized-personnel warnings); TwinCAT 3 PLC Online Change (`https://infosys.beckhoff.com/content/1033/tc3_plc_intro/2531444363.html`: certain actions/edits make online change no longer possible, requiring full download). No uniform cross-vendor v2-core mixed-version contract found (2026-12-15 search); model knowledge/repo-specific.
**Community baseline**: PLC vendors offer online change as a tool/runtime convenience with explicit caveats and fallbacks: CODESYS re-downloads only changed parts and skips initializations, Siemens warns RUN-mode changes immediately affect the process and requires prerequisites/authorized personnel, TwinCAT falls back to full download after certain actions. None prescribes a core-level rolling mixed-version ABI; all require compatibility/reinitialization trade-offs. D199 therefore defines a conservative whole-controller tick-boundary atomic swap with prepare validation and explicit preserve declarations, leaving full diff/symbol migration and cycle-preserving claims to host/L4a. Evidence caliber: CODESYS/Siemens/TwinCAT official doc snippets verified 2026-12-15; cross-vendor core contract absence is model knowledge.
**Long-term account**: A gives v2 a bounded, testable warm-update contract without mixed-version risk and reuses D167/D184/D188/D190/D191/D192/D193: prepare validates while old image runs, commit is one short pause at a tick boundary, failures abort cleanly or take the D148/D179 stop-safe path, post-commit faults follow D94 with no auto-rollback. B (rolling per-task mixed versions) would add per-program image/state handles, shared-signal/force compatibility and partial rollback complexity beyond the small-core goal; C would drop D165 hooks and force downtime for every patch. v3+ can add versioned per-program/rolling upgrades or cycle-preserving orchestration on top of A if a concrete zero-downtime requirement appears; retained user variables can be ruled separately later.
**Impact**: no code today. Documents updated: `docs/architecture.md` revision note, Online change/warm update row, Open owed bullet; `docs/contracts/opendiads-bc.md` Online change/warm update row; `docs/modules/runtime/README.md` Online change/warm update row; `docs/modules/runtime/source-layout.md` D199 note; `docs/plans/rte-phase1/PLAN.md` D165 row extension, D199 row and second-review table row 29.
## D200: `odi_vm_ctx` appends one `odi_runtime *` link; control-block/snapshot/per-task links live in a separately versioned `odi_runtime` exact-pair struct; headerless v1 ctx uses explicit legacy v1 entries (2026-12-15)
**Status**: accepted (user-adjudicated, adjudication 1 of 27 of the third independent review queue: A). Amends D145/D157/D171 layout wording; preserves D38/D176 exact-pair/append-only principle, D198 read-only view/API-only mutation/caller ownership, D23 pointer register file, D93/D117/D174 input snapshot requirement, D190 control block, D177/D194/D195 per-task state, D171 minimal alignment order; no v1 image/opcode change.
**Context**: D157 fixed the headered ctx at 32-bit 48 bytes / 64-bit 64 bytes (signal@36/code@40/code_len@44; 64-bit signal@40/code@48/code_len@56), while D145 requires each program context to reach the controller control block and D93/D117/D174 require a read-only input snapshot distinct from the live signal array; the frozen 48/64 layout has no pointer space for either, and the committed v1 header still has a headerless 40/56-byte struct. The user chose A (single appended runtime pointer to a separately versioned runtime link struct) over B (keep ctx 48/64 and pass runtime as an explicit parameter to every new API) and C (append multiple concrete pointers directly to ctx).
**Ruling**:
1. **Single runtime link in ctx**: the new D157+ ctx layout appends exactly one `odi_runtime *runtime` pointer after the D157 fields; ctx keeps its leading struct_size/abi_version exact-pair header and read-only execution-state role (D198). The exact new ctx sizes/offsets (32-bit and 64-bit) are published in the D171 layout table with static assertions/bindings before implementation; the D157 48/64-byte sizes are superseded as the v2 ctx shape and remain only historical/never-shipped wording.
2. **Runtime link struct**: `odi_runtime` is a pointer-passed public ABI struct with its own leading struct_size/abi_version exact pair and compatibility table (D176). It carries the links needed by the task/VM: controller control block pointer (D145/D190), read-only input snapshot pointer/boundary view (D93/D117/D150/D174), per-task state/control word/counters/event latch and task identity/index (D177/D194/D195), and the image/version/epoch/warm-update link needed by D199; fields are task/runtime wiring, not direct execution-state writes. Exact field offsets/types are fixed with the layout table; the runtime struct evolves through its own exact pair without re-freezing ctx.
3. **Access/validation**: new v2 entry APIs accept ctx, validate the ctx exact pair, then validate ctx->runtime non-null/exact pair/attached state before dereferencing any runtime link; `odi_vm_step(ctx)` remains the step call shape and reaches runtime links only through the validated ctx->runtime pointer; callers own ctx, runtime, control block, snapshot buffers, image/register/signal/task state and keep all valid through run/stop/reload/join-timeout/teardown (D198/D179). No file-scope mutable state, no heap, no opaque handle in v2. New mutation APIs validate both headers and return D187 errors without partial writes.
4. **Legacy v1**: the committed headerless v1 ctx (32-bit 40 bytes/64-bit 56 bytes; current header before D157 header) has no pair header and cannot be listed or read as a D176 pair. It is served only through explicit legacy v1 entry points/adapters (existing v1 load/step/scheduler surface); new D157+/D200 entry APIs reject headerless structs with D187 ABI error. Headerless v1 images/opcodes/goldens remain unchanged; no pretend "legacy v1 pair" is added to the pair table.
5. **Owed with explicit code approval**: D171 layout table with new ctx and runtime exact pairs/field offsets/types/static assertions for 32/64-bit; update `opendiads_bc.h` (new runtime type, ctx runtime pointer, legacy entry boundary, validation helpers), vendored copy/bindings/ABI tests, architecture/contract/README/source-layout/PLAN wording; define runtime initialization/attach and per-task state ownership with D190/D195; tests for pair/offset/alignment, null/invalid runtime rejection, v1 legacy adapter compatibility, snapshot/control-block access through runtime, 32/64-bit layout. No code/header change in this ruling.
**Sources**:
- Repo: `.agents/memorys/decisions.md` D23 (register pointer), D38 (single header/frozen layout), D93/D117/D150/D174 (input snapshot/boundary), D145/D190 (control block/accessors), D157/D171/D176 (header/exact pair/alignment), D177/D194/D195 (control word/counters/events), D198 (read-only ctx/API mutation/ownership), D199 (image epoch/links), D179 (timeout lifetime); `docs/contracts/opendiads-bc.md:98,102-103,134,154`; `docs/modules/runtime/source-layout.md:34-35,458`; `3rdparty/OpenDIADS-RTE/include/opendiads_bc.h:127-139,152`; `crates/opendiads-rte/src/lib.rs:214-222`; `crates/opendiads-rte-sys/tests/abi_frozen.rs:21,37`.
- Live-web, checked 2026-12-15 (search snippets, full pages not opened): OpenPLC Runtime API docs (`https://openplcproject.gitlab.io/openplc_v3/group__openplc__runtime.html`: module functions/global runtime variables rather than a public frozen per-task context layout); MerceMay "Opaque Handles and Ownership Transfer in C APIs" (`https://mercemay.com/articles/language-runtimes/ffi-and-interop/opaque-handles-and-ownership/`: explicit ownership/opaque handle vs fixed layout guidance). No direct public precedent found for a 48/64-byte frozen C VM ctx with appended runtime pointer; model knowledge/repo-specific for that specific shape.
**Community baseline**: Mainstream C/FFI ABI practice either hides runtime state behind opaque handles with explicit ownership or publishes fixed layouts with clear ownership/size validation; industrial runtimes such as OpenPLC expose module-level/global runtime state rather than a frozen per-task C context with multiple appended pointers. D200 keeps D198's chosen public frozen readable context (no opaque handle in v2), but confines growing links to one versioned runtime struct rather than multiple raw pointers in ctx. Evidence caliber: OpenPLC and MerceMay live-web snippets verified 2026-12-15; no exact 48/64 C VM precedent found.
**Long-term account**: A keeps ctx growth to one pointer, preserves the step call shape and gives v2/v3+ runtime links (control block, snapshot, per-task state, epoch, future per-core/observability links) one evolvable versioned home; B preserves ctx size perfectly but forces every API signature to carry runtime and risks ctx/runtime mismatch; C is literal to D145 but repeatedly grows/re-locks the frozen ctx as links are added and exposes more raw pointers. Legacy v1 remains through explicit adapters, keeping v1 images/opcodes/goldens stable while new v2 entry APIs stay exact-pair validated.
**Impact**: no code today. Documents updated: `docs/architecture.md` revision note, Context layout/Control block rows, owed D200 bullet, D171 alignment bullet; `docs/contracts/opendiads-bc.md` Context layout/API ownership/Control block rows and control-block paragraph; `docs/modules/runtime/README.md` Context layout/control block/authority row; `docs/modules/runtime/source-layout.md` header and D200 note; `docs/plans/rte-phase1/PLAN.md` status card, D171 alignment row and third-review adjudication table.
## D201: v1 contract is frozen as the v1-only spec; `docs/contracts/opendiads-bc-v2.md` is the sole complete normative v2 spec home with an explicit v1/v2 authority map (2026-12-15)
**Status**: accepted (user-adjudicated, adjudication 2 of 27 of the third independent review queue: B). Clarifies D38/T-3/D171/D176/D187/v2 rulings; v1 contract/header/image/opcodes/goldens stay valid; v2 implementation still blocked until the v2 normative sections and D171 layout table are complete; no code/header change.
**Context**: `docs/contracts/opendiads-bc.md` calls itself "Phase 1 spec, IMPLEMENTED" and says "Version 1 is the only version this spec defines", yet also carries v2 additions (D160/D184 constants, D162/D183 REAL, D188 extensions, D192 caps, D193 bus table, D199 warm update, D200 ctx/runtime); it references "v2 header spec"/"v2 opcode spec" files that do not exist, and stale v1/v2 sentences already contradict each other. The user chose B (freeze the v1 contract and create a separate complete v2 contract file) over A (keep one evolving contract) and C (machine-readable canonical tables + generated docs/headers/bindings now).
**Ruling**:
1. **v1 contract frozen**: `docs/contracts/opendiads-bc.md` is the v1-only normative contract. New v2 byte-level/runtime rules are not appended to it; v1 header/image/opcodes/goldens/tests stay unchanged. It adds a visible pointer to the v2 contract and the explicit version map.
2. **Separate complete v2 contract**: `docs/contracts/opendiads-bc-v2.md` is created as the sole normative home for the complete v2 specification: v2 image header/offsets/section descriptors/image_sum, constant table/LOADK, v2 opcode/encoding/type rules (including REAL/TIME/LTIME), variable/task/program tables, strict TLV extensions, caps/bus/manifest slot tables, safe values/readback, ring v2, control-block/accessor/API/error-code/ABI-pair and ring/runtime contracts, and warm-update/port-facing v2 rules from D157-D200 plus later third-review rulings. The file is a normative scaffold now; its complete normative content and exact layouts are owed and must be consolidated from adjudicated D-entries before any v2 implementation slice. Unsettled v2 values are never guessed (D171).
3. **Authority map**: image/runtime version 1 maps to the frozen v1 contract (`opendiads-bc.md`); version 2 maps to `opendiads-bc-v2.md`; the public header `opendiads_bc.h` and generated bindings/tests must state which contract section/version they transcribe; after a v2 header slice lands under D171 the header remains the transcription authority for that slice (T-3/D38), never a second hand-written copy. Shared cross-version concepts (endianness, fixed-width types, common error concepts) are referenced or clearly delimited; v3+ opens another versioned contract file rather than appending to v1/v2. v2 rows currently embedded in the v1 contract are provisional pointers only; for v2 the v2 contract wins, and those rows are relocated during the documentation migration.
4. **Documentation/gate wiring**: architecture/contracts index/runtime README/source-layout/PLAN point to both contracts and state the version map; a gate checks that the v2 contract exists, that v1 contract does not receive new v2 normative tables, and that header/bindings cite the correct contract version. Existing `gate-doc-recon` remains for drift; a v2-spec completeness checker is owed with the spec content.
5. **Owed with explicit approval**: populate `opendiads-bc-v2.md` with the full adjudicated v2 sections/exact byte layouts/field tables/opcode and error identifiers/API and ABI pairs; move/retire embedded v2 additions from the v1 contract; add section map/TOC, version-map table and gates; update links/indexes/tests. No code or header changes in this ruling.
**Sources**:
- Repo: `.agents/memorys/decisions.md` D38/T-3 (header authority/single include), D171 (minimal alignment/no guessed v2 fields), D176 (exact ABI pairs), D184/D187/D188/D190/D192/D193/D199/D200 (v2 subject rules); `docs/contracts/opendiads-bc.md:3-17,61-80,116-126`; `docs/architecture.md:922`; `docs/plans/rte-phase1/PLAN.md:375`; third-review finding H02/A05.
- Live-web, checked 2026-12-15 (search snippets, full pages not opened): WebAssembly core specification versions (`https://webassembly.github.io/spec/versions/core/WebAssembly-2.0.pdf`: older core spec edition published separately); Kratos Protobuf guide (`https://go-kratos.dev/docs/guide/api-protobuf/`: public APIs in versioned protobuf packages; new API version for incompatible public changes). No direct PLC VM C ABI contract split found; model knowledge/repo-specific for that combination.
**Community baseline**: versioned standards/specifications commonly publish a complete document per major version (WebAssembly editions) or version package/API namespace on incompatible changes (Protobuf/Kratos guidance), rather than mixing an unreleased next version's byte tables into a frozen implemented version-1 contract. D201 follows that boundary with a frozen v1 contract plus a separate complete v2 contract; machine-readable generation remains a later option on top of a stable v2 document. Evidence caliber: WebAssembly and Kratos live-web snippets verified 2026-12-15; cross-vendor PLC VM precedent not found.
**Long-term account**: B gives v1 a stable frozen reference and v2 a clean complete home; future v3 opens another contract file without re-reading mixed v1/v2 prose. A avoids a second file but keeps accumulating mixed-version text and makes v1 freeze/review harder; C would reduce generated-table drift but adds schema/generator work before the v2 byte decisions are finished. If v2 tables later stabilize, a machine-readable table can be extracted/generated from the v2 contract without changing the version boundary; legacy v1 remains served by the frozen v1 contract/header/bindings.
**Impact**: no code today. Added `docs/contracts/opendiads-bc-v2.md` normative scaffold; updated `docs/contracts/opendiads-bc.md` version pointer, `docs/architecture.md` revision/docs index, `docs/modules/runtime/README.md` contract-split row, `docs/modules/runtime/source-layout.md` D201 note, `docs/plans/rte-phase1/PLAN.md` status/third-review table and D201 row.
## D202: v2 errors use a canonical 32-bit extended error code as the single identity; legacy one-byte `ctx->err` is the low-byte compatibility projection; one error-code registry replaces fixed one-byte zone rationing (2026-12-15)
**Status**: accepted (user-adjudicated, adjudication 3 of 27 of the third independent review queue: B-4, after the B width amendment). Amends D158/D187's one-byte only error-code allocation for v2 errors; preserves frozen v1 contract/header error values (D201), D200 ctx/runtime ABI, D176 exact pairs, D190 control block, D191 audit and D186 ring/diagnostics; no v1 image/opcode or header change.
**Context**: D187 required every ruled v2/port rule to have its own explicit error identifier, but the one-byte zones gave only 16 slots each to task, variable/bus, API and port/system categories while v2 rules already span constants/TLV/caps/bus/safe/readback/warm-update/ports and keep growing; the contract still carried wildcard zone names. The user rejected conservative one-byte re-zoning and chose B (refactor the error model so the detailed canonical error code is the single truth and the old byte is a compatibility projection), then selected B-4 (4-byte / 32-bit canonical width) over B-2 (16-bit).
**Ruling**:
1. **Canonical 32-bit identity**: v2 uses a 32-bit unsigned extended error code as the single identity for every ruled v2/port/API/load/runtime rule; each rule maps to one unique 32-bit code in one registry (value, C identifier/name, rule/owner, domain/class, meaning, version); no wildcard/shared generic code and no fixed 16-slot per-category rationing. The exact C type name/typedef and API return/accessor shape are fixed in the v2 contract before implementation.
2. **Bit layout and legacy projection**: low 8 bits are the compatibility projection seen by the legacy `ctx->err` one-byte view; v1 error values map to canonical codes with high bits zero and their low byte unchanged so existing v1 values stay valid. Upper 24 bits carry domain/class/severity, rule detail and reserved expansion space (including future port/vendor categories); the exact bit allocation and projection policy are published in the v2 contract and registry before any code uses them. New v2 codes must not silently change, alias or overload an existing v1 identifier.
3. **Where each representation lives**: `ctx->err` stays the frozen one-byte field in the public ctx view (D157/D198/D200) and carries the low-byte projection only; full 32-bit codes are returned by new v2 APIs and stored/exposed through runtime/control-block/accessor surfaces, diagnostic ring v2, logs/audit and bindings as applicable. Legacy v1 entry points/contracts keep exactly their one-byte behavior; callers needing detail use the v2 API/registry. Errors retain first-fault latch/stop semantics (D32/D94) with the canonical code, not a second semantic channel.
4. **One registry and gates**: a single machine-checkable error-code registry is the source for the v2 contract table, header identifiers/values, generated bindings, tests and docs. A gate checks unique values/names, no duplicates/wildcards, that every ruled v2/port error is mapped, that no undocumented code exists, and that v1 frozen values did not move. Registry format/fields and v2 contract table are owed.
5. **Owed with explicit code approval**: exact bit allocation and typedef, v1-to-canonical mapping/projection helper, v2 API/accessor signatures and struct placements (with D200/D190), ring/log/audit encoding, registry table and gate, header/bindings/v2 contract/tests/docs updates (including moving v2 error rules out of the frozen v1 contract per D201). No code/header change in this ruling; v1 contract/header remain frozen.
**Sources**:
- Repo: `.agents/memorys/decisions.md` D32/D94 (fault latch/stop), D157/D176/D190/D198/D200 (ctx/runtime/control block/API), D186/D191 (ring/audit), D158/D187 (old one-byte zones/one-per-rule), D201 (frozen v1 contract + v2 contract home); `docs/contracts/opendiads-bc.md:318-335`; `3rdparty/OpenDIADS-RTE/include/opendiads_bc.h:101-121`; `docs/contracts/opendiads-bc-v2.md`; third-review finding M01.
- Live-web, checked 2026-12-15 (search snippets, full pages not opened): SQLite extended result codes (`https://sqlite.org/rescode.html#extrc`, `https://sqlite.org/c3ref/c_abort_rollback.html`: low 8 bits primary code, higher bits extended detail); OPC UA StatusCode (`https://reference.opcfoundation.org/search/17?t=StatusCodes`, `https://github.com/OPCFoundation/UA-Nodeset/blob/latest/Schema/StatusCode.csv`: 32-bit bitfield status code, list managed by the specification); CANopen emergency error codes (`https://webhelp.kollmorgen.com/AKD/English/Content/CANopen/CANopen_07_01_CANopen%20Errors.htm`: standard error-code table plus profile/application-specific additional codes); JSON-RPC 2.0 (`https://www.jsonrpc.org/specification`: integer error codes with reserved protocol/server range). No direct PLC bytecode-VM 32-bit error registry precedent found; model knowledge/repo-specific for that combination.
**Community baseline**: mainstream APIs carry more than a tiny flat byte for error identity: SQLite widens one integer with low 8 bits primary + high extended detail, OPC UA uses a managed 32-bit bitfield status code, CANopen combines a standard 16-bit-class emergency code with profile/application extension, and JSON-RPC reserves explicit integer ranges. D202 follows the same principle in a refactored v2 model: one canonical 32-bit identity and registry, with the old one-byte view as a low-byte compatibility projection instead of a scarce partitioned namespace. Evidence caliber: SQLite/OPC UA/CANopen/JSON-RPC live-web snippets verified 2026-12-15; exact VM precedent is model knowledge/repo-specific.
**Long-term account**: B-4 removes the recurring "will 16 slots be enough" argument for v2/v3+: new rules and future port/vendor categories add registry entries without re-zoning, while legacy ctx/log readers still see the low-byte projection. B-2 would likely fit today's rule count but repeats a narrower version of the same bit-budget problem and forces re-expansion later; A (rebalanced one-byte zones) keeps the whole identity coupled to one byte and v3+ growth; C only defers the scarcity. The extra two bytes per canonical error value are negligible against ctx/runtime/control-block/ring/32-bit word structures, and 32-bit identity matches existing u32 slots and FFI/record widths. v1 stays frozen under D201 and maps cleanly through high-zero canonical codes; reversal to a narrower design later would touch every v2 error interface/binding/test, so deciding wide now is the low-regret choice.
**Impact**: no code today. Updated `docs/contracts/opendiads-bc-v2.md` error-model direction section; `docs/architecture.md` revision note/D202 owed bullet; `docs/modules/runtime/README.md` D202 row; `docs/modules/runtime/source-layout.md` D202 note; `docs/plans/rte-phase1/PLAN.md` third-review table row 3/27 and D202 owed row; v1 contract remains frozen (no v2 rules added).
## D203: D196 acceptance keeps on-target per-task worst-case measurement as input and adds mandatory system-level fixed-priority response-time analysis with blocking/turn-quantum budgets and 20% response-time margin for every task (2026-12-15)
**Status**: accepted (user-adjudicated, adjudication 4 of 27 of the third independent review queue: A). Extends D196/D104/D170/D128; respects D92 (priority override), D114 (native block no time bound), D135/D172 (OS threads/peer time slicing), D143/D173/D144/D182 (blocking/short sections), D148/D179 (join timeout), D166/D192 (multi-core/port declarations); no v1 image/opcode change.
**Context**: D196 required each task's on-target longest pass repeated >=100 times and `max_worst_case_time * 1.20 <= task_period_time` per task, but that is only a per-task condition: preemption by higher-priority tasks, equal-priority OS peer time slicing (D172), short critical-section/ring/accessor blocking (D143/D173/D144/D182), and unbounded native blocks (D114) can make a task set miss deadlines even when every task passes alone. The user chose A (keep D196 measurements as input plus system-level fixed-priority response-time analysis with declared interference/blocking budgets and 20% response-time margin) over B (whole-system worst-case scenario measurement only) and C (add only a total-utilization sanity check).
**Ruling**:
1. **Keep D196 measurement input**: declared target profile, per-task/per-program worst-case case matrix (all opcodes/worst loops/DIV, max 8 breakpoints, per-step checks, dispatch/switch, declared interrupt entry/exit/nesting, REAL soft-float/conversions, LTIME/SIG/constant/frame paths), on-target DWT/port cycle counter, each task's longest pass repeated >=100 times recording min/max/median, calibrated/included instrumentation overhead, no averaging/fastest-task masking. The resulting measured worst-case execution time `C_i` per task is the input to system analysis.
2. **Mandatory system-level response-time analysis**: for every task set on each core, compute worst-case response time `R_i` using fixed-priority preemptive response-time analysis (or a proven conservative equivalent): `R_i` includes the task's own `C_i`, interference from every higher-priority task, equal-priority OS peer turn-slice wait per the port's declared time-slicing quantum where applicable (D172), and blocking budgets from declared interrupt load, short critical sections/ring/accessors (D143/D173/D144/D182), and native blocks. Priority overrides (D92) and OS scheduling/priority mapping (D135/D146/D172) must be analyzed using the declared configuration, not the rate-monotonic default. Total utilization is a required sanity report but never the sole pass criterion.
3. **Acceptance threshold**: every task must satisfy `R_i * 1.20 <= T_i` (20% response-time engineering margin floor; stricter allowed, never lower), where `T_i` is that task's period/deadline; any task failing fails the D104 fitness claim. Native blocks have no default time bound (D114): a task containing a native block without a declared hard execution/blocking bound accepted by the target profile/port is not v2-fit (or must be replaced/excluded by an explicit ruling); it cannot be silently ignored in the analysis.
4. **Report and gate**: the `tests/perf` report/validator records target profile, case matrix, raw repetition statistics/overhead, all model parameters (interrupt load, OS turn quantum, blocking budgets, native-block bounds), each task's `C_i`, interference/blocking breakdown, `R_i`, period/deadline, utilization, margin factor and all-task pass/fail; acceptance checks `R_i * 1.20 <= T_i` for every task and reproducible commit/profile. Linux host runs remain throughput-only and Renode supplies no timing; 20% margin is engineering evidence, not formal WCET or safety certification, which stays separate.
5. **Owed with explicit code approval**: response-time analysis tool/calculation and report schema/validator; target profile/port declarations for interrupt, turn-quantum and blocking budgets; native-block bound/priority-ceiling admission rule; tests with passing/failing task sets, priority-override and OS peer-slicing cases, critical-section blocking cases, unbounded-native-block rejection, per-core extension and reproducible perf report; update v2 contract/architecture/README/source-layout/PLAN. No code/header change in this ruling.
**Sources**:
- Repo: `.agents/memorys/decisions.md` D92 (priority override), D104/D128/D170/D196 (fitness/measurement/20% margin), D114 (native block no time bound), D135/D146/D166/D172 (OS threads/priority/peer time slicing), D143/D173/D144/D182 (short critical sections/LTIME pair blocking), D148/D179 (join timeout), D192 (caps/RAM/port declarations); `docs/architecture.md:840,844-849,881,885`; `docs/contracts/opendiads-bc.md:126`; `docs/contracts/opendiads-bc-v2.md`; third-review finding H03.
- Live-web, checked 2026-12-15 (search snippets, full pages not opened): HSM University CMP-440 lesson 4 (`https://hsmuniversity.org/us/course/cmp-440-real-time-systems/lesson-4-fixed-priority-scheduling-and-response-time-analysis`: fixed-priority scheduling and response-time analysis; bound test can be inconclusive and response-time analysis decides); Atlas of Engineering (`https://atlasofengineering.com/computer-engineering/rate-monotonic-scheduling`: Liu-Layland RM utilization bound is sufficient only, exact response-time analysis decides; bound shrinks toward ln 2 ~0.69 for many tasks). No PLC-specific response-time-analysis standard found for this core; model knowledge/repo-specific for mapping native blocks/port turn quantum into the analysis.
**Community baseline**: fixed-priority real-time scheduling practice uses per-task WCET measurements as input and then proves schedulability with response-time analysis including higher-priority preemption and blocking; a utilization bound is only a fast sufficient/necessary screen and can be inconclusive. D203 therefore keeps D196's on-target worst-case measurements but adds exact fixed-priority response-time analysis with declared interrupt/turn-quantum/blocking/native-block budgets and a 20% per-task response-time margin; it rejects relying on whole-system sampling alone or total utilization alone. Evidence caliber: HSM University and Atlas of Engineering live-web snippets verified 2026-12-15; PLC-specific adaptation is model knowledge/repo-specific.
**Long-term account**: A gives a defensible engineering proof chain: measured C_i on target -> response-time analysis with explicit interference/blocking terms -> per-task 20% margin -> auditable report/validator; it scales to priority overrides, OS peer time slicing and per-core extension and makes hidden blocking/native-block costs explicit. B samples a combinatorial space of phasing/interleavings and cannot prove all cases; C (utilization only) is necessary but misses blocking/preemption deadline misses. Reversal costs: A adds report fields/ports parameters/analysis tool now, but later changes add terms rather than replacing the acceptance model; B/C would eventually need A anyway for a convincing fitness claim.
**Impact**: no code today. Updated `docs/contracts/opendiads-bc-v2.md` fitness direction; `docs/architecture.md` revision note, Fitness evidence row and D203 owed bullet; `docs/modules/runtime/README.md` fitness row; `docs/modules/runtime/source-layout.md` D203 note; `docs/plans/rte-phase1/PLAN.md` third-review table row 4/27 and D203 owed row; v1 contract unchanged.
## D204: v2 deployment manifest is a separate signed artifact bound to the image hash/version and verified through the D167 trust chain before use; unsigned manifests only in explicit non-production simulation mode (2026-12-15)
**Status**: accepted (user-adjudicated, adjudication 5 of 27 of the third independent review queue: B). Clarifies/extends D167/D169/D189/D191/D193 and D201 v2 contract home; D179/D189 pre-manifest failure safe-state rules stand; D167 key management/provisioning details remain owed; no v1 image/opcode change.
**Context**: D189 made safe values/readback "trusted-manifest-only" but manifest validation was only syntactic/semantic: D167 signed only the boot container (image + version/anti-rollback counter + signature), while D193 kept the bus/device manifest as host/deployment config outside the image. A modified deployment manifest could change safe values, readback mappings or bus slot tables to valid-but-dangerous values without touching the signed image; D191 gateway permissions protect who may edit, not file authenticity. The user chose B (separate signed manifest bound to image hash/version and verified before use) over A (bundle all manifest data into the signed image/boot container) and C (keep manifest unsigned, rely on gateway/filesystem permissions/audit).
**Ruling**:
1. **Signed deployment manifest**: the v2 manifest (safe values, readback declarations, bus/device slot/direction and deployment-level declarations) remains a host/deployment artifact outside the image (D193), but becomes a signed artifact carrying a versioned schema, canonical signed bytes/signature (with signer/key identity/role), optional signer roles (for example firmware vs deployment/integrator keys), and a cryptographic binding to the exact image identity (image hash/`image_sum`, image version/version epoch as applicable, and the anti-rollback/version fields coordinated with D167). A manifest from another image, version, site or signer must not be accepted as matching.
2. **Verification chain and ownership**: before use, production boot/load verifies the image signed boot container per D167 and then the signed manifest's signature, image binding, schema/semantic validity and freshness/anti-rollback status through the same hardware-root-anchored trust chain. The port/bootloader verifies on real hardware before loading/arming or applying any manifest declaration; host/deployment tools verify before writing/deploying; D191 gateway authentication/authorization/audit remains required for who may deploy/change but never substitutes for manifest cryptographic integrity. `opendiads_bc.h`/core stay crypto-free; verification code/keys stay port/bootloader/host-tool owned. A Linux/edge production deployment without a hardware/platform trust anchor (secure boot/TPM/verified boot/measured state/etc.) must declare its trust configuration or run only in an explicit non-production/local-trust mode; unsigned/unverified manifests are allowed only under an explicit non-production simulation flag and never in production.
3. **Only verified declarations take effect**: safe values, readback declarations and bus slot/direction tables from a manifest take effect only after D167 image verification + successful load + manifest signature/binding/schema/semantic/freshness verification (D189 trusted-manifest ordering). Any missing manifest, invalid signature/key, image hash/version mismatch, unsupported schema, semantic/range failure, expired/rollback-rejected version or unverifiable path rejects the manifest and does not apply any of its declarations: pre-manifest boot/load failure stays stopped with port/hardware default safe state (D189), normal host stop uses only previously verified state, and the failure/reason is recorded/audited (D191/D202 error codes). No fallback to unverified safe values.
4. **Audit/keys**: D191 audit logs manifest deployment/change/verification result (principal/role/session/source, manifest version/hash/signature/key id, bound image identity, result/reason, no secrets); key generation/provisioning/rotation/revocation and separate signing roles belong to host/toolchain and port/device provisioning (D167/N22); hardware root of trust/public-key-hash provisioning and manifest-verification storage/layout are owed with the port.
5. **Owed with explicit code approval**: signed-manifest schema/canonicalization/signature format/binding fields/version/freshness rules (coordinated with anti-rollback/rollback ruling), port/bootloader/host verifier interfaces and errors (D202 canonical codes), Linux production trust-anchor modes/local-trust declaration, safe-value/readback/bus-table application gating, tests for tampering, wrong key, wrong image/version, replay/rollback, unsigned simulation flag, failure safe state, audit and key provisioning. Update v2 contract/architecture/README/source-layout/PLAN; no code/header change in this ruling; v1 contract/header frozen.
**Sources**:
- Repo: `.agents/memorys/decisions.md` D167 (signed boot container/hardware root/update), D169/D189 (trusted manifest safe values/readback/pre-manifest safe state), D191 (gateway/audit/trust boundary), D193 (bus/deployment manifest outside image), D201 (v2 contract home), D202 (canonical error codes), D100/D138/D148/D179 (trust/safe-state/timeout); `docs/contracts/opendiads-bc.md:113,123,125,126`; `docs/architecture.md:876,880`; `docs/contracts/opendiads-bc-v2.md`; third-review finding H04.
- Live-web, checked 2026-12-15 (search snippets, full pages not opened): Alertica (`https://www.alertica.io/articles/device-configuration-standards`: IEC 62443 FR3 System Integrity covers firmware/software/configuration-data integrity verification and configuration baseline checks); Safeguard Blog (`http://safeguard.sh/resources/blog/unified-kernel-images-explained-uki-systemd-boot-and-measured-linux-boot`: UKI bundles kernel/initrd/kernel command line into one signed UEFI PE file so Secure Boot protects all; separate config file is not protected by the kernel signature); RAUC reference (`https://rauc.readthedocs.io/en/latest/reference.html#gdbus-method-de-pengutronix-rauc-installer-installbundle-args-require-manifest-hash`: signed manifest identifies bundle contents; install can require manifest hash so a different correctly-signed bundle is detected and aborted). No direct PLC bytecode deployment-manifest precedent found; model knowledge/repo-specific for that mapping.
**Community baseline**: industrial security guidance (IEC 62443-4-2 FR3) treats configuration data as part of system integrity, not only firmware images; boot/update systems either put config inside a signed image/bundle (UKI style) or sign a separate manifest and bind it to the image/bundle hash (RAUC manifest-hash style). D204 chooses the signed separate manifest branch to preserve D193's image/deployment separation while giving safe values/readback/bus slot tables cryptographic authenticity and image binding. Evidence caliber: Alertica/Safeguard/RAUC live-web snippets verified 2026-12-15; PLC-specific adaptation is model knowledge/repo-specific.
**Long-term account**: B preserves the application-image vs site-deployment split: changing bus slot tables or safe values requires a newly signed manifest bound to the same image, not rebuilding/re-signing the firmware image; it supports separate firmware and integrator/deployment signing roles and multi-site manifests for one image. A gives one signed container but couples every site's deployment to a firmware rebuild/version bump; C keeps convenience but fails configuration-integrity expectations and would require redesign later. B also gives a natural place for the anti-rollback/rollback policy (next adjudication) and manifest freshness checks. Reversal cost: extracting safety-critical declarations into the signed image later is possible on top of B; splitting A's image-embedded deployment config later requires redoing image/version/signing flows.
**Impact**: no code today. Updated `docs/contracts/opendiads-bc-v2.md` manifest trust direction; `docs/architecture.md` revision note/D204 owed bullet; `docs/modules/runtime/README.md` D204 row; `docs/modules/runtime/source-layout.md` D204 note; `docs/plans/rte-phase1/PLAN.md` third-review table row 5/27 and D204 owed row; v1 contract/header unchanged.
## D205: Anti-rollback uses an independent security version/floor advanced only after trial health confirmation; explicit rollback is allowed only in the trial window to the previous known-good slot, and old images below the advanced floor are rejected unless re-signed as a higher security version (2026-12-15)
**Status**: accepted (user-adjudicated, adjudication 6 of 27 of the third independent review queue: A). Clarifies/amends D167 (signed boot/anti-rollback/dual-slot) and D199 (warm update rollback/diagnosis); coordinates D204 signed manifest image binding, D191 auth/audit, D197 reset/boot token, D148/D179 stop/join timeout, D94 post-commit fault; no v1 image/opcode change.
**Context**: D167 required a version/anti-rollback counter and rejected images below the stored minimum, while D199 retained the old image for explicit rollback/diagnosis and allowed explicit rollback via prepare/commit old image or stop/full reload. Once a new version advanced the floor, rolling back the old image became a prohibited downgrade; the two rulings contradicted each other. The user chose A (two-phase trial/health-confirmation with floor advanced only after confirmation; rollback allowed in the trial window only; after floor advance old images need re-signing with a higher security version) over B (always-allowed rollback through signed override/maintenance mode) and C (immediate floor advance / old image never executable, removing executable rollback).
**Ruling**:
1. **Independent security version/floor**: every production boot image carries a monotonic security version (anti-rollback counter) independent of its normal image/main version. The device stores the current minimum allowed security version (floor) in port/hardware-protected monotonic storage (D167 hardware root/N22; counter cannot decrease). Boot/load accepts an image only if its signature/integrity, manifest binding (D204) and security version satisfy the floor (`image_security_version >= floor`).
2. **Trial window and two-phase confirmation**: after an update/warm-update commit writes/activates the new image, the controller enters a declared **trial window**; the floor is **not** advanced yet. The trial state (candidate slot/image identity/security version, previous known-good slot/image, confirmation deadline/policy) is persisted by the port/bootloader/host so reset/power loss cannot silently lose it. During the trial window, explicit rollback to the previous known-good slot/image is allowed (D199 prepare/commit old image or stop+full reload; authorized/audited through D191; signed image and matching D204 manifest verified) and does not violate anti-rollback. Health confirmation uses a port/profile/host-declared criterion (for example successful boot/run to an application confirmation point, healthy live window, or explicit authorized operator confirmation within a declared deadline). Only after confirmation does the port/bootloader advance the floor to the new image's security version and record/audit the confirmation.
3. **Post-confirmation behavior**: once the floor is advanced, every image with a lower security version is rejected by D167 even if correctly signed; the old image may remain only for diagnostics/non-executable retention or be reclaimed. Reverting old functionality requires the vendor to re-package and sign the old code as a **new image with security version >= floor** (the monotonic floor never decreases). No signed override/maintenance path bypasses the floor in this ruling. D199's explicit rollback/diagnosis promise is therefore scoped to the trial window or to a newly re-signed higher-security-version image.
4. **Failure/edge behavior**: during the trial window, boot failure, power loss or reset follows D167 dual-slot/known-good fallback or stays stopped in port/hardware safe state, with trial state preserved and no premature floor advance; post-commit runtime fault follows D94 stop with no automatic rollback, and an explicit rollback remains available only while still inside the trial window and authorized/audited. D197 reset/boot-token detection, D148/D179 join-timeout safe-state handoff and D191 gateway/audit rules apply; D204 manifest must match whichever image is active/rolled back (no mixed image/manifest). Rollback attempts outside the window or below floor are rejected with explicit canonical error codes (D202) and audited.
5. **Owed with explicit code approval**: security-version field in signed image/container and manifest binding rules; floor storage/read/write/confirmation protocol and port/bootloader/host confirmation hooks/deadlines; persisted trial state and power-loss/dual-slot recovery; explicit rollback eligibility check during commit/reload; error identifiers/audit records; tests for trial rollback before confirmation, floor advance after confirmation, rejection after floor advance, power-loss/failed-boot/no-premature-advance, re-signed higher-security-version old code, manifest/image mismatch, unauthorized rollback, audit and key/counter provisioning. Update v2 contract/architecture/README/source-layout/PLAN; no code/header change in this ruling; v1 contract/header frozen.
**Sources**:
- Repo: `.agents/memorys/decisions.md` D167 (signed container/anti-rollback/dual-slot/safe-state), D199 (warm update rollback/diagnosis/explicit rollback), D204 (signed manifest image binding), D191 (gateway/audit), D197 (reset/boot token), D94 (post-commit fault stop), D148/D179 (join-timeout stop-safe), D202 (error codes); `docs/contracts/opendiads-bc.md:121,123`; `docs/architecture.md:876,877`; `docs/contracts/opendiads-bc-v2.md`; third-review finding S01.
- Live-web, checked 2026-12-15 (search snippets, full pages not opened): Habsi Blog (`https://blog.habsi.net/over-the-air-firmware-updates-for-constrained-devices-explained-how-a-b-slots-signed-manifests-and-rollback-protection-keep-fleets-recoverable`: rollback and anti-rollback pull in opposite directions; rollback allowed only inside the trial window to the previous slot; monotonic counter moves only after health confirmation, never before; hardware monotonic counters are one-way doors; security counter is independent from image version); Alertica (`https://www.alertica.io/articles/device-configuration-standards`: IEC 62443 FR3 configuration/integrity baseline checks). No direct PLC-specific trial-window/anti-rollback standard found; model knowledge/repo-specific for the PLC warm-update mapping.
**Community baseline**: mainstream secure A/B update practice does not advance an irreversible anti-rollback floor at the instant of switching: it writes the inactive slot, boots the new image in a trial window, allows rollback to the previous slot while unconfirmed, and advances the monotonic security counter only after a health check confirms the new image. After the counter advances, downgrade is a one-way door; recovering old code requires re-signing/repackaging it as a higher version. D205 adopts this for D167/D199: trial-window rollback preserves recoverability without weakening post-confirmation anti-rollback; signed-override rollback (B) would reopen the downgrade hole, and immediate floor advance (C) would break recoverability and D199. Evidence caliber: Habsi live-web snippet verified 2026-12-15; Alertica live-web snippet for industrial integrity context; PLC mapping is model knowledge/repo-specific.
**Long-term account**: A separates "update failed/trial" recovery from "confirmed downgrade protection": engineers can roll back a bad update during trial without waiting for a vendor rescue image, while an attacker cannot downgrade a confirmed device even with a correctly signed old image; after confirmation, old functionality is still recoverable only through a properly signed, higher-security-version reissue, preserving the one-way-door property. v2 warm update/rollback (D199) and D204 signed manifest fit this two-phase model; B would create a permanent exception path and broaden attack surface; C would make every signed bad update unrecoverable and force D199 rollback to be abandoned. Reversal cost: A's trial state/confirmation hooks are additive to D167; moving to B or C later would require weakening or removing rollback guarantees across bootloader/port/host/tests.
**Impact**: no code today. Added `docs/contracts/opendiads-bc-v2.md` anti-rollback/trial direction; updated `docs/architecture.md` revision note/D205 owed bullet and D167/D199 wording; `docs/modules/runtime/README.md` D205 row; `docs/modules/runtime/source-layout.md` D205 note; `docs/plans/rte-phase1/PLAN.md` third-review table row 6/27 and D205 owed row; v1 contract/header unchanged.
## D206: Warm-update commit and privileged operations use a short-lived single-use prepared-update capability, commit-time revalidation/fencing, immutable or rehashed staging, serialized gateway access, and durable write-ahead audit with fail-closed post-swap handling (2026-12-15)
**Status**: accepted (user-adjudicated, adjudication 7 of 27 of the third independent review queue: A). Clarifies/extends D191 (gateway/auth/replay/freshness/audit fail-closed), D199 (warm update prepare/commit/abort), D204 (signed manifest binding), D205 (trial/anti-rollback), D197 (reset/boot token), D143/D173 (sync seam), D202 (canonical errors); no v1 image/opcode change.
**Context**: D199 separates prepare (validate while old image runs) from commit (tick-boundary swap) and D191 requires authentication/roles/replay-freshness/session controls plus fail-closed audit, but no rule required commit to revalidate principal/session freshness/revocation, the prepared update identity/checksum/signature, immutable staging or hash recheck, old-image/epoch/boot-token freshness since prepare, serialized privileged operations, or a write-ahead durable audit order. A stale/revoked authorization, a host buffer mutated/swapped after prepare (TOCTOU), a reset/power cycle or old-image change between prepare and commit, a concurrent force/stop/debug/read operation, or an audit failure after swap could apply an unauthorized/outdated image or leave no trustworthy audit record. The user chose A (prepare capability + commit revalidation/fencing + immutable/rehashed staging + serialized gateway + two-phase durable audit) over B (commit re-auth only, trust prepared buffer, audit after swap) and C (collapse prepare/commit into one operation at swap).
**Ruling**:
1. **Prepared-update capability**: a successful prepare returns a short-lived, single-use prepared-update ID/capability bound to canonical image identity (hash/`image_sum`, signature/key identity, version/epoch/security version, manifest hash per D204), old image/version/epoch and boot_token/reset_cause observed at prepare (D197), principal/role/session/source, preserve declaration, quiesce expectations and a declared expiry/nonce. Commit requires a valid, unexpired, unused capability; abort consumes/releases it; no swap without one.
2. **Commit-time revalidation and fencing**: commit is a separate privileged request through the D191 gateway. Before swapping, re-check principal/role/session freshness/revocation, replay/nonce and single-use capability status, expired/aborted capability, and that boot_token/reset_cause, old image/version/epoch and active manifest identity are unchanged since prepare; any changed/expired/revoked/reset condition rejects commit with the old image/state untouched (no mutation) and requires re-prepare (or follows the D148/D179/D167 safe-stop path when quiesce/join/reset requires it). Commit cannot apply a capability prepared for another controller, session, image or epoch.
3. **Staging integrity (TOCTOU)**: host/port must either provide an immutable/write-protected staging buffer/handle held from prepare through commit or commit must re-verify/recompute the canonical image hash/checksum/signature over the exact same buffer/handle/path and compare against the prepared digest before swap; mismatch/missing/changed buffer rejects commit with old state untouched. The active manifest must match the exact image being switched (D204/D205); no mixing old/new image, tables or manifest.
4. **Serialization and quiescence**: the gateway serializes privileged operations for a controller across prepare/commit/abort; concurrent force/clear, variable write, pause/step/breakpoint/DAP debug, stop/restart, reload, other updates or privileged reads are blocked/rejected during the commit transaction (and host readers/control/ring/bus access are quiesced per D199) so no mixed view or state change slips between validation and swap. Aborted/failed transactions release/lock out the capability deterministically. Ordinary non-privileged diagnostics may continue unless quiesced by commit.
5. **Durable two-phase audit**: privileged commit requires a synchronous durable append-only audit `commit-intent` record written and confirmed before swap (principal/role/session/source, prepared-update ID/nonce, old/new image and manifest identities/hashes/versions/epochs, preserve list, quiesce/join result/expectation, decision/result intent; no secrets). If the intent cannot be durably recorded, commit is rejected fail-closed with the old state untouched. Only after durable intent may the swap run; after swap a durable `commit-result` record is appended atomically/durably. If the post-swap result append fails, the controller enters the stopped/port safe-state path with a durable failure marker/record (D191/D179/D167) and does not continue normal operation; audit records are never dropped/overwritten. This durable append-only privileged-audit path is distinct from best-effort asynchronous diagnostic/telemetry logs; other privileged operations (force/write/pause/stop/reload/boot update) use the same durable path/fail-closed rule per D191. The ported async/drop-oldest audit design is overridden for privileged audit records.
6. **Owed with explicit code approval**: prepared-update ID/capability schema/lifetime/nonce/single-use store; session revocation/freshness checks and gateway serialization/locks; boot-token/epoch/old-image fencing fields; immutable staging/handle or commit rehash verification; durable synchronous audit backend/schema/write-ahead intent/result and post-swap fail-closed stop marker; host/port/audit integrations; error identifiers (D202) and audit fields; tests for expired/replayed/wrong-session/wrong-controller capability, reset/old-image change between prepare and commit, revoked session, staging buffer swapped/corrupted, concurrent force/stop/debug/read attempt, audit backend failure before swap (old untouched), audit failure after swap (fail-closed stopped), abort/lockout, manifest/image mismatch and D205 trial interaction. Update v2 contract/architecture/README/source-layout/PLAN and reconcile audit design; no code/header change in this ruling; v1 frozen.
**Sources**:
- Repo: `.agents/memorys/decisions.md` D191 (security gateway/auth/roles/replay-freshness-session/fail-closed audit), D199 (prepare/commit/abort/swap/quiesce/preserve), D204 (signed manifest/image binding), D205 (trial/anti-rollback floor), D197 (reset/boot token), D143/D173 (sync seam/short section), D148/D179 (join timeout/stop-safe), D167 (boot safe state), D202 (canonical errors); `docs/contracts/opendiads-bc.md:110,121,123,125`; `docs/architecture.md:1000-1014,1059-1075`; `docs/contracts/opendiads-bc-v2.md`; third-review findings S02/M08/S03.
- Live-web, checked 2026-12-15 (search snippets, full pages not opened): TUF metadata roles (`https://theupdateframework.io/docs/metadata`: version numbers stop rollback attacks, expiration stops freeze attacks, snapshot metadata stops mix-and-match; signed role/freshness consistency required); RAUC reference (`https://rauc.readthedocs.io/en/latest/reference.html#gdbus-method-de-pengutronix-rauc-installer-installbundle-args-require-manifest-hash`: install can require manifest hash; a different correctly-signed bundle is detected and installation aborted); Alertica IEC 62443 FR3 context (`https://www.alertica.io/articles/device-configuration-standards`: configuration/firmware integrity checks). No direct PLC warm-update commit-token/TOCTOU standard found; model knowledge/repo-specific for mapping these update-security practices to D199's tick-boundary swap.
**Community baseline**: secure update frameworks separate metadata freshness/anti-rollback/mix-and-match protection from content verification and bind install to an exact manifest/content hash (TUF, RAUC manifest-hash); TOCTOU and authorization freshness are treated as real attack surfaces, and privileged actions need tamper-evident audit. D206 applies that to D199/D191: prepare issues a short-lived capability, commit re-authenticates/fences/revalidates the exact staged content, serializes other privileged actions, and uses durable write-ahead audit intent + result with fail-closed handling instead of best-effort async logs. Evidence caliber: TUF/RAUC/Alertica live-web snippets verified 2026-12-15; PLC mapping is model knowledge/repo-specific.
**Long-term account**: A turns warm update into an explicit bounded privileged transaction with a single-use capability and durable two-phase audit, matching the safety/security stakes of whole-controller switching; it scales to multi-controller/multi-session fleets and makes incident forensics possible (who prepared, what hash/epoch, what quiesce/join result, what outcome). B leaves TOCTOU, replay/stale capability and audit-loss holes; C removes the cross-phase window but pushes validation/signature/hash time into the stop/quiesce window and changes D199's low-downtime design. Reversal cost: A's capability/audit fields can be simplified later if overhead proves high (e.g., cached verified immutable handle) without weakening security; moving from B to A later requires reworking every deploy/update path and audit backend.
**Impact**: no code today. Added `docs/contracts/opendiads-bc-v2.md` capability/commit/audit direction; updated `docs/architecture.md` revision note/D206 owed bullet; `docs/modules/runtime/README.md` D206 row; `docs/modules/runtime/source-layout.md` D206 note; `docs/plans/rte-phase1/PLAN.md` third-review table row 7/27 and D206 owed row; v1 contract/header unchanged.
## D207: Audit is split into a synchronous durable append-only tamper-evident fail-closed privileged-audit channel and an asynchronous RT-safe droppable diagnostic/telemetry channel that cannot serve as privileged-audit evidence (2026-12-15)
**Status**: accepted (user-adjudicated, adjudication 8 of 27 of the third independent review queue: A). Extends D191 and D206 to all privileged operations, resolves the conflict with the async/drop-oldest reference audit design (`docs/modules/runtime/audit-logging-design.md`); coordinates D186/D180 (ring/tick/time), D50 (logs/MCAP), D179/D167 (safe-state), D202 (canonical errors); no v1 image/opcode change.
**Context**: D191 requires every privileged operation (allowed or denied) to produce an append-only audit record and remote privileged writes to fail closed when audit cannot be written, while the ported audit-logging design says writes never enter the RT path, complete asynchronously, drop oldest events on a full buffer, reject writes on disk-full without blocking runtime, and fsync in 100 ms batches. D206 already made warm-update commit use durable write-ahead intent/result and stated that the privileged-audit path overrides async diagnostic logs; ruling 8 makes the two-channel boundary and integrity/retention rules general. The user chose A (split privileged audit = synchronous durable append-only tamper-evident fail-closed / never dropped, diagnostic telemetry = asynchronous RT-safe droppable) over B (all logs synchronous durable fail-closed) and C (keep async/droppable logs and relax D191).
**Ruling**:
1. **Privileged audit channel**: every D191 privileged operation (force mark/value set/clear, program variable write, pause/resume/step/breakpoint modification, stop/restart request, image reload, D199/D206 warm update prepare/commit/abort/rollback, D167 boot update/slot switch trigger, security/deployment configuration change) produces a synchronous durable append-only audit record; the operation does not take effect/complete until the required durable audit record/ordering is confirmed (D206 commit-intent before swap/result after swap remains the reference; other privileged ops declare their pre-effect/result ordering). If the audit record cannot be durably committed, the operation is rejected fail-closed with state unchanged (or stopped/safe-state per the applicable D148/D179/D167 rule if already mid-transaction). An explicit local-trust/unsigned non-production simulation profile may declare a non-durable mode only when visibly non-production; production never relaxes this rule.
2. **Privileged-audit integrity and availability**: records are append-only, never overwritten/dropped/truncated while unarchived, tamper-evident (hash chain/Merkle/WORM or equivalent with verification/optional external anchor/remote replication), and readable read-only by authorized auditors. Each record includes principal/role/session/source, action, target/before/after values where applicable, host time and controller tick (D180/D186), result/reason, and no secrets; denied operations are also recorded. Disk-full/write/fsync/retention failure blocks new privileged operations and raises an explicit alarm/status (no silent loss); retention/rotation policy may archive/roll over but never deletes unarchived privileged audit records without a declared retention rule; backup/export is allowed for audit offload. Timestamp/tick correlation and retention policy are deployment-declared.
3. **Diagnostic/telemetry channel**: pass begin/end, faults, bus events, performance, and general diagnostics remain on the asynchronous RT-safe path (ring/log/MCAP; D186 record rules, drop-oldest with explicit loss counters/alerts, batched fsync allowed). Diagnostic/telemetry records are never accepted as privileged-audit evidence; the ported `audit-logging-design.md` privileged-audit/asynchronous-fsync parts are superseded for OpenDIADS runtime privileged audit by D191/D206/D207, while its generic diagnostic logging ideas remain reference input. Both channels are explicitly distinguished in docs/config/UI.
4. **Trust/ownership**: the core stays crypto-free/RT-safe; privileged audit storage, durability, tamper-evidence/anchoring, read-only access, key/protection and audit backend are host/gateway/deployment-owned under D191; audit writes are not accepted from untrusted callers; no secrets logged; audit failure/cause maps to D202 canonical error codes and D191 gateway responses.
5. **Owed with explicit code approval**: privileged-audit record schema/fields/ordering per operation, synchronous durable backend/storage (WORM/hash chain/external anchor/remote forwarding), read-only auditor access/export, retention/rotation/retention-failure policy, disk-full/fsync-failure/retention failure handling and alarms, time/tick correlation, denied-operation coverage, local-trust non-production declaration, reconciliation of `audit-logging-design.md`, tests for disk-full/fsync failure before/after operation, tamper verification, read-only access, drop-count visibility on diagnostic channel, no privileged evidence from diagnostic records, RT latency unaffected by ordinary diagnostic logging, and audit ordering for D206. Update v2 contract/architecture/audit design/README/source-layout/PLAN; no code/header change in this ruling; v1 frozen.
**Sources**:
- Repo: `.agents/memorys/decisions.md` D191 (privileged op gateway/audit/fail-closed/no secrets), D206 (warm-update two-phase durable audit, override async diagnostic logs), D202 (canonical errors), D186/D180 (ring/tick/time correlation), D50 (logs/MCAP), D167/D179 (safe-state), D148/D179 (stop paths); `docs/contracts/opendiads-bc.md:110,121`; `docs/architecture.md:1000-1014`; `docs/modules/runtime/audit-logging-design.md:12-17,166,343,379,390`; `docs/contracts/opendiads-bc-v2.md`; third-review finding S03.
- Live-web, checked 2026-12-15 (search snippets, full pages not opened): UpGuard ISA/IEC 62443-3-3 (`https://upguard.com/blog/isa-62443-3-3-2013`: all audit records use timestamps; authorized users get read-only access without modification capability); Industrial Defender IEC 62443 compliance (`https://industrialdefender.com/ot-cybersecurity/iec-62443-compliance`: reconstruct what happened including logs, time synchronization, event retention and context); Dmitrii Zatona tamper-evident audit logs (`https://zatona.dev/blog/tamper-evident-audit-logs`: hash chains, Merkle trees, external anchoring); GitHub pg-tamper-evident-audit (`https://github.com/JooyoungOfficielEpitech/pg-tamper-evident-audit`: WORM triggers, SHA-256 hash chain, verify()). No direct PLC runtime audit-channel split precedent found; model knowledge/repo-specific for the RT-safe diagnostic split.
**Community baseline**: industrial audit expectations require tamper-evident, timestamped audit records with read-only authorized access, retention and reconstructable context; practical tamper-evident logs use append-only/WORM storage, hash chains/Merkle trees and optional external anchoring/remote replication. At the same time real-time runtimes keep high-frequency diagnostic telemetry off the RT path via asynchronous/droppable buffers with loss accounting. D207 separates the two: privileged audit is synchronous durable append-only tamper-evident fail-closed; diagnostic telemetry stays async/RT-safe/droppable and cannot substitute for privileged audit. Evidence caliber: UpGuard/Industrial Defender/Zatona/GitHub live-web snippets verified 2026-12-15; PLC-specific split is model knowledge/repo-specific.
**Long-term account**: A lets ordinary control-path diagnostics remain lock-free/droppable without ever weakening the security/compliance guarantee for privileged actions; audit backend/WORM/anchor/read-only access can evolve independently (local durable file to remote SIEM/anchoring) without touching VM/RT internals. B couples every pass/fault diagnostic to disk/fsync and risks missing RT deadlines; C keeps RT easy but destroys the D191 fail-closed/audit-integrity guarantee and would have to be redone for any industrial security claim. Reversal cost: A's channel boundary and schema are additive; B-to-A or C-to-A require reworking all logging call sites, storage backends and tests.
**Impact**: no code today. Added `docs/contracts/opendiads-bc-v2.md` audit-channel direction; updated `docs/architecture.md` revision note/D207 owed bullet; `docs/modules/runtime/README.md` D207 row; `docs/modules/runtime/source-layout.md` D207 note; `docs/modules/runtime/audit-logging-design.md` OpenDIADS ruling banner; `docs/plans/rte-phase1/PLAN.md` third-review table row 8/27 and D207 owed row; v1 contract/header unchanged.
## D208: Warm update is restricted to layout-compatible task/program/variable/signal/priority/stack layouts; incompatible topology falls back to stop+full reload; preallocated reusable task/thread resources, explicit warm-update peak RAM budget, image/version epoch, and staged failure/timeout/rollback semantics apply (2026-12-15)
**Status**: accepted (user-adjudicated, adjudication 9 of 27 of the third independent review queue: A). Clarifies/amends D199 and coordinates D205 (trial rollback/anti-rollback), D206 (commit capability/audit), D204 (signed manifest), D198 (caller ownership), D192 (RAM budget), D190/D200 (control block/runtime/epoch), D148/D179 (join-timeout safe stop), D94 (post-commit fault stop), D165 (fallback stop+full reload), D202 (canonical errors); no v1 image/opcode change.
**Context**: D199 allowed prepare/commit/abort warm update and retained old images for rollback but left resource ownership/RAM peak, task/thread topology changes, rollback state semantics, epoch field placement and failure/timeout branches ambiguous: "pre-commit failure aborts old intact" conflicted with join-timeout D148/D179 stop-safe, D190 lacked the image version/epoch field D199/D206 assumed, and D192's RAM budget did not account for old+new buffers during update. The user chose A (strict layout-compatible warm update; topology changes reject and fall back to stop+full reload; preallocated reusable task/thread resources; warm-update peak RAM budget and epoch field; staged failure/timeout/rollback semantics) over B (fully flexible topology updates with complete shadow runtime/threads/stacks) and C (drop warm update; every update is stop+full reload).
**Ruling**:
1. **Warm-update scope and layout compatibility**: warm update is allowed only when the new image is layout-compatible with the running image: same task count/IDs/periods/priorities/core-ids, same program count/list and task-program binding, same program/task ctx/stack slot sizes and task-state layout, same variable table names/types/slot layout, same signal array shape/type/LTIME pair layout, and compatible bus slot/direction table (D193/D204); code instructions, constant table, TLV extensions, layout-conforming safe-value/readback declarations, signed manifest contents and image/security versions may change. Any task/program/priority/period/stack/variable/signal-layout incompatibility is rejected at prepare with a D202 canonical error and falls back to stop+full reload (D165/D199). No implicit topology/layout change is allowed through warm update.
2. **Resource ownership and warm-update peak RAM**: all image/table/ctx/task/stack/register/control-block buffers remain caller/host-owned (D198); core allocates/frees/copies none. Task slots, ctx, task state/control words/counters/event latches, register blocks, OS thread stacks/TCBs/TLS/FPU contexts are preallocated at deployment/load for the strict layout and retained/reused across warm update; no task/thread/stack/priority creation, deletion or allocation may occur once commit's quiesce begins. A port that must park tasks at safe step/pass boundaries and resume them keeps those slots; if it must join/terminate and restart threads, equivalent resources are preallocated/deprovisioned only during prepare, and allocation/creation failure rejects prepare with old state running. D192 platform RAM budget tables and the host/deployment validator add an explicit warm-update peak term: old image + old tables + new image + new tables + preserve/staging/validation buffers (task stacks/threads/control blocks are not doubled because layout is compatible) plus declared port overhead; over-budget rejects prepare/deployment. Old image/tables are pinned read-only by the host through the D205 trial window/rollback decision and reclaimed only after explicit trial end/cleanup or permitted D205 re-sign; the core never frees/reuses them implicitly.
3. **Staged failure and timeout semantics**: (a) prepare/validation/authorization/signature/layout/budget failure or abort before commit quiesce: old image/state continues untouched, shadow prepared resources are discarded/released; (b) once commit enters quiesce/join, a D148 join-deadline timeout follows the D148/D179 stop-safe path: controller stops, no host safe-value/zero fill, no final port write/readback, port/hardware watchdog owns outputs, runtime memory/control block/stacks are held until reset; this is not abort-to-old and old execution does not resume; the timeout/failure is recorded/audited; no mixed state is created; (c) successful swap: new image starts at the next tick/input boundary, old image/tables stay pinned read-only; a post-commit fault in the new image follows D94 stop with no automatic rollback; (d) explicit rollback (D205 trial window or authorized re-signed higher-security-version image) is another whole-controller validated/fenced/audited switch to the old image, not a historical snapshot rewind: signal array, same-power-cycle force values/marks, tick, applicable control-block fields and declared retained signal slots keep their current switch-time values; task/program internals (pc/registers/flags/err/halted/breakpoints/pause/counters/event pending) reset per D111/D194/D199, so prior output side effects are not undone; rollback also obeys D204 manifest/image binding, D205 trial/anti-rollback floor, D206 capability/revalidation/fencing/durable audit, and D148/D179 timeout safe-stop rules. No automatic rollback/ping-pong occurs.
4. **Image/version epoch field**: add an explicit public image/version epoch field to the D190 control block/runtime (D200) layout with exact type/offset in the v2/D171 layout table; it is updated atomically in the same short seam critical section as a successful swap or rollback, identifies the active image/version pair (together with D204 manifest hash/D205 trial state/D206 prepared capability/old-image fencing), and is readable by host/port/tools so readers can detect mixed old/new views and stale prepared capabilities. Exact field name/width/offset/API and reader checks are owed; D190/D200/D205/D206 references are updated together.
5. **Task/thread lifecycle across commit**: because the layout is compatible, the task/program/ctx/stack/thread slot set is identical before and after; commit quiesces/park tasks at safe boundaries, swaps code/constant/table/ctx binding and resets internal task/program state, then new scheduling starts next tick; priority/peer mapping (D135/D146/D172) and native-block join/watchdog behavior (D148/D179) are validated before swap; no mid-pass migration; declared state preservation follows D199/D205/D206. Any port unable to satisfy park/switch or preallocated-join semantics must reject warm update and use stop+full reload.
6. **Owed with explicit code approval**: exact layout-compatibility field checklist/table and rejection error codes; epoch field layout/API/reader checks; D192 warm-update peak formula/platform RM table/deployment validator; old/new buffer pin/release lifecycle; port thread park/reuse or preallocated join/recreate protocol and failure cleanup; D199/D205/D206 text/API alignment for rollback-as-switch; tests for compatible code/constant change commit preserving signals/force/tick/declared slots, incompatible layout rejection with old running, prepare/auth failure old untouched, join-timeout D148/D179 stop-safe no fill/final write/no mixed state, post-commit fault D94 stop no auto rollback, explicit trial rollback old image with current preserved state and reset internals (no side-effect rewind), rollback timeout, epoch change/mixed-view/stale-capability rejection, warm-update peak RAM budget reject, old/new buffer lifetime/pin/reclaim, no allocation/thread creation after quiesce begins, audit/error codes. Update v2 contract/architecture/README/source-layout/PLAN; no code/header change in this ruling; v1 frozen.
**Sources**:
- Repo: `.agents/memorys/decisions.md` D199 (warm update/rollback), D205 (trial/anti-rollback), D206 (capability/fencing/durable audit), D204 (signed manifest image binding), D198 (caller ownership), D192 (RAM budget/caps), D190/D200 (control block/runtime/epoch), D148/D179 (join-timeout safe stop), D94 (post-commit fault stop), D165 (stop+full reload fallback), D202 (canonical errors), D111/D194 (reset/counters/events); `docs/contracts/opendiads-bc.md:102-105,121,123,126`; `docs/architecture.md:1059-1075,1224-1230,876-881`; `docs/contracts/opendiads-bc-v2.md`; third-review findings H06/S06.
- Live-web, checked 2026-12-15 (search snippets, full pages not opened): PLCMD (`https://plcmd.com/platforms/codesys/online-change-failed`: CODESYS online change requires identical data layouts, matching application IDs and sufficient patch buffer; violating conditions blocks the update to prevent memory corruption/undefined behavior); CODESYS Online Change (`https://content.helpme-codesys.com/en/CODESYS%20Development%20System/_cds_cmd_online_change.html`: online change patches running application under constraints; full download needed otherwise); Mender MCUboot (`https://docs.mender.io/operating-system-updates-zephyr/bootloader-support`: new image marked temporary, confirmed only after successful start, otherwise reboot reverts to old image). No PLC runtime warm-update peak-RAM/epoch-field standard found; model knowledge/repo-specific for the exact resource accounting.
**Community baseline**: mainstream PLC online-change implementations enforce strict layout/application compatibility and refuse incompatible incremental updates (falling back to stop/full download), while secure A/B update systems pre-plan dual slots and revert to the old image on failure until confirmed; they do not dynamically create task/thread resources inside the atomic switch or claim rollback rewinds process side effects. D208 adopts strict compatible-layout warm update with preallocated reusable runtime resources, explicit peak RAM accounting, an image/version epoch for mixed-view/stale-capability detection, and staged failure/timeout semantics that separate old-intact prepare failure from D148/D179 join-timeout stop-safe. Evidence caliber: PLCMD/CODESYS/Mender live-web snippets verified 2026-12-15; PLC peak-RAM/epoch mapping is model knowledge/repo-specific.
**Long-term account**: A keeps warm update fast/bounded for the common code/constant/declaration-only change, avoids doubling task stacks/threads and dynamic thread creation at the commit boundary, and gives D192 a precise peak-RAM term; incompatible topology changes use the already-ruled stop+full reload path, while D205/D206/D204 still provide trial rollback, fencing and signed manifests. B could avoid downtime for topology changes but doubles runtime resources and thread/TCB lifecycle complexity on MCU/OS ports, crowding out the small-core goal; C drops D199's availability benefit and would abandon the online-change direction mainstream PLCs expect. Reversal cost: A's layout-compat checker and peak-budget/epoch fields are additive; later adding topology-change warm update requires shadow runtime (B's model) without breaking A; B-to-A would require removing shadow/lifecycle machinery; C-to-A would rebuild warm update.
**Impact**: no code today. Added `docs/contracts/opendiads-bc-v2.md` warm-update layout/resource/epoch/rollback direction; updated `docs/architecture.md` revision note/D208 owed bullet and D199 warm-update wording; `docs/modules/runtime/README.md` D208 row; `docs/modules/runtime/source-layout.md` D208 note; `docs/plans/rte-phase1/PLAN.md` third-review table row 9/27 and D208 owed row; v1 contract/header unchanged.
## D209: Warm update automatically preserves the whole signal array, same-power-cycle force state and applicable control fields when layout and manifest slot roles are compatible; incompatible force/readback/status roles reject and require stop+full reload or explicit authorized force clear; D199's per-slot preserve declaration is retired for v2 warm update (2026-12-16)
**Status**: accepted (user-adjudicated, adjudication 10 of 27 of the third independent review queue: A). Clarifies/amends D199/D208 and resolves the D176 (pointer-passed public ABI struct) vs D188 (serialized TLV extension) preserve-declaration conflict; preserves D176/D188 scope, D204 signed manifest binding, D205 trial/anti-rollback, D206 capability/audit, D207 privileged audit, D182 LTIME pair width, D178/D190 force state, D189 readback/non-forceable roles, D197 reset/boot token, D90 deferred retained-variable scope; no v1 image/opcode change.
**Context**: D199 said warm update preserves the signal array, same-power-cycle force marks/values, applicable control-block fields and declared retained signal slots in a "versioned D176 public struct/extension validated against new variable table", but D176 applies only to pointer-passed public ABI structs (not serialized/embedded image data) while D188 TLV extension is serialized image data with no pointers; D208 later restricted warm update to layout-compatible task/program/variable/signal layouts and allowed layout-conforming safe/readback declaration changes, but force marks/values could still face a slot whose forceability/readback/status role changed in the new manifest (D189 forbids forcing readback/read-only status slots), and force/LTIME pair width/migration rules were unclear. The user chose A (strict-compatible automatic preservation: no per-slot preserve declaration for v2 warm update; require manifest slot-role compatibility; incompatible roles reject and require stop+full reload or explicit authorized force clear) over B (signed D188 TLV preserve/migration extension) and C (D176 pointer-passed preserve request struct from host).
**Ruling**:
1. **Compatibility extension (D208)**: warm-update compatibility additionally requires that the new image/manifest keeps the same per-slot forceability, direction, readback/status and safe-value target roles as the running image/manifest; code/instructions, constants, TLV extensions, layout-conforming data values and safe-value contents may change only while those slot roles stay compatible. Changing a slot from forceable to readback/status/non-forceable, changing direction/readback/status roles, or changing type/width/LTIME pair layout makes the image incompatible: prepare rejects with a D202 canonical error naming the slot/reason, and the update falls back to stop+full reload (or requires a compatible manifest).
2. **Automatic preservation on compatible update**: when the update is compatible, no per-slot preserve declaration is needed: the whole signal array values, all same-power-cycle force marks/values (validated for matching slot role/type/width and complete LTIME lo/hi pair), controller tick/boot_token/reset_cause and applicable control-block fields are preserved automatically (D180/D182/D197/D199/D208); task/program internals (pc/registers/flags/err/halted/breakpoints/pause/counters/event latches) reset for the new run (D111/D194); old/new manifest/image binding, epoch and D205/D206 security rules apply unchanged. Explicit rollback (D205/D208) uses the same automatic preservation of current signals/force/tick/control fields, not snapshot rewind.
3. **Never silently migrate/clear force**: no warm-update path may silently drop, remap or coerce force marks/values, and no path may force a readback/read-only/status slot (D189) or write past the new signal array; if the operator wants to discard force state before an otherwise incompatible update, the force marks/values must first be cleared through the D191/D206 gateway as an explicit privileged operation on the old state, durably audited (D207), and the update re-prepared; old image continues before quiesce on rejection. Rejected update leaves old state/force intact.
4. **Retire D199 per-slot preserve declaration for v2 warm update**: D176 pointer-passed structs and D188 serialized TLV extensions keep their separate roles; v2 warm update does not carry a per-slot declared-retained-slots structure/extension, because D208 layout compatibility plus slot-role compatibility means the whole signal array/force state carries over automatically. Retained/user variables beyond signal slots remain D90 separate/deferred. A future layout-changing or state-migration online update requires a new ruling using a proper D188 TLV (serialized) schema or explicit D176 API struct, never a mixed D176-struct-in-TLV formulation.
5. **Owed with explicit code approval**: update D208 compatibility checklist with forceability/direction/readback/status/safe-target role equality and D202 slot-role error identifiers; manifest/loader role validation; automatic preserve implementation for signal array/force (including LTIME pairs)/tick/boot token/applicable control fields; remove D199 preserve-declaration language from v2 contract/plan; tests for compatible code/constant/safe-content update preserving all signals/force/LTIME pairs/tick/control with internals reset, forceable↔readback/status role change rejected with old state/force intact, type/width/LTIME pair mismatch rejected, explicit audited force clear then re-prepare, no silent force drop/remap, rollback automatic preservation, audit/error codes. Update v2 contract/architecture/README/source-layout/PLAN; no code/header change in this ruling; v1 frozen.
**Sources**:
- Repo: `.agents/memorys/decisions.md` D199/D208 (warm-update layout/rollback/preservation), D176 (pointer-passed public ABI structs), D188 (strict TLV serialized extension), D204 (signed manifest binding), D205 (trial/anti-rollback), D206/D207 (capability/fencing/privileged audit), D178/D190 (force state/filter), D182 (LTIME pair), D189 (readback/non-forceable), D180/D197 (tick/boot token), D90 (retained variables deferred); `docs/contracts/opendiads-bc.md:102-104,116,121,125`; `docs/architecture.md:877,880`; `docs/contracts/opendiads-bc-v2.md`; third-review findings H06/S05.
- Live-web, checked 2026-12-16 (search snippets, full pages not opened): CODESYS Online Change (`https://content.helpme-codesys.com/en/CODESYS%20Development%20System/_cds_cmd_online_change.html`: only changed application part re-downloaded; running values retained and application-specific initializations not executed under compatible layout); PLCMD (`https://plcmd.com/platforms/codesys/online-change-failed`: online change requires identical data layouts, matching application IDs and sufficient patch buffer; violated conditions block the update); Industrial Monitor Direct TIA Portal Force Tables (`https://industrialmonitordirect.com/blogs/knowledgebase/tia-portal-force-tables-simulating-s7-1500-io-for-testing`: S7-1500 program download retains forced values until explicit Remove Force/Stop Forcing, memory reset or new project download). No PLC per-slot preserve-declaration structure precedent found; model knowledge/repo-specific for D176/D188 retirement.
**Community baseline**: mainstream PLC online change preserves existing variable/application values automatically when layout is compatible and refuses incompatible changes (falling back to full stop/download); force values are retained across compatible downloads/online edits and are cleared/rejected by explicit operations or incompatible project changes, not by per-slot migration declarations. D209 follows that practice: compatible warm update auto-preserves the whole signal array and force state, enforces manifest slot-role compatibility to prevent forcing readback/non-forceable slots, and sends role/layout changes to stop+full reload; the D176/D188 preserve declaration conflict is removed by retiring the per-slot declaration for v2 warm update. Evidence caliber: CODESYS/PLCMD/Industrial Monitor Direct live-web snippets verified 2026-12-16; no per-slot preserve-declaration precedent found.
**Long-term account**: A removes an entire schema/parser/verifier/migration surface from v2 warm update and makes the rule "compatible layout + compatible manifest roles => automatic full preservation; anything else => stop+full reload" easy to test and audit; force state cannot leak into readback/status slots or be silently dropped. B would add TLV preserve/migration records on top of a strict layout-compatible warm update where most migrations are unreachable, creating security-sensitive validation surface; C would add host-owned pointer declaration/ABI pair and unsigned/unbound declaration risk unless duplicated into D204 manifest. Future layout-changing/state-migration online updates can be added on top of A as a separately ruled D188 TLV extension when a real requirement appears. Reversal cost: A's compatible-role check is additive; B/C would require reworking D199/D208 and force/manifest validation. v1 remains frozen.
**Impact**: no code today. Added `docs/contracts/opendiads-bc-v2.md` automatic-preservation/role-compatibility direction; updated `docs/architecture.md` revision note/D209 owed bullet and D199 warm-update preservation wording; `docs/modules/runtime/README.md` D209 row; `docs/modules/runtime/source-layout.md` D209 note; `docs/plans/rte-phase1/PLAN.md` third-review table row 10/27 and D209 owed row; v1 contract/header unchanged.
## D210: OS-port stop has explicit stop-initiated / in-flight-window / stopped phases, atomic single-winner stop-cause arbitration, immediate D153 bus quiesce preventing in-flight egress, next-step thread exit / native-block return, and join-then-final-state or D179 timeout (2026-12-16)
**Status**: accepted (user-adjudicated, adjudication 11 of 27 of the third independent review queue: A). Clarifies/amends D110 (stop semantics/"nothing else runs"), D135 (OS threads stop flag/join), D119 (single stop path/cause record), D153 (host bus quiesce/stop order), D148/D179 (join deadline/timeout safe path), D173/D177 (seam/atomic control word), D114 (native block no time bound), D169/D189 (safe/readback), D202 (canonical errors); no v1 image/opcode change.
**Context**: D110 said on stop "nothing else runs" and the tick ends at the faulting step, while D135 says OS ports use one OS thread per task and stop via a stop flag that each thread observes at its next step boundary; the contract admitted an unjoined thread may still write and the runtime README still claimed "Nothing else runs". On a real OS port, after one task faults or the host requests stop, other threads may execute further instructions (or remain inside a native block) and write live signals/counters/ring before observing the flag; concurrent faults or a concurrent host stop request can race the single controller stop cause/status word and overwrite the recorded cause. The user chose A (explicit stop-initiated/in-flight-window/stopped phases, atomic single-winner primary cause plus recorded secondary causes, immediate D153 bus quiesce so in-flight writes never egress, next-step thread exit/native-block return, normal joined final state or D179 timeout safe path) over B (port-enforced immediate thread suspension/stop, conflicting with native block/no-thread-kill constraints) and C (wording-only "eventually stops" with no arbitration/in-flight rules).
**Ruling**:
1. **Stop phases**: every controller stop (task fault, instruction bound, stuck task, host stop request) has explicit phases: (a) **stop-initiated**: an atomic compare-and-set on the controller stop/request word (D177 seam) records the primary stop cause and triggering task/error/tick before any stop output action; no new task releases/dispatch occur after this point; (b) **in-flight window**: OS task threads check the atomic stop word at every step boundary (D177) and exit before executing the next instruction; a native block cannot be interrupted (D114) and is waited for return; the host immediately quiesces bus input copy and output egress per D153/D148 so writes from threads that have not yet observed the stop never reach physical outputs; in-flight writes may still update live signals/counters/ring and are treated/tagged as in-flight window events, not as final outputs; threads are never killed mid-code (D148/D179); (c) **stopped**: after every task thread has joined (normal path), the host performs the D130/D153/D169/D189 unforced safe/zero fill, forced hold and one final port write/readback per D189; if the D148 deadline expires, the D179 branch applies with no host fill, no final port write/readback, port outer watchdog/hardware safe-state hook owning outputs and runtime memory/control block/stacks held until reset; only status/fault/audit records occur after stopped (normal diagnostic/audit rules D207 apply).
2. **Atomic single-winner cause arbitration**: the primary stop cause/status is atomically won by the first CAS on the controller stop word; later concurrent faults/requests (including a host stop request racing a task fault/bound/stuck) do not overwrite it; they are recorded as secondary causes/counters/trigger task+error+tick (control-block stop cause/secondary fields, D119 stop record kind/ring, D202 error codes, audit/status). Simultaneous reports are serialized by the seam; no cause is silently lost. The primary cause is recorded before outputs go to the stopped/final state (D110), and all causes route through the one D119 stop path.
3. **Scoped wording**: D110/README/D135 wording "nothing else runs" is amended to mean no new task dispatch and no task executes a next instruction once it observes the stop word; on OS ports a bounded in-flight window (one step boundary or native-block return, bounded by D148 deadline/D179 timeout) is acknowledged, during which bus egress is quiesced and in-flight effects are tagged; the final stopped state is deterministic only after join/D148 deadline per D153/D179. Bare-metal step-boundary stop semantics (D93/D110) remain unchanged; OS ports follow this phase model.
4. **Owed with explicit code approval**: control-block stop phase/primary cause/winner task/tick/secondary-cause/counter fields and APIs (D190/D200); atomic CAS transition rules; D119 stop-without-fault record kind/per-kind payload map (D186); host/port egress-quiesce ordering and test hooks; fake-seam/OS-fixture tests for concurrent task faults, fault vs host stop, native-block delay/return, in-flight writes, bus egress quiesce preventing in-flight output leakage, D179 timeout path, primary cause never overwritten with secondary causes retained, no thread kill; documentation/D110/README updates; diagnostics/audit integration. Update v2 contract/architecture/README/source-layout/PLAN; no code/header change in this ruling; v1 frozen.
**Sources**:
- Repo: `.agents/memorys/decisions.md` D110/D119 (stop path/cause before zero), D135 (OS threads stop flag/join), D114 (native block no time bound), D143/D173/D177 (seam/atomic control word), D148/D179 (join deadline/timeout safe path/no thread kill), D153 (host I/O/stop quiesce order), D130/D169/D189 (final safe/forced/readback), D186/D202/D207 (ring/error/audit); `docs/architecture.md:654,766-774,854-856,885`; `docs/contracts/opendiads-bc.md:100,105,111,121,125`; `docs/modules/runtime/README.md:114`; `docs/contracts/opendiads-bc-v2.md`; third-review findings S06/H11.
- Live-web, checked 2026-12-16 (search snippets, full pages not opened): CODESYS task configuration/watchdog (`https://content.helpme-codesys.com/en/CODESYS%20Development%20System/_cds_obj_task_configuration.html`: task watchdog/exception halts affected application and child applications, all tasks of affected applications halted; "Update I/O s" option resets outputs to defined default values); P2CDS-622 Watchdog/Outputs (`https://docs.codesys-p2cds622.com/en/latest/Additional%20Topics/wdog.html`: watchdog/output reset behavior); PLCMD TwinCAT PLC Exception Task Stopped (`https://plcmd.com/troubleshoot/twincat-plc-exception-task-stopped`: exception causes TwinCAT error message and TwinCAT stop). No direct multi-task primary/secondary stop-cause arbitration standard found; model knowledge/repo-specific for the CAS winner/secondary cause mapping.
**Community baseline**: mainstream PLC runtimes stop all tasks of an affected application on task exception/watchdog and optionally reset outputs to defined defaults; they do not claim all OS task threads vanish instantaneously, they stop task execution and apply defined output/safe-state behavior. D210 makes that explicit: primary stop cause is atomically locked, other concurrent causes retained as secondary, in-flight window exists but bus egress is quiesced so transient writes never leave, final stopped state follows join+D153/D169 or D179 timeout safe path. Evidence caliber: CODESYS/P2CDS/PLCMD live-web snippets verified 2026-12-16; primary/secondary cause arbitration is model knowledge/repo-specific.
**Long-term account**: A makes OS-port stop behavior honest, testable and auditable, reuses existing seam/atomic/join/bus-quiesce machinery and does not conflict with native-block non-interruptibility or no-thread-kill; primary/secondary cause records are durable evidence for incident analysis/audit. B (port-enforced immediate thread suspension) would complicate native blocks/locks/OS portability and still cannot guarantee zero in-flight; C leaves cause overwrites and untagged in-flight side effects, contradicting D110/D119 and leaving diagnostics untrustworthy. Reversal cost: A's stop phase/cause fields are additive to D190/D200; B would add port-specific suspension/kill machinery with long-term lock/native-block hazards; C-to-A would require reworking stop path/tests.
**Impact**: no code today. Added `docs/contracts/opendiads-bc-v2.md` stop-phase/cause arbitration direction; updated `docs/architecture.md` revision note/D210 owed bullet and D110/OS-stop wording; `docs/modules/runtime/README.md` D210 row; `docs/modules/runtime/source-layout.md` D210 note; `docs/plans/rte-phase1/PLAN.md` third-review table row 11/27 and D210 owed row; v1 contract/header unchanged.
## D211: Real-output ports must provide an independent port/hardware safety supervisor (external watchdog/SBC/safe output stage on independent clock/power domain) that drives declared safe outputs on heartbeat loss/host/CPU/clock/power/native-block hang; host hook is only an early idempotent trigger, ports without independent supervision cannot drive real outputs, and timeout/safety causes persist across reset (2026-12-16)
**Status**: accepted (user-adjudicated, adjudication 12 of 27 of the third independent review queue: A). Clarifies/extends D148/D179 (join-timeout outer watchdog/safe-state hook), D167/D189 (boot/pre-manifest safe state), D114 (native block no time bound), D197 (reset cause/boot token/retained storage), D207/D202 (audit/canonical errors), D102 (safety/partitioning outside core), D153/D169 (normal stop/final write); not a functional-safety certification claim; no v1 image/opcode change.
**Context**: D148/D179 had the host record a join-timeout cause and then invoke a port outer watchdog/safe-state hook, and D189/D167 used port/hardware default safe state on boot/pre-manifest failure, but nothing required the supervisor to be independent of the host/CPU/main clock/power domain; if the host hung, crashed, was suspended, or the CPU/clock/brown-out failed, the hook was never called; bare-metal real-output ports had no join-deadline/hook path (D114 hung native block undetectable); timeout cause lived only in volatile control block and could be lost if the hook reset the controller; no interface/declarations/self-test/deployment refusal defined for missing/failed safety hooks. The user chose A (mandatory independent port/hardware safety supervisor with declared safe states/time bounds/self-test and nonvolatile cause persistence; host hook only early trigger) over B (software-only secondary host watchdog thread/timer, not truly independent) and C (status quo host-invoked hook with documented core non-guarantee).
**Ruling**:
1. **Independent safety supervisor contract**: every real-output port must provide a port/hardware safety supervisor independent of the main CPU/host clock and power domain (for example an external watchdog IC/SBC/FPGA/hardware safe output stage/safety relay circuit with independent clock and supply monitoring). The healthy runtime/host path refreshes/feeds it within a declared window or heartbeat; loss of refresh due to host hang/crash/suspension, OS lockup, CPU fault, clock failure, brown-out/power loss, or a native-block hang (D114/D148) must cause the supervisor **itself** to drive physical outputs to the port-declared safe state without requiring any host function call. The D148/D179 host hook remains as an early/graceful, idempotent trigger of the same safe-state path (usable from constrained/interrupt context, independent of stopped threads); it is not the sole dependency and its failure/unresponsiveness the supervisor timeout handles its failure/unresponsiveness.
2. **Port declarations, self-test and deployment refusal**: the port/platform must declare per output/class the hardware-achievable safe state (safe value/drive de-energized/high-impedance/relay release/active-low etc.), the maximum time bound from last heartbeat/stop deadline to physical safe state (watchdog timeout + output-stage/driver/relay release/discharge time), which outputs are hardware-safeable, timeout/window/heartbeat/refresh policy and watchdog/self-test strategy. Platform/deployment validation checks these declarations; a real-output port lacking a compliant independent supervisor, with failed/unavailable self-test, or with outputs outside the declared safe state must refuse to drive real outputs at deployment/boot or be explicitly configured/declared as simulation/non-safety-only with no safety claim. Bare-metal real-output ports must satisfy the same supervisor requirement (no native-block/D114 exception); OS/non-output/simulation ports may explicitly declare no supervisor/non-production mode.
3. **Coordination with normal stop and boot**: normal join-complete stop follows D153/D169/D189 (quiesce bus, join, unforced safe/zero fill, forced hold, one final port write/readback) while the supervisor is armed/monitored and transitions to the stopped-safe/disabled-output state without fighting the final write; on D148/D179 join timeout the host hook early-triggers the same safe state and the independent supervisor still backs it; D189 pre-manifest failure and D167 boot/signature/load failure use the same port/hardware default safe state; sensor/native-block/OS faults that hang before or during control reach the same supervisor timeout.
4. **Cause persistence and recovery**: the safety-trigger/timeout cause, reset cause and boot token (D197) must be stored in reset/power-surviving port status/retained register storage and read on next boot/host, recorded/audited (D207/D202), not held only in the volatile control block; a hook/supervisor reset or power cycle must not erase the evidence of why safe state was entered. Entering the safety-safe state keeps normal output drive disabled until an explicit reset/recovery/authorization path (D167/D189/D197/D191) completes; no automatic re-enable of outputs.
5. **Boundary**: this rules the port/hardware safety-supervisor contract, declarations and failure behavior; it does not claim functional-safety certification (D100/D114/D189/D196 boundaries stand). The core/VM remains OS/hardware/crypto-free (D24/D102/D191); the physical safety loop, hardware safe-state design and safety-case certification remain port/project/hardware responsibility.
6. **Owed with explicit code approval**: port safety interface/declaration schema (safe states, hardware-safeable outputs, max time bounds, heartbeat/window/refresh/timeout, self-test, failure reporting), platform/deployment validator and refusal/simulation-mode encoding, normal-stop vs supervisor coordination state machine, reset-surviving cause/boot-token storage and recovery/authorization flow, bare-metal/OS port implementations and tests (host hang/crash, CPU/clock fault, brown-out/power loss, native-block hang, hook missing/failing, self-test failure, supervisor timeout drives declared safe outputs, time-bound verification, normal stop does not falsely trip, cause survives reset and is audited, missing-supervisor real-output port refused), update v2 contract/architecture/README/source-layout/PLAN; no code/header change in this ruling; v1 frozen.
**Sources**:
- Repo: `.agents/memorys/decisions.md` D148/D179 (join timeout/outer watchdog/safe-state hook/held memory), D167/D189 (boot/pre-manifest default safe state), D114 (native block no time bound), D197 (reset cause/boot token/retained storage), D207/D202 (privileged audit/error codes), D153/D169 (normal stop/final write/readback), D102/D24/D191 (core hardware/OS/crypto boundary); `docs/contracts/opendiads-bc.md:105,123,125`; `docs/architecture.md:995-998,1224-1230,904-907,944-946`; `docs/contracts/opendiads-bc-v2.md`; third-review findings S04/M07.
- Live-web, checked 2026-12-16 (search snippets, full pages not opened): S32K Automotive Embedded Mastery Path — Safety Mechanisms: SBC & External Watchdogs (`https://sigilipelli.github.io/s32k-mastery-path/level-3/05-sbc-external-watchdog`: internal MCU watchdog remains affected by failed rail/clock; external watchdog/SBC runs on independent clock and supply monitoring with supervisor logic/safe output control; catches brown-out/clock failure/core lockup); ST STM32 independent watchdog IWDG product training (`https://www.st.com/resource/en/product_training/STM32WB-WDG_TIMERS-Independent-Watchdog-IWDG.pdf`: independent watchdog on independent LSI clock triggers reset/interrupt/fault latch/safe-state action if software fails to refresh within a defined window). No direct PLC runtime safety-hook interface standard found; model knowledge/repo-specific for the OpenDIADS port contract mapping.
**Community baseline**: safety-critical embedded designs do not rely on the supervised CPU/software to call its own safe-state hook; they pair internal monitoring with an independent external watchdog/SBC/safe output stage on a separate clock/power domain, use windowed/heartbeat refresh, declare safe output states and response-time bounds, self-test supervision, and persist fault/reset causes so an automatic reset does not erase evidence. D211 applies that to the OpenDIADS port contract: host hook is early trigger only; independent supervisor is mandatory for real outputs (bare-metal and OS), missing/untested supervision refuses real output drive, and causes survive reset for audit/recovery. Evidence caliber: S32K/ST live-web snippets verified 2026-12-16; PLC-specific port-schema mapping is model knowledge/repo-specific.
**Long-term account**: A separates soft/graceful stop (host hook + D153/D169/D189 final write) from independent hardware safe-state fallback: a host hang/CPU/clock/power failure or hung native block still reaches declared safe outputs within a declared time bound, and the cause survives reset for diagnosis/audit. B (software-only host watchdog) still fails with the same OS/CPU/clock/power as the supervised path and can only be an optional extra layer; C leaves real outputs unprotected whenever the host fails to call the hook and cannot support industrial safety claims/deployment validation. A's port declaration schema/time bounds/nonvolatile cause storage scale to OS/bare-metal/multi-core ports and are externally auditable; B-to-A or C-to-A would rework ports, hardware, deployment and safety evidence. Functional-safety certification remains a separate hardware/project phase.
**Impact**: no code today. Added `docs/contracts/opendiads-bc-v2.md` independent supervisor/port safety direction; updated `docs/architecture.md` revision note/D211 owed bullet and D148/D179/D189 safety-hook wording; `docs/modules/runtime/README.md` D211 row; `docs/modules/runtime/source-layout.md` D211 note; `docs/plans/rte-phase1/PLAN.md` third-review table row 12/27 and D211 owed row; v1 contract/header unchanged.
## D212: Boot token/epoch and reset cause must come from reset-surviving protected hardware/trusted-element storage; the token changes on every cold/reset path and stays only across explicit same-power-cycle reload; reset cause is honestly snapshotted/cleared with hardware-ambiguous cases reported unknown; host/tool/UI clear stale force/cache on change/unknown and use the token as D204/D205/D206 old-state fencing (2026-12-16)
**Status**: accepted (user-adjudicated, adjudication 13 of 27 of the third independent review queue: A). Clarifies/extends D197 (reset cause/boot token/force clear after reset) and D211 (protected port safety/reset storage); coordinates D204/D205/D206/D207/D202/D191/D167/D126/D168/D130; no v1 image/opcode change.
**Context**: D197 required ports to expose reset_cause and boot_token/boot_epoch (unchanged on same-power-cycle reload, changed on cold/reset, unknown/mismatch => conservative force clear) but did not require the token/cause to come from a reset-surviving software-unwritable/tamper-evident hardware or trusted-element source; a port could generate a token in ordinary/retained RAM, software reset paths could keep/forge the old token to make a reset look like reload (or a corrupt retained token could look valid), and hardware reset-cause registers themselves are often ambiguous or become contaminated by uncleared flags (for example nRF52 no-flag means on-chip reset source and cannot distinguish power-on from brown-out; un-cleared reset flags make the next cause ambiguous). The user chose A (hardware/trusted-element protected token/epoch source with guaranteed change per reset and unchanged only across explicit reload, honest reset-cause snapshot/clear and unknown reporting, protected shared storage with D211 safety causes, host/tool stale-force/UI clearing and D204/D205/D206 fencing) over B (software/retained-RAM token/cause with host conservative policy) and C (no dynamic token; fixed device ID/zero and host clears on every reconnect/disconnect).
**Ruling**:
1. **Protected boot token/epoch source**: every port must provide a reset-surviving, application-software-unwritable (or tamper-evident/detectable-tamper) boot token/epoch source: protected monotonic boot counter/secure element/TPM NV counter/tamper-protected backup domain/trusted RTC/OTP lifecycle information or equivalent. Every cold/reset path (power-on/power loss, external/hardware reset, watchdog reset, software reset, brown-out, clock/lockup, controller restart) must produce a token/epoch different from the previous one (monotonic increment or fresh unpredictable nonce); only an explicit same-power-cycle reload without control-block reset/reinit keeps it unchanged. Software reload/init APIs must not reset or preserve the token in a way that pretends a cold reset is a reload. If hardware cannot guarantee changed/unique token, the port must report token/epoch unavailable/unknown and the host follows conservative force clear (D197).
2. **Honest reset-cause classification and register hygiene**: the port reads/snapshots hardware reset-cause registers, PMIC/watchdog/software reset records and clears/records prior flags per chip requirements before they can contaminate the next reset; it classifies causes as far as the hardware reliably distinguishes (power-on, brown-out, external/hardware, watchdog, software reset, clock/lockup, controller restart, unknown/ambiguous). Where hardware cannot distinguish causes (for example no reset flag set may mean power-on or brown-out), the port reports unknown/ambiguous with raw register/auxiliary information (supply measurement etc. where available) and must never guess a definite cause. Unknown/ambiguous cause follows the same conservative force-clear/UI-clear policy as unknown token.
3. **Protected storage, persistence and fencing**: boot token/epoch, reset cause and D211 safety-trigger causes live in the same class of reset/power-surviving protected port storage; on the next boot/host read they are recorded/audited (D207/D202) and then safely cleared/updated before the next reset so old flags/reasons do not persist unnoticed. Storage loss/corruption/unverifiable state reports unknown/new token and forces conservative clear. The boot token/epoch and observed old-image/epoch are part of D204 signed-manifest image binding, D205 trial/anti-rollback state and D206 prepared-update capability old-state fencing, so a reset/power cycle after prepare invalidates the stale capability/update attempt; reset events/clears/reapplies are audited.
4. **Host/tool/UI behavior**: host/DAP/UI cached force lists/UI state are untrusted UI state only. On start/reconnect/periodic query the host/tool compares boot token/epoch, reset cause, actual control-block force mask/values and old-image epoch; on any change/unknown/ambiguous/storage fault it clears cached force UI/lists, disables old-force display/actions and requires explicit re-application through the D191/D206 gateway with durable D207 privileged audit; it never auto-replays or restores force. Explicit same-power-cycle reload with unchanged token keeps force UI valid per D126/D168/D130/D197. Audit records reset-induced clear, cause (including unknown/ambiguous), explicit re-application (principal/role/session/source), and no secrets.
5. **Simulation/non-production and core boundary**: software-only token/no-token mode is allowed only under an explicit non-production simulation flag with a visible warning; it cannot be used for production, real outputs or safety claims. The core stays OS/hardware/crypto-free (D24/D102/D191); the port/trusted element owns token storage/reset-cause capture, D211 supervision and D167 key provisioning (N22 details remain owed). Simulation ports may record unknown/server-declared software identity with explicit non-production labeling only.
6. **Owed with explicit code approval**: port interface/declaration for protected token/epoch source (type/width/monotonicity/nonce rules, lifetime, tamper detection, clear/update protocol, failure/unknown reporting), reset-cause register/PMIC snapshot-clear-classify contract, shared protected storage with D211 safety causes, D204/D205/D206 fencing field bindings, host/DAP/UI comparison/clear/reapply/audit integration, D197/D211/D207/D202 doc alignment, and tests for power-on/external/watchdog/software/brown-out/clock restart token changes, same-power-cycle reload token unchanged, reset-cause snapshot/clear so next reset cause is not contaminated, ambiguous/no-flag cause reported unknown, storage corrupt/lost => unknown + conservative clear, stale force UI cleared/disabled/reapply audited with no auto-replay, prepared-update capability invalid after reset, simulation non-production flag, audit fields. Update v2 contract/architecture/README/source-layout/PLAN; no code/header change in this ruling; v1 frozen.
**Sources**:
- Repo: `.agents/memorys/decisions.md` D197 (reset force clear/token/cause), D211 (independent safety supervisor/protected cause storage), D204 (signed manifest binding), D205 (trial/anti-rollback), D206 (prepare capability/fencing/audit), D207 (privileged audit/clear/reapply), D202 (canonical errors), D191 (gateway/auth/audit), D167 (hardware root/boot), D126/D130/D168 (force/reload/stop), D24/D102 (core hardware/OS boundary); `docs/contracts/opendiads-bc.md:103,121,123,124,125`; `docs/architecture.md:870,876,879,1088-1095`; `docs/contracts/opendiads-bc-v2.md`; third-review findings S09/M07; live-web evidence below.
- Live-web, checked 2026-12-16 (search snippets, full pages not opened): Nordic nRF52832 POWER/RESETREAS (`https://docs.nordicsemi.com/r/bundle/ps_nrf52832/page/power.html`: with no flag set the reset came from the on-chip reset generator, which can be power-on or brown-out; the register alone cannot tell them apart, needs supply measurement/other evidence); ESP-IDF reset reason API (`https://docs.espressif.com/projects/esp-idf/en/stable/esp32/api-reference/system/misc_system_api.html`: distinguishes power-on, brownout, panic, different watchdogs); Zephyr hwinfo reset-cause API (`https://docs.zephyrproject.org/latest/doxygen/html/group__hwinfo__interface.html`: portable hardware reset-cause query); OpenWCH CH32 application note (`https://github.com/openwch/ch32_application_notes/blob/c0011330/zh/AN01003/AN01003.md`: reset flags retained until cleared, uncleared flags make next reset cause ambiguous, record before clearing). No direct PLC boot-token standard found; model knowledge/repo-specific for TPM/secure-element/OTP monotonic token mapping.
**Community baseline**: MCU/RTOS practice reads and clears hardware reset-cause registers carefully because stale flags/ambiguous no-flag states exist; reliable boot identity/anti-replay therefore uses hardware-rooted protected storage (secure element/TPM/OTP/monotonic counter/trusted backup domain) rather than ordinary RAM or software conventions. D212 requires a reset-surviving software-unwritable/tamper-evident boot token/epoch that changes on every reset and only stays across explicit same-power-cycle reload, honest reset-cause snapshot/clear/unknown handling, protected shared storage with D211 safety causes, and host/tool stale-force clearing plus D204/D205/D206 fencing. Evidence caliber: Nordic/ESP-IDF/Zephyr/CH32 live-web snippets verified 2026-12-16; PLC boot-token mapping is model knowledge/repo-specific.
**Long-term account**: A gives reset/force/update state a hardware-rooted identity: force UI can be safely cleared, stale prepare capabilities cannot survive a reset, reset/safety causes are auditable, and ambiguous hardware flags are reported honestly instead of fabricated. It aligns v2 with D204/D205/D206/D211 and supports multi-controller/fleet security and later remote attestation. B (software/retained-RAM token) can be kept/forged/corrupted and cannot underpin safety/replay claims; C (fixed token/no token) cannot detect an in-connection software reset and clears force on every normal reconnect, breaking reload/force UX and fencing. Reversal cost: A's port contract/storage can be extended (richer cause/aux data, nonce/monotonic choice); moving from B/C to A requires changing hardware/ports/host/tests, while A-to-B/C would discard security guarantees. Core remains crypto/hardware-free; trusted element/port owns keys/storage/classification.
**Impact**: no code today. Added `docs/contracts/opendiads-bc-v2.md` protected boot token/reset-cause direction; updated `docs/architecture.md` revision note/D212 owed bullet and D197/D211 wording; `docs/modules/runtime/README.md` D212 row; `docs/modules/runtime/source-layout.md` D212 note; `docs/plans/rte-phase1/PLAN.md` third-review table row 13/27 and D212 owed row; v1 contract/header unchanged.
## D213: Input-boundary snapshots use a host-owned bounded snapshot pool with tick/generation-tagged immutable buffers, atomic latest-buffer publication, reader pin/release lifetime, never overwriting pinned buffers, and explicit bounded overflow/coalesce policy; bare-metal single snapshot semantics stay unchanged (2026-12-16)
**Status**: accepted (user-adjudicated, adjudication 14 of 27 of the third independent review queue: A). Clarifies/extends D93/D117 (snapshots/input consistency), D135/D152/D150/D174 (OS per-task release snapshot/tick boundary publication/no task barrier), D192 (RAM budget), D194 (event boundary), D198 (caller ownership), D208/D210 (warm-update reuse/stop), D143/D173 (seam/atomics), D189/D178/D153 (readback/force/I/O order), D196/D203 (real-time overhead); no v1 image/opcode change.
**Context**: On OS ports there is no controller-wide task barrier: the host publishes one tick-indexed input boundary per tick and each task snapshots the latest published boundary at release (D174/D152), while D174 only said "double buffering or seam so a task never sees a half-copied input". Classic double buffering fails when asynchronous readers overlap/chase ticks (a slow, preempted or native-block-stalled reader can still be copying an old snapshot when the host wraps and overwrites it); copying 256 slots/LTIME pairs inside a short critical section would violate short-section/real-time constraints; reader buffer ownership/reclamation, maximum concurrent readers, and what happens if all buffers are pinned were undefined. The user chose A (host-owned bounded snapshot pool + generation/tick-tagged immutable buffers + atomic latest publication + reader pin/release + never overwrite pinned buffers + explicit bounded overflow/coalesce policy) over B (double buffer + seqlock optimistic retry without pins) and C (publication barrier/quiesce tasks or full-copy short critical section).
**Ruling**:
1. **Pool and ownership/sizing**: the host/caller owns a fixed snapshot buffer pool (D198; core allocates/frees/copies none). Each buffer holds a complete signal snapshot of the declared signal-slot shape/types (including full LTIME lo/hi pairs) plus metadata: tick index, generation/epoch, valid/ownership/loss state. Pool size is bounded and declared: maximum concurrent pinned task readers (each task holds at most one pin at a time; at most task_count) + publisher working/latest/spare buffers; exact sizing formula is fixed in the v2/D171 layout and added to D192/platform RAM tables and deployment validation (over-budget rejects configuration). Bare-metal keeps its one shared read-only tick snapshot semantics (D93/D117) unchanged (may use the same pool with one shared reader or equivalent immutable snapshot).
2. **Atomic publication and buffer reuse**: after bus input copy and force overlay (D153/D178), the host fills a free buffer and atomically publishes the latest buffer index/generation/tick under the D143/D173 seam with release/acquire barriers; publication is ordered with event boundary consumption (D150/D194) and readback next-boundary visibility (D189/D174). Host publication never blocks waiting for readers and never overwrites/reuses a buffer whose reader pin is non-zero; only unpinned retired buffers are reused. Host I/O order bus copy -> force overlay -> snapshot publication -> tasks -> egress remains D153/D174.
3. **Reader pin/release lifetime**: at its release/declared snapshot acquisition (D152/D174/D150/D194) a task atomically reads the latest published index/generation and pins that buffer via the seam; it reads/copies a complete, consistent, immutable snapshot and releases the pin at end of pass/declared snapshot lifetime, when switching to a next required tick boundary snapshot (D117 pass-spanning rule declared per port; max one pin per task at a time), and on every fault/pause/stop/teardown/reload path. D210 stop-initiated/gateway action quiesces further publications; in-flight readers finish/release safely; D208 layout-compatible warm update reuses the pool shape, incompatible topology uses stop+full reload. Pin/release and publication use D143/D173 atomic/seam operations with barriers; D196/D203 measurement/interference analysis includes pin/release/publication overhead.
4. **Bounded overflow/coalesce policy**: if the host needs to publish and no buffer is free (all pinned by slow/hung readers), the host must not block its real-time path and must not overwrite a pinned buffer: it skips/coalesces that boundary publication per a declared policy and increments lost/coalesced-boundary counters/status/alarm and ring diagnostic (D186/D202); already pinned snapshots remain valid; the latest published boundary remains the previous one; D194 event pending latch stays pending for the next successfully published boundary (events are not lost solely due to a dropped boundary); tasks detect the tick/generation gap/stale boundary. A dropped boundary alone does not fabricate a task fault/controller stop unless the port/profile explicitly declares that policy; normal publication resumes when pins release. Exact counters/status/error identifiers/ring records are owed.
5. **Event/readback/stop interaction**: D194 boundary consumption happens after successful publication; a skipped boundary does not consume pending; D189 readback published at next successful input boundary; D153/D174/D178 force overlay and D210 stop phases unchanged; D117 per-tick refresh for a pass spanning ticks is implemented by releasing the old pin and acquiring the new boundary at each declared tick boundary (max one pin per task at a time; a task that is not at a boundary keeps its prior pinned snapshot until it declares the next acquisition). D150 event tasks read the next successfully published boundary after the change that raised the event.
6. **Owed with explicit code approval**: buffer/pool layout, pin/refcount/generation/tick metadata, atomic publish/acquire/release API and C89 seam mapping; exact pool sizing formula and D192 RAM/platform/deployment validation; overflow/coalesce/lost counters/status/alarm/ring records and D202 error identifiers; D194 pending preservation on skipped boundary; pin release on every fault/pause/stop/reload/D179 path; port/host integration and D210/D208 interaction; tests for slow/hung/many readers, pinned buffer never overwritten, bounded pool exhaustion/coalesce/lost counters/event pending preserved, tick/generation gap detection, readback boundary ordering, stop/reload/Warm-update reuse, bare-metal compatibility, D196/D203 overhead measurement. Update v2 contract/architecture/README/source-layout/PLAN; no code/header change in this ruling; v1 frozen.
**Sources**:
- Repo: `.agents/memorys/decisions.md` D93/D117 (tick snapshots/input consistency), D135/D150/D152/D174 (OS per-task release snapshot/no task barrier/boundary publication/event), D192 (RAM budget), D194 (event latch/boundary), D198 (caller ownership), D208/D210 (warm update/stop), D143/D173 (seam/atomics), D178/D153/D189 (force/I/O order/readback), D196/D203 (real-time acceptance); `docs/architecture.md:651,779-784,846-847`; `docs/contracts/opendiads-bc.md:100,104,109,111,119,134-135,152,126`; `docs/contracts/opendiads-bc-v2.md`; third-review finding H05.
- Live-web, checked 2026-12-16 (search snippets, full pages not opened): Medium Triple Buffer (`https://medium.com/@sgn00/triple-buffer-lock-free-concurrency-primitive-611848627a1e`: triple-buffer lock-free primitive; classic double buffer unsuitable for overlapping readers; triple buffer atomic index/publish); CERN real-time control framework triple-buffer paper snippet (search summary without exposed single URL: double buffering infeasible with overlapping real-time tasks, locking causes unpredictable jitter, lock-free wait-free triple buffer guarantees atomicity at cost of contention delay); RCU/immutable-snapshot engineering snippet (search summary without exposed single URL: readers observe permitted immutable snapshot, publication orders initialized state, retired storage must stay alive until all readers that could reference it quiesce; freshness/writer serialization/grace-period progress/memory capacity/shutdown/old-snapshot consequences must be explicit). No direct PLC runtime input-boundary pool standard found; model knowledge/repo-specific for mapping to OpenDIADS signals/LTIME/D152/D174.
**Community baseline**: real-time multi-reader buffer publication practice warns that plain double buffering cannot protect asynchronous overlapping readers and that locks inside the fast path add unpredictable jitter; it uses bounded multi/triple buffers with atomic publication and explicit reader lifetime/reclamation (pinned/refcounted/RCU-style immutable snapshots) plus declared capacity/grace-period behavior. D213 adopts a bounded host-owned immutable snapshot pool with reader pin/release, atomic generation/tick publication, never-overwrite-pinned reuse and explicit overflow/coalesce counters; double-buffer seqlock retry (B) risks retry/stale semantics and data races, while barrier/quiesce (C) breaks D174's no-task-barrier design. Evidence caliber: Medium/CERN/RCU live-web snippets verified 2026-12-16; PLC snapshot-pool mapping is model knowledge/repo-specific.
**Long-term account**: A makes input snapshots safe for slow/preempted/native-block-stalled OS tasks without blocking the host or tasks, gives deterministic reader-complete data, and turns memory cost into an explicit bounded pool formula in D192/platform validation; dropped-boundary/lost counters keep overload visible and D194 pending events survive skipped publications. B (double-buffer seqlock retry) saves RAM but moves nondeterministic retry/failure into the control task and needs very careful C memory-order/atomic-load rules against concurrent writers; C (task barrier or full-copy short section) returns to global synchronization/stalls and contradicts OS-port async semantics. On v3+ multi-core/multi-port, A's per-core/per-port independent pools and generation/tick metadata extend naturally; B's retry/ABA and C's global barrier become harder to scale. Reversal cost: A's pool/pin APIs are additive to D192; shrinking pool at deployment is configuration, not redesign; moving B/C to A requires reworking reader paths/tests.
**Impact**: no code today. Added `docs/contracts/opendiads-bc-v2.md` snapshot-pool/pin/publication direction; updated `docs/architecture.md` revision note/D213 owed bullet and D174 input-boundary wording; `docs/modules/runtime/README.md` D213 row; `docs/modules/runtime/source-layout.md` D213 note; `docs/plans/rte-phase1/PLAN.md` third-review table row 14/27 and D213 owed row; v1 contract/header unchanged.
## D214: Per-SIG force filtering stays lock-free; the live signal array is a task working buffer and force is authoritative only at defined observation points (snapshot publication, bus egress/final write/readback, stop safe write, debug/monitor/audit reads) where host applies forced values and the gateway serializes force changes; dropped-write counts mask-observed drops (2026-12-16)
**Status**: accepted (user-adjudicated, adjudication 15 of 27 of the third independent review queue: A). Clarifies D178 (force filter/check-then-write race), D153/D174 (host I/O/egress order), D189 (readback/force slots), D190 (control block force mask/values), D182 (LTIME pairs), D213 (snapshot publication/overlay), D191/D206 (gateway/commit serialization), D209 (warm-update force preservation), D210 (stop quiesce/overlay); no v1 image/opcode change.
**Context**: D178's lock-free SIG write path atomically reads the force-mask word and, when unmarked, atomically writes the live signal slot, while the host writes the forced value + release barrier before setting the mark and applies forced values before snapshot, before egress and at stop. Because the mask check and slot write are two operations, a task can read mask=0, then the host forces the signal (writes forced value/sets mark), then the task writes the live slot and temporarily overwrites the forced value until the next host overlay; debug/monitor/host direct readers of raw live slots or egress racing concurrent force changes can observe non-forced values, and dropped-write counting/observation authority was ambiguous. The user chose A (keep lock-free per-SIG path; define live array as task working buffer and force authoritative at defined observation points with host overlay/gateway serialization and debug-read rules) over B (make mask-check+slot-write atomic in a per-write short critical section) and C (queue host force changes to controller tick boundaries so mask is frozen during task execution).
**Ruling**:
1. **Live array authority**: the signal array written by `SIG dir=1` is the task working buffer, not the authoritative value view for forced signals. A forced (marked) slot is authoritative only at the defined force observation points: (a) input-boundary snapshot publication (D213/D153/D174/D150), where the host applies forced values to all marked slots before publishing; (b) bus egress/one final port write/readback (D153/D174/D178/D189), where the host re-applies forced values immediately before egress/final write and the readback samples the resulting physical output; (c) stop safe-value/forced-hold fill and final write (D130/D169/D178/D189); (d) debug/monitor/host/audit/diagnostic reads of a marked slot, which must return the forced value or mark the live value stale/non-authoritative (never present raw live as the current valid value); (e) D213 snapshot readers, which only read the force-overlaid published snapshot.
2. **Ordering/serialization**: the host writes the forced value (for LTIME complete lo/hi pair under D182 short section/seam), issues release barrier, then sets the mark bit; clearing/updating a mark follows the reverse safe ordering so readers never observe inconsistent mark/value. All force set/clear/change operations go through the D191/D206 gateway and are serialized with snapshot publication, bus egress/final write, stop and warm-update commit so no force change races those observation points; host applies forced values to every marked slot (including complete LTIME pairs) before each observation point and checks that no marked slot is skipped. The per-SIG write path remains lock-free per D178/D143/D173 (atomic mask test then atomic slot write or short section for LTIME pair), and D196/D203 measurement includes it.
3. **Dropped-write semantics**: `dropped-write` counts every `SIG dir=1` write that observed its mask bit set and was discarded; a write that read mask=0 before the mark was set and therefore wrote the layout slot is not counted as dropped (it was allowed at its check time). Ports/contract may additionally expose race-attempt/secondary counters/status but they never replace the defined dropped-write semantics; forced value/mark correctness does not depend on retrying/undoing that racing write because the next observation point overlay overwrites it and raw live is non-authoritative.
4. **Readers/tools and docs**: raw direct signal reads must not be used as the authoritative value of a marked slot; DAP/monitor/ring/log/audit/FFI/direct-host readers use the forced overlay view or consult mark+forced value and tag stale/forced source; public contract/runtime docs/API state this observation-point rule. Any new reader/protocol that needs authoritative signal values must go through the observation-point overlay/API. D198 caller-owned raw arrays remain; same-process malicious tampering trust boundary unchanged (D100/D191).
5. **Boundaries/other rules**: D209 warm-update preserves force only after role/width/LTIME-pair validation; D210 in-flight writes never egress because bus egress is quiesced and stopped/final output is force-overlaid; D213 snapshots are force-overlaid before publication; D189 readback slots are separate non-forceable input slots; no forced writeback to readback/status; no change to v1 image/opcode or D178 lock-free path.
6. **Owed with explicit code approval**: force observation-point overlay helper (all marked slots incl complete LTIME pairs) called at snapshot publication/egress/final write/readback/stop/debug/audit reads and checked for no skipped marked slot; gateway serialization lock/order with snapshot/egress/stop/commit; debug/monitor API/readback stale/forced source tags; raw-array documentation; dropped-write and optional race-attempt counters; tests injecting check-then-force interleavings proving published snapshot/egress/stop/debug read always return forced values, gateway-vs-egress concurrency serialized, LTIME pair never half-overlaid/torn, mark/value ordering, multiple forced slots and D196/D203 overhead included; update v2 contract/architecture/README/source-layout/PLAN; no code/header change in this ruling; v1 frozen.
**Sources**:
- Repo: `.agents/memorys/decisions.md` D178 (force filter/overlay/order), D153/D174 (I/O/egress/stop order), D189 (readback/force roles), D190 (control block mask/forced values), D182 (LTIME pairs), D213 (snapshot publication/overlay), D191/D206 (gateway serialization/commit), D209 (warm-update force preservation), D210 (stop quiesce), D100/D191 (trust boundary); `docs/contracts/opendiads-bc.md:100,104,111,116,121,125`; `docs/architecture.md:724-733,756-774,878`; `docs/contracts/opendiads-bc-v2.md`; third-review finding H05.
- Live-web, checked 2026-12-16 (search snippets, full pages not opened): CWE-367 Time-of-Check Time-of-Use / SEI CERT FIO45-C (`https://wiki.sei.cmu.edu/confluence/display/c/FIO45-C.+Avoid+TOCTOU+race+conditions+while+accessing+files`: check-then-act TOCTOU race); Linux kernel atomic operations/memory barriers (`https://www.kernel.org/doc/html/v4.15/core-api/atomic_ops.html`, `https://kernel-internals.org/locking/atomics`: atomic RMW/test-and-set and memory-barrier ordering semantics). No direct PLC force-filter race standard found; model knowledge/repo-specific for observation-point semantics.
**Community baseline**: concurrent systems treat a check followed by a separate write as a TOCTOU race unless it is one atomic operation or the check/action is serialized; lock-free designs either use atomic RMW/CAS or establish explicit publication/linearization points with release/acquire barriers and make readers use the published immutable view. D214 keeps D178's fast check-then-write path but defines force authority at explicit observation points with host overlay/gateway serialization and requires all readers to use the overlaid/authoritative view; B would make every write atomic via critical section at RT cost, C would delay force commands to tick boundaries and hurt debugging/force responsiveness. Evidence caliber: SEI/CWE-367 and Linux atomic-docs live-web snippets verified 2026-12-16; PLC force observation-point mapping is model knowledge/repo-specific.
**Long-term account**: A preserves the lock-free per-SIG write path required by D196/D203/real-time portability while making all externally effective views (task input snapshot, physical egress/final write/readback, stop, debug/monitor/audit) force-correct and testable; LTIME pairs and gateway serialization give a clear multi-word/ordering rule; future ports/readers inherit one observation-point contract. B's per-write critical section introduces lock contention/priority-inversion/jitter and re-measures all RTA margins; C delays force application to the next tick boundary and makes debugging/long-period tasks/urgent force impractical. Reversal cost: A's overlay/observation-point rules can later be strengthened locally (per-slot atomics/cached forced view) without changing task path; B-to-A removes synchronization/returns lock-free path; C-to-A restores immediate gateway force responsiveness. D209/D213/D214 together define: force survives warm update only for compatible roles, snapshot publication overlays force, raw live is working data only.
**Impact**: no code today. Added `docs/contracts/opendiads-bc-v2.md` force observation-point/authority direction; updated `docs/architecture.md` revision note/D214 owed bullet and D178 force wording; `docs/modules/runtime/README.md` D214 row; `docs/modules/runtime/source-layout.md` D214 note; `docs/plans/rte-phase1/PLAN.md` third-review table row 15/27 and D214 owed row; v1 contract/header unchanged.
## D215: Port short critical sections require bounded blocking (priority inheritance/priority ceiling/declared bounded preemption control) with declared worst-case hold/block budgets included in D196/D203 response-time analysis; `opendiads_sync.h` atomic/barrier semantics and the D173 field-access table are normative; seqlock/multi-word payload words use seam atomic primitives or short sections (2026-12-16)
**Status**: accepted (user-adjudicated, adjudication 16 of 27 of the third independent review queue: A). Clarifies/extends D143/D173 (sync seam/field-access table/short critical sections), D177 (per-step atomic control words), D185 (seqlock execution rules), D182/D180/D191? (LTIME pairs/tick pair reads), D144/D186 (shared ring), D196/D203 (RTA/measurement), D202 (errors/capability rejection); no v1 image/opcode change.
**Context**: D143/D173 let the port supply 32-bit atomics, barriers and a "short critical section" used by ring/accessors/control transitions/LTIME pairs/accounting, with per-step control checks lock-free (D177) and D185 seqlock rules, but did not define the OS critical-section blocking semantics (an ordinary mutex/semaphore allows a medium-priority task to preempt a low-priority holder and block a high-priority waiter without bound, unbounded priority inversion not represented in D196/D203 RTA), did not require the D173 field-access table to be complete before core use, and did not state that C89 plain shared reads/writes/`memcpy` on seqlock/multi-word payload are data races/undefined behavior; seqlock payload words must be accessed via seam atomic primitives or a short critical section with explicit barriers/ordering. The user chose A (bounded-blocking port critical-section contract + exact seam/memory-model/field-table rules + atomic seqlock payload words, all measured in D196/D203) over B (remove short critical sections and make every shared structure lock-free) and C (keep short sections/documentation only without bounded-blocking or payload atomic rules).
**Ruling**:
1. **`opendiads_sync.h` normative semantics**: the port supplies the exact API/semantics for 32-bit aligned single-copy atomic load/store, atomic RMW/test-and-set/CAS where required, release/acquire/full memory barriers (including compiler and hardware barriers), and short-critical-section enter/exit. Atomics must be single-copy 32-bit, alignment/width declared; barriers must prevent both compiler and hardware reordering; critical-section enter/exit must pair/nest correctly, declare interrupt/task-context/nesting rules, and never block, allocate, call OS/host callbacks, or span a VM step/pass. Ports declare their primitives/capabilities; a port that cannot provide bounded-blocking sections or required atomics must reject multi-thread/OS images needing them or explicitly run a declared single-task/non-production mode (D202 canonical error).
2. **Bounded blocking for OS short critical sections**: OS ports must implement short critical sections with a provably bounded blocking mechanism: priority-inheritance mutex, immediate/priority-ceiling protocol, or a port-declared bounded preemption-control mechanism (e.g., bounded preemption/scheduler lock or interrupt masking with declared window); plain unprotected blocking mutex/semaphore is forbidden. Ports must declare (and where needed measure/analyze) each critical section's worst-case hold duration, worst-case blocking bound including priority-inheritance chains/ceiling blocking/preemption-disabled windows/interrupt masking, and nesting depth. D196/D203 case matrix and fixed-priority response-time analysis add these blocking budgets (including PI/ceiling blocking and preemption-disabled/masked-IRQ terms) for every task; overhead of seam calls/atomics/barriers/sections is included in the measured `C_i`/report. Critical sections must be kept short/non-blocking; if declared bounds cannot satisfy `R_i*1.20<=T_i` the image/port is not v2-fit.
3. **Mandatory D173 field-access table**: before any core/port code uses shared state, a complete normative field-access table enumerates every shared structure/field (control words/stop word/tick/force mask/forced values/counters/event latch/control block/accessors/ring descriptor/records/seqlock payload/LTIME pairs/etc.) with classification task-private/atomic-word/short-critical-section, owners/writers/readers/interrupt-or-task context, alignment/width, call sites and ordering. All cross-task/interrupt shared accesses must follow the table through seam primitives/critical sections; raw plain shared reads/writes are forbidden in core and ports; 64-bit values/LTIME pairs are not 32-bit atomic words and must use the declared pair/short-section rule (D180/D182). Core never calls OS/includes `opendiads_plat.h`; seam is the single D24 exception (D173).
4. **Seqlock/multi-word payload memory model**: for D185 32-bit seqlocks/multi-slot frames, every shared payload 32-bit word is loaded/stored through seam atomic primitives (or the entire copy runs inside a short critical section); version increments/odd/even transitions use atomic RMW; writer order version-odd/claims/atomic payload stores/release barrier/even; reader acquire version/copy with atomic loads/barrier/re-check equal/retry finite budget/explicit stale result; no `memcpy`/plain struct assignment/ordinary reads/writes on shared payload; ABA/2^31 wrap proof or 64-bit seq/toggle-ack per D185; LTIME pairs use D182 short section; ring v2/shared ring writes/snapshots use D144/D186 short section/seam rules; all shared multi-word operations require explicit barrier/atomic evidence.
5. **Tests/evidence and acceptance**: provide a fake seam test double as well as bare-metal/OS port mappings; tests must prove barrier/ordering (including sabotage tests where removing a barrier/making an access plain causes failure), OS priority-inversion fixture (low-priority task in a short section preempted by medium task while high-priority task waits; blocking bounded by declared ceiling/inheritance/budget), nested/IRQ-context section rules, seqlock concurrency/retry exhaustion/ABA/toggle-ack paths, LTIME pair consistency, ring/accessor/control consistency, and D196/D203 report inclusion of blocking/overhead terms. C0/C5 require executable evidence/tests named in the contract/plan; no test may rely on timing flake without capture.
6. **Owed with explicit code approval**: exact `opendiads_sync.h` prototype/semantic spec and bare-metal/Linux/OS fixture mappings; port capability/declaration schema, critical-section hold/block budgets, priority-inheritance/ceiling behavior and nesting/IRQ rules; complete D173 field-access table; atomic/barrier/access code changes and no-raw-access audit; seqlock payload atomic access changes and tests; D196/D203 report/schema/RTA blocking-budget update; fake-seam/OS-fixture/barrier-sabotage/priority-inversion tests and measurement; documentation updates in v2 contract/architecture/README/source-layout/PLAN; no code/header change in this ruling; v1 frozen.
**Sources**:
- Repo: `.agents/memorys/decisions.md` D143/D173 (seam/field table/short sections), D177 (atomic control words/per-step checks), D180/D182 (64-bit tick/LTIME pair rules), D185 (seqlock protocol), D144/D186 (shared ring), D196/D203 (RTA/20% margin/measurement), D202 (canonical errors/capability rejection), D198/D204? (trust/ownership), D207? (not needed); `docs/contracts/opendiads-bc.md:100,112,116,126`; `docs/architecture.md:679-712,740-754,881`; `docs/contracts/opendiads-bc-v2.md`; third-review finding H05.
- Live-web, checked 2026-12-16 (search snippets, full pages not opened): Belgavi.AI Lab `Seqlock, in depth` (`https://aicassindra.com/blogs/algorithms/algo_seqlock.html`: seqlock retry protocol/ordering/a version legal under C++ memory model; references Boehm `https://dl.acm.org/citation.cfm?doid=2247684.2247688` "Can seqlocks get along with programming language memory models": plain payload seqlocks face data-race/memory-model issues without atomic payload accesses/barriers); Linux kernel atomic operations/memory barriers (`https://www.kernel.org/doc/html/v4.15/core-api/atomic_ops.html`, `https://kernel-internals.org/locking/atomics`: atomic RMW/test-and-set and memory-barrier ordering semantics); real-time priority-inversion/priority-ceiling search snippets (ordinary semaphores have unbounded priority inversion; real-time Linux uses priority inheritance; priority-ceiling protocol bounds blocking; no single URL exposed in snippets, treated as industry practice/search summary). No direct PLC runtime seam/memory-model standard found; model knowledge/repo-specific for OpenDIADS port contract mapping.
**Community baseline**: real-time OS concurrency practice requires bounded priority inversion (priority inheritance/priority ceilings/bounded preemption control) and explicit memory barriers/atomic operations for shared data; lock-free seqlock implementations need atomic payload accesses/barriers to be legal under modern language memory models rather than ordinary reads/writes around a version check. D215 codifies both in the OpenDIADS port seam: bounded-blocking short critical sections with declared hold/block budgets analyzed by D203, mandatory field-access table, seam atomic/barrier contract, atomic payload words for seqlocks/multi-word frames, and fake-seam/OS-fixture/barrier-sabotage/priority-inversion tests. Evidence caliber: Belgavi.AI/Linux docs live-web snippets verified 2026-12-16; priority-ceiling/RTOS summary is search-snippet/industry practice; PLC seam mapping is model knowledge/repo-specific.
**Long-term account**: A preserves the high-performance design (lock-free per-step control checks with short critical sections only for multi-field/rare operations) while making blocking bounded and analyzable in the D196/D203 RTA; it gives every port a uniform seam contract, field table and test strategy, and closes the C89/seqlock data-race hole before implementation. B (all lock-free multi-word structures) removes locks at the cost of complex multi-writer/refcount/toggle/retry protocols, retry/exhaustion semantics and portability/atomic-primitive demands; C leaves unbounded priority inversion/data races hidden in ports and makes RTA margins and concurrency proof unsound. On v3+ multi-core/weak-memory targets, A's atomic/barrier/field-table/blocking-budget discipline is reusable per core/port; B becomes harder across architectures; C is untenable on weakly ordered multi-core. Reversal cost: A's seam/field-table additions are incremental and can later be optimized/replaced section-by-section with lock-free protocols under the same table; B-to-A would rewrite protocols; C-to-A requires re-auditing all shared fields/ports/tests.
**Impact**: no code today. Added `docs/contracts/opendiads-bc-v2.md` seam/blocking/memory-model/seqlock direction; updated `docs/architecture.md` revision note/D215 owed bullet and D143/D173/D185 wording; `docs/modules/runtime/README.md` D215 row; `docs/modules/runtime/source-layout.md` D215 note; `docs/plans/rte-phase1/PLAN.md` third-review table row 16/27 and D215 owed row; v1 contract/header unchanged.
## D216: A single controller tick-boundary coordinator/transaction atomically advances the tick, publishes the D213 input snapshot, consumes D194 event pending in task-table order, collects/orders/coalesces D195 period releases (priority+task-table), and records counters; OS timers/event sources only report via seam to bounded queues/bitmaps, and later arrivals belong to the next generation (2026-12-16)
**Status**: accepted (user-adjudicated, adjudication 17 of 27 of the third independent review queue: A). Clarifies/extends D150/D151/D180 (tick/input boundary/single authority), D174/D152 (OS per-task release snapshots/no task barrier), D194 (event pending/coalesce/discard), D195/D115/D172 (release reports/priority/table order/peer slicing), D213 (snapshot pool/generation), D215 (bounded sync seam), D153/D178/D214 (I/O/force overlay), D148/D179/D210 (join/stop), D202 (errors), D196/D203 (RTA/measurement); no v1 image/opcode change.
**Context**: D150/D194 define event tasks reading the next input boundary and atomically consuming a pending latch in task-table order, D180 defines one controller 64-bit tick and same-tick release ordering priority then task-table order, D195 defines a release-report API, D213 defines a snapshot pool/generation publication, and D174/D135 OS ports use per-task OS timers; but "publish snapshot then atomically consume pending" were two separate operations (an event raised between them could be consumed for the wrong boundary), concurrent OS timer callbacks could capture different ticks/race the tick advance, and same-boundary period+event coalescing / same-tick ordering had no single serialization point. The user chose A (one tick-boundary coordinator performing an explicit boundary transaction of tick advance + D213 snapshot publish + D194 pending consume + D195 period release collection/order/coalesce under D215 bounded section; timer/event sources only queue/report via seam; arrivals after the boundary point belong to the next generation) over B (generation-tagged concurrent reports without a single transaction) and C (status quo/probabilistic boundary attribution).
**Ruling**:
1. **Single boundary coordinator/transaction**: each controller (and each core when multi-core is enabled) has one tick-boundary coordinator — on bare metal the host tick authority/pacing, on OS ports the port tick authority/dispatcher thread/hook — that exclusively owns tick advance (D180), input snapshot publication (D213), event pending consumption (D194), period release collection/ordering/coalescing (D195/D115/D172) and boundary counters. At a controller tick/input boundary the coordinator performs a fixed, linearizable boundary transaction:
   (a) determine/advance the boundary tick/generation (D180 single authority; 64-bit tick; D213 generation/tick tag);
   (b) ensure host bus input copy and force overlay for the boundary are complete before publication (D153/D178/D214; input copy/force data preparation may occur outside the short section, ordered before the publish point);
   (c) atomically publish the D213 snapshot buffer/generation/tick (new latest published boundary; readers pin/read per D213);
   (d) in the same indivisible boundary transaction (under the D215 bounded-blocking short-critical-section/seam rules; processing only per-task flags/bitmaps/queues/counters, not copying the signal snapshot) consume D194 event pending in task-table order (not-ready task: clear pending and get one event release; already ready/running/paused or same-boundary period release: clear pending and count discard; same-boundary period+event for the same task coalesces into one ready), collect the period release reports belonging to this boundary, order them by priority then task-table order (D115/D172), apply D84 busy-skip/D95/D111 pause-skip/D116/D129 stuck/starved/overrun and D194/D195 counters in the dispatch-consistent order, and record releases/ready/coalesced/discarded/overflow counters;
   (e) after the transaction the tasks become ready/dispatched per normal scheduling; event/timer reports arriving after the snapshot publish or during the transaction belong to the next boundary generation (the report linearization point is atomically defined so no report is double-attributed or lost between "after snapshot"/"before pending consume").
2. **Timers/event sources report only**: OS per-task timers, external event sources and host/persona event producers do not directly mutate ready/pending/counters; via the D215 seam they register a release/event request (atomic pending bit/sequence/bounded queue entry with captured boundary tick/generation or next-generation marker) that the coordinator drains/applies at the boundary. Repeated/duplicate reports follow D195 ordinary-release semantics; bounded queue/bitmap/coalescing capacity/overflow counters/errors/ring records are declared. If D213 cannot publish a boundary because no snapshot buffer is free, the coordinator skips/coalesces that boundary publication and D194 pending latch/timer release requests persist to the next successfully published boundary with explicit lost/coalesced counters/alerts (no silent event/release loss); D213 overflow policy and D194 pending/discard rules align.
3. **Determinism/ordering and tick**: the boundary transaction is the sole linearization point for boundary attribution; same-boundary period+event coalescing and same-tick priority/task-table ordering are guaranteed by the coordinator processing order, not by wall-clock race order. Tick remains the single 64-bit controller tick (D180) advanced only by the authority; timer jitter/drift/late/skip/stuck accounting follows D84/D109/D116/D195; OS equal-priority peer time-slicing/round-robin remains dispatch policy (D172). A skipped boundary (D213 pool exhaustion) does not consume pending/period requests and leaves latest published boundary/tick-gap detectable; a later successful boundary consumes requests with their generation attribution.
4. **Stop/state interactions**: D210 stop-initiated/gateway action prevents new boundary publication/dispatch; pending/ready state after stop follows D194 stop rejects/ignores raises and D111/D120/D210 rules; D210 in-flight/stopped ordering remains; D207? (not needed), D202 canonical errors for invalid report/status; D208 warm-update layout-compatible reuse of coordinator/buffers; D213 reset/stop/reload releases pins; no task barrier is introduced for ordinary task execution (only the short boundary/state transaction, not waiting for task completion; D174 stands).
5. **Real-time reporting**: coordinator dispatch latency, timer-report enqueue/drain time, boundary transaction worst-case duration, queue/bitmap capacity and interrupt masking/blocking bounds (D215/D203) are declared by the port and included in D196/D203 case matrix/response-time analysis for tasks (including event tasks); port declarations/caps and D192 RAM budget include queue/bitmap/coordinator metadata; bare-metal host-paced ticks implement the same transaction order synchronously.
6. **Owed with explicit code approval**: coordinator interface/state machine, boundary transaction ordering and linearization points, report queue/bitmap/generation capture/clear protocol, bounded capacity/overflow counters/error codes/ring/diagnostic records, D195 release-report API integration, D213 snapshot pool/generation/time binding, D194 pending/discard/coalesce/discard counters/task-table processing, D210 stop/raise/ignore behavior, port timer/dispatcher integration and declared jitter/latency/blocking bounds, D196/D203 report/RTA update, tests for concurrent timer reports/event before-after-during boundary/same-boundary period+event/tick wrap/D213 skipped boundary/queue overflow/priority+task-table order/stop/no duplicate/lost attribution/no task barrier/OS fixture priority inversion, bare-metal compatibility; update v2 contract/architecture/README/source-layout/PLAN; no code/header change in this ruling; v1 frozen.
**Sources**:
- Repo: `.agents/memorys/decisions.md` D150/D151/D180 (event input boundary/tick count/single authority), D152/D174 (OS per-task snapshot/no task barrier), D194 (event pending/coalesce/discard/task-table order), D195/D115/D172 (release reports/priority/table/peer slicing), D213 (snapshot pool/generation/pins/overflow), D215 (bounded sync seam/short section), D153/D178/D214 (bus/force/overlay order), D148/D179/D210 (join/stop phases), D202 (errors), D196/D203 (RTA/measurement); `docs/contracts/opendiads-bc.md:104-108,116,121,152`; `docs/architecture.md:720-722,827-836,840,104-108`; `docs/contracts/opendiads-bc-v2.md`; third-review finding H07.
- Live-web, checked 2026-12-16 (search snippets, full pages not opened): CODESYS Task reference (`https://content.helpme-codesys.com/en/CODESYS%20Development%20System/_cds_f_reference_task.html`: event tasks edge-triggered; task type differences; rising edge may be missed if sampling too low) and External Event Task (`https://content.helpme-codesys.com/en/CODESYS%20Control/_rtsl_extension_external_event_task.html`: external event triggers task, message content irrelevant); TwinCAT 3 Task configuration (`https://infosys.beckhoff.com/content/1033/tc3_system/5210416139.html`: task input update timing/separate input update/pre-ticks refresh inputs before task execution); live-web search summary of Logix/Siemens event tasks/hardware interrupt OBs (sampled cyclic tasks can miss short input pulses; event tasks trigger on input-module change/hardware interrupt; unbounded event rate can overload CPU; no single URL exposed in snippet). No direct PLC boundary-transaction protocol standard found; model knowledge/repo-specific for OpenDIADS coordinator mapping.
**Community baseline**: PLC event tasks are asynchronous triggers, while cyclic tasks sample inputs at defined task/process-image update boundaries; mainstream practice warns that sampled cyclic tasks can miss brief input pulses and that input update timing must be explicitly configured; event sources can arrive faster than service capacity, requiring bounded/coalescing/counted handling. D216 makes OpenDIADS' boundary deterministic: a single tick-boundary coordinator performs tick advance, snapshot publish, event pending consume and period release collection/order/coalesce in one linearizable transaction under D215 bounded section; OS timers/event sources only report via bounded seam queues/bitmaps; later arrivals go to next generation. Evidence caliber: CODESYS/TwinCAT/live-web snippets verified/recorded 2026-12-16; PLC boundary-transaction mapping is model knowledge/repo-specific.
**Long-term account**: A turns D150/D180/D194/D195/D213 from prose promises into one serializable boundary transaction, so event attribution, same-boundary coalescing, same-tick priority/table order and D213 skipped-boundary behavior are deterministic and testable; timer/event sources become simple reporters, eliminating concurrent tick/counter races. Coordinator/timer enqueue/drain latency and boundary section cost are explicit in D196/D203 RTA/port declarations. B (concurrent generation-tagged reports/no single transaction) could reduce centralized dispatch latency but requires proving atomic tick/generation capture, per-task RMW merging and pending consumption ordering across every report site; C abandons deterministic boundary attribution. On v3+ multi-core, A's per-core coordinator/transaction with cross-core report routing maps cleanly; B gets harder under weak memory; C becomes uncontrollable. Reversal cost: A's coordinator/queue can be optimized (bitmaps/batching/lock-free queues) while preserving boundary semantics; B-to-A would still need a serialization point for pending/coalesce; C-to-A requires rebuilding event/timer/release/counter paths/tests.
**Impact**: no code today. Added `docs/contracts/opendiads-bc-v2.md` boundary coordinator transaction direction; updated `docs/architecture.md` revision note/D216 owed bullet and D150/D180/D194 wording; `docs/modules/runtime/README.md` D216 row; `docs/modules/runtime/source-layout.md` D216 note; `docs/plans/rte-phase1/PLAN.md` third-review table row 17/27 and D216 owed row; v1 contract/header unchanged.
## D217: LTIME force is stored in two adjacent 4-byte signal slots; both mask bits and both value words are set/cleared/read/overlaid atomically as a complete 8-byte lo/hi pair under the D182/D215 short section, and loader/API/debug/UI reject or flag half-pairs; control block stays 1KB/256-slot mask (2026-12-16)
**Status**: accepted (user-adjudicated, adjudication 18 of 27 of the third independent review queue: A). Clarifies/extends D190/D192 (control block forced values 1KB/256 slots, signal-slot/LTIME capacity), D182/D181/D175 (LTIME pair/8-byte safe/readback/C89 two-word), D214/D209 (force overlay/warm-update pair preservation), D215 (bounded short section), D178 (force filter/dropped-write), D213/D189/D202; no v1 image/opcode change.
**Context**: D190's fixed control block has a 256-bit force mask and forced values for 256 signals (1KB = 4 bytes per signal slot), while D182 defines LTIME as two adjacent 4-byte slots/8-byte pair shared accesses under a short critical section and requires 8-byte lo/hi pairs for safe values/readback; D214 requires complete LTIME pair overlays and D209 validates pair/width/role on warm update, but no rule defined how LTIME force marks/values are stored/indexed (per slot vs per variable), how a half-marked/half-written pair is prevented, or how force API/debug/UI target LTIME. The user chose A (slot-pair storage, keep 1KB/256-slot mask, both mask bits and both 4-byte value words atomically set/cleared/read/overlaid under one short section, loader/API/debugger reject/flag half-pairs) over B (grow control block to 8-byte width-aware forced values per variable/base slot, ~2KB+, new exact pair) and C (forbid forcing LTIME in v2; force only 32-bit scalars while safe/readback stay 8-byte pairs).
**Ruling**:
1. **Storage/layout/capacity**: the D190 control block stays 1KB forced values (256 x 4-byte words indexed by 4-byte signal slot) plus the 256-bit force mask (one bit per signal slot); no control-block size/ABI pair growth. An LTIME variable occupies two adjacent signal slots (lo at base index, hi at base+1; D175/D181/D182/D192), loader checks both slots exist, are adjacent/non-overlapping/within signal_count/caps and are typed LTIME; with 256 signal slots the maximum LTIME count is 128 (mixed scalar/LTIME layouts bounded by slot count). D192 RAM budget per slot remains 4B (LTIME 8B across two slots).
2. **Atomic pair force operations**: setting, clearing, reading or overlaying an LTIME force target must operate on the complete 8-byte variable pair in one D182/D215 bounded short critical section/seam transaction: set/clear both force-mask bits and write/read/clear both 4-byte forced-value words atomically as a pair; never set one bit or update one word alone. Host writes forced lo/hi words with release ordering then sets both mark bits (or updates the complete pair inside the short section); clearing/updating follows reverse safe ordering so no reader sees an inconsistent mark/value pair. The core LTIME SIG write filter checks both mask bits in the same short section and treats the pair as forced (drops the whole LTIME write and increments the defined dropped-write count once per attempted pair write) if either/the pair is marked; a half-marked/half-valued pair is an invalid state that API/loader/overlay/accessor must reject or fail-closed protect (never produce it; diagnostics flag it).
3. **API/loader/debug/UI mapping**: force APIs target either a 4-byte scalar slot or a typed LTIME variable/base slot with pair width; invalid width/pair/adjacency/misaligned or half-pair requests return D202 canonical errors; the loader/variable table identifies LTIME variables and pair slots; debug/monitor/FFI/UI operations on a marked LTIME return the complete 64-bit lo/hi value (or a stale/non-authoritative marker per D214), never a torn half; UI pair force/clear uses the pair operation; safe values/readback remain 8-byte lo/hi pairs under D182/D189 and use the same slot mapping; D213 snapshots/D214 observation overlays copy complete LTIME pairs atomically; D209 warm-update preservation checks LTIME type/width/pair adjacency/role and both mask/value words, rejecting/requiring explicit clear on mismatch.
4. **Dropped-write/overflow/concurrency**: `dropped-write` increments once per discarded LTIME SIG write pair (not once per word); optional per-slot/race counters may exist but never replace pair semantics. Concurrent host force set/clear, task LTIME write, snapshot publication, egress/stop overlay, debug/readback and warm-update role validation are serialized/atomic per D214/D215/D182; tests with fake seam interleavings must prove no half-marked pair is ever observable, no half-lo/hi mixed read on marked LTIME, API/loader reject half targets, pair clear/set ordering, 128-LTIME capacity/mixed layout, warm-update rejection/retention, debug stale/forced marker, D196/D203 overhead measured.
5. **Owed with explicit code approval**: exact pair-index/alignment rules in v2/D171 layout; force mask/forced-values access helpers and pair API prototypes in opendiads_bc.h; loader variable-table/pair validation and D202 error identifiers; debug/monitor/FFI/UI pair display and force/clear operations; core LTIME SIG filter pair semantics/dropped-write counting; D214 overlay pair helper/no half-pair check; D209 warm-update pair validation; safe/readback interface alignment; fake-seam/concurrency/error/overflow tests and D196/D203 overhead measurement; update v2 contract/architecture/README/source-layout/PLAN; no code/header change in this ruling; v1 frozen.
**Sources**:
- Repo: `.agents/memorys/decisions.md` D175/D181/D182 (64-bit two-word types/unsigned LTIME/8-byte pair shared access/safe/readback), D190/D192 (control block forced values 1KB/256 slots/caps/RAM), D178/D214 (force filter/observation overlay/raw-live non-authority), D209 (warm-update role/width/LTIME-pair force preservation), D213 (snapshot pair data), D215 (bounded short section/seam), D189/D202 (readback/errors); `docs/contracts/opendiads-bc.md:103-104,116,121,125,126`; `docs/architecture.md:724-733,870,873,880`; `docs/contracts/opendiads-bc-v2.md`; third-review finding M03.
- Live-web, checked 2026-12-16 (search snippets, full pages not opened): 64-bit tearing/multi-word plain access search summary (on a 32-bit target a plain 64-bit integer has tearing: reader may see low half of one value and high half of another; plain multi-word objects need synchronization/atomic operations; no single URL exposed in snippet, industry practice/search summary); Belgavi.AI Lab `Seqlock, in depth` (`https://aicassindra.com/blogs/algorithms/algo_seqlock.html`: payload accesses need atomic/barrier-correct protocol under language memory model); Boehm `Can seqlocks get along with programming language memory models?` (`https://dl.acm.org/citation.cfm?doid=2247684.2247688`: multi-word seqlock requires atomic payload/barriers). No direct PLC LTIME force-pair standard found; model knowledge/repo-specific for slot-pair force mapping.
**Community baseline**: on 32-bit targets/memory models, plain 64-bit/multi-word values can tear between the two 32-bit words and are data races without atomic/short-section protection; safe systems protect the entire multi-word value (atomic pair/critical section/versioned protocol) rather than exposing half-updated state. D217 keeps the compact slot-based control block and defines LTIME force as an indivisible two-slot/8-byte pair operation with loader/API/debug/UI rejection of half-pairs; B's width-aware 8-byte array would simplify variable-level indexing but doubles control-block RAM/ABI, C would drop LTIME force capability. Evidence caliber: seqlock/64-bit tearing live-web snippets verified 2026-12-16; PLC LTIME pair-force mapping is model knowledge/repo-specific.
**Long-term account**: A preserves D190's 1KB/256-slot control block and D192 per-slot RAM budget, fits D182 safe/readback 8-byte pairs and D214 observation overlays, and supports LTIME force with a testable pair invariant; loader/API/debug/UI carry the variable-to-slot pair mapping (one extra software rule but no RAM/ABI growth). B gives clean variable-width entries and future 64-bit type headroom at the cost of doubling control block forced-value RAM (2KB+) and changing D176/D190/D192/platform tables; with mixed scalar-heavy images half the 8-byte entry is wasted. C avoids pair complexity by removing LTIME force, contradicting D182's force-pair wording and leaving a future 64-bit force redesign. A can later be generalized to multi-slot types (padding/extra words) with explicit pair rules; B can be adopted as a new control-block exact-pair version if a real 64-bit force-heavy target requires it; C would require re-adding the capability later. D209/D213/D214/D215 align: pair preserved only if complete, snapshots/overlays carry complete pair, bounded short section protects pair updates.
**Impact**: no code today. Added `docs/contracts/opendiads-bc-v2.md` LTIME force pair/slot direction; updated `docs/architecture.md` revision note/D217 owed bullet and D178/D182 force wording; `docs/modules/runtime/README.md` D217 row; `docs/modules/runtime/source-layout.md` D217 note; `docs/plans/rte-phase1/PLAN.md` third-review table row 18/27 and D217 owed row; v1 contract/header unchanged.
