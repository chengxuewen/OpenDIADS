# Agent Governance Port — PLAN

> Status: ✅ delivered (P1+P2 landed 2026-12-08/09; P3 product-bound remains trigger-based) | date: 2026-12-08 | supersedes: (none) | recovery anchor: initial draft, no prior plan
>
> Scope: agent governance only — files, configuration, scripts, MCP, agents, rules, skills,
> memory, hooks, gates, CI. Product code, contracts, ABI, wire, packaging are OUT.
>
> Purpose: bring a proven agent-governance tree into the empty OpenDIADS repo by porting the
> *mechanism* (not the product content) from three read-only reference checkouts under `.refinfo/`.
>
> `.refinfo/**` is read-only reference material. Nothing under it is ever edited, `git add`-ed,
> or treated as project content.
>
> Post-delivery ruling sync (D227-D251, docs-only): D236 requires C4 full generation of the
> governed host layers including committed deterministic `.mcp.json` plus fresh-clone checks,
> D235 requires gate tri-state/strict CI equivalence and C0 self-tests, D248 sets docs/context
> budgets and decision archive chunks with pruning/size/freshness gates, D249 adds community
> and supply-chain baseline files, and D250 adds audience-separated user docs/public status.
> These are owed with explicit script/CI/file approval; this plan's delivered P1/P2 status is
> unchanged until the relevant generated layers are re-synced.

## 0. Why this plan

OpenDIADS is a new repository with a single tracked asset so far: `.refinfo/` (read-only reference
checkouts). It has no agent layer, no MCP, no rules, no skills, no gates. Before any product work
starts, the repo needs the same governance backbone the reference projects already operate so that:

- an AI session loads one English-artifact rule set and one project memory, not ad-hoc prompts;
- search tools (native grep / LSP / codegraph / playwright) have an explicit division of labour;
- generated host layers are produced from ONE source (`.agents/`) and never hand-edited;
- agent roles exist only where they own an acceptance command nobody else can sign;
- commits and CI pass the same gate chain that the reference projects trust.

This plan adjudicates what to port, what to adapt, and what to reject, then lays out a bounded,
tiered work queue. It does **not** execute the port — execution waits for explicit user approval
(reference rule: describing a plan ≠ approval to execute).

## 1. Source snapshot (read-only evidence, measured 2026-12-08)

| Surface | ms_rtc (release shell) | MediaServo (engineering reference) | ModuKit (modern modular reference) |
|---|---|---|---|
| Role of reference | Shell over a submodule: thin release/pin layer + shell conventions | Mature full engineering governance tree | Standalone, modular, full-rewrite governance tree |
| `.agents/` | shell triad only (`shell/entry.md`, `shell/docs-convention.md`, `shell/release.md`) + frozen `memorys/` (9 files) + `targets.json`; `skills` is a **symlink** to the submodule | full: rules + skills + agents + teams + memorys + `mcp.json` + `targets.json` | full: rules + skills + memorys + `mcp.json` + `AGENTS.md` hub (no role files) |
| Rules | delegates to 3rdparty submodule | 17 common + 14 language dirs (84 rule files) | 15 common + 14 language dirs (82 rule files) |
| Skills | 0 local (symlink) | 39 skill dirs (~4.5 MB) | 43 skill dirs (~796 KB) |
| Agents / teams | 1 role (`release-captain`) | 10 roles + 5 teams | 0 roles (intent labels only) |
| Toolchain | `scripts/` (gates, mcp-launch) + `msrtc.sh` thin passthrough | `scripts/agents/` 44 files; monolithic `cli.py` (1157 lines, `cli.py:7` dual-context S/P) | `scripts/agents/` 20 files; modular dispatchers (`agents-cli.py` → `agent-links.py` + `skills-links.py`), `mcp-links.py` full rewrite, `check.sh` leg registry |
| MCP | `local-codegraph` / `local-playwright` / `local-serena` via `scripts/mcp-launch.sh` | same 3 servers, `merge`+`drop_mcp` | same 3 servers, **full-object rewrite**, `opencode_extra_mcp` allowlist (`agent-targets.json:11`) |
| Memory model | append-only, archived `*-archived.md` | status/conventions/decisions/pitfalls (+ archive cases) | status/conventions/decisions/pitfalls/backlog/history-archive |
| CI | `submodule-pin` + `cache` + `gates` jobs (`ci.yml:14,26,35`) | full multi-job Rust/JS matrix | local-gate mirror + MSRV + SDD trace |

Cross-cutting evidence anchors:

