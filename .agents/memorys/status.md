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
| Stack | Rust; pixi + cargo primary, native + npm fallback |
| Git | master; history via `git log` (volatile counts not recorded here) |

## Phase

Agent governance: **P1+P2 landed**.
RTE Phase 1: **P0 COMPLETE (2026-12-10)** — T3-T13 done; submodule pinned 65246d5; sub-repo check ok=14.
P1: **gateable batches landed** (D54): P1-0..P1-7, P1-8a, P1-9a. Two manual legs remain (P1-8b deploy, P1-9b Modbus): clang+libclang in `ffi-spike` (LIBCLANG_PATH). Ten gate legs in `scripts/gate-p1-batches.sh` (in `check.sh`), named sabotage each. DAG nodes: C89 compile+link, D35 ring, `opendiads run`.
bindgen must be >= 0.73.2 with `--formatter=none` (0.69.5 reds edition 2024).
RTE task scheduling: **ruled, not built** (D76-D226/D254-D257). `src/task.c` is absent; when
built it counts ticks, never a clock (D83). D254 profiles: U mainline step-boundary/shared
snapshot/cyclic order/one pinned OS thread per VM/core; P preserves D135 per-task OS threads/
OS preemption/priority mapping. D255 4a/4b multi-VM (4c deferred); D256 U native-block bounded/
checkpoint+RTA admission; D257 platform/deployment schema owner + D204 manifest profile.
D129-D257 (2026-12-17, docs-only): v2 runtime/security/NFR/verification/docs/delivery rulings and
governance baseline; D254 U/P profiles; D255 multi-VM 4a/4b, 4c deferred; D256 U native-block admission; D257 platform/deployment schema + D204 profile; implementation/tooling owed. Three defects open: D80 bound unbuilt,
`sched.c:23` clears pause every pass, register block not zeroed at load (D127 closed clock/vector).
Unbuilt/unmeasured (D128): quantum, stuck threshold, task recovery, target fitness, I/O image,
outer watchdog, event bindings, native-block interface, stop record/power-loss survival,
cross-task value.
Plans of record: `agent-governance-port`, `rte-phase1`, `v2-runtime` (rev 5 drafted/reviewed:
P1-1/P1-2 profile-neutral, P1-3 N0/M0 contract gate, C1-13..C1-19 N1-N6, 4c/N3/N5 deferred;
N0/M0 scheduling contract text frozen in v2 contract/deployment-config-v1; P1-3 gate/C0/ledger/
task cards/authorization owed), `sim-plant-steel` (Track A landed; Track B manual Renode run
only, D233 steel gate/CI owed), `product-roadmap` (positions, scenarios, five-layer map, P0-P3).
Scheduling design D254-D257 adopted (U mainline/P explicit D135, multi-VM 4a/4b with 4c
deferred, strict U native-block admission, platform/deployment schema owner).
Bytecode contracts: v1 `docs/contracts/opendiads-bc.md` (frozen); v2 `docs/contracts/opendiads-bc-v2.md` (normative home).
Decisions D1-D257 in `.agents/memorys/decisions.md` (D101 never minted); 2026-12-08 to 2026-12-17.

## Modules

| Module | What |
|---|---|
| agent layer | `.agents/` single source -> generated host layers; 33 skills (29 + D63: decision-lenses, brainstorming, writing-plans, executing-plans), 9 roles (2 deferred), 3 teams |
| product | P1/P2 Rust workspace crates landed (v2 not built); P1-8b/P1-9b manual legs remain |
| module docs | reference tree mirrored: 41 translated docs + per-layer READMEs under `docs/modules/` |

## Verification
E0-2 traceability ledger/view and E0-3 strict gate landed 2026-12-17; the 2026-12-14 row below is historical only.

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
| generator tests | `python3 scripts/agents/test_agents.py` | 6 tests pass including absent-/skill negative (2026-12-17) |
| skill-lint | `python3 scripts/agents/skills-links.py check` | 33 skills, 0 finding (2026-12-17) |
| entry contract | `bash scripts/check-entry.sh` | pass; bad-mode + native-forward + pixi-required negatives observed red (2026-12-08) |
| manifest discipline | `python3 scripts/agents/check-manifest.py` | pass, red observed on pixi drift + per-crate version (2026-12-08) |
| agent-lint | `python3 scripts/agents/agent-lint.py` | 9 roles, teams ok, 0 finding (2026-12-08) |
| MCP full-rewrite negative | ghost server inject -> check red -> sync -> green | pass (2026-12-08) |
| full local gate | `bash scripts/check.sh` | historical snapshot ok=36 skip=1 fail=0 (37 legs, 2026-12-14); skip = commit-shape |
| strict gate (E0-2/E0-3) | `bash scripts/check.sh --strict` | ok=39 skip=0 optional_skip=0 fail=0 (2026-12-17); CI pins action SHAs + pixi sha256; selftest 67 checks |
| gate selftest | `bash scripts/gate-selftest.sh` | 67 negative/positive checks pass (2026-12-17); planted skip/zero-test/missing-result/anchor cases red |
| traceability | `bash scripts/gate-traceability.sh` | ok 256 rulings/70 slices/3 defects; 16 C0 checks; view [docs/traceability.md](../../docs/traceability.md) (2026-12-17) |

## Open items

- ~~RTE submodule not wired~~ RESOLVED 2026-12-10 (D53 skeleton, pinned; PIT-3 residue cleaned).
- **Three defects in committed RTE code**, see Phase: `sched.c` compares a time budget not D80's
  instruction count; `sched.c:23` clears `pause` every pass; register block not zeroed at load.
  D127 closed clock/vector.
- ~~D36 versus the code~~ RESOLVED by D96: a pause takes effect at the next step boundary, which is
  what `src/vm.c:280,293` already did. D36's pass-boundary sentence is withdrawn because D93 made
  the input atomic, so a mid-pass stop tears nothing.
- **Gaps D94/D87/D99/D186**: committed v1 ring still has no task id/tick index; v2 32-byte
  self-describing record with loss accounting is ruled (D186) but unbuilt; the caller-provided
  register block is still not zeroed at load (D99 item 4).
- **v2 runtime ruled, not built**: image v2/runtime rules D157-D226 + D254-D257 scheduling
  profile/native-block/schema are documents only. Phase 0 enablers + v1 blocker fixes precede
  P1-1 D171 settled-ABI alignment, profile-neutral P1-2 W1, P1-3 N0/M0 gate; v2-runtime plan
  exists rev 5 with N0/M0 contract text frozen, P1-3 gate/C0/headers/ledger/slice
  authorization owed; no code without explicit approval.
- D231: v2 is sole mainline; v1 is an unsupported prototype reference; cleanup prompt triggers at first v2 end-to-end mainline gate or before first public release, tracked as backlog R.
- Deferred with unlock conditions: multi-core mechanics (D82/D166), IEC configuration/resource
  completion, retained variables (D90), native-block interface/outer watchdog, and real-hardware
  ports. See plan `Open risk`/`Deliberately deferred` / whitepaper 11. R9/R10 ruled; MISRA/GJB
  licensing (R8) pending.
