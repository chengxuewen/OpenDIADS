# OpenDIADS Traceability Matrix

> GENERATED from `docs/traceability/ledger.json` by `scripts/traceability-check.py --write-view`; do not hand-edit (C4/D230).

## Summary

| Entity | Total | Status counts |
|---|---|---|
| Rulings | 256 | deferred=9, implemented=45, ruled-not-built=199, superseded=3 |
| Slices | 70 | implemented=6, ruled-not-built=64 |
| Defects | 3 | open=3 |

## Deferred rulings

| Ruling | Unlock condition |
|---|---|
| D9 | Phase 2 graphical-language (LD/FBD/SFC) front-end implementation slice |
| D11 | compiler CLI --emit-ast feature slice |
| D61 | first release cut (R1-4/R1-5 release record creation) |
| D70 | Studio/simulator interface slice (post-P1 host surface) |
| D90 | retained-variable implementation after v2 core lifecycle (D221) |
| D98 | MPU-capable target and clock-reading scheduler implementation (D102) |
| D114 | hardware/outer-watchdog native-block implementation slice (D245/D256) |
| D166 | multi-core target enablement slice C1-18 (D166 deferred unlock) |
| D255 | 4c worker-pool lease slice after multi-VM 4a/4b evidence (D255 deferred register) |

## Open defects

| Defect | Ruling | Summary | Evidence |
|---|---|---|---|
| DEF-1 | D80 | D80 instruction-count bound not built; sched.c compares a time budget | .agents/memorys/status.md |
| DEF-2 | D129 | sched.c clears pause every pass (D95/D129 pause semantics) | .agents/memorys/status.md |
| DEF-3 | D234 | caller register block not zeroed at load (D234/D99/D87) | .agents/memorys/status.md |

## Ruling traceability matrix