- Always-on core (five bottom-line constraints): `MediaServo/.agents/rules/common/constraints.md:20-24`.
- Lesson memory append-only + supersedes + archive exception: `MediaServo/.agents/rules/common/lesson-memory.md:65,73`.
- Tool-routing division matrix + lock-in convention: `MediaServo/.agents/rules/common/tool-routing.md:13,38`.
- Role admission / derivation / hard-cap table: `MediaServo/.agents/rules/common/agents.md:86,93,97`.
- Modular generator + full-rewrite MCP + generated-file list: `ModuKit/scripts/agents/agent-targets.json:11,28` and `ModuKit/scripts/agents/agents-cli.py`.
- Gate registry as the single leg source: `ModuKit/scripts/check.sh:58,67` (`--list`).
- Shell pin/pointer/rollback discipline: `ms_rtc/.agents/shell/release.md:7,19`.

## 2. Analysis — anatomy and divergence of the three reference projects

### 2.1 The shared skeleton (all three agree)

Every reference project converges on the same five-layer governance contract, which OpenDIADS will inherit:

1. **Single source** — `.agents/` (rules, skills, memorys, `mcp.json`) is the only editable copy.
2. **Generated host layers** — host readers (`.opencode/`, `.codebuddy/`, `.qoder/`, `.mcp.json`,
   `AGENTS.md`/`SKILL.md`/`CONSTRAINTS.md` regions) are *generated*, never hand-edited.
3. **Generator + gates** — a CLI (`agents sync` / `agents check`) plus gates (`gate-agents`,
   `gate-mcp`, `skill-lint`, `gate-i18n`) that turn drift red.
4. **Memory discipline** — append-only; supersede instead of delete; archive a whole block to a
   sibling `*-archived.md` with a pointer left behind.
5. **Execution gate** — no plan executes without explicit user confirmation; silence ≠ approval.

### 2.2 Where they diverge (this drives the adjudication)

- **ms_rtc is a *shell*, not a governance tree.** It delegates all rules/skills to a submodule and
  keeps only pin/pointer/release discipline + three shell conventions. Correct reference only if
  OpenDIADS is itself a release shell over a submodule. OpenDIADS is currently **standalone**, so
  ms_rtc is a *pattern* reference (shell-triad + release-captain discipline), not a structural one.
- **MediaServo is the richest *content* reference**: 5 always-on constraints, append-only lesson memory
  with the archive exception, edit-safety cases, code-review severity ladder, role-derivation rule,
  teams-as-orchestration-intent. But it is product-entangled (mediasoup/WebRTC/weaknet, cmake, the
  monolithic 1157-line `cli.py`, cxw-specific commit identity guard).
- **ModuKit is the best *structural* reference for a fresh standalone repo**: modular generator CLIs
  (small, testable, single-responsibility), full-object MCP rewrite that prevents orphan servers,
  a leg registry (`check.sh --list`) as the single gate census, TRIGGERS matrix, slim "common+rust
  mounted, others on disk unmounted" language policy, and clean memory split
  (status/conventions/decisions/pitfalls/backlog/history-archive).

### 2.3 Non-goals / things NOT to copy as-is (anti-patterns inherited by the reference projects)

- Product content (crates, mediasoup, WebRTC, weaknet, cmake, `3rdparty` pins, product pixi tasks).
- The `cxw@huanweitech.com` committer-email guard (reference-specific identity rule).
- The monolithic `cli.py` (1157 lines) — prefer ModuKit's split.
- Bulk-copying 39–43 skills / 84 rule files into a greenfield repo (the ModuKit reference's own
  `agent-governance-borrow-plan.md` explicitly warns: "do not re-import 30 skills or 200 KB").
- `.refinfo/**` as project content; reference-number literals (bare `D47`/`C17`) misread as local ids.

## 3. Adjudication — rulings (N-table)

Tier meaning: **P1** do next (skeleton, no product); **P2** after P1 (gates/skills/roles);
**P3** reference until a named trigger fires; **ADAPT** port the mechanism but re-scope content;
**REJECT** never import as-is.

