# OpenDIADS — Status

> Loaded into `instructions[]` on every turn. Keep it short (hard cap < 8000 bytes); detail belongs in `decisions.md` / `pitfalls.md` / `history-archive.md`.

## Project

| Field | Value |
|---|---|
| Name | **OpenDIADS** — Open Distributed Industrial Automation Development System |
| Chinese | 开源分布式工业自动化开发系统 <!-- c1:allow:trigger --> |
| Tagline | *One program. Simulator and steel.* |
| This repo | Main repo: Rust toolchain + host extensions (five IEC 61131-3 compilers + G-code (six frontends), dap-adapter, agent, runtime-client, amw-zenoh, modbus, hart, diag) |
| Sibling | `OpenDIADS-RTE` — independent C89 runtime core repo (GJB 5369 + MISRA C:2004) |
| Stack | Rust core; pixi + cargo primary, native + npm fallback |
| Git | master; history via `git log` (volatile counts not recorded here) |

## Phase

Agent-governance port: **P1 skeleton + P2 core landed**.
RTE Phase 1: **P0 vertical slice COMPLETE (2026-12-10)** — T3-T13 done; submodule wired,
pinned at 65246d5; sub-repo check ok=14 fail=0 (leg 4 needs cxx).
P1: **all gateable batches landed** (D54): P1-0 · scaffold · P1-1..P1-7 · P1-8a · P1-9a. Only two manual legs remain (P1-8b deploy, P1-9b Modbus), human-in-the-loop — clang+libclang in `ffi-spike` (LIBCLANG_PATH by activation). Ten gate legs registered in `scripts/gate-p1-batches.sh` (wired into `check.sh`), named sabotages each. Three DAG nodes were added: C89 compile+link (P1-2), the D35 ring (P1-6), `opendiads run` (P1-7).
bindgen must be >= 0.73.2 with `--formatter=none` (0.69.5 reds edition 2024).
RTE task scheduling: **ruled, not built** (D76-D141). `src/task.c` counts ticks, never a clock
(D83). Tasks preempt at a step boundary (D93); priority from the period (D92); one core (D82); a
late release is skipped (D84); a fault stops the controller (D94). D102: partitioning is the OS's;
D103: `task.c` decides who runs, a port supplies the switch; D104: interpretation; D105: align with
IEC where visible; D106: native blocks linked at build time; D107-D113, D119: event tasks, the
instruction bound, the host-owned tick schedule, one stop path, pause and resume, an event carries
no data; D114: a native block has no time bound; D115: one meaning per word; D116: stuck means no
progress; D117: inputs consistent per tick; D118: a forced signal holds; D120: no self-restart after
a stop, the stop's record outlives a reload; D121: one instruction count per task, the bound and the
quantum are task-table fields; D122: a task calls several programs in order; D123: globals live in a
variable table in the image; D124: the contract's prose follows the rulings; D125: host duties
listed; D126: a reload keeps the force marks; D127: the bare-metal clock counts interrupts; D128:
the perf measurement waits for task.c; D129: a paused task is never stuck; D130: a force outranks the stop; D131: the host reads task data through core accessors; D132: the bound is checked every step; D133: a timer's time is ticks; D134: the shim clock's unit is the platform tick; D135: OS ports run one OS thread per task, bare metal keeps D93; D136: ctx layout frozen per pointer width; D137: v2 has five scalar types; D138: host loads the boot image at power-up; D139: latest value wins, no max input age; D140: one output slot atomic, a frame is not; D141: bus fault policy is the protocol's, ring kind 0x04. Three defects stay open: the D80 bound is
unbuilt, `sched.c:23` clears `pause` every pass, the register block is not zeroed at load (D127
closed the vector table and the clock). Ports follow D75. Unbuilt or unmeasured (D128): the quantum, stuck threshold, task recovery, fitness on a
target, the I/O image, an outer watchdog, event bindings, the native block interface, a stop
record kind, a stop record that survives a power loss, a value passed between two programs of one
task.
Plans of record: `docs/plans/agent-governance-port/PLAN.md` (N-table + section 9 R0–R12/S9),
`docs/plans/rte-phase1/PLAN.md` (F-1..T-5 ledger + task graph).
Current execution plan: `docs/plans/sim-plant-steel/PLAN.md` — Track A landed, Track B landed
through the Renode run; implements D64-D71.
Product plan of record: `docs/plans/product-roadmap/PLAN.md` (positioning, scenarios,
five-layer map, P0-P3).
Bytecode contract spec: `docs/contracts/opendiads-bc.md`.
Decisions D1-D141 are in `.agents/memorys/decisions.md` (D101 was never minted). Dated 2026-12-08 to
2026-12-14; the dated batches and every supersession are listed at the head of each entry, not here.