| Ruling | Status | Layer | Impl | Tests | Evidence | Docs | Unlock/Successor/Links |
|---|---|---|---|---|---|---|---|
| D1 | implemented | governance | scripts/agents/agents-cli.py, scripts/agents/skills-links.py, scripts/check.sh | GeneratorTest :: scripts/agents/test_agents.py :: python3 scripts/agents/test_agents.py | gate-agents green (scripts/check.sh --strict) | .agents/memorys/decisions.md, docs/plans/agent-governance-port/PLAN.md, .agents/rules/common/constraints.md | - |
| D2 | implemented | runtime-v1 | 3rdparty/OpenDIADS-RTE/CMakeLists.txt, 3rdparty/OpenDIADS-RTE/src/vm.c | RTE check.sh :: 3rdparty/OpenDIADS-RTE/check.sh :: bash 3rdparty/OpenDIADS-RTE/check.sh | p1-preflight RTE check.sh green | .agents/memorys/decisions.md, docs/plans/rte-phase1/PLAN.md, docs/architecture.md | - |
| D3 | implemented | runtime-v1 | 3rdparty/OpenDIADS-RTE/ports/linux/host.c, 3rdparty/OpenDIADS-RTE/src/hal.c | RTE check.sh :: 3rdparty/OpenDIADS-RTE/check.sh :: bash 3rdparty/OpenDIADS-RTE/check.sh | RTE host/shim check green | .agents/memorys/decisions.md, docs/plans/rte-phase1/PLAN.md, docs/architecture.md | - |
| D4 | superseded | runtime-v1 | - | - | - | .agents/memorys/decisions.md, docs/plans/rte-phase1/PLAN.md, docs/architecture.md | superseded_by: D23 |
| D5 | ruled-not-built | runtime-v1 | - | - | - | .agents/memorys/decisions.md, docs/plans/rte-phase1/PLAN.md, docs/architecture.md | - |
| D6 | superseded | runtime-v1 | - | - | - | .agents/memorys/decisions.md, docs/plans/rte-phase1/PLAN.md, docs/architecture.md | superseded_by: D17 |
| D7 | implemented | runtime-v1 | 3rdparty/OpenDIADS-RTE/ports/linux/host_main.c | RTE check.sh :: 3rdparty/OpenDIADS-RTE/check.sh :: bash 3rdparty/OpenDIADS-RTE/check.sh | RTE host over shim green | .agents/memorys/decisions.md, docs/plans/rte-phase1/PLAN.md, docs/architecture.md | - |
| D8 | ruled-not-built | runtime-v1 | - | - | - | .agents/memorys/decisions.md, docs/plans/rte-phase1/PLAN.md, docs/architecture.md | - |
| D9 | deferred | runtime-v1 | - | - | - | .agents/memorys/decisions.md, docs/plans/rte-phase1/PLAN.md, docs/architecture.md | unlock: Phase 2 graphical-language (LD/FBD/SFC) front-end implementation slice |
| D10 | implemented | runtime-v1 | 3rdparty/OpenDIADS-RTE/include/opendiads_bc.h, docs/contracts/opendiads-bc.md | RTE check.sh :: 3rdparty/OpenDIADS-RTE/check.sh :: bash 3rdparty/OpenDIADS-RTE/check.sh | RTE check.sh green | .agents/memorys/decisions.md, docs/plans/rte-phase1/PLAN.md, docs/architecture.md | - |
| D11 | deferred | runtime-v1 | - | - | - | .agents/memorys/decisions.md, docs/plans/rte-phase1/PLAN.md, docs/architecture.md | unlock: compiler CLI --emit-ast feature slice |
| D12 | ruled-not-built | runtime-v1 | - | - | - | .agents/memorys/decisions.md, docs/plans/rte-phase1/PLAN.md, docs/architecture.md | - |
| D13 | ruled-not-built | runtime-v1 | - | - | - | .agents/memorys/decisions.md, docs/plans/rte-phase1/PLAN.md, docs/architecture.md | - |
| D14 | implemented | runtime-v1 | scripts/agents/agents-cli.py | GeneratorTest :: scripts/agents/test_agents.py :: python3 scripts/agents/test_agents.py | gate-agents green | .agents/memorys/decisions.md, docs/plans/rte-phase1/PLAN.md, docs/architecture.md | - |
| D15 | ruled-not-built | runtime-v1 | - | - | - | .agents/memorys/decisions.md, docs/plans/rte-phase1/PLAN.md, docs/architecture.md | amends: D9 |
| D16 | implemented | runtime-v1 | deny.toml, scripts/gate-deps.sh | deps gate :: scripts/gate-deps.sh :: bash scripts/gate-deps.sh | strict deps leg green (cargo-deny pinned in pixi.toml) | .agents/memorys/decisions.md, docs/plans/rte-phase1/PLAN.md, docs/architecture.md | - |
| D17 | ruled-not-built | runtime-v1 | - | - | - | .agents/memorys/decisions.md, docs/plans/rte-phase1/PLAN.md, docs/architecture.md | supersedes: D6 |
| D18 | ruled-not-built | runtime-v1 | - | - | - | .agents/memorys/decisions.md, docs/plans/rte-phase1/PLAN.md, docs/architecture.md | - |
| D19 | ruled-not-built | runtime-v1 | - | - | - | .agents/memorys/decisions.md, docs/plans/rte-phase1/PLAN.md, docs/architecture.md | - |
| D20 | ruled-not-built | runtime-v1 | - | - | - | .agents/memorys/decisions.md, docs/plans/rte-phase1/PLAN.md, docs/architecture.md | - |
| D21 | ruled-not-built | runtime-v1 | - | - | - | .agents/memorys/decisions.md, docs/plans/rte-phase1/PLAN.md, docs/architecture.md | - |
| D22 | ruled-not-built | runtime-v1 | - | - | - | .agents/memorys/decisions.md, docs/plans/rte-phase1/PLAN.md, docs/architecture.md | - |
| D23 | ruled-not-built | runtime-v1 | - | - | - | .agents/memorys/decisions.md, docs/plans/rte-phase1/PLAN.md, docs/architecture.md | supersedes: D4 |
| D24 | implemented | runtime-v1 | 3rdparty/OpenDIADS-RTE/include/opendiads_bc.h, 3rdparty/OpenDIADS-RTE/src/vm.c, 3rdparty/OpenDIADS-RTE/ports/linux/plat.c | RTE check.sh :: 3rdparty/OpenDIADS-RTE/check.sh :: bash 3rdparty/OpenDIADS-RTE/check.sh | RTE check.sh green | .agents/memorys/decisions.md, docs/plans/rte-phase1/PLAN.md, docs/architecture.md | - |
| D25 | ruled-not-built | runtime-v1 | - | - | - | .agents/memorys/decisions.md, docs/plans/rte-phase1/PLAN.md, docs/architecture.md | - |
| D26 | implemented | runtime-v1 | 3rdparty/OpenDIADS-RTE/src/vm.c | RTE check.sh :: 3rdparty/OpenDIADS-RTE/check.sh :: bash 3rdparty/OpenDIADS-RTE/check.sh | RTE check.sh green | .agents/memorys/decisions.md, docs/plans/rte-phase1/PLAN.md, docs/architecture.md | - |
| D27 | implemented | runtime-v1 | 3rdparty/OpenDIADS-RTE/src/vm.c, 3rdparty/OpenDIADS-RTE/include/opendiads_bc.h | RTE check.sh :: 3rdparty/OpenDIADS-RTE/check.sh :: bash 3rdparty/OpenDIADS-RTE/check.sh | RTE check.sh green | .agents/memorys/decisions.md, docs/plans/rte-phase1/PLAN.md, docs/architecture.md | - |
| D28 | implemented | runtime-v1 | 3rdparty/OpenDIADS-RTE/src/vm.c | RTE check.sh :: 3rdparty/OpenDIADS-RTE/check.sh :: bash 3rdparty/OpenDIADS-RTE/check.sh | RTE check.sh green | .agents/memorys/decisions.md, docs/plans/rte-phase1/PLAN.md, docs/architecture.md | - |
| D29 | superseded | runtime-v1 | - | - | - | .agents/memorys/decisions.md, docs/plans/rte-phase1/PLAN.md, docs/architecture.md | superseded_by: D30 |
| D30 | implemented | runtime-v1 | 3rdparty/OpenDIADS-RTE/include/opendiads_bc.h | RTE golden regen :: 3rdparty/OpenDIADS-RTE/check.sh :: bash 3rdparty/OpenDIADS-RTE/check.sh | RTE golden byte-exact check green | .agents/memorys/decisions.md, docs/plans/rte-phase1/PLAN.md, docs/architecture.md | supersedes: D29 |
| D31 | implemented | runtime-v1 | docs/contracts/project-yaml-v1.md, crates/opendiads-cli/src/manifest.rs | project yaml tests :: crates/opendiads-cli/tests/project_yaml.rs :: pixi run cargo test -p opendiads-cli --test project_yaml | p1-7-cli leg green | .agents/memorys/decisions.md, docs/plans/rte-phase1/PLAN.md, docs/architecture.md | - |
| D32 | implemented | runtime-v1 | 3rdparty/OpenDIADS-RTE/src/vm.c | RTE check.sh :: 3rdparty/OpenDIADS-RTE/check.sh :: bash 3rdparty/OpenDIADS-RTE/check.sh | RTE check.sh green | .agents/memorys/decisions.md, docs/plans/rte-phase1/PLAN.md, docs/architecture.md | - |
| D33 | implemented | runtime-v1 | 3rdparty/OpenDIADS-RTE/include/opendiads_bc.h, 3rdparty/OpenDIADS-RTE/src/vm.c | load rules :: 3rdparty/OpenDIADS-RTE/tests/test_load_rules.c :: bash 3rdparty/OpenDIADS-RTE/check.sh | RTE load rules green | .agents/memorys/decisions.md, docs/plans/rte-phase1/PLAN.md, docs/architecture.md | - |
| D34 | implemented | runtime-v1 | crates/opendiads-dap-adapter/src/server.rs | breakpoint test :: crates/opendiads-dap-adapter/tests/breakpoint.rs :: pixi run cargo test -p opendiads-dap-adapter | p1-9a-dap leg green | .agents/memorys/decisions.md, docs/plans/rte-phase1/PLAN.md, docs/architecture.md | - |
| D35 | implemented | runtime-v1 | 3rdparty/OpenDIADS-RTE/src/ring.c | ring test :: 3rdparty/OpenDIADS-RTE/tests/test_ring.c :: bash 3rdparty/OpenDIADS-RTE/check.sh | p1-6 RTE ring green | .agents/memorys/decisions.md, docs/plans/rte-phase1/PLAN.md, docs/architecture.md | - |
| D36 | implemented | runtime-v1 | crates/opendiads-dap-adapter/src/server.rs | breakpoint pause :: crates/opendiads-dap-adapter/tests/breakpoint.rs :: pixi run cargo test -p opendiads-dap-adapter | p1-9a-dap leg green | .agents/memorys/decisions.md, docs/plans/rte-phase1/PLAN.md, docs/architecture.md | - |
| D37 | ruled-not-built | runtime-v1 | - | - | - | .agents/memorys/decisions.md, docs/plans/rte-phase1/PLAN.md, docs/architecture.md | - |
| D38 | implemented | runtime-v1 | 3rdparty/OpenDIADS-RTE/include/opendiads_bc.h, crates/opendiads-rte-sys/src/bindings.rs | frozen ABI :: crates/opendiads-rte-sys/tests/abi_frozen.rs :: pixi run cargo test -p opendiads-rte-sys --test abi_frozen | p1-2-bindgen leg green | .agents/memorys/decisions.md, docs/plans/rte-phase1/PLAN.md, docs/architecture.md | - |
| D39 | implemented | runtime-v1 | crates/opendiads-sim/src/session.rs, crates/opendiads-cli/src/main.rs | session tests :: crates/opendiads-sim/tests/session.rs :: pixi run cargo test -p opendiads-sim | plant and p2 legs green | .agents/memorys/decisions.md, docs/plans/rte-phase1/PLAN.md, docs/architecture.md | - |
| D40 | ruled-not-built | runtime-v1 | - | - | - | .agents/memorys/decisions.md, docs/plans/rte-phase1/PLAN.md, docs/architecture.md | - |
| D41 | ruled-not-built | runtime-v1 | - | - | - | .agents/memorys/decisions.md, docs/plans/rte-phase1/PLAN.md, docs/architecture.md | - |
| D42 | ruled-not-built | runtime-v1 | - | - | - | .agents/memorys/decisions.md, docs/plans/rte-phase1/PLAN.md, docs/architecture.md | - |
| D43 | ruled-not-built | runtime-v1 | - | - | - | .agents/memorys/decisions.md, docs/plans/rte-phase1/PLAN.md, docs/architecture.md | - |
| D44 | ruled-not-built | runtime-v1 | - | - | - | .agents/memorys/decisions.md, docs/plans/rte-phase1/PLAN.md, docs/architecture.md | - |
| D45 | ruled-not-built | runtime-v1 | - | - | - | .agents/memorys/decisions.md, docs/plans/rte-phase1/PLAN.md, docs/architecture.md | - |
| D46 | ruled-not-built | runtime-v1 | - | - | - | .agents/memorys/decisions.md, docs/plans/rte-phase1/PLAN.md, docs/architecture.md | - |
| D47 | ruled-not-built | runtime-v1 | - | - | - | .agents/memorys/decisions.md, docs/plans/rte-phase1/PLAN.md, docs/architecture.md | - |
| D48 | ruled-not-built | runtime-v1 | - | - | - | .agents/memorys/decisions.md, docs/plans/rte-phase1/PLAN.md, docs/architecture.md | - |
| D49 | ruled-not-built | runtime-v1 | - | - | - | .agents/memorys/decisions.md, docs/plans/rte-phase1/PLAN.md, docs/architecture.md | - |
| D50 | ruled-not-built | runtime-v1 | - | - | - | .agents/memorys/decisions.md, docs/plans/rte-phase1/PLAN.md, docs/architecture.md | - |
| D51 | ruled-not-built | runtime-v1 | - | - | - | .agents/memorys/decisions.md, docs/plans/rte-phase1/PLAN.md, docs/architecture.md | - |
| D52 | ruled-not-built | runtime-v1 | - | - | - | .agents/memorys/decisions.md, docs/plans/rte-phase1/PLAN.md, docs/architecture.md | - |
| D53 | implemented | runtime-v1 | 3rdparty/OpenDIADS-RTE/CMakeLists.txt | RTE check.sh :: 3rdparty/OpenDIADS-RTE/check.sh :: bash 3rdparty/OpenDIADS-RTE/check.sh | p1-preflight green | .agents/memorys/decisions.md, docs/plans/rte-phase1/PLAN.md, docs/architecture.md | - |
| D54 | implemented | runtime-v1 | scripts/gate-p1-batches.sh | P1 batch registry :: scripts/gate-p1-batches.sh :: bash scripts/gate-p1-batches.sh p1-preflight | strict gate p1 legs green | .agents/memorys/decisions.md, docs/plans/rte-phase1/PLAN.md, docs/architecture.md | - |
| D55 | implemented | runtime-v1 | scripts/gate-gjb-subset.sh | GJB subset gate :: scripts/gate-gjb-subset.sh :: bash scripts/gate-gjb-subset.sh | strict gjb-subset leg green (not a compliance claim) | .agents/memorys/decisions.md, docs/plans/rte-phase1/PLAN.md, docs/architecture.md | - |
| D56 | implemented | runtime-v1 | crates/opendiads-sim/src/interp.rs, crates/opendiads-sim/tests/cross_check.rs | cross check :: crates/opendiads-sim/tests/cross_check.rs :: pixi run cargo test -p opendiads-sim --test cross_check | p2-1-crosscheck leg green | .agents/memorys/decisions.md, docs/plans/rte-phase1/PLAN.md, docs/architecture.md | - |
| D57 | implemented | runtime-v1 | scripts/agents/check-manifest.py | manifest gate :: scripts/agents/check-manifest.py :: python3 scripts/agents/check-manifest.py | manifest leg green | .agents/memorys/decisions.md, docs/plans/rte-phase1/PLAN.md, docs/architecture.md | - |
| D58 | implemented | runtime-v1 | crates/opendiads-rte-sys/c89/VENDORED, scripts/batch/vendor-c89.sh | vendor check :: scripts/batch/vendor-c89.sh :: bash scripts/batch/vendor-c89.sh --check | p2-4-vendor leg green | .agents/memorys/decisions.md, docs/plans/rte-phase1/PLAN.md, docs/architecture.md | - |
| D59 | implemented | runtime-v1 | crates/opendiads-rte-sys/src/bindings.rs, scripts/batch/gen-bindings.sh | bindings idempotence :: scripts/batch/gen-bindings.sh :: bash scripts/batch/gen-bindings.sh --check | p2-2-idempotence leg green | .agents/memorys/decisions.md, docs/plans/rte-phase1/PLAN.md, docs/architecture.md | - |
| D60 | implemented | runtime-v1 | 3rdparty/OpenDIADS-RTE/CMakeLists.txt, scripts/gate-rte-version.sh | rte version gate :: scripts/gate-rte-version.sh :: bash scripts/gate-rte-version.sh | rte-version leg green | .agents/memorys/decisions.md, docs/plans/rte-phase1/PLAN.md, docs/architecture.md | - |
| D61 | deferred | runtime-v1 | - | - | - | .agents/memorys/decisions.md, docs/plans/rte-phase1/PLAN.md, docs/architecture.md | unlock: first release cut (R1-4/R1-5 release record creation) |
| D62 | implemented | runtime-v1 | crates/opendiads-sim/tests/p2_exit.rs | P2 exit :: crates/opendiads-sim/tests/p2_exit.rs :: pixi run cargo test -p opendiads-sim --test p2_exit | p2-exit leg green | .agents/memorys/decisions.md, docs/plans/rte-phase1/PLAN.md, docs/architecture.md | - |
| D63 | implemented | runtime-v1 | .agents/skills/decision-lenses/SKILL.md | skills lint :: scripts/agents/skills-links.py :: python3 scripts/agents/skills-links.py check | skill-lint leg green | .agents/memorys/decisions.md, docs/plans/rte-phase1/PLAN.md, docs/architecture.md | - |
| D64 | implemented | runtime-v1 | crates/opendiads-sim/src/plant.rs | plant tests :: crates/opendiads-sim/tests/plant.rs :: pixi run cargo test -p opendiads-sim | plant leg green | .agents/memorys/decisions.md, docs/plans/rte-phase1/PLAN.md, docs/architecture.md | - |
| D65 | implemented | runtime-v1 | crates/opendiads-sim/src/plant.rs | plant models :: crates/opendiads-sim/tests/plant.rs :: pixi run cargo test -p opendiads-sim | plant leg green | .agents/memorys/decisions.md, docs/plans/rte-phase1/PLAN.md, docs/architecture.md | - |
| D66 | implemented | runtime-v1 | crates/opendiads-cli/src/simconf.rs | simconf tests :: crates/opendiads-cli/tests/simconf.rs :: pixi run cargo test -p opendiads-cli --test simconf | plant simconf suite green | .agents/memorys/decisions.md, docs/plans/rte-phase1/PLAN.md, docs/architecture.md | - |
| D67 | implemented | runtime-v1 | 3rdparty/OpenDIADS-RTE/ports/arm-cm/none/gnu/plat.c, 3rdparty/OpenDIADS-RTE/ports/arm-cm/none/gnu/start.c | bare-metal clock :: 3rdparty/OpenDIADS-RTE/ports/arm-cm/none/gnu/run_clock.sh :: bash 3rdparty/OpenDIADS-RTE/ports/arm-cm/none/gnu/run_clock.sh | RTE arm-cm shim/clock leg present | .agents/memorys/decisions.md, docs/plans/rte-phase1/PLAN.md, docs/architecture.md | - |
| D68 | implemented | runtime-v1 | scripts/provision-cross.sh | cross provisioning script :: scripts/provision-cross.sh :: bash scripts/provision-cross.sh --list | provisioning script present | .agents/memorys/decisions.md, docs/plans/rte-phase1/PLAN.md, docs/architecture.md | - |
| D69 | implemented | runtime-v1 | crates/opendiads-sim/src/clock.rs | sim clock tests :: crates/opendiads-sim/tests/clock.rs :: pixi run cargo test -p opendiads-sim | plant sim suite green | .agents/memorys/decisions.md, docs/plans/rte-phase1/PLAN.md, docs/architecture.md | - |
| D70 | deferred | runtime-v1 | - | - | - | .agents/memorys/decisions.md, docs/plans/rte-phase1/PLAN.md, docs/architecture.md | unlock: Studio/simulator interface slice (post-P1 host surface) |
| D71 | implemented | runtime-v1 | crates/opendiads-sim/src/interp.rs | session pass boundary :: crates/opendiads-sim/tests/session.rs :: pixi run cargo test -p opendiads-sim | session tests green | .agents/memorys/decisions.md, docs/plans/rte-phase1/PLAN.md, docs/architecture.md | - |
| D72 | implemented | runtime-v1 | crates/opendiads-sim/src/session.rs | session tests :: crates/opendiads-sim/tests/session.rs :: pixi run cargo test -p opendiads-sim | session tests green | .agents/memorys/decisions.md, docs/plans/rte-phase1/PLAN.md, docs/architecture.md | - |
| D73 | ruled-not-built | runtime-v1 | - | - | - | .agents/memorys/decisions.md, docs/plans/rte-phase1/PLAN.md, docs/architecture.md | - |
| D74 | ruled-not-built | runtime-v1 | - | - | - | .agents/memorys/decisions.md, docs/plans/rte-phase1/PLAN.md, docs/architecture.md | - |
| D75 | implemented | runtime-v1 | 3rdparty/OpenDIADS-RTE/ports/linux/README.md, 3rdparty/OpenDIADS-RTE/ports/arm-cm/none/gnu/README.md | RTE check.sh :: 3rdparty/OpenDIADS-RTE/check.sh :: bash 3rdparty/OpenDIADS-RTE/check.sh | RTE ports compile in check.sh | .agents/memorys/decisions.md, docs/plans/rte-phase1/PLAN.md, docs/architecture.md | - |
| D76 | ruled-not-built | runtime-v1-scheduler | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md | - |
| D77 | ruled-not-built | runtime-v1-scheduler | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md | - |
| D78 | ruled-not-built | runtime-v1-scheduler | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md | - |
| D79 | ruled-not-built | runtime-v1-scheduler | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md | - |
| D80 | ruled-not-built | runtime-v1-scheduler | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md | amends: D27 |
| D81 | ruled-not-built | runtime-v1-scheduler | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md | amends: D28 |
| D82 | ruled-not-built | runtime-v1-scheduler | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md | - |
| D83 | ruled-not-built | runtime-v1-scheduler | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md | - |
| D84 | ruled-not-built | runtime-v1-scheduler | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md | - |
| D85 | ruled-not-built | runtime-v1-scheduler | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md | - |
| D86 | ruled-not-built | runtime-v1-scheduler | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md | - |
| D87 | ruled-not-built | runtime-v1-scheduler | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md | - |
| D88 | ruled-not-built | runtime-v1-scheduler | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md | - |
| D89 | ruled-not-built | runtime-v1-scheduler | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md | - |
| D90 | deferred | runtime-v1-scheduler | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md | unlock: retained-variable implementation after v2 core lifecycle (D221) |
| D91 | ruled-not-built | runtime-v1-scheduler | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md | supersedes: D81 |
| D92 | ruled-not-built | runtime-v1-scheduler | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md | - |
| D93 | ruled-not-built | runtime-v1-scheduler | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md | supersedes: D91 |
| D94 | ruled-not-built | runtime-v1-scheduler | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md | supersedes: D85 |
| D95 | ruled-not-built | runtime-v1-scheduler | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md | - |
| D96 | ruled-not-built | runtime-v1-scheduler | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md | amends: D36 |
| D97 | ruled-not-built | runtime-v1-scheduler | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md | - |
| D98 | deferred | runtime-v1-scheduler | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md | unlock: MPU-capable target and clock-reading scheduler implementation (D102) |
| D99 | ruled-not-built | runtime-v1-scheduler | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md | - |
| D100 | ruled-not-built | runtime-v1-scheduler | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md | - |
| D102 | ruled-not-built | runtime-v1-scheduler | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md | - |
| D103 | ruled-not-built | runtime-v1-scheduler | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md | amends: D75, D76 |
| D104 | ruled-not-built | runtime-v1-scheduler | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md | - |
| D105 | ruled-not-built | runtime-v1-scheduler | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md | - |
| D106 | ruled-not-built | runtime-v1-scheduler | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md | - |
| D107 | ruled-not-built | runtime-v1-scheduler | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md | - |
| D108 | ruled-not-built | runtime-v1-scheduler | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md | - |
| D109 | ruled-not-built | runtime-v1-scheduler | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md | - |
| D110 | ruled-not-built | runtime-v1-scheduler | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md | - |
| D111 | ruled-not-built | runtime-v1-scheduler | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md | - |
| D112 | ruled-not-built | runtime-v1-scheduler | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md | - |
| D113 | ruled-not-built | runtime-v1-scheduler | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md | - |
| D114 | deferred | runtime-v1-scheduler | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md | unlock: hardware/outer-watchdog native-block implementation slice (D245/D256) |
| D115 | ruled-not-built | runtime-v1-scheduler | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md | - |
| D116 | ruled-not-built | runtime-v1-scheduler | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md | amends: D108 |
| D117 | ruled-not-built | runtime-v1-scheduler | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md | - |
| D118 | ruled-not-built | runtime-v1-scheduler | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md | - |
| D119 | ruled-not-built | runtime-v1-scheduler | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md | - |
| D120 | ruled-not-built | runtime-v1-scheduler | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md | - |
| D121 | ruled-not-built | runtime-v1-scheduler | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md | - |
| D122 | ruled-not-built | runtime-v1-scheduler | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md | amends: D76, D79, D108 |
| D123 | ruled-not-built | runtime-v1-scheduler | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md | - |
| D124 | ruled-not-built | runtime-v1-scheduler | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md | - |
| D125 | ruled-not-built | runtime-v1-scheduler | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md | - |
| D126 | ruled-not-built | runtime-v1-scheduler | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md | - |
| D127 | implemented | runtime-v1-scheduler | 3rdparty/OpenDIADS-RTE/ports/arm-cm/none/gnu/run_clock.sh, 3rdparty/OpenDIADS-RTE/ports/arm-cm/none/gnu/plat.c | bare-metal clock proof :: 3rdparty/OpenDIADS-RTE/ports/arm-cm/none/gnu/run_clock.sh :: bash 3rdparty/OpenDIADS-RTE/ports/arm-cm/none/gnu/run_clock.sh | D127 closed clock/vector; RTE clock leg green | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md | - |
| D128 | ruled-not-built | runtime-v1-scheduler | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md | - |
| D129 | ruled-not-built | runtime-v1-scheduler | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md | amends: D116 |
| D130 | ruled-not-built | runtime-v1-scheduler | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md | - |
| D131 | ruled-not-built | runtime-v1-scheduler | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md | - |
| D132 | ruled-not-built | runtime-v1-scheduler | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md | - |
| D133 | ruled-not-built | runtime-v1-scheduler | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md | amends: D18 |
| D134 | ruled-not-built | runtime-v1-scheduler | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md | amends: D27 |
| D135 | ruled-not-built | runtime-v1-scheduler | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md | amends: D83, D93, D94, D97, D103, D110, D114, D115, D117, D121, D132 |
| D136 | ruled-not-built | runtime-v1-scheduler | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md | amends: D38 |
| D137 | ruled-not-built | runtime-v2 | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md | - |
| D138 | ruled-not-built | runtime-v2 | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md | - |
| D139 | ruled-not-built | runtime-v2 | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md | - |
| D140 | ruled-not-built | runtime-v2 | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md | - |
| D141 | ruled-not-built | runtime-v2 | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md | - |
| D142 | ruled-not-built | runtime-v2 | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md | - |
| D143 | ruled-not-built | runtime-v2 | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md | - |
| D144 | ruled-not-built | runtime-v2 | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md | amends: D35 |
| D145 | ruled-not-built | runtime-v2 | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md | - |
| D146 | ruled-not-built | runtime-v2 | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md | amends: D135 |
| D147 | ruled-not-built | runtime-v2 | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md | amends: D115, D132, D146 |
| D148 | ruled-not-built | runtime-v2 | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md | - |
| D149 | ruled-not-built | runtime-v2 | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md | - |
| D150 | ruled-not-built | runtime-v2 | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md | - |
| D151 | ruled-not-built | runtime-v2 | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md | amends: D133 |
| D152 | ruled-not-built | runtime-v2 | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md | - |
| D153 | ruled-not-built | runtime-v2 | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md | - |
| D154 | ruled-not-built | runtime-v2 | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md | - |
| D155 | ruled-not-built | runtime-v2 | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md | - |
| D156 | ruled-not-built | runtime-v2 | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md | - |
| D157 | ruled-not-built | runtime-v2 | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md | amends: D38, D136 |
| D158 | ruled-not-built | runtime-v2 | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md | - |
| D159 | ruled-not-built | runtime-v2 | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md | - |
| D160 | ruled-not-built | runtime-v2 | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md | - |
| D161 | ruled-not-built | runtime-v2 | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md | amends: D137 |
| D162 | ruled-not-built | runtime-v2 | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md | - |
| D163 | ruled-not-built | runtime-v2 | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md | - |
| D164 | ruled-not-built | runtime-v2 | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md | - |
| D165 | ruled-not-built | runtime-v2 | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md | - |
| D166 | deferred | runtime-v2 | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md | unlock: multi-core target enablement slice C1-18 (D166 deferred unlock) |
| D167 | ruled-not-built | runtime-v2 | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md | - |
| D168 | ruled-not-built | runtime-v2 | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md | - |
| D169 | ruled-not-built | runtime-v2 | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md | - |
| D170 | ruled-not-built | runtime-v2 | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md | - |
| D171 | ruled-not-built | runtime-v2 | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md | - |
| D172 | ruled-not-built | runtime-v2 | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md | amends: D146, D147 |
| D173 | ruled-not-built | runtime-v2 | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md | amends: D24, D38 |
| D174 | ruled-not-built | runtime-v2 | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md | amends: D152, D153, D150 |
| D175 | ruled-not-built | runtime-v2 | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md | amends: D156, D160, D161 |
| D176 | ruled-not-built | runtime-v2 | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md | - |
| D177 | ruled-not-built | runtime-v2 | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md | - |
| D178 | ruled-not-built | runtime-v2 | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md | - |
| D179 | ruled-not-built | runtime-v2 | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md | - |
| D180 | ruled-not-built | runtime-v2 | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md | - |
| D181 | ruled-not-built | runtime-v2 | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md | amends: D161 |
| D182 | ruled-not-built | runtime-v2 | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md | - |
| D183 | ruled-not-built | runtime-v2 | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md | - |
| D184 | ruled-not-built | runtime-v2 | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md | - |
| D185 | ruled-not-built | runtime-v2 | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md | - |
| D186 | ruled-not-built | runtime-v2 | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md | - |
| D187 | ruled-not-built | runtime-v2 | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md | - |
| D188 | ruled-not-built | runtime-v2 | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md | - |
| D189 | ruled-not-built | runtime-v2 | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md | - |
| D190 | ruled-not-built | runtime-v2 | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md | - |
| D191 | ruled-not-built | runtime-v2 | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md | - |
| D192 | ruled-not-built | runtime-v2 | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md | - |
| D193 | ruled-not-built | runtime-v2 | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md | - |
| D194 | ruled-not-built | runtime-v2 | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md | - |
| D195 | ruled-not-built | runtime-v2 | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md | - |
| D196 | ruled-not-built | runtime-v2 | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md | - |
| D197 | ruled-not-built | runtime-v2 | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md | - |
| D198 | ruled-not-built | runtime-v2 | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md | - |
| D199 | ruled-not-built | runtime-v2 | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md | - |
| D200 | ruled-not-built | runtime-v2 | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md | amends: D145, D157, D171 |
| D201 | ruled-not-built | runtime-v2 | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md | - |
| D202 | ruled-not-built | runtime-v2 | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md | amends: D158, D187 |
| D203 | ruled-not-built | runtime-v2 | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md | - |
| D204 | ruled-not-built | runtime-v2 | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md | - |
| D205 | ruled-not-built | runtime-v2 | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md | amends: D167, D199 |
| D206 | ruled-not-built | runtime-v2 | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md | - |
| D207 | ruled-not-built | runtime-v2 | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md | - |
| D208 | ruled-not-built | runtime-v2 | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md | amends: D199 |
| D209 | ruled-not-built | runtime-v2 | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md | amends: D199, D208 |
| D210 | ruled-not-built | runtime-v2 | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md | - |
| D211 | ruled-not-built | runtime-v2 | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md | - |
| D212 | ruled-not-built | runtime-v2 | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md | - |
| D213 | ruled-not-built | runtime-v2 | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md | - |
| D214 | ruled-not-built | runtime-v2 | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md | - |
| D215 | ruled-not-built | runtime-v2 | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md | - |
| D216 | ruled-not-built | runtime-v2 | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md | - |
| D217 | ruled-not-built | runtime-v2 | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md | - |
| D218 | ruled-not-built | runtime-v2 | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md | - |
| D219 | ruled-not-built | runtime-v2 | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md | - |
| D220 | ruled-not-built | runtime-v2 | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md | amends: D153, D189, D179, D110, D210, D182, D217, D211 |
| D221 | ruled-not-built | runtime-v2 | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md | - |
| D222 | ruled-not-built | runtime-v2 | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md | - |
| D223 | ruled-not-built | runtime-v2 | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md | - |
| D224 | ruled-not-built | runtime-v2 | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md | - |
| D225 | ruled-not-built | runtime-v2 | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md | - |
| D226 | implemented | runtime-v2 | scripts/traceability-check.py, scripts/gate-traceability.sh, docs/traceability/ledger.json, docs/traceability/README.md | traceability gate :: scripts/gate-traceability.sh :: bash scripts/gate-traceability.sh | traceability leg green; ledger validates D1-D257 mapping + slice rows | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md, docs/traceability/README.md | - |
| D227 | ruled-not-built | governance-delivery | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md | - |
| D228 | ruled-not-built | governance-delivery | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md | - |
| D229 | implemented | governance-delivery | scripts/contract-sync-check.py, scripts/gate-contract-sync.sh, docs/contracts/opendiads-bc-v2.md, docs/contracts/opendiads-bc.md | contract-sync gate + C0 fixtures :: scripts/gate-contract-sync.sh :: bash scripts/gate-contract-sync.sh | contract-sync self-test 15 checks; v1 header/vendor/bindings projections synced; v2 phase-1 sections anchored; strict gate includes contract-sync leg | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md | amends: D198 |
| D230 | implemented | governance-delivery | scripts/traceability-check.py, scripts/gate-traceability.sh, docs/traceability/ledger.json, docs/traceability/README.md, docs/traceability.md, tests/gates/fixtures/traceability | ledger validation + C0 fixtures :: scripts/gate-traceability.sh :: bash scripts/gate-traceability.sh | gate-traceability self-test fixtures red/green; view freshness green | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/traceability/README.md, docs/traceability.md | - |
| D231 | ruled-not-built | governance-delivery | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md | - |
| D232 | ruled-not-built | governance-delivery | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md | - |
| D233 | ruled-not-built | governance-delivery | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md | - |
| D234 | ruled-not-built | governance-delivery | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md | - |
| D235 | implemented | governance-delivery | scripts/check.sh, scripts/lib/gate-protocol.sh, scripts/lib/gate-runner.sh, scripts/gate-selftest.sh, scripts/tool-matrix.env, scripts/provision-ci-pixi.sh, .github/workflows/ci.yml, pixi.toml | 68 negative/positive checks :: scripts/gate-selftest.sh :: bash scripts/check.sh --strict | strict local gate green; gate-selftest 68 checks; CI pins/artifacts configured | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, .agents/memorys/status.md | - |
| D236 | ruled-not-built | governance-delivery | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md | - |
| D237 | ruled-not-built | governance-delivery | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md | - |
| D238 | implemented | governance-delivery | docs/security/threat-model.md, scripts/verification-baseline-check.py, scripts/gate-verification-baseline.sh | verification-baseline gate + C0 mutations + hermetic self-test :: scripts/gate-verification-baseline.sh :: bash scripts/gate-verification-baseline.sh | threat model v1 A1-A9/B1-B9/AC-1..6/TM-001..026; verification-baseline self-test 17 checks; hermetic 11 probes; strict gate ok=41 | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/security/threat-model.md, docs/plans/v2-runtime/VERIFICATION.md | - |
| D239 | ruled-not-built | governance-delivery | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md | - |
| D240 | ruled-not-built | governance-delivery | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md | - |
| D241 | ruled-not-built | governance-delivery | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md | - |
| D242 | ruled-not-built | governance-delivery | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/runtime-limits-v1.md, tests/fixtures/input-limits/README.md | - |
| D243 | ruled-not-built | governance-delivery | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md | - |
| D244 | ruled-not-built | governance-delivery | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md | - |
| D245 | ruled-not-built | governance-delivery | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md | - |
| D246 | ruled-not-built | governance-delivery | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md | - |
| D247 | ruled-not-built | governance-delivery | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/plans/v2-runtime/VERIFICATION.md, docs/security/threat-model.md | - |
| D248 | ruled-not-built | governance-delivery | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md | - |
| D249 | ruled-not-built | governance-delivery | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md | - |
| D250 | ruled-not-built | governance-delivery | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md | - |
| D251 | ruled-not-built | governance-delivery | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md | - |
| D252 | ruled-not-built | governance-delivery | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md | - |
| D253 | ruled-not-built | governance-delivery | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md | - |
| D254 | ruled-not-built | governance-delivery | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md, docs/contracts/deployment-config-v1.md, docs/modules/runtime/execution-scheduling-design.md, docs/contracts/project-yaml-v1.md | amends: D93, D103, D135, D146, D147, D152, D172 |
| D255 | deferred | governance-delivery | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md, docs/contracts/deployment-config-v1.md, docs/modules/runtime/execution-scheduling-design.md, docs/contracts/project-yaml-v1.md | unlock: 4c worker-pool lease slice after multi-VM 4a/4b evidence (D255 deferred register) |
| D256 | ruled-not-built | governance-delivery | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md, docs/contracts/deployment-config-v1.md, docs/modules/runtime/execution-scheduling-design.md, docs/contracts/project-yaml-v1.md | - |
| D257 | ruled-not-built | governance-delivery | - | - | - | .agents/memorys/decisions.md, docs/plans/v2-runtime/PLAN.md, docs/architecture.md, docs/contracts/opendiads-bc-v2.md, docs/contracts/deployment-config-v1.md, docs/modules/runtime/execution-scheduling-design.md, docs/contracts/project-yaml-v1.md | - |