| ID | Ruling | Source evidence | Tier |
|---|---|---|---|
| N1 | Adopt `.agents/` as single source; all host layers generated. | all three reference projects | P1 |
| N2 | Use **ModuKit's modular generator** shape (`agent_common` + `agents-cli` dispatcher + `agent-links`/`skills-links`/`mcp-links`), **not** MediaServo's monolithic `cli.py`. | `cli.py:7` vs `agents-cli.py` | P1 (ADAPT) |
| N3 | Use **full-object MCP rewrite** + `opencode_extra_mcp` allowlist. | `agent-targets.json:11`, `mcp-links.py` | P1 (ADAPT) |
| N4 | Language packs: place all 14 packs **on disk**; **mount `common` + `rust`** (per R7-Δ/whitepaper: OpenDIADS main repo = Rust toolchain + host extensions; Studio IDE frozen D119). `typescript`/`web` mount only if a frontend surface revives; other packs on trigger. | ModuKit G10 slim + whitepaper §8 | P1 mounted, remainder P3 |
| N4a | Scope of THIS repo: Rust workspace (8 compilers incl. 6 IEC 61131-3 + G-code, dap-adapter, agent, runtime-client, amw-zenoh, modbus, hart). The C89 runtime core lives in the **independent `OpenDIADS-RTE` repo** (CMake, GJB 5369 + MISRA) — out of this plan's scope. | whitepaper §4, §8 | scope boundary |
| N5 | Adopt **15 common rules** (agents, code-review, coding-style, communication, constraints, development-workflow, docker, edit-safety, hooks, lesson-memory, patterns, performance, security, testing, tool-routing). | `ModuKit/.agents/rules/common/` listing | P1 |
| N6 | Adopt the **five always-on constraints** verbatim as the always-on core. | `constraints.md:20-24` | P1 |
| N7 | Adopt **append-only memory + supersede + archive exception**; memory set = status/conventions/decisions/pitfalls/backlog/history-archive. | `lesson-memory.md:65,73` | P1 |
| N8 | Adopt **tool-routing division matrix + lock-in convention**; register in instructions. | `tool-routing.md:13,38` | P1 (ADAPT to stack) |
| N9 | Skills: port a **curated core set** only (see §4.4), with `TRIGGERS.md` + `skill-lint`; do **not** bulk-copy 39–43. | borrow-plan ADR | P1 core, P2 rest |
| N10 | Agent roles: **derive by artifact surface**, role = one acceptance command; start with a small set (see §4.5); do not copy MediaServo's 10 wholesale. | `agents.md:93,97` | P2 |
| N11 | Adopt **teams-as-orchestration-intent** (agent-infrastructure, delivery-review, routing) — teams are intents over existing roles, not host files. | `MediaServo/.agents/teams/` | P2 |
| N12 | Adopt **gate registry** (`check.sh --list` as single leg census) + `gate-agents`/`gate-mcp`/`skill-lint`/`gate-i18n` legs; CI mirrors the same local gate (no drift). | `check.sh:58,67`, `ci.yml` | P1/P2 |
| N13 | Adopt **shell-triad conventions** (entry / docs-convention / release) and **release-captain discipline** as a role+rule. | `ms_rtc/.agents/shell/*`, `release-captain.md` | P1 triad, P2 pin gate |
| N13a | Dependency/pin policy: **gitlink pin machinery applies to each real gitlink submodule** — the family projects live under **`3rdparty/` as submodules (R10)**, not integrated automatically; the maintainer wires them manually. ModuKit may also be consumed as a cargo git dependency. `OpenDIADS-RTE` is an independent repo (separate checkout). No `branch=` floating refs; any gitlink bump = standalone `chore(deps): bump <sub> <old>..<new>` commit. | whitepaper §7/§8 + R10 + ModuKit C2 | policy; P3 trigger |
| N14 | Adopt `C1 all-artifacts-English; chat follows user` and `C0 every constraint is executable` as the first two conventions. | `ModuKit/.agents/memorys/conventions.md:8,17` | P1 |
| N15 | REJECT product content, `cxw@` identity guard, monolithic `cli.py`, reference-number literals, and `.refinfo` as content. | §2.3 | REJECT |

Han-off note: N13 stays pending until OpenDIADS gains a submodule/pin surface; if it never does, the
release-captain role still lands (P2) and the shell/submodule half is dropped with a recorded reason.

## 4. Target architecture for OpenDIADS

### 4.1 Tree (to be materialized across P1/P2)

