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

Agent-governance port: **P1 skeleton + P2 core landed** (product code not started).
RTE Phase 1: **P0 vertical slice COMPLETE (2026-12-10)** — T3-T13 done; submodule wired
@ 083934e, P0-1..P0-6 landed as six subrepo commits (2ee52c3..b554450); the subrepo's own
`bash check.sh` is ok=9 fail=0 bare and ok=11 fail=0 under the pixi `cxx-spike` environment.
P1: **all gateable batches landed** (D54): P1-0 · scaffold · P1-1..P1-7 · P1-8a · P1-9a. Only the two manual legs (P1-8b deploy, P1-9b Modbus) remain, both human-in-the-loop by decision — clang+libclang in `ffi-spike`, LIBCLANG_PATH
published by activation. Ten gate legs registered (`scripts/gate-p1-batches.sh`, wired into
`check.sh`); each carries a named sabotage. Three DAG nodes added that the first draft assumed:
the C89 compile+link (P1-2), the D35 ring (P1-6), and the `opendiads run` producer (P1-7).
bindgen must be >= 0.73.2 with `--formatter=none` (0.69.5 reds edition 2024).
RTE task scheduling: **ruled, not built** (D76-D112). `src/task.c` counts ticks, never a clock
(D83). Tasks preempt at a step boundary with one input snapshot per tick (D93); priority derives
from the period, 0 highest (D92); one core (D82); a late release is skipped and counted (D84), a
fault stops the controller (D94). D102: partitioning is the OS's; D103 splits the scheduler
(`task.c` decides who runs, a port supplies the switch; this defines a SylixOS port); D104 rules
bytecode interpretation; D105 aligns with IEC where the user sees it; D106 adds native blocks linked
at build time (trusted code); D107 adds event tasks; D108 makes the instruction bound per task
across preemptions; ten periods without a finished pass is stuck; D109 gives the host the tick
schedule and late-tick count; D110 ends the tick at a faulting step; D111: a paused task misses its
releases and events and resume continues from the stopped step; D112: an event carries no data. Five
code defects stay open: the D80 instruction bound is unbuilt, `sched.c:23` clears `pause` every
pass, the register block is never zeroed at load, the bare-metal vector table has two entries, and
the clock jumps about 233 ms across a counter wrap. Ports follow D75. Unbuilt or unmeasured: the
quantum, the stuck threshold, task recovery, the SylixOS switch shape, fitness on a target, the I/O
image, event bindings, the native block interface.
Plans of record: `docs/plans/agent-governance-port/PLAN.md` (N-table + section 9 R0–R12/S9),
`docs/plans/rte-phase1/PLAN.md` (F-1..T-5 ledger + task graph).
Current execution plan: `docs/plans/sim-plant-steel/PLAN.md` — Track A landed, Track B landed
through the Renode run; implements D64-D71.
Product plan of record: `docs/plans/product-roadmap/PLAN.md` (positioning, scenarios,
five-layer map, P0-P3).
Bytecode contract spec: `docs/contracts/opendiads-bc.md`.
Decisions D1-D109 minted in `.agents/memorys/decisions.md` (D101 never minted) (D16-D31: 2026-12-09
architecture session; D32-D52: 2026-12-10 pass-boundary, load, debug, ring, monitor, API,
simulator, config, tiers, CNC, language bridge, fusion, plugins, SDK, id registry, IDE, sim
tiers, log analysis, phase discipline, plan repair, subrepo push; D53-D75: subrepo push through
port layout; D76-D90: 2026-12-11 RTE task scheduling after a five-role panel review. D23
supersedes D4's inline register file; D80 amends D27's watchdog; D81 amends D28's atomic window;
D83 amends D69's per-pass time step).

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
| cargo leg skip | `bash scripts/check.sh cargo-check` | skip (no crates) (2026-12-08) |
| cargo leg lock | `OPENDIADS_TOOLCHAIN=pixi bash scripts/check.sh cargo-check` (crate present) | fail red observed, then skip (2026-12-08) |
| pixi provisioned | `./bootstrap.sh` (auto) | pixi 0.78.0 installed, env resolved (2026-12-08) |
| mcp setup live | `./opendiads.sh mcp setup` | exit 0, installed to local prefix (2026-12-08) |
| mcp index live | `./opendiads.sh mcp index` | exit 0, 124 nodes / 222 edges (2026-12-08) |
| mcp setup idempotent | `./opendiads.sh mcp setup` x2 | 2nd run skip (1.5s→0.024s); pin drift re-installs (2026-12-08) |
| MCP handshake | initialize to codegraph/Playwright/Serena | all 3 respond with serverInfo (2026-12-08) |
| serena env | `pixi install -e serena` | installed (python 3.13 + serena-agent 2.1.0) (2026-12-08) |
| MCP flat-shape key | `mcp{}` uses `enabled` (not `disabled`) | all 4 uniform; websearch `enabled:false` (2026-12-08) |
| generator tests | `python3 scripts/agents/test_agents.py` | 4 tests pass; sabotage -> 2 red (2026-12-08) |
| skill-lint | `python3 scripts/agents/skills-links.py check` | 29 skills, 0 finding (2026-12-09) |
| entry contract | `bash scripts/check-entry.sh` | pass; bad-mode + native-forward + pixi-required negatives observed red (2026-12-08) |
| manifest discipline | `python3 scripts/agents/check-manifest.py` | pass, red observed on pixi drift + per-crate version (2026-12-08) |

| agent-lint | `python3 scripts/agents/agent-lint.py` | 9 roles, teams ok, 0 finding (2026-12-08) |
| MCP full-rewrite negative | ghost server inject -> check red -> sync -> green | pass (2026-12-08) |
| full local gate | `bash scripts/check.sh` | pass ok=12 skip=4 fail=0 (16 legs; doc-recon leg live-caught 3 stragglers at first run, 2026-12-10) |

## Open items

- ~~RTE submodule not wired~~ RESOLVED 2026-12-10 (D53 skeleton, pinned; PIT-3 residue cleaned).
- **Five defects in committed RTE code**, listed under Phase. The first is that `src/sched.c` still
  compares a time budget, not the instruction count D80 rules (on Linux that time bound can fire;
  on bare metal the clock itself is wrong, PIT-12); the second is the bare-metal clock.
- ~~D36 versus the code~~ RESOLVED by D96: a pause takes effect at the next step boundary, which is
  what `src/vm.c:280,293` already did. D36's pass-boundary sentence is withdrawn because D93 made
  the input atomic, so a mid-pass stop tears nothing.
- **Gaps D85/D87 name**: the ring record carries no task id; the caller-provided register block
  is not zeroed at load. Both are recorded as requirements, neither is implemented.
- Deferred with an unlock condition (backlog): image format v2 (task-table layout, checksum
  coverage, full load rules), multi-core mechanics, IEC configuration-level completion, and
  retained variables (D90).
- See the plan's `Open risk` and `Deliberately deferred` sections / whitepaper section 11. R9/R10 ruled;
  MISRA/GJB licensing (R8) pending.
