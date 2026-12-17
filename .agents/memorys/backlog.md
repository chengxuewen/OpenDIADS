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

| # | Item | Action | Phase | Status |
|---|---|---|---|
| E | RTE repo track | MISRA/GJB licensing probe (R8); C89 skeleton | deferred until P0-0 wiring flips it active (statuses flip at S-1) | P0* |
| F | R-11 feasibility page | cppcheck + gcov negative-result record | owed when the RTE submodule lands (rte-phase1 T13) | P0* |
| G | present-state / vision pages | F-3 split: present page carries only gated claims | owed when present-state content exists (P1 exit) | P1* |
| H | v2 issue register | ARI sub-op policy segments (0x10/0x20, D26); fault-injection golden cases (R5); barrier family into core (M2 deferred); v2/v3 one-ticket-or-two (D20 stated option); FB ecosystem as the peripheral language face (COM/CNT/PWM/FILE FB families — V6: state in slots, service in host, core untouched); motion FB family (D42: gcode frontend -> motion service calls, axis slots + host interpolator); external-function FB family (D43: host-registered function table, language engines as personas, slow-ring only); fusion integration faces (D44: deployment.yaml schema, zenoh diagnostic topic aggregation, media-plane integration with MediaServo/WebRTC -- P3 class) | fires after the P2 contract-alignment exit | P2+ |
| I | RETAIN variables | power-fail persistent variables — zero-core-change option exists (host-persisted signal slots); domain question for the ST compiler | when a real project needs it | P3+ |
| J | I/O binding dehydrator | toolchain verb turning a yaml binding into const-array C source (bridges the V5 representation split: bare-metal const vs edge yaml vs simulator UI) | with the P1-exit toolchain build/run verb design (the D52 CLI crate batch) | P1-exit verb design |
| K | Log container selection | RESOLVED (D50): own format (.odiag ring dump) is the truth, MCAP is export interchange (analysis face self-built React+uPlot; PlotJuggler/Foxglove Desktop optional externals; fork of the last open Foxglove = reference corpus + per-leaf extraction only, never whole-base) | P2 analysis batch | P2 |
| L | platform.yaml schema | the custom-PLC architecture/resource face (cpu tier, memory, watchdog budget, signal count -- profile-shaped, D31 project.yaml's sibling) + the D41 feature-tier face (library link list vm/sched/hal/cnc/amw/map/fb + FB-service registry declaration); consumers: Renode repl generation, sim resource limiting, CMake preset/link list, deploy artifacts; D49: the physical/visual sim carrier is the VisiaEngine family route (Rust+wgpu dual-end) -- kinematics parameters ride this yaml; glTF model library is data | with the P2 simulator work (Renode backend + process models) | P2+ |
| M | Template library + form editor | out-of-box config templates (STM32-PLC/Linux-edge/simulator-default tiers) + the Studio schema-generated form editor writing the same yaml (D40 projection: single source, UI never a second truth) + the LD/FBD/SFC React Flow editor stack (V31: framework + AI-built domain layer; GLSP vs React Flow re-ruled at P3 integration) | P2/P3 Studio batches | P2 |
| N | SDK examples + version matrix | the D46 landing batch: C/Python/JS SDK examples against the RTE library (the main repo's first C consumer -- the polyglot assembly layer lands with them, V25/V26) + the version-alignment details (bc.h contract x crate semver x image magic) | P2 release batch | P2 |
| O | Mechanism acceptance commands | ring test (D35), breakpoint golden (D36), force+audit host test (D37), bindgen idempotence (D38), error-enum grep (D47) -- each with its implementation batch | S-1/P2 impl |
| P | PolyOrch as the family toolchain abstraction | RULED DEFERRED (V41=C): PolyOrch already supplies pixi / conan / vcpkg / cmake-rust helpers (0.9.2, `LANGUAGES NONE` pure CMake surface) and ModuKit / VisiaEngine / MediaServo already embed it via `*_ensure_polyorch` sentinel shims (first-wins, lowest-tested-SHA + COMMAND probes, no semver until 1.0). This repo does NOT join yet: it has no CMake top level (PolyOrch's entire surface is CMake functions), its toolchain need is narrow enough for one `pixi.toml`, and every supplier polish round costs all consumers a re-pin + re-verify. Trigger to reopen: the first time this repo needs a CMake top level (the P1 FFI consumption face) OR first real vcpkg/conan need. Until then a PolyOrch spike would have to prove a gain over the single manifest before any migration |
| Q | DAP transport + entry point | The adapter is a library with no transport and no binary: add message transport over standard input/output, an entry point that starts it, and one launch configuration for an editor; then connect a real editor once and record the result. Owed when the Studio debug face starts (D48 places it in P2). Until then the adapter has passed its tests and has never faced an editor (D70) | P2 (Studio) | open |

| R | V1 prototype cleanup trigger (D231) | At first v2 end-to-end mainline gate green (D171 alignment + v2 runtime/host/toolchain with v2 image in simulator and steel/target) or immediately before the first public release tag, whichever comes first: surface a cleanup prompt to remove/archive v1 contract/header/code/tests/D200 legacy references and update docs/ledger/plan/status; cleanup itself after explicit confirmation; automatic gate wiring owed | v2 mainline / pre-release trigger | open (D231) |