```text
OpenDIADS/
├── README.md                         # front door
├── AGENTS.md                         # project knowledge hub (generated regions)
├── SKILL.md                          # skill registry (generated)
├── CONSTRAINTS.md                    # constraints hub (generated)
├── 3rdparty/                         # family submodules (ModuKit / OmniLet / MediaServo / RTE-lineage)
│                                     #   — gitlinks, NOT auto-integrated; maintainer wires manually (R10)
├── .agents/
│   ├── AGENTS.md                     # governance subtree hub (ModuKit style)
│   ├── mcp.json                      # canonical local MCP registry (mcpServers)
│   ├── mcp.local.json.example        # local-only overlay template
│   ├── agents/targets.json           # host declarations (single source of targets)
│   ├── memorys/                      # status, conventions, decisions, pitfalls, backlog, history-archive
│   ├── rules/common/                 # 15 common rules
│   ├── rules/{rust,typescript,...}/  # language packs (on disk; mount per N4)
│   ├── skills/                       # curated skills + TRIGGERS.md
│   ├── agents/                       # derived roles (P2)
│   └── teams/                        # orchestration-intent teams (P2)
├── .opencode/
│   ├── opencode.json                 # instructions[], mcp{}, plugins, policies, commands (mcp{} generated)
│   ├── init-mcp-*.mjs                # MCP bootstrap wrappers
│   ├── init-lsp-wrap.mjs             # LSP wrapper
│   └── .gitignore
├── scripts/
│   ├── agents/                       # generator: agent_common, agents-cli, agent-links,
│   │                                 #   skills-links, mcp-links, mcp-cli, mcp-launch.sh,
│   │                                 #   mcp-serve.mjs, mcp-servers.json, skill-lint, rule-ref-lint
│   ├── hooks/ (or .githooks/)        # pre-commit, commit-msg (+ install-hooks)
│   └── check.sh                      # local gate registry (--list) + legs
├── .github/workflows/ci.yml          # mirrors `check.sh` (single gate source)
├── .gitignore /.gitattributes
└── docs/
    ├── README.md                     # docs index / status source
    ├── architecture.md               # living
    ├── plans/README.md               # plan index
    └── plans/agent-governance-port/PLAN.md  # this file
```

Environment manifest (`pixi.toml` / `package.json`) is **product-stack dependent** — deferred to P3
pending the user's ruling on the OpenDIADS tech stack (see §7 open items).

### 4.2 Instructions mount (proposed `opencode.json` `instructions[]`)

Mount order (cheap-first; every mounted file loads every turn):

1. `AGENTS.md`
2. `.agents/memorys/status.md`, `.agents/memorys/conventions.md`
3. `.agents/rules/common/{constraints,security,coding-style,agents,edit-safety,tool-routing,lesson-memory}.md`
4. `.agents/rules/rust/coding-style.md`, `.agents/rules/rust/hooks.md` (whitepaper: this repo = Rust toolchain).
   Other language dirs (`typescript`/`web` etc.) stay on disk unmounted (Studio IDE frozen, D119).

Do **not** mount `memorys/decisions.md`, `pitfalls.md`, `backlog.md`, `history-archive.md` (on-demand).

### 4.3 MCP (3 local servers, mirror of the reference projects)

| Server | Source | Launcher |
|---|---|---|
| `local-codegraph` | npm `@colbymchenry/codegraph` 1.6.x | `scripts/agents/mcp-launch.sh local-codegraph` |
| `local-playwright` | npm `@playwright/mcp` 0.0.82 | `scripts/agents/mcp-launch.sh local-playwright` |
| `local-serena` | pixi env `serena` (LSP) | `scripts/agents/mcp-launch.sh local-serena` |
| `websearch` | remote, disabled | (allowlist `opencode_extra_mcp`) |

Versions live in `scripts/agents/mcp-servers.json` (single pin source); `.mcp.json` and
`.opencode/opencode.json` `mcp{}` are generated by full rewrite.

### 4.4 Skills — curated core set (P1) + remainder (P2)

Port the *mechanism* only: each skill = a dir with `SKILL.md` (frontmatter `name`/`description`
carrying trigger keywords) + optional `.skill_id`, `scripts/`, `data/`; `TRIGGERS.md` maps
intent → exactly one owning skill; `skill-lint.py` enforces one owner per phrase + dangling refs.

P1 core (process backbone, language-agnostic):
`think-before-act`, `test-driven-development`, `debugging-and-error-recovery`,
`code-review-and-quality`, `security-hardening`, `incremental-implementation`,
`api-interface-design`, `documentation-and-adrs`, `lesson-review`, `skill-router`,
`repo-triage`, `context-engineering`.

P2 additions (on demand): `repo-audit`, `doc-audit`, `expert-panel-review`, `reuse-first`,
`shipping-and-launch`, `openspec-{explore,propose,apply-change,archive-change,sync-specs}`,
`observability-and-instrumentation`, `parallel-subagent-delivery`, `plan-brief`,
`mechanism-porting`, `ui-ux-review`, `design-system`, `browser-testing`, `test-harness`.