## Modules

| Module | What |
|---|---|
| agent layer | `.agents/` single source -> generated host layers; 33 skills (29 + D63: decision-lenses, brainstorming, writing-plans, executing-plans), 9 roles (2 deferred), 3 teams |
| product | not started; Rust workspace crates land after the governance layer stable |
| module docs | reference tree mirrored: 41 translated docs + per-layer READMEs under `docs/modules/` |

## Verification

| Check | Command | Result |
|---|---|---|
| instructions parse | `python3 -m json.tool .opencode/opencode.json > /dev/null` | pass (2026-12-08) |
| agents sync idempotent | `python3 scripts/agents/agents-cli.py sync` x2 | pass (2nd run: no change) (2026-12-08) |
| pixi provisioned | `./bootstrap.sh` (auto) | pixi 0.78.0 installed, env resolved (2026-12-08) |
| mcp setup live | `./opendiads.sh mcp setup` | exit 0, installed to local prefix (2026-12-08) |
| mcp index live | `./opendiads.sh mcp index` | exit 0, 124 nodes / 222 edges (2026-12-08) |
| mcp setup idempotent | `./opendiads.sh mcp setup` x2 | 2nd run skip (1.5s→0.024s); pin drift re-installs (2026-12-08) |
| MCP handshake | initialize to codegraph/Playwright/Serena | all 3 respond with serverInfo (2026-12-08) |
| serena env | `pixi install -e serena` | installed (python 3.13 + serena-agent 2.1.0) (2026-12-08) |
| MCP flat-shape key | `mcp{}` uses `enabled` (not `disabled`) | all 4 uniform; websearch `enabled:false` (2026-12-08) |
| generator tests | `python3 scripts/agents/test_agents.py` | 4 tests pass; sabotage -> 2 red (2026-12-08) |
| skill-lint | `python3 scripts/agents/skills-links.py check` | 33 skills, 0 finding (2026-12-14) |
| entry contract | `bash scripts/check-entry.sh` | pass; bad-mode + native-forward + pixi-required negatives observed red (2026-12-08) |
| manifest discipline | `python3 scripts/agents/check-manifest.py` | pass, red observed on pixi drift + per-crate version (2026-12-08) |

| agent-lint | `python3 scripts/agents/agent-lint.py` | 9 roles, teams ok, 0 finding (2026-12-08) |
| MCP full-rewrite negative | ghost server inject -> check red -> sync -> green | pass (2026-12-08) |
| full local gate | `bash scripts/check.sh` | pass ok=36 skip=1 fail=0 (37 legs, 2026-12-14); the skip is commit-shape, which the git hook runs |

## Open items

- ~~RTE submodule not wired~~ RESOLVED 2026-12-10 (D53 skeleton, pinned; PIT-3 residue cleaned).
- **Three defects in committed RTE code**, listed under Phase: `src/sched.c` still compares a time
  budget, not the instruction count D80 rules; `sched.c:23` clears `pause` every pass; the register
  block is not zeroed at load. D127 closed the bare-metal clock and the vector table.
- ~~D36 versus the code~~ RESOLVED by D96: a pause takes effect at the next step boundary, which is
  what `src/vm.c:280,293` already did. D36's pass-boundary sentence is withdrawn because D93 made
  the input atomic, so a mid-pass stop tears nothing.
- **Gaps D94/D87/D99 name**: the ring record carries no task id (D94 makes it the first thing an
  operator needs); the caller-provided register block is not zeroed at load (D99 item 4).
- Deferred with an unlock condition (backlog): image format v2 (task-table layout, checksum
  coverage, full load rules), multi-core mechanics, IEC configuration-level completion, and
  retained variables (D90).
- See the plan's `Open risk` and `Deliberately deferred` sections / whitepaper section 11. R9/R10 ruled;
  MISRA/GJB licensing (R8) pending.
