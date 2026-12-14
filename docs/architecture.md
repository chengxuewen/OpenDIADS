# OpenDIADS — Architecture

> Status: living. The five-layer split is ruled; implementations land phase by phase.

## Overview

OpenDIADS is an open-source distributed industrial automation development system:
*one program, simulator and steel.*

Two repositories, one contract between them:

```
OpenDIADS (this repo, Rust)            OpenDIADS-RTE (separate repo, C89)
  L1 toolchain: 6 IEC 61131-3           L3 runtime core: register VM
     5 IEC compilers + G-code + DAP             cycle/event scheduler, HAL, AMW
  L5 host extensions: modbus,           L4a/L4b: Linux/edge + MCU/RTOS
     hart, zenoh, agent                  include/opendiads_bc.h  <-- the hub (L2)
                    \                       /
                     generation -> bytecode -> execution
```

**The hub is the bytecode contract**, not either side. The Rust toolchain emits bytes; the
C89 runtime executes them. Once frozen, the two sides evolve independently.

## Ruled shape

| Decision | Effect |
|---|---|
| Rust toolchain in this repo, C89 core in `OpenDIADS-RTE` | two build systems, two gate sets, priced in |
| C89 first (F-1) | the contract is defined before an implementation can define it |
| No reference code ported in (F-2) | the reference projects are read-only; cross-checks run against them in place |
| C89 runtime has no file-scope mutable state (T-2) | multiple VM instances per process; all state via `odi_vm_ctx *` |
| Rust binds the header, never mirrors it (T-1/T-2) | `opendiads-bytecode` constants -> `opendiads-rte-sys` generated FFI -> `opendiads-rte` wrapper |
| `project.yaml` single file + `includes` (F-4) | one project entry point, no invented format |
| Cross-platform runtime: freestanding core + compile-time shim + host personas (D24) | same VM on five platforms |
| The core interprets bytecode; it does not generate native code (D104) | one image on every platform, a faulty program is bounded by construction, timing is bounded per instruction; fitness for a target is unmeasured (unlock: the first `task.c` measurement run). The bound covers interpreted code only (D106) |
| Two levels: interpreted user code, and a native environment level (D106) | native code reaches a program only as a function block linked at build time, used like a timer; a block may have an interpreted and a native implementation behind one interface, so a program does not change when a block moves either way. A native block is trusted code: a fault in it can reach any memory |
| IEC 61131-3 alignment follows what the user can see (D105) | languages, configuration hierarchy, cyclic tasks, monitor and force face; not the execution model, scheduling or partitioning. No conformance claim. Event-triggered tasks are ruled (D107) and unbuilt; the I/O image is unbuilt (unlock: the first port that drives real hardware) |

## Platform matrix (D24)

The runtime spans five platform forms with **one** freestanding C89 core:

```
core    src/vm.c sched.c hal.c      strict freestanding C89, zero OS calls, zero malloc
        src/task.c ring.c           task scheduler (D76) and the diagnostic ring (D35);
                                     opt-in by linking, zero cost when absent
shim    ports/<plat>/plat.c          compile-time-selected; D24 requires four functions
                                     (init, clock, signal array, signal count) plus the
                                     optional protection pair of D78
        ports/arm-cm/none/gnu/       bare-metal: architecture / kernel / compiler (D75)
        ports/{linux,win32,macos}/   OS-backed: one level, the OS decides the rest (D75)
header  include/opendiads_plat.h      what a platform supplies
        include/opendiads_host.h      what a host supplies (bare-metal main, Linux main)
persona = a host program linking the core:
        desktop simulator (Rust host, FFI; N virtual PLCs via D23) | Windows / macOS / Linux
        edge management plane (Rust L5 extensions)                  | Linux
        bare-metal main loop (no management plane, D17)             | MCU / FreeRTOS

Simulator stack (D39, three tiers): (1) the P1 main face is the native host persona --
`opendiads-sim` runs the same C89 core natively on Linux/macOS/Windows (the golden harness
is its early form); (2) P2+ steel-tier CI: Renode as an `opendiads-sim` backend -- the
ports/<plat> shim builds (bare-metal arm-cm/none/gnu, FreeRTOS, and full Linux boots -- Renode
boots Linux verified) run under Renode with no hardware, automating the R-5 cross-target goldens;
QEMU stays out of the mainline (no foreign firmware to boot, Cortex-M board list short,
peripherals weak where Renode is strong); (3) P2+ process models: host-side signal-level
plant models injected between passes (V5/V6 value-plane consumers).
Feature tiering (D41): tiers are a linking decision plus a service-registry decision --
library level (the low tier links vm+sched+hal; high tiers add cnc/amw/map/fb per the
whitepaper 4.1 split), protocol level (CAN/PROFINET/Ethernet are L5 personas -- not
linked = not present), and FB-service level (the V6 service plane is a registry the
persona declares; referencing an unregistered service is a load error, the D33 shape).
The tier is declared in platform.yaml and generates the CMake link list (the D40
single-source discipline applied to tiers). No #ifdef in the core (the Marlin lesson),
no runtime dynamic loading (MCU reality + no-heap rule).

CNC G-code (D42): the sixth frontend (opendiads-gcode) compiles into the same pipeline --
bytecode + motion-FB service calls (CALL/RET reserved, D30). The motion library
(libopendiads_rte_cnc.a) is the V6 service plane's motion family: axis positions and
in-flight flags in signal slots, the interpolator/axis group in the host backend
(hard-RT host thread, outside the VM pass cadence). No interpreter ever enters the RTE
(grbl is a single-purpose shape; "one program" forbids a second VM).
Multi-language bridge (D43): external-function FB family (v2, CALL targets into a
host-registered function table) -- Python/JS/Lua/C# engines are interchangeable
personas behind the same protocol; UE-blueprint graph logic = the 61499 FB network
editor; ROS-like distribution = amw-zenoh signal bridge; AI vision = host process
writing detection results into signal slots. Slow-ring/event-ring calls only -- never
inside the hard-RT pass.

Fusion integration (D44, remote-cockpit class): two planes, no second orchestrator --
in-application the 61499 FB network (the node graph is native), cross-machine the
amw-zenoh signal bridge; control signals (i32 slots + FB events) ride the bridge,
bulk media rides the media plane (WebRTC / MediaServo). Engines are the D43
registered-function personas; packaging is crates/processes (no OSGi container).
Diagnostics stay per-node local (the D35 ring discipline) with a zenoh diagnostic
topic as the aggregation face (the dora logs-topic concept, borrowed -- the dependency
is not imported). The deployment is declared in deployment.yaml -- the third yaml
family member (project/platform/deployment). Physical e-stop is hard-wired, never
through any bus; the soft e-stop rides the bridge as the highest-priority topic (D22).

Plugin hosting (D45): three layers. The RT face is plugin-free (D41/D43 stand);
the bridge protocol is the D43 registered-function table and never changes (any host
sits behind it -- a future container replaces the host without touching the protocol);
the host layer is scene-dependent: crate-direct for simple scenes (mlua/napi/ctypes as
direct dependencies, no container), ModuKit as an optional host persona for
cockpit-class scenes (multi-process isolation, polyglot bindings, script sandbox, UI
composition, WebRTC -- imported at P3-class scene inception via the family-submodule
discipline). The mainline never links ModuKit; the family project's health never gates
the product line.

Polyglot assembly (V25/V26, 2026-12-10): the main repo's eventual multi-language shape
follows the family-validated ModuKit three-layer pattern -- pixi for the environment
(compilers/node/python via conda-forge), cargo for the Rust face (rust-analyzer +
CodeLLDB is the IDE contract), and a CMake assembly layer for the C/C++ consumers
(bindings/examples/test-bundles; ctest bridge + IDE grouping, the ModuKit shape). The
timing is consumption-driven: the layer lands with the main repo's first real C consumer
(the SDK examples, D46) -- never as an empty shell today (no C sources exist to
assemble). PolyOrch as the embedded build engine is evaluated THEN (family gitlink
discipline, mainline health not keyed to family); the thin-handwritten-CMake first
(iceoryx2 cmake-modules precedent) is the default. The RTE repo keeps its standalone
CMake (whitepaper 8.2: the two tracks are never forced together).

SDK face (D46): dual-surface delivery. The C surface is the RTE repo as a CMake library
(three native consumption modes -- find_package and friends); the Rust surface is the
crate family on crates.io (semver; the R9 name allocation (D1 Addendum C)). VS Code/Theia extensions
speak DAP/LSP standards -- VS Code's native debug protocol is DAP, so SDK users connect
to the RTE debugger with zero extra protocol. Joint debugging: one deployment.yaml
declares N nodes + bridge topology + per-node DAP endpoints; runtime-client issues
deploy/pause/resume/force. Multi-language: one thin binding layer per language (zenoh's
delivery shape). The version-alignment discipline: bc.h contract version x crate semver
x image magic align (details with the P2 release batch; law now).

Process-simulation depth (D49): three tiers, each with its own tool. Signal tier (P2,
D39 tier-3): host-side transfer models into the signal array -- the 80% engineering
case. Motion tier (P3): the D42 interpolator's simulacrum twin (motor/screw/cylinder
dynamics, multi-axis). Physical/visual tier (P3+, on demand): the DEFAULT carrier is the
VisiaEngine family route (Rust+wgpu dual-end -- desktop native + browser wasm, family
discipline R10 gitlink, mainline never keyed to family health); the preset model library
(motors/screws/cylinders/gantries/arms/conveyors) is DATA not engine -- glTF assets +
parameterized kinematics bound to signal slots (yaml, D40). Three.js is the browser-light
fallback if the wasm tier proves heavy (single stack default; a second 3D stack is a
re-ruling). Gazebo is an optional external for deep robotics simulation via the same
signal bridge -- never in the default dependency tree. The full production-site scene =
all three tiers under one deployment.yaml.

Simulator persona (D24, ruled M4 = C): the simulator IS the same C89 core in a Rust host
process — never its own engine. Its early-P1 form is the golden harness (the .hex/.in ->
.expected CLI run IS a first simulation); its P1-exit form is the `opendiads-sim` host
crates: N virtual PLCs (D23 register-pointer), virtual I/O = signal array mapped to UI
controls (panel SignalBridge pattern as reference), observation UI deferred to P2. Fidelity
is proven, not claimed: cross-target goldens (R-5) make simulator-vs-steel equivalence
a testable property, closing the roadmap risk "if the simulator ever gets its own engine,
the tagline becomes marketing".
```