SKIP (product/domain-bound): `weaknet-testing`, `lsp-code-analysis` (absorb into tool-routing),
`design-library` (3.7 MB data), Qt/remote-control skills.

### 4.5 Agent roles — derived by surface (P2; R5 ruled 8, R7-Δ reweights to the Rust toolchain)

Each role must state ONE acceptance command nobody else can sign (`agents.md:93`).

| Role | Surface | Acceptance (one line) | Status |
|---|---|---|---|
| `agent-infra` | `scripts/agents/**` (generator/gates/MCP) | sync idempotent; S/P outputs consistent; negatives truly red | P2 core |
| `code-reviewer` | any diff | five-axis verdict, every finding carries a reproducible command | P2 core |
| `evidence-critic` | any claim/report | every conclusion anchored to `file:line` or a command; else labelled speculation | P2 core |
| `build-ci` | `pixi.toml`/`Cargo.toml`/`scripts/`/CI | configure passes; native+npm fallback intact; gate strength unchanged | P2 core |
| `release-captain` | dependency/pointer bumps, changelog | pins consistent; gates green; changelog entry + correct bump | P2 core |
| `rust-core` | `crates/**` (8 compilers, dap, agent, runtime-client, amw-zenoh, modbus, hart) | `clippy -D` clean + `test --workspace` green + invariants preserved | P2 (in-repo Rust crates) |
| `toolchain-compiler` | `crates/*-compiler`, bytecode contract output | golden frames match; bytecode contract version-compatible | P2 (per whitepaper §5) |
| `studio-frontend` | Studio IDE (TS/React/Theia) | `tsc --noEmit` clean + browser verify + design tokens | P3 — DEFERRED (frozen D119) |
| `deploy-ops` | deploy / real-device / release runtime | real-device survival + usable rollback + single-instance non-conflict | P3 — deferred |

### 4.6 Memory (seed content, P1)

- `status.md` — project phase table (initialised empty/⏳; hard cap < 8000 bytes).
- `conventions.md` — C0 executable checks, C1 English artifacts, C2 branch/pin (N14).
- `decisions.md` — D-series; D1 = this port ruling set (if user ratifies).
- `pitfalls.md` — PIT-series five-part.
- `backlog.md` — agent-system track items.
- `history-archive.md` — empty, ready for the first offload.

### 4.7 Gates (P1 skeleton, P2 complete)

`scripts/check.sh --list` is the single leg census (N12). Initial legs:
`gate-i18n`, `skill-lint`, `gate-agents`, `gate-mcp`, `numbering`, `commit-shape`.
Each leg skips cleanly when its target is absent (SKIP is visible/countable, never silently green).
`ci.yml` runs the same `check.sh` (zero local/CI drift).

## 5. Workstreams (bounded tasks, acceptance, rollback)

### P1 — Skeleton (no product code)

1. **N1/N2** Create `.agents/` skeleton + `scripts/agents/` modular generator
   (`agent_common.py`, `agents-cli.py`, `agent-links.py`, `skills-links.py`, `mcp-links.py`),
   re-scoped, product-free.
   - Acceptance: `agents check` exits 0 on a clean tree; `agents sync` idempotent (2nd run writes 0);
     hand-editing a generated file → `check` red → `sync` repairs → green.
   - Rollback: delete the skeleton; no runtime effect.
2. **N3** `.agents/mcp.json` + `scripts/agents/mcp-servers.json` + `mcp-launch.sh` + `mcp-serve.mjs`;
   full-rewrite `mcp-links.py` with `opencode_extra_mcp` allowlist.
   - Acceptance: ghost server injected → `check` red → `sync` removes → green; `websearch` survives
     rewrite disabled; allowlisted extra never leaks into `.mcp.json`.
3. **N4/N5/N6** Place 14 language packs on disk; write 15 common rules; always-on core in
   `constraints.md`; `opencode.json` `instructions[]` per §4.2.
   - Acceptance: `gate-i18n` green on planted-then-removed CJK line (red observed once); instructions
     parse (`python -m json.tool`).
4. **N7/N14** Seed `memorys/` + `conventions.md` (C0/C1/C2) + `AGENTS.md` hub.
5. **N12 skeleton** `scripts/check.sh --list` + first legs + `ci.yml` mirroring it.
6. **N13** Shell-triad conventions `.agents/shell/{entry,docs-convention,release}.md` + the parent
   shell entry (`openDIADS.sh` passthrough) + `release-captain` role. Submodule pin policy recorded
   (N13a); the pin-consistency gate writes at P2, first submodule at P3.