## Slice traceability matrix

| Slice | Status | Owner | Reviewer | Deps | Rulings | Impl | Tests | Evidence | Docs | Rollback | Unlock |
|---|---|---|---|---|---|---|---|---|---|---|---|
| slice:E0-1 | ruled-not-built | M | R-G,R-E | - | D227, D248, D251 | - | - | - | docs/plans/v2-runtime/PLAN.md | Revert gate/generator/view edits; docs return to manual snapshot; row back to ruled-not-built | - |
| slice:E0-2 | implemented | M | R-G,R-E | - | D226, D230, D251 | scripts/traceability-check.py, scripts/gate-traceability.sh, docs/traceability/ledger.json, docs/traceability/README.md, docs/traceability.md, tests/gates/fixtures/traceability | ledger validation + C0 fixtures :: scripts/gate-traceability.sh :: bash scripts/gate-traceability.sh | gate-traceability self-test fixtures red/green; strict check includes traceability leg | docs/plans/v2-runtime/PLAN.md, docs/traceability/README.md | Revert ledger/gate/view; no product or git-history impact; row back to owed | - |
| slice:E0-3 | implemented | M | R-G,R-E | - | D233, D235, D247, D238, D249 | scripts/check.sh, scripts/lib/gate-protocol.sh, scripts/lib/gate-runner.sh, scripts/gate-selftest.sh, scripts/tool-matrix.env, scripts/provision-ci-pixi.sh, .github/workflows/ci.yml, pixi.toml, pixi.lock | gate selftest :: scripts/gate-selftest.sh :: bash scripts/check.sh --strict | strict local gate green; gate-selftest 68 checks; commit 9b8912c | docs/plans/v2-runtime/PLAN.md, .agents/memorys/status.md | Revert script/CI/hook to previous passing state; row back to ruled-not-built | - |
| slice:E0-4 | ruled-not-built | M | R-G,R-E | - | D236, D235 | - | - | - | docs/plans/v2-runtime/PLAN.md | Revert generator/target config/hook/generated files together; no runtime impact | - |
| slice:E0-5 | ruled-not-built | M | R-C,R-G,R-E | slice:E0-6 | D237, D229, D235 | - | - | - | docs/plans/v2-runtime/PLAN.md | Revert manifest/gate/procedure/harness docs; restore gitlink pin if tested; row back to owed | - |
| slice:E0-6 | implemented | M | R-C,R-G,R-E | - | D229, D171, D251, D192, D193, D186, D202, D225 | scripts/contract-sync-check.py, scripts/gate-contract-sync.sh, docs/contracts/opendiads-bc-v2.md, tests/gates/fixtures/contract-sync | contract-sync gate + C0 fixtures :: scripts/gate-contract-sync.sh :: bash scripts/gate-contract-sync.sh | contract-sync gate green; 25 C0 fixture checks; phase-1 v2 sections + extension rule; strict gate includes contract-sync leg | docs/plans/v2-runtime/PLAN.md, docs/contracts/opendiads-bc-v2.md | Revert gate/section additions; header not modified until P1-1; row back to owed | - |
| slice:E0-7 | implemented | M | R-S,R-G,R-T,R-E | slice:E0-3 | D238, D242, D247, D235, D246 | docs/security/threat-model.md, docs/plans/v2-runtime/VERIFICATION.md, scripts/run-hermetic.sh, scripts/hermetic-selftest.sh, scripts/run-nightly-heavy.sh, scripts/verification-baseline-check.py, scripts/gate-verification-baseline.sh, .github/workflows/nightly.yml, scripts/tool-matrix.env | verification-baseline C0 mutations + hermetic probes + nightly visible fail :: scripts/gate-verification-baseline.sh :: bash scripts/gate-verification-baseline.sh | threat model TM-001..026/cert deferred; VERIFICATION T0-T5 pinned tools/baseline 70.65% (195/276); hermetic 11 probes; nightly --check-tools visible fail; 17 C0 checks; strict gate ok=41 | docs/plans/v2-runtime/PLAN.md, docs/security/threat-model.md, docs/plans/v2-runtime/VERIFICATION.md | Revert docs/job/tool config; keep existing gate baseline; row back to owed | - |
| slice:E0-8 | ruled-not-built | M | R-G,R-E | slice:E0-2 | D228 | - | - | - | docs/plans/v2-runtime/PLAN.md | Revert files/gate edits; no history rewrite; row back to owed | - |
| slice:E0-9 | ruled-not-built | M | R-S,R-C,R-G,R-E | slice:E0-6 | D239, D191, D204, D206, D228, D238, D229 | - | - | - | docs/plans/v2-runtime/PLAN.md | Revert contract/gate additions; no key material created; row back to owed | - |
| slice:E0-10 | implemented | M | R-S,R-C,R-G,R-E | slice:E0-6 | D242, D229, D238, D247 | docs/contracts/runtime-limits-v1.md, tests/fixtures/input-limits/cases.json, tests/fixtures/input-limits/README.md, scripts/contract-sync-check.py | contract-sync runtime-limits validation + C0 fixtures :: scripts/gate-contract-sync.sh :: bash scripts/gate-contract-sync.sh | runtime-limits contract LIM-001..LIM-039 + 8 error categories; shared corpus 74 cases covering all limits/tags; contract-sync self-test 25 checks; strict gate green | docs/plans/v2-runtime/PLAN.md, docs/contracts/runtime-limits-v1.md, tests/fixtures/input-limits/README.md | Revert contract/fixtures; no runtime impact; row back to owed | - |
| slice:E0-11 | ruled-not-built | M | R-S,R-G,R-E | slice:E0-7 | D241, D238, D242, D247, D229 | - | - | - | docs/plans/v2-runtime/PLAN.md | Revert policy/fixtures; no runtime/log changes; row back to owed | - |
| slice:E0-12 | ruled-not-built | M | R-G,R-E | slice:E0-1 | D248, D227, D243, D230 | - | - | - | docs/plans/v2-runtime/PLAN.md | Revert docs migration/gates; chunk archive preserved in git history; row back to owed | - |
| slice:E0-13 | ruled-not-built | M | R-G,R-E | slice:E0-1 | D243, D227, D228, D230, D235 | - | - | - | docs/plans/v2-runtime/PLAN.md | Restore files from git/archive; manifest/gate revert; no history rewrite; row back to owed | - |
| slice:B0-1 | ruled-not-built | M | R-C,R-T,R-S,R-E,R-G | slice:E0-2, slice:E0-5, slice:E0-6 | D80, D84, D87, D89, D95, D99, D121, D129, D132, D234, D237 | - | - | - | docs/plans/v2-runtime/PLAN.md | Revert commits and restore gitlink pin/vendor/bindings together; header/ABI unchanged; ledger row reverts; no storage migration | - |
| slice:B0-2a | ruled-not-built | M | R-C,R-T,R-S,R-E,R-G | slice:E0-2, slice:E0-5, slice:E0-6 | D234, D242, D202, D224, D237, D247 | - | - | - | docs/plans/v2-runtime/PLAN.md | Per-defect revert commits + restore RTE pin/vendor; no schema/data migration; rerun previous green gate | - |
| slice:B0-2b | ruled-not-built | M | R-C,R-T,R-S,R-E | slice:E0-2, slice:E0-5, slice:E0-6 | D242, D247, D202, D224, D237 | - | - | - | docs/plans/v2-runtime/PLAN.md | Per-defect revert commits; no data migration; rerun previous green gate | - |
| slice:B0-3 | ruled-not-built | M | R-C,R-T,R-S,R-E | slice:E0-2, slice:E0-5, slice:E0-10 | D242, D247, D229 | - | - | - | docs/plans/v2-runtime/PLAN.md | Revert Rust/C helper/contract/fixtures/commit pin together; no runtime state; ledger reverts | - |
| slice:B0-2c | ruled-not-built | M | R-C,R-T,R-S,R-E | slice:E0-2, slice:E0-5, slice:B0-3 | D242, D247, D31, D66, D237 | - | - | - | docs/plans/v2-runtime/PLAN.md | Per-defect revert commits; no user data migration; ledger reverts | - |
| slice:C1-1 | ruled-not-built | M | R-C,R-T,R-E | slice:P1-2, slice:P1-3 | D143, D154, D173, D177, D185, D215, D176, D254, D255 | - | - | - | docs/plans/v2-runtime/PLAN.md | Revert seam commits/tests; no persisted data | - |
| slice:C1-2 | ruled-not-built | M | R-C,R-T,R-E | slice:P1-2, slice:P1-3 | D180, D190, D194, D195, D176, D254, D255 | - | - | - | docs/plans/v2-runtime/PLAN.md | Revert control/counter/event commits/tests; ledger reverts | - |
| slice:C1-3 | ruled-not-built | M | R-C,R-T,R-E | slice:C1-1, slice:C1-2, slice:P1-3 | D213, D198, D176, D221, D254, D255 | - | - | - | docs/plans/v2-runtime/PLAN.md | Revert snapshot slice commits/tests; no state migration | - |
| slice:C1-4 | ruled-not-built | M | R-C,R-T,R-S,R-E | slice:C1-1, slice:C1-2, slice:P1-3 | D178, D182, D214, D217, D143, D254, D255 | - | - | - | docs/plans/v2-runtime/PLAN.md | Revert force slice commits/tests; no state migration | - |
| slice:C1-5 | ruled-not-built | M | R-C,R-T,R-E | slice:C1-1, slice:C1-2, slice:C1-3, slice:C1-4, slice:P1-3 | D153, D174, D216, D225, D254, D255 | - | - | - | docs/plans/v2-runtime/PLAN.md | Revert coordinator/I/O commits/tests; no state migration | - |
| slice:C1-6 | ruled-not-built | M | R-C,R-T,R-S,R-E | slice:P1-1, slice:C1-2 | D141, D153, D155, D193, D169 | - | - | - | docs/plans/v2-runtime/PLAN.md | Revert manifest/table/driver-test commits; no external state | - |
| slice:C1-7 | ruled-not-built | M | R-C,R-T,R-S,R-E | slice:C1-5, slice:C1-6, slice:P1-3 | D148, D179, D210, D220, D153, D254, D255 | - | - | - | docs/plans/v2-runtime/PLAN.md | Revert stop/join commits/tests; no state migration | - |
| slice:C1-8 | ruled-not-built | M | R-C,R-T,R-S,R-E | slice:C1-4, slice:C1-5, slice:C1-7, slice:P1-3 | D169, D189, D197, D221, D234, D254, D255, D256 | - | - | - | docs/plans/v2-runtime/PLAN.md | Revert lifecycle/safe/readback commits/tests; no data migration | - |
| slice:C1-9 | ruled-not-built | M | R-C,R-T,R-E | slice:P1-2, slice:P1-3 | D158, D159, D187, D202, D222, D224, D254, D257 | - | - | - | docs/plans/v2-runtime/PLAN.md | Revert error/numeric slice commits/contract/tests; no persistence | - |
| slice:C1-10 | ruled-not-built | M | R-C,R-T,R-E | slice:P1-1, slice:C1-9, slice:P1-3 | D163, D176, D192, D198, D234, D254, D255, D257 | - | - | - | docs/plans/v2-runtime/PLAN.md | Revert caps slice commits/contract/header/tests; no state migration | - |
| slice:C1-11 | ruled-not-built | M | R-C,R-T,R-E | slice:C1-9 | D160, D161, D162, D175, D181, D182, D183, D184, D202, D224 | - | - | - | docs/plans/v2-runtime/PLAN.md | Revert slice commits/contract/header/vendor/tests; no persistence | - |
| slice:C1-12 | ruled-not-built | M | R-C,R-T,R-E | slice:C1-9 | D164, D188, D176, D184 | - | - | - | docs/plans/v2-runtime/PLAN.md | Revert TLV slice commits/tests; no persistence | - |
| slice:C1-13 | ruled-not-built | M | R-C,R-T,R-S,R-E | slice:C1-1, slice:C1-2, slice:C1-5, slice:P1-3 | D76, D116, D121, D122, D132, D147, D254, D256, D80 | - | - | - | docs/plans/v2-runtime/PLAN.md | Revert task/scheduler slice commits/tests; no persisted state | - |
| slice:C1-14 | ruled-not-built | M | R-C,R-T,R-S,R-E | slice:C1-13, slice:C1-2, slice:C1-5, slice:P1-3 | D176, D194, D195, D218, D216, D221, D254, D255 | - | - | - | docs/plans/v2-runtime/PLAN.md | Revert task-state slice commits/contract/header/tests; no state migration | - |
| slice:C1-15 | ruled-not-built | M | R-C,R-T,R-S,R-E | slice:C1-13, slice:C1-14, slice:C1-8, slice:P1-3 | D93, D103, D135, D146, D147, D152, D172, D254, D256, D196, D203, D245 | - | - | - | docs/plans/v2-runtime/PLAN.md | Revert port/tests; no persisted data | - |
| slice:C1-16 | ruled-not-built | M | R-C,R-T,R-S,R-E | slice:C1-15, slice:P1-3 | D135, D146, D172, D254, D255, D143, D173, D215, D148, D179, D210 | - | - | - | docs/plans/v2-runtime/PLAN.md | Revert port/tests; no state migration | - |
| slice:C1-17 | ruled-not-built | M | R-C,R-T,R-S,R-E | slice:C1-13, slice:C1-15, slice:C1-14, slice:P1-3 | D254, D255, D193, D140, D154, D213, D196, D203, D94, D210, D240, D242, D257 | - | - | - | docs/plans/v2-runtime/PLAN.md | Revert slice commits/tests; no state migration | - |
| slice:C1-18 | ruled-not-built | M | R-C,R-T,R-S,R-E | slice:C1-13, slice:C1-15, slice:C1-17, slice:P1-3 | D82, D77, D78, D79, D144, D149, D151, D166, D213, D254 | - | - | - | docs/plans/v2-runtime/PLAN.md | Revert slice commits/tests; hardware recovery if target used | - |
| slice:C1-19 | ruled-not-built | M | R-C,R-T,R-S,R-E | slice:C1-13, slice:C1-14, slice:C1-8, slice:P1-3 | D103, D135, D146, D147, D152, D172, D148, D179, D254, D256, D245 | - | - | - | docs/plans/v2-runtime/PLAN.md | Revert port/tests; no state migration | - |
| slice:D1-1 | ruled-not-built | M | R-S,R-C,R-E | slice:C1-7, slice:C1-8, slice:E0-7, slice:P1-3 | D211, D245, D240, D238, D247, D254, D255, D256 | - | - | - | docs/plans/v2-runtime/PLAN.md | Revert slice commits/mock harness/config; no production hardware state; ledger reverts; production claim remains blocked until G3-2 | - |
| slice:D2-1 | ruled-not-built | M | R-S,R-C,R-E | slice:E0-9, slice:P1-1, slice:C1-8, slice:D1-1, slice:P1-3 | D167, D204, D205, D212, D239, D228, D254, D257 | - | - | - | docs/plans/v2-runtime/PLAN.md | Revert manifest/boot/test commits; do not advance production floor during tests; test keys only; ledger reverts | - |
| slice:D2-2 | ruled-not-built | M | R-S,R-C,R-E | slice:E0-9, slice:P1-1 | D191, D239, D238, D241, D242, D247 | - | - | - | docs/plans/v2-runtime/PLAN.md | Revert commits/config/schema; rotate test-only keys; no production secret material; ledger reverts | - |
| slice:D2-3 | ruled-not-built | M | R-S,R-C,R-E | slice:D2-2, slice:C1-2 | D191, D206, D207, D225, D239, D241, D240 | - | - | - | docs/plans/v2-runtime/PLAN.md | Revert audit channel/config/tests; no production audit deletion; ledger reverts | - |
| slice:D2-4 | ruled-not-built | M | R-S,R-C,R-E | slice:D2-2, slice:D2-3, slice:C1-7, slice:P1-3 | D191, D207, D210, D240, D148, D179, D245, D254, D255 | - | - | - | docs/plans/v2-runtime/PLAN.md | Revert policy/gateway/tests; no production state change; ledger reverts | - |
| slice:D2-5 | ruled-not-built | M | R-S,R-C,R-E | slice:E0-9, slice:D2-2 | D239, D204, D228, D238, D247, D252 | - | - | - | docs/plans/v2-runtime/PLAN.md | Revert backend/config/tests; destroy/rotate test keys; no production key material retained; ledger reverts | - |
| slice:D2-6 | ruled-not-built | M | R-S,R-C,R-T,R-E | slice:C1-3, slice:C1-4, slice:C1-5, slice:C1-7, slice:C1-8, slice:D1-1, slice:D2-1, slice:D2-2, slice:D2-3, slice:D2-4, slice:P1-3 | D165, D199, D208, D209, D221, D245, D254, D255, D257 | - | - | - | docs/plans/v2-runtime/PLAN.md | Revert prepare slice commits; rollback staged test images only; production floor untouched; ledger reverts | - |
| slice:D2-7 | ruled-not-built | M | R-S,R-C,R-T,R-E | slice:D2-6, slice:D2-3, slice:D2-4, slice:D1-1, slice:P1-3 | D199, D206, D207, D208, D209, D210, D216, D221, D245, D254, D255, D257 | - | - | - | docs/plans/v2-runtime/PLAN.md | Revert commit slice commits; restore test images; no production floor advance; ledger reverts | - |
| slice:D2-8 | ruled-not-built | M | R-S,R-C,R-E | slice:E0-11, slice:D2-2 | D241, D238, D239, D242, D247 | - | - | - | docs/plans/v2-runtime/PLAN.md | Revert privacy/endpoint commits/config; no audit/log deletion in production; rotate test keys; ledger reverts | - |
| slice:F1-1 | ruled-not-built | M | R-C,R-T,R-S,R-E | slice:C1-3, slice:C1-4, slice:C1-5, slice:D2-3, slice:D2-8 | D186, D207, D225, D241, D176, D218, D221 | - | - | - | docs/plans/v2-runtime/PLAN.md | Revert ring/observability slice commits/contract/tests; no external log deletion; ledger reverts | - |
| slice:F1-2 | ruled-not-built | M | R-C,R-T,R-S,R-E | slice:C1-13, slice:C1-14, slice:D2-2, slice:D2-3, slice:D2-4, slice:D2-8, slice:P1-3 | D191, D198, D207, D214, D219, D224, D201, D202, D240, D241, D254, D255 | - | - | - | docs/plans/v2-runtime/PLAN.md | Revert debug slice commits/API/tests; no state migration; ledger reverts | - |
| slice:F1-3 | ruled-not-built | M | R-C,R-T,R-S,R-E | slice:P1-2, slice:B0-2c, slice:B0-3, slice:F1-1, slice:P1-3 | D242, D250, D31, D66, D247, D241, D257, D254 | - | - | - | docs/plans/v2-runtime/PLAN.md | Revert CLI slice commits/fixtures/CI examples; no user data migration; ledger reverts | - |
| slice:G1-1 | ruled-not-built | M | R-C,R-T,R-S,R-E | slice:C1-10, slice:C1-11, slice:C1-13, slice:C1-19, slice:P1-3 | D106, D114, D176, D192, D196, D203, D223, D245, D256, D254 | - | - | - | docs/plans/v2-runtime/PLAN.md | Revert slice commits/contract/header/tests; no state migration; ledger reverts | - |
| slice:G1-2 | ruled-not-built | M | R-C,R-T,R-E | slice:C1-9, slice:C1-11, slice:C1-12 | D156, D157, D158, D159, D160, D161, D162, D163, D164, D181, D182, D183, D184, D185, D186, D187, D188, D175, D201, D202, D222, D224 | - | - | - | docs/plans/v2-runtime/PLAN.md | Revert slice commits/contract/header/vendor/bindings/tests; no persistence; ledger reverts | - |
| slice:G2-1 | ruled-not-built | M | R-C,R-T,R-E | slice:P1-2, slice:G1-2 | D42, D105, D244, D229, D247 | - | - | - | docs/plans/v2-runtime/PLAN.md | Revert profile/compiler/test commits; no data migration; ledger reverts | - |
| slice:G2-2 | ruled-not-built | M | R-C,R-T,R-S,R-E | slice:C1-6, slice:D2-2, slice:D2-8 | D43, D44, D193, D244, D239, D241, D247 | - | - | - | docs/plans/v2-runtime/PLAN.md | Revert framework commits/contract/tests; no external service state; ledger reverts | - |
| slice:G2-3a | ruled-not-built | M | R-C,R-T,R-S,R-E | slice:G2-2 | D43, D193, D244, D239, D241, D247 | - | - | - | docs/plans/v2-runtime/PLAN.md | Revert profile commits/tests; no external state; ledger reverts | - |
| slice:G2-3b | ruled-not-built | M | R-C,R-T,R-S,R-E | slice:G2-2 | D244, D239, D241, D247, D43 | - | - | - | docs/plans/v2-runtime/PLAN.md | Revert profile commits/tests; no external state; ledger reverts | - |
| slice:G2-3c | ruled-not-built | M | R-C,R-T,R-S,R-E | slice:G2-2 | D244, D193, D239, D241, D247 | - | - | - | docs/plans/v2-runtime/PLAN.md | Revert profile commits/tests; no external state; ledger reverts | - |
| slice:G2-4 | ruled-not-built | M | R-C,R-T,R-E | slice:G2-1, slice:G2-2, slice:C1-2 | D21, D25, D223, D244, D247 | - | - | - | docs/plans/v2-runtime/PLAN.md | Revert slice commits/profile/tests; ledger reverts/deferred | - |
| slice:G3-1 | ruled-not-built | M | R-C,R-T,R-S,R-E | slice:P1-2, slice:C1-13, slice:D1-1, slice:P1-3 | D128, D170, D203, D232, D233, D246, D247, D254, D255, D256, D257 | - | - | - | docs/plans/v2-runtime/PLAN.md | Revert gate/profile/target scripts; no hardware state retention; ledger reverts | - |
| slice:G3-2 | ruled-not-built | M | R-S,R-T,R-E | slice:G3-1, slice:D1-1, slice:D2-5, slice:P1-3 | D167, D211, D239, D245, D246, D247, D238, D254, D255, D256 | - | - | - | docs/plans/v2-runtime/PLAN.md | Revert target configs/slice commits; hardware recovery procedure; ledger reverts/deferred | - |
| slice:G3-3 | ruled-not-built | M | R-T,R-S,R-E | slice:E0-7, slice:G3-1, slice:P1-3 | D246, D247, D233, D245, D254, D255, D256 | - | - | - | docs/plans/v2-runtime/PLAN.md | Revert job config/scripts; no product code change; ledger reverts | - |
| slice:R1-1 | ruled-not-built | M | R-G,R-E | slice:G3-1, slice:R1-5 | D231, D243, D230, D248 | - | - | - | docs/plans/v2-runtime/PLAN.md | Restore archive/cleanup commits; no history rewrite; ledger reverts | - |
| slice:R1-2 | ruled-not-built | M | R-G,R-E | - | D249, D228, D46, D237, D248 | - | - | - | docs/plans/v2-runtime/PLAN.md | Revert files/workflow/policy commits; no published artifact; ledger reverts | - |
| slice:R1-3 | ruled-not-built | M | R-G,R-E | slice:E0-1, slice:E0-12, slice:F1-3, slice:P1-2 | D250, D227, D248, D242, D243, D249 | - | - | - | docs/plans/v2-runtime/PLAN.md | Revert docs/examples/index commits; no product behavior change; ledger reverts | - |
| slice:R1-4 | ruled-not-built | M | R-S,R-G,R-E | slice:E0-3, slice:E0-4, slice:E0-7, slice:E0-8, slice:D2-5 | D228, D239, D249, D235, D237, D252 | - | - | - | docs/plans/v2-runtime/PLAN.md | Revert workflow/scripts/config; revoke/rotate test-only keys; ledger reverts | - |
| slice:R1-5 | ruled-not-built | M | R-G,R-S,R-E | slice:R1-1, slice:R1-2, slice:R1-3, slice:R1-4, slice:G3-1, slice:G3-2, slice:G3-3 | D249, D61, D228, D227, D231, D250, D246, D247, D238, D253 | - | - | - | docs/plans/v2-runtime/PLAN.md | Revert dry-run artifacts/approval record; no published artifact; ledger reverts | - |
| slice:R1-6 | ruled-not-built | M | R-G,R-S,R-E | slice:R1-5 | D249, D61, D228, D239, D231, D252, D253 | - | - | - | docs/plans/v2-runtime/PLAN.md | Protected release rollback procedure; never silently delete immutable releases; ledger updated with outcome | - |
| slice:R1-7 | ruled-not-built | M | R-G,R-S,R-E | - | D253, D249, D235, D247, D245, D252, D227, D250 | - | - | - | docs/plans/v2-runtime/PLAN.md | Withdraw/delete preview artifacts/tags per preview rollback; no production keys retained; ledger updated with preview outcome/limits | - |
| slice:P1-1 | ruled-not-built | M | R-C,R-G,R-E | slice:E0-2, slice:E0-5, slice:E0-6, slice:E0-7 | D254, D255, D256, D257, D171, D157, D176, D198, D200, D202, D190, D192, D193, D186, D225, D143, D170, D230 | - | - | - | docs/plans/v2-runtime/PLAN.md | revert header/vendor/bindings/tests/contract section together; gitlink pin restored; | - |
| slice:P1-2 | ruled-not-built | M | R-C,R-T,R-E | slice:P1-1, slice:E0-2, slice:E0-6, slice:E0-7, slice:B0-2a, slice:B0-3 | D254, D255, D256, D257, D192, D193, D232, D186, D225, D230, D201, D202, D234, D221, D94, D119, D210 | - | - | - | docs/plans/v2-runtime/PLAN.md | revert W1 commits (encoder/st/loader/wrapper/sim/cli/fixtures/contract section) | - |
| slice:P1-3 | implemented | M | R-C,R-G,R-E | slice:E0-2, slice:E0-3, slice:E0-6, slice:E0-7, slice:E0-10 | D254, D255, D256, D257, D204, D171, D230, D231 | docs/contracts/opendiads-bc-v2.md, docs/contracts/deployment-config-v1.md, docs/contracts/project-yaml-v1.md, docs/architecture.md, docs/plans/v2-runtime/PLAN.md, scripts/scheduling-contract-check.py, scripts/gate-scheduling-contract.sh, tests/gates/fixtures/scheduling-contract/cases.json | scheduling-contract N0/M0 consistency + 16 C0 mutations :: scripts/gate-scheduling-contract.sh :: bash scripts/gate-scheduling-contract.sh | N0/M0 anchors/error 0xD0-0xD9/10-concern profile matrix/schema owner/forbidden claims enforced; scheduling-contract self-test 17 checks; strict gate ok=42 | docs/plans/v2-runtime/PLAN.md, docs/contracts/opendiads-bc-v2.md, docs/contracts/deployment-config-v1.md, docs/contracts/project-yaml-v1.md, docs/architecture.md | revert contract/plan/architecture/doc edits to previous revision; ledger row | - |