The port is an include shim, never a core fork (the QP/C lesson, qpc.md section 4).

## 61499 execution model (D25)

ECC is a compile target, not a core mechanism. The compiler lowers each FB's ECC into the
plain instruction stream (transitions = CMP/JZ/JMP; action bodies = sequential code;
instance state = signal slots, the D18 precedent). The host scheduler routes events per
the D21 connection tables: an event becomes "enter at the target state's entry label, run
one pass to HALT" (M3 single-pass shape). The C89 core never grows ECC machinery; the
MCU tier runs the same stream with a minimal bare-metal router — routing is execution, not
a management plane, so D17 holds.
Equivalence across the matrix is proven by cross-target goldens (R-5): the same `.hex`
must produce identical output on every tier. "One program. Simulator and steel." is this
mechanism, not a slogan: the simulator persona and the steel persona run the same VM code.

## Scheduling model

Two schedulers, one per side of the line. The **core** scheduler (D76-D90, C, `src/task.c`)
decides which program runs next inside one controller; the **host** event tier (D22, L5)
decides which controller-level event runs next.

### Core task scheduler (D76-D90)

Ruled, not yet built: `src/task.c` does not exist yet. `src/sched.c` stays what it is -- how
one program runs one pass (D32 boundary, D80 bound).

| Question | Ruling |
|---|---|
| Where it lives | `src/task.c`, core, beside `sched.c`; never a port (D76) |
| Cores | one core implemented; every task's core number is 0 and the loader rejects any other (D82). Per-core scheduler with no shared state is the model (D77), unbuilt |
| What it counts | ticks, never a clock (D83). A call is one tick; a period is a whole number of ticks; the host paces ticks against `plat_now_us()` |
| Input consistency | the host copies the 256-slot array into a read-only snapshot at tick start; a pass reads the snapshot and writes the live array, so one pass sees one consistent input set (D93). Outputs reach the next tick, never a concurrent pass |
| Priority | derived from the period by default (shorter period, higher priority); a declared number overrides it; **0 is highest**, range 0-48, out of range rejected (D92). An override forfeits the rate-monotonic bound, and the loader warns |
| Preemption | at a **step boundary**: each task counts instructions; at the caller's quantum the scheduler switches ctx if a higher-priority task is ready (D93). Switching is choosing another `odi_vm_ctx`, so no assembly and no stack switch |
| Event order on one step | fault, then breakpoint or pause, then preemption (D93 addendum 2): a pause is observable to a human, a preemption is not, so the visible stop wins and the preemption defers one quantum |
| Release while still in pass | skipped, never queued and never abandoned; counted, first pass exempt (D84) |
| One task faults | the controller stops on that tick, the faulted task and its error code are recorded, every signal goes to zero (D94, superseding D85 1-3). Faults are never isolated to one task |
| What stops | a controller stop zeroes every signal through the existing fill function (D86). Zero is a **defined** value, not a proven safe one: whether it is safe belongs to the machine, and a per-signal safe value has no declaration site yet (D100) |
| Load | zeroes every signal through `odi_hal_signal_init`, so one image starts identically everywhere (D87) |
| First pass | no mechanism; a program marks its own first pass with a signal that starts at 0 (D88) |
| Breakpoint | pauses the task that hit it; every other task and the tick continue (D89). Its skipped releases go to a **separate** counter, never the overrun count, and only a resume clears `pause` (D95). A pause between two output writes leaves a **partial frame** that every other task reads next tick (D100) |
| Runaway pass | bounded by an instruction count supplied by the caller; exceeding it sets `ODI_BC_ERR_WATCHDOG` and halts (D80, amending D27's time budget for this purpose) |
| Shared signal | one writing core by default, rejected at load otherwise; protection, if ever needed, comes from an optional port pair -- the core holds no lock (D78) |

Not ruled, therefore not drawn: the quantum N (needs measurement), whether the snapshot is per
tick or per dispatch, and how a "stuck" task is told from a merely slow one. Priority direction is
settled by D92 (0 is highest); fault escalation is settled by D94 (there is none -- a fault stops
the controller). Tie-break among equal priorities is NOT open: D22's
`(priority, insertion order)` total order already answers it. What a task sees of another task's
writes is no longer open either: a pass is atomic again (D91), so a task sees a consistent array.

### Host event tier (D22)

One programming model (all events; a cyclic task is a function block subscribed to a timer
event), two execution tiers:

| Tier | Model | Real-time |
|---|---|---|
| Hard real-time | dedicated thread, PREEMPT_RT | bounded jitter, never the event scheduler |
| Event | priority queue: alarms, state machines, 61499 chains — ordered by (priority, insertion order), a total order (D22) | best effort |

## Documents

This file is the single entry point of the `docs/` tree.

| What | Where |
|---|---|
| Product positioning, scenarios, phasing | [`plans/product-roadmap/PLAN.md`](plans/product-roadmap/PLAN.md) |
| Bytecode contract (frozen surface) | [`contracts/opendiads-bc.md`](contracts/opendiads-bc.md) |
| RTE Phase-1 execution plan | [`plans/rte-phase1/PLAN.md`](plans/rte-phase1/PLAN.md) |
| Agent governance layer | [`plans/agent-governance-port/PLAN.md`](plans/agent-governance-port/PLAN.md) |
| Plant simulation and steel-target plan | [`plans/sim-plant-steel/PLAN.md`](plans/sim-plant-steel/PLAN.md) |
| Module design docs (full index) | [`modules/README.md`](modules/README.md) |
| Reference corpus + source analysis | [`reference/README.md`](reference/README.md) |
| Plans index | [`plans/README.md`](plans/README.md) |
| Outward-facing authority | `.refinfo/OpenDIADS-whitepaper.md` (read-only) |

## Modules

`docs/modules/` mirrors the reference module tree one-to-one: 41 translated design docs across
8 domains, plus our own `bc/` and `deploy/` layers. Per-layer rulings live in each
directory's `README.md`; the full index is [`modules/README.md`](modules/README.md).

| Layer | Directory | Reference domain(s) | Status |
|---|---|---|---|
| L1 | [`modules/compiler/`](modules/compiler/README.md) | `compiler/` (2) | ported; rulings |
| L2 | [`modules/bc/`](modules/bc/README.md) | none (our hub) | 3 design docs |
| L3/L4 | [`modules/runtime/`](modules/runtime/README.md) | `runtime/` (8) | ported + 3 design docs (dir carries L3 design + L4 reference ports) |
| L3 | [`modules/hal/`](modules/hal/README.md) | `hal/` (19) | ported |
| L4 | [`modules/deploy/`](modules/deploy/README.md) | none | rulings |
| L5 | [`modules/host/`](modules/host/README.md) | none | rulings |
| L5 | [`modules/agent/`](modules/agent/README.md) | `agent/` (1) | ported |
| L5 | [`modules/hub/`](modules/hub/README.md) | `hub/` (1) | ported; P3 |
| P3 | [`modules/cnc/`](modules/cnc/README.md) | `cnc/` (5) | ported; deferred (F-3) |
| frozen | [`modules/studio/`](modules/studio/README.md) | `studio/` (4) | ported; frozen (D119) |
| frozen | [`modules/ld-editor/`](modules/ld-editor/README.md) | `ld-editor/` (1) | ported; frozen (D119) |

## Open

Ruled, for the record: `odi_vm_ctx` keeps the register file as a pointer to a caller-provided
array (D23, superseding D4's inline form); the MCU tier executes programs and carries no
management plane, network or hot update (D17, superseding D6); the core task scheduler's shape
is D76-D90 (above).

Ruled but unbuilt, with the gap named:

- **Two defects in committed code.** (1) The pass watchdog cannot fire on any host: `host.c`
  snapshots the clock once so the wrap-safe difference never grows. (2) The bare-metal clock
  never advances: its reload value and its wrap arithmetic disagree, measured as 0 us reported
  after 1, 10, 100 and 1,000 us of real time. D80 rules the replacement for (1); (2) needs its
  arithmetic fixed and a unit test (PIT-12).
- **The register block is not zeroed at load.** D87 zeroes the signal array; the caller-provided
  register block is the same class of uninitialised RAM on bare metal and D87 lists it as a
  no-discretion follow-up.
- **The ring's threading rule is unstated** (D99): one ring per controller written between steps is
  safe only while D82 builds one core. A multi-core target must make it per-core or give it a
  port-supplied lock.
- **The ring record carries no task id.** D85 item 6 makes that a requirement once several tasks
exist, and D94 raises its priority: a fault now stops the whole controller, so identifying which
task faulted is the first thing an operator needs.
- **Not ruled at all**: the value of the quantum, and how "stuck" is distinguished from "slow" (the
  reference uses ten of the task's own periods; this runtime has no such notion). Tie-break is settled by D22; priority direction by D92; fault
  handling by D94.
- **Partitioning is the operating system's, not this runtime's** (D102, closing D93 item 8): space
  partitioning needs an MPU and the privilege to program it, time partitioning needs a clock-reading
  scheduler; the core has neither on purpose (D24, D83). A partitioning deployment runs this runtime
  as one process and lets `src/task.c` schedule inside the window. What the runtime owes such an OS
  is a bound on its own execution time, which is not measured yet (unlock: the first `task.c` run).
- MISRA/GJB: licensed tooling or an explicitly abandoned compliance gate.