7. **docs** `docs/README.md`, `docs/architecture.md` stub, `docs/plans/README.md` index.

### P2 — Gates, skills, roles, teams

8. **N9** Port the curated core skills (§4.4) with `TRIGGERS.md` + `skill-lint`; one owner per phrase.
9. **N10** Author the derived roles (§4.5) with frontmatter (`name`, `description`, `mode`, `tools`,
   `skills`, `model`) and an explicit acceptance line.
10. **N11** Author teams (agent-infrastructure, delivery-review, routing) as orchestration intents.
11. **N8** Wire tool-routing matrix + the two-way `gate-mcp` rule lock (server↔rule membership).
12. **hooks** `scripts/hooks/pre-commit` (sync + gate + doc-ref leg) + `install-hooks.sh`; `commit-msg`.
13. **N13 pin gate** submodule pin-consistency gate + `release-captain` runbook (armed for the first
    submodule at P3).

### P3 — Product-bound (triggered)

14. **N13a** First runtime submodule lands: add the gitlink, `.gitmodules`, and the pin-consistency
    gate (each bump = standalone `chore(deps): bump <sub> <old>..<new>` gitlink-only commit).
15. **env manifest** `pixi.toml` + `Cargo.toml` (primary) with a native-cargo + npm fallback lane
    (§R2); MCP launcher PATH wiring. Keep each build path documented so a pixi-less container
    still builds (native fallback).
16. Remaining language packs mount + remaining skills, on a named trigger.

## 6. Execution gates (non-negotiable, inherited)

- **No execution without explicit user approval.** This document is a plan, not an authorisation.
- Before P1 starts, the user confirms the plan via `question` (Confirm execution).
- Before any architectural change (MCP shape, generator contract, memory/commit contract), ask first;
  never silently switch approach.
- Every claim carries evidence (`file:line` or a reproducible command).
- Verify immediately after every change; on failure STOP, re-read, restore — never stack fixes.

## 7. Open items (need a user ruling before P3 / before execution)

- [x] **Product stack** — RULED (R1), then reconciled by whitepaper (R7-Δ): OpenDIADS main repo is a
      **Rust toolchain + host extensions**; the C89 runtime core (`OpenDIADS-RTE`) is an **independent
      repository**, not this one. Language packs mounted in *this* repo: `common` + `rust`
      (+ `typescript`/`web` only when Studio IDE work revives; Studio IDE is frozen, D119).
- [x] **Packaging/runtime** — RULED (R2): pixi + cargo primary; native + npm fallback.
- [x] **Packaging across the family** — RULED (R10): all family projects live under `3rdparty/` as
      submodules; **not integrated now, manual by maintainer**. Real gitlinks → N13a pin machinery applies.
- [x] **Name collision (crates.io)** — RULED (R9): publish `opendiads-*`; old `weftik` crate stays, README re-pointed.
- [x] **Submodule / release-shell?** — RULED (R3) as "parent multi-submodule shell", but the whitepaper
      shows consumers are **mostly cargo-git-dependencies / independent repos, not gitlinks**. Reconcile
      via R7-Δ (below) — the pin/policy machinery still applies where a real gitlink exists.
- [ ] **First submodule identity/timing** — which (if any) lands as a real gitlink vs a cargo/dependency edge.
- [ ] **Licensing of MISRA/GJB static analysis** — High risk: if unlicensable the C-compliance gate is empty
      (whitepaper §4.5 / §10); fallback = protocol-bridge route (MCU acquires/reports only).
- [ ] **Skill set breadth** — RULED (R4): curated P1 core = 12; remainder on demand.
- [x] **Ratify N-table** — RULED (R6): D1 minted.
- [x] **Naming/positioning** — RULED (R7): sourced from the whitepaper.

## 7b. Whitepaper reconciliation (R7-Δ) — pending ruling

The whitepaper (`/.refinfo/OpenDIADS-whitepaper.md`) **overrides several structural assumptions**
made in R1/R3 before it was read. These are recorded, not silently applied:

| # | Older assumption | Whitepaper fact | Effect on plan |
|---|---|---|---|
| Δ1 | "Rust core + TS/React Studio IDE" mounted typescript/web (R1) | Studio IDE **frozen** (D119, CLI-first); main repo = Rust toolchain + host extensions | Mount set narrows to `common`+`rust`; ts/web stay on disk; `studio-frontend` role deferred |
| Δ2 | "Parent multi-submodule shell" with gitlinks (R3/N13a) | ModuKit = **cargo git dependency**, not submodule; RTE = **independent repo**; consumers mostly cargo/dependency edges | N13a pin machinery applies only where a real gitlink exists; drop the "everything is a submodule" reading |
| Δ3 | roles incl. `deploy-ops`, `studio-frontend`, `rust-core` (R5) | main repo owns **8 compilers + dap + agent + runtime-client + amw-zenoh + modbus + hart**; C89 runtime lives elsewhere | `rust-core` = the in-repo Rust crates; add a `toolchain-compiler` surface; `studio-frontend`/`deploy-ops` deferred |
| Δ4 | env manifest single (`pixi.toml`) | **two tracks**: pixi (Rust side) + standalone CMake (C side, in RTE repo) | this repo: pixi+cargo; RTE repo: CMake (out of scope here) |

## 8. Recovery anchor

- Baseline: repo at master, empty tree + `.refinfo/` only (no prior plan to recover to).
- This plan is self-contained: every path and rule anchor above resolves inside `.refinfo/` today.
- Rollback for the whole port = remove `.agents/`, `scripts/agents/`, `.opencode/`, generated hubs,
  `docs/plans/agent-governance-port/`; no product effect.

## 9. Adjudication ledger (record)

> The maintainer runs a one-at-a-time adjudication; each row is one ruling. Artifacts English;
> only agent interaction (chat) may be Chinese (C1). Conforms to N14.
> Status: ◐ in progress (R1..).

| # | Item | Ruling | Date |
|---|---|---|---|
| R0 | Language policy (C1): all artifacts English; only agent interaction (chat) may be Chinese | ✅ ratified by maintainer | 2026-12-08 |
| R1 | Positioning + primary tech stack | ✅ ratified: Rust-core industrial control runtime (IEC 61131-3 / G-code, HAL, Simulator, CNC, Studio IDE in TS/React/Theia); refactor-rebuild of `.refinfo/weftik` + `.refinfo/AUDESYS` | 2026-12-08 |
| R2 | Packaging / runtime | ✅ ratified: pixi + cargo primary; native + npm fallback (avoid pixi-unavailable / container-build desync). Polyglot: Rust cargo + TS/npm + native | 2026-12-08 |
| R3 | Submodule / release-shell | ✅ ratified: YES — OpenDIADS is a parent multi-submodule shell; future runtime submodules (HMI, modukit-style) land as gitlink submodules. Activates N13 (shell-triad + release-captain + pin/pointer) at P1/P2, not P3 | 2026-12-08 |
| R4 | Skill set breadth | ✅ ratified: curated P1 core = 12 process-backbone skills (§4.4: think-before-act, test-driven-development, debugging-and-error-recovery, code-review-and-quality, security-hardening, incremental-implementation, api-interface-design, documentation-and-adrs, lesson-review, skill-router, repo-triage, context-engineering); P2 adds openspec-*/repo-audit/etc on demand. Not the full weftik reference tree | 2026-12-08 |
| R5 | Agent role set | ✅ ratified: 8 roles at P2 — agent-infra, code-reviewer, evidence-critic, build-ci, release-captain, rust-core, studio-frontend, deploy-ops. Domain roles included now (R1 covers their surfaces) | 2026-12-08 |
| R6 | Ratify N1–N13a and mint D1 into `decisions.md` | ✅ ratified: N1–N13a approved; D1 minted as the project's first decision record | 2026-12-08 |
| R7 | Naming / brand and README positioning copy | ✅ ratified: positioning is sourced from `.refinfo/OpenDIADS-whitepaper.md` — "OpenDIADS = Open Distributed Industrial Automation Development System" (开源分布式工业自动化开发系统) <!-- c1:allow:trigger -->, tagline "One program. Simulator and steel." README is an English artifact (C1) | 2026-12-08 |
| R7-Δ | Reconciliation of whitepaper vs R1/R3 structural assumptions | ✅ ratified: adopt whitepaper as authority — Δ1 mount narrows to common+rust (Studio IDE frozen, D119); Δ2 pin machinery only for real gitlinks, ModuKit = cargo git dep; Δ3 in-repo Rust crates dominate, studio-frontend/deploy-ops deferred; Δ4 this repo = pixi+cargo, RTE repo = CMake (out of scope) | 2026-12-08 |
| R8 | C89 runtime compliance toolchain (MISRA C:2004 / GJB 5369) | ✅ ratified: probe licensing first → if licensable, C89 full route; if not, **protocol-bridge fallback** (MCU acquires/reports only, no full control program on MCU, loses one minimal VM). Whitepaper Phase-1 decision point | 2026-12-08 |
| R9 | crates.io migration for name collision (whitepaper App. A) | ✅ ratified: publish `opendiads-*` crate names; keep the old `weftik` crate untouched, point its README at the new name. 12 downloads = no real external users, low risk | 2026-12-08 |
| R10 | Family integration form — OmniLet (HMI) / MediaServo / ModuKit (submodule vs cargo git dep vs independent) | ✅ ratified: ALL family projects are **sub-repos under `3rdparty/` as submodules**. Currently **not integrated**; integration is **manual by maintainer**. Real gitlinks exist → N13a pin machinery applies to each `3rdparty/*` submodule | 2026-12-08 |
| R11 | Execution approval — start P1/P2 now, or hold | ✅ ratified: start **P1** now (skeleton: generator + .agents rules/memory + MCP + first gates + shell-triad + 3rdparty dir). Batch reports to user as it proceeds | 2026-12-08 |
| S1 | Entry-script form (missing bootstrap + CLI + MCP lifecycle) | ✅ ratified: `opendiads.sh` static-first dispatch + `bootstrap.sh` idempotent native-degrading + `mcp_cli.py` read-only (status/pins; setup/sync/index deferred) + `scripts/pixi.sh` optional activation. No task table. D1 addendum D | 2026-12-08 |
| S2 | Toolchain switch (native vs pixi) | ✅ ratified: auto+loud default, `OPENDIADS_TOOLCHAIN=pixi\|native` override, no config file; `entry` leg asserts the mode contract (bad-mode=2, native-forward=127, pixi-required=127), each proven red→green. D1 addendum F | 2026-12-08 |
| S3 | Cargo gate legs + toolchain resolver | ✅ ratified: `scripts/toolchain.sh` resolver + `cargo-check`/`cargo-test`/`cargo-lint` legs; visible SKIP when no crates/cargo; `OPENDIADS_TOOLCHAIN=pixi` absent = FAIL (lock). D1 addendum G | 2026-12-08 |
| S4 | mcp setup defects (pixi-blind npm / global install / missing import) | ✅ ratified: `mcp_cli.py` rewritten — toolchain-aware npm resolution (pixi env first), project-local prefix install (no `-g`), import fixed; proven live with a fake pixi-env npm. D1 addendum H | 2026-12-08 |
| S5 | Toolchain provisioning closed the loop (pixi-init + node PATH + i18n fix) | ✅ ratified: `scripts/pixi-init.sh` (auditable pixi install, pin 0.78.0) + `bootstrap.sh` auto-provision; `pixi.toml` schema fix; npm/node PATH injection; `mcp-launch` local bin; gate-i18n excludes deps. Live: pixi 0.78.0 installed, `mcp setup`=0, `mcp index`=0, launcher=0, gate ok=8. D1 addendum I | 2026-12-08 |
| S6 | Idempotent mcp setup | ✅ ratified: install-state compare (pkg@version + live bin) → skip when correct, `--force` to reinstall; pin drift re-installs only the drifted server. Proven (1.5s→0.024s; drift→reinstall). D1 addendum J | 2026-12-08 |
| S7 | MCP end-to-end: serena made real | ✅ ratified: project deps moved to `feature.base`; `serena` env (py 3.13 + serena-agent) + `mcp-serena` task + `serena-launch.sh`; mcp-launch exports pixi; mcp_cli handles npm+pixi idempotently. Initialize handshake green for codegraph/Playwright/Serena; gate ok=8. D1 addendum K | 2026-12-08 |
| S8 | opencode MCP flat-shape `enabled` key (websearch ECONNRESET) | ✅ ratified: flat `mcp` shape uses `enabled` (not `disabled`); generator now writes local `enabled:true`, allowlist websearch `enabled:false`; endpoint also unreachable so correct disable stops the probe. Flip/prove/restore verified; gate ok=8. D1 addendum L | 2026-12-08 |
| R12/S9 | Skill set completion (12→29) | ✅ ratified: port generic A (14) + Rust B (3) = 17 new, re-scoped to OpenDIADS, each with a TRIGGERS row; explicit no-port list (duplicates: ecosystem-scan/review-hardcode/lsp-code-analysis; no-surface: browser/ui/design/weaknet/book; deferred: openspec-*, test-harness, branch-isolation, C-tier). skill-lint 0; gate ok=8. D1 addendum M | 2026-12-08 |