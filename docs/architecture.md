# OpenDIADS — Architecture

> Status: living, informative (D229). The five-layer split is ruled; implementations land phase
> by phase. Versioned contracts in `docs/contracts/` are the sole normative spec (D229).
> Revised 2026-12-14 for D102-D128: partitioning, the scheduler seam, bytecode interpretation,
> IEC alignment, the native level, event-triggered tasks, and the task lifecycle that followed a
> panel review (bound, stuck, late ticks, stop, pause, event data, priority, vocabulary).
> Revised 2026-12-15 for D129-D142: the fourth panel's adjudications - paused and stuck, force
> and stop, host accessors, the bound's check point, timer time, the shim clock unit, OS ports one
> thread per task, the ctx layout per pointer width, the v2 type list, the boot image, bus inputs
> and faults, the output frame, and breakpoint resume.
> Revised 2026-12-15 for D143-D170: the independent re-review's adjudications - OS-port sync
> seam, shared ring, control block, lossless priority, equal-priority rotation, stop-join deadline,
> core task counters, event input boundary, one controller tick count, per-task OS I/O, host
> I/O/stop order, seqlock handshake, bus status slots, ring record v2, struct_size/abi_version
> header, error-code zones, 65535-instruction cap, v2 constant table, TIME ms + LTIME ns, IEEE
> binary32 REAL, per-port capacities/RAM budget, v2 extension mechanism, warm-update hooks,
> multi-core reservation, signed boot, force on power cycle, per-signal safe values/readback, and
> on-target WCET evidence.
> Revised 2026-12-15 for D171: authority-chain repair order - one minimal settled-ABI
> alignment before any D143-D170 implementation slice, then per-ruling header/bindings/
> contract/layout-evidence sync; unsettled v2 fields are not guessed.
> Revised 2026-12-15 for D172: OS-port equal-IEC-priority peers share one OS priority level and
> rotate by OS time slicing (OS-defined order); different IEC priorities stay lossless;
> cyclic task-table order remains bare-metal-only.
> Revised 2026-12-15 for D173: the core-port synchronization seam is the dedicated header
> `opendiads_sync.h` (the single D24 exception); a normative field-access table precedes use.
> Revised 2026-12-15 for D174: the host I/O cycle is the controller tick boundary with no task
> barrier - one published input boundary per tick, OS tasks snapshot the latest published boundary
> at release, host egress reads live outputs at tick end.
> Revised 2026-12-15 for D175: 64-bit values are pure C89 two-word types (`odi_i64`/`odi_u64`,
> two u32 fields lo/hi, 4-byte aligned) with core helper operations; no long long/stdint extension.
> Revised 2026-12-15 for D176: D157's struct_size/abi_version header applies only to
> pointer-passed public ABI structs via an exact (abi_version, struct_size) compatibility table;
> serialized/embedded structures are excluded; larger/newer pairs are rejected.
> Revised 2026-12-15 for D177: task/controller control state uses packed atomic control/stop
> words for per-step fast checks plus short critical sections for multi-field transitions;
> no per-step lock; critical sections never span a VM step or pass.
> Revised 2026-12-15 for D178: core SIG-write path tests the atomic force-mask word, drops and
> counts forced writes; host maintains forced values at input boundary, egress and stop.
> Revised 2026-12-15 for D179: a join-timeout stop performs no host safe-value fill or final port
> write; the port outer watchdog/safe-state hook owns outputs, host records timeout and holds
> runtime memory until reset.
> Revised 2026-12-15 for D180: the controller tick count is 64-bit `odi_u64` in the control
> block; one authority advances it, all readers copy it under the short critical section, and OS
> timers only report releases stamped with the current tick.
> Revised 2026-12-15 for D181: TIME and LTIME are unsigned durations (TIME u32 ms, LTIME u64 ns)
> matching CODESYS/TwinCAT; arithmetic wraps modulo, out-of-range literals compile-error, timers
> compare with 64-bit helpers firing first tick at/after preset never early.
> Revised 2026-12-15 for D182: shared LTIME values are read/written as two-slot pairs under the
> D143/D173 short critical section; D169 safe values and readback for LTIME are 8-byte lo/hi pairs
> validated by the loader.
> Revised 2026-12-15 for D183: REAL uses fixed IEEE 754 binary32 semantics (round-to-nearest-even,
> no traps, canonical qNaN, explicit typed opcodes) with a pure C89 soft-float reference; hardware
> FPU ports must be bit-identical and save/restore context.
> Revised 2026-12-15 for D184: v2 images use a whole-image FNV-1a checksum (image_sum) covering
> header, code, constant table, variable/task tables and extension records; v1 keeps code_sum;
> constant-table descriptor, LOADK shape and bounds are fixed.
> Revised 2026-12-15 for D185: the 32-bit odd/even seqlock stays default and is completed with
> initialization, barrier, single-logical-writer, retry-budget/failure and per-frame ABA-bound
> rules; unprovable frames use the optional 64-bit sequence or toggle/ack.
> Revised 2026-12-15 for D186: ring v2 records are fixed 32-byte self-describing records with
> exact field layout, per-record version/size, ring descriptor version, and explicit
> overwrite/truncation/per-reader-gap loss accounting.
> Revised 2026-12-15 for D187: error codes stay one byte in D158 zones; 0x8A is
> ODI_BC_ERR_LOAD_SIZE; 0xA2 canonical name is ODI_BC_ERR_INSN_BOUND with legacy WATCHDOG alias;
> every ruled v2/port rule gets a unique identifier/value before implementation.
> Revised 2026-12-15 for D188: v2 extension mechanism is a strict TLV section with fixed type
> codes 0x01-0x06, header extension descriptor under image_sum, fixed tag/length records and
> unknown/undeclared-vendor rejection.
> Revised 2026-12-15 for D189: safe values/readback are trusted-manifest-only; pre-manifest boot
> failure uses port/hardware safe state; readback slots are dedicated write-protected input
> slots (not forceable) visible at the next input boundary.
> Revised 2026-12-15 for D190: the control block has a public fixed layout under D176 with a
> core accessor/mutator API in opendiads_bc.h; host initializes/owns it, shared access goes
> through functions under the seam, and NULL/invalid headers are rejected.
> Revised 2026-12-15 for D191: high-privilege operations sit behind a host/transport security
> gateway with authentication, least-privilege roles, replay/freshness protection and
> fail-closed audit; the core remains security-agnostic.
> Revised 2026-12-15 for D192: runtime capacity is a public odi_runtime_caps struct passed by
> host to v2 load/init; ports publish measured RAM budget tables; loader enforces capacity and
> host/deployment tool enforces RAM budget.
> Revised 2026-12-15 for D193: bus/device manifest is versioned host/deployment config validated
> by a host validator emitting a compact slot/direction table passed to v2 load; heartbeat u32
> wrap uses change/modulo-delta; stale thresholds use controller ticks; first refresh starts
> stale.
> Revised 2026-12-15 for D194: event-bound tasks use one pending latch plus arrival/coalesced/
> discarded counters consumed atomically at the input-image boundary; same-boundary period+event
> releases coalesce into one ready; reload/stop/power-cycle clear the latch.
> Revised 2026-12-15 for D195: core per-task counters are u32 saturating, updated under the seam
> via a release-report API and local step-delta publication; reload resets them, stop preserves
> them, and tick schedule/late-tick counts stay host-owned.
> Revised 2026-12-15 for D196: D104/D170 acceptance needs a declared target profile/case matrix,
> on-target cycle-counter measurement of each task's longest pass repeated >=100 times, overhead
> accounting, and at least 20% margin against every task period; formal WCET stays separate.
> Revised 2026-12-15 for D197: every controller reset restarts with no force state; only an
> explicit same-power-cycle reload keeps force marks/values; ports provide reset cause and a boot
> token/epoch so host/tools clear stale force UI and demand explicit reapply.
> Revised 2026-12-15 for D198: `odi_vm_ctx` stays a public frozen layout as a read-only
> execution-state view; all mutation goes through core APIs with defensive entry validation, and
> callers own image/signal/register/control-block lifetime.
> Revised 2026-12-15 for D199: v2 warm update is a host-orchestrated whole-controller tick-boundary
> atomic prepare/commit/abort with explicit state-preserve declarations and no mixed-version
> running; commit validates, quiesces, swaps once, or aborts/stops safe.
> Revised 2026-12-15 for D200: ctx keeps its D157 header/read-only role and appends one
> `odi_runtime *runtime` link; control-block, snapshot and per-task state links live in a
> separately versioned `odi_runtime` exact-pair struct; headerless v1 ctx is served only by
> explicit legacy v1 entries, never as a D176 pair.
> Revised 2026-12-15 for D201: v1 contract is frozen as v1-only; the complete v2 normative
> byte/runtime contract lives in `docs/contracts/opendiads-bc-v2.md`, with image/runtime
> version 1 mapped to the v1 contract and version 2 to the v2 contract.
> Revised 2026-12-15 for D202: v2 error identity is one canonical 32-bit extended error
> code from a single registry; the frozen one-byte `ctx->err` view is its low-byte
> compatibility projection (v1 values high-zero/unchanged); no fixed one-byte zone rationing.
> Revised 2026-12-15 for D203: D196 acceptance keeps on-target per-task worst-case measurement
> as input and adds mandatory system-level fixed-priority response-time analysis with
> interference/peer-turn/critical-section/native-block budgets and `R_i*1.20<=T_i` per task.
> Revised 2026-12-15 for D204: v2 deployment manifest (safe values/readback/bus slot table)
> is a separate signed artifact bound to image hash/version and verified through the D167
> trust chain before use; unsigned/unverified only in explicit non-production simulation mode.
> Revised 2026-12-15 for D205: independent security version/floor advances only after trial
> health confirmation; explicit rollback allowed only in the trial window to the previous
> known-good slot; after floor advance old images need re-signing as higher security version.
> Revised 2026-12-15 for D206: warm-update commit uses a short-lived single-use prepared
> capability, commit-time revalidation/fencing, immutable or rehashed staging, serialized
> gateway access and durable write-ahead audit intent/result with fail-closed handling.
> Revised 2026-12-15 for D207: audit splits into a synchronous durable append-only
> tamper-evident fail-closed privileged-audit channel and an asynchronous RT-safe droppable
> diagnostic/telemetry channel that never serves as privileged-audit evidence.
> Revised 2026-12-15 for D208: warm update is restricted to layout-compatible task/program/
> variable/signal/priority/stack layouts (incompatible topology falls back to stop+full
> reload); preallocated reusable task/thread resources, explicit warm-update peak RAM
> budget, image/version epoch field and staged failure/timeout/rollback semantics apply.
> Revised 2026-12-16 for D209: compatible warm update auto-preserves the whole signal
> array/force state/control fields when layout and manifest slot roles match; incompatible
> force/readback/status roles reject and require stop+full reload or explicit authorized
> force clear; D199 per-slot preserve declaration retired for v2 warm update.
> Revised 2026-12-16 for D210: OS-port stop has stop-initiated/in-flight-window/stopped
> phases, atomic single-winner primary + secondary cause records, immediate D153 bus
> quiesce preventing in-flight egress, next-step thread exit/native-block return, and
> join-then-final-state or D179 timeout; "nothing else runs" is scoped accordingly.
> Revised 2026-12-16 for D211: real-output ports require an independent clock/power-domain
> hardware safety supervisor (external watchdog/SBC/safe output stage) that drives declared
> safe outputs on heartbeat loss/host/CPU/clock/power/native-block hang; host hook is early
> trigger only; missing/self-test-failed supervision refuses real outputs; causes persist
> across reset for audit/recovery.
> Revised 2026-12-16 for D212: boot token/epoch and reset cause require reset-surviving
> protected hardware/trusted-element storage; token changes on every cold/reset path and
> stays only across explicit same-power-cycle reload; reset cause is honestly snapshotted/
> cleared with hardware-ambiguous cases reported unknown; host/tool/UI clear stale force/
> cache on change/unknown and use the token for D204/D205/D206 fencing.
> Revised 2026-12-16 for D213: OS-port input boundary uses a host-owned bounded snapshot
> pool with tick/generation-tagged immutable buffers, atomic publication, reader pin/release
> lifetime, never-overwrite-pinned reuse, and explicit loss/coalesce policy; bare-metal
> single shared snapshot stays unchanged.
> Revised 2026-12-16 for D214: per-SIG force filtering stays lock-free; live signal
> array is a task working buffer, and force is authoritative at defined observation points
> (snapshot publication, egress/final write/readback, stop safe write, debug/monitor/audit
> reads) with host force overlay, gateway serialization and raw-live non-authority.
> Revised 2026-12-16 for D215: port short critical sections require bounded blocking
> (priority inheritance/ceiling/declared bounded preemption control) with declared worst-
> case hold/block budgets included in D196/D203 RTA; opendiads_sync.h atomic/barrier
> semantics and D173 field-access table are normative; seqlock/multi-word payload words use
> seam atomics or short sections (no plain shared reads/writes/memcpy).
> Revised 2026-12-16 for D216: one controller tick-boundary coordinator performs an
> indivisible boundary transaction (tick advance, D213 snapshot publish, D194 pending
> consume in task-table order, D195 period release collect/order/coalesce, counters); OS
> timers/events only report via seam, later arrivals belong to next generation.
> Revised 2026-12-16 for D217: LTIME force uses two adjacent 4-byte signal slots with
> both mask bits and both value words set/cleared/read/overlaid atomically as a complete
> 8-byte lo/hi pair under D182/D215 short section; loader/API/debug/UI reject or flag
> half-pairs; control block stays 1KB/256-slot mask.
> Revised 2026-12-16 for D218: per-task runtime state lives in caller/host-owned
> `odi_task_state` array linked via D200 `odi_runtime` (D176 exact-pair layout bounded by
> task_count/caps); STUCK/STARVED judged by D216 coordinator from authoritative progress/
> execution-state/publish-request confirmation, not stale shared snapshots; native-block/
> paused/unscheduled tasks not falsely declared stuck.
> Revised 2026-12-16 for D219: debug access splits into running online monitoring via
> published views/snapshots, PAUSED/STOPPED authoritative debug snapshot via API, and
> API-only mutation through D191/D207 gateway/audit; raw ctx/live-signal offsets are
> authoritative only when task suspended/stopped; full debug API set defined.
> Revised 2026-12-16 for D220: normal joined stop performs one final stop-readback status
> capture after the final output write through a dedicated stopped-status API/record (not a
> normal input update/input boundary); D153 status-only-after-stop includes this single
> capture; D179 join timeout performs no readback; failures/timeouts/passivation recorded.
> Revised 2026-12-16 for D221: authoritative lifecycle state-transition matrix normative;
> v2 load/init/reload/reset APIs zero caller-owned register/signal arrays (incl LTIME slots),
> snapshots/readback status and execution/task state before arming, with defined force-
> preserve/overlay ordering on same-power-cycle reload and explicit cold/reset/stop/timeout/
> warm-update/rollback/fault semantics; host only provides valid storage/lifetime.
> Revised 2026-12-16 for D222: supported C89 targets must satisfy an explicit 32-bit binary
> two's-complement no-trap representation contract enforced by compile-time/init assertions;
> bit-pattern/sign-extension/INT_MIN/64-bit conversions use centralized helpers; D26 exact
> claim scoped to supported two's-complement C89 hosts with boundary and negative tests.
> Revised 2026-12-16 for D223: v2 core defines explicit standard-FB instance state/opcodes,
> bounded image-local CALL/RET, versioned native-block C ABI/build registry/hard-real-time
> admission, and host/L5 layering for 61499/CNC; FB/native/CALL state integrates with
> lifecycle/RAM/warm-update/debug/error rules.
> Revised 2026-12-16 for D224: numeric faults remain strict fail-fast (integer DIV0 and
> REAL->INT/DINT NaN/Inf/out-of-range latch their D202 errors and follow D94/D119 controller
> stop, no silent saturation/clamp), with a complete type/bit-pattern/conversion/force/safe/
> readback/debug validation contract across loader, compiler trust boundary, untagged VM
> (D137), and typed APIs; signed/trusted production images vs explicit non-production
> unsigned mode.
> Revised 2026-12-16 for D225: diagnostic observability keeps the D186 32-byte record and
> D207 audit/diagnostic split, fixes the append-only kind/domain/status/payload registry,
> adds explicit timeline/epoch identity plus host-side tick-to-clock correlation, and
> defines layered loss/drop accounting APIs for ring/truncation/reader-gap/pre-ring/export
> drops.
> Revised 2026-12-16 for D226: ruling-to-implementation/test traceability uses one
> machine-readable ledger keyed by ruling IDs plus a `gate-traceability` consistency gate
> (status, implementation pointers, tests/evidence, docs, deferred unlock conditions,
> generated views) integrated with C0/C5, `check.sh` and CI; formal requirements tooling
> stays deferred until a real certification/audit need exists.
> Revised 2026-12-17 for D227-D251: the fourth independent re-review's adjudicated queue -
> present-state single source and documentation currency; dual licensing; contract-sole
> authority; JSON traceability ledger; v2 mainline with v1 prototype status; one C89 core
> for simulator and steel; first-class steel/Renode gate; core-owned lifecycle zeroing;
> gate tri-state/strict CI; C4 full generation; cross-repo lockstep slices; threat model;
> key/session/auth contract; safety-stop priority; diagnostic privacy and secure endpoints;
> untrusted-input confinement; donor namespace/archive; layered standards/interoperability;
> independent safety supervisor and OTA policy; NFR budgets; verification baseline;
> documentation/context scale governance; community/release/supply-chain baseline; user
> documentation/public status surface; and a v2 implementation dependency DAG with a
> walking-skeleton first slice. All remain ruled and implementation/tooling owed.
> Revised 2026-12-17 for D254-D257 (N0/M0 scheduling contract freeze):
> official CODESYS/TwinCAT/OpenPLC source research clarified task/thread/core behavior
> (TwinCAT is vendor RT task contexts, not one OS thread per task; CODESYS does not always
> pin one controller's tasks to one core; CODESYS priority inheritance withdrawn as
> undocumented). D254 adopts one logical execution model with explicit per-VM Profile U
> (unified core scheduler, semantic mainline) or Profile P (preemptive OS preserving D135);
> D255 adopts Profile U multi-VM composition 4a/4b and defers 4c worker-pool leases; D256
> requires trusted bounded/non-blocking or cooperative-checkpoint native-block metadata +
> RTA admission for Profile U; D257 assigns scheduling/profile fields to the existing
> platform.yaml/deployment.yaml schema owner (backlog L/H) with per-VM profile in D204
> signed manifest. Normative contract text is frozen in
> [`contracts/opendiads-bc-v2.md`](contracts/opendiads-bc-v2.md) and
> [`contracts/deployment-config-v1.md`](contracts/deployment-config-v1.md); plan rev5 maps
> N0-N7/M0-M6 to D251 slices; P1-3 N0/M0 consistency gate/C0 landed; header/layout/tests remain owed. Design basis:
> [`modules/runtime/execution-scheduling-design.md`](modules/runtime/execution-scheduling-design.md);
> evidence notes: [`reference/plc-runtime-scheduling.md`](reference/plc-runtime-scheduling.md).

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

**Reading order.** The rest of this document is long because the scheduler is specified to the
ruling. Read it in this order: the Ruled shape table below (one line per decision); the platform
matrix (what exists on which platform); "Architecture after D102-D251" with its diagrams (the
stack, one tick, tailoring, and what is built versus ruled); the v2 runtime/governance contract
summaries; the Scheduling model table only when a scheduling question needs its exact wording;
and the Open section last, which lists what is not built, not measured or not designed. Every
ruling is cited as `D<n>` and lives in `.agents/memorys/decisions.md`; the audience-separated
docs index is [`docs/README.md`](README.md); the internal present-state digest is
`.agents/memorys/status.md` (D227's machine-readable status source and generated public status
remain owed).

## Ruled shape

| Decision | Effect |
|---|---|
| Rust toolchain in this repo, C89 core in `OpenDIADS-RTE` | two build systems, two gate sets, priced in |
| C89 first (F-1) | the contract is defined before an implementation can define it |
| No reference code ported in (F-2) | the reference projects are read-only; cross-checks run against them in place |
| C89 runtime has no file-scope mutable state (T-2) | multiple VM instances per process; all state via `odi_vm_ctx *` |
| Rust binds the header, never mirrors it (T-1/T-2) | `opendiads-bytecode` constants -> `opendiads-rte-sys` generated FFI -> `opendiads-rte` wrapper |
| `project.yaml` single file + `includes` (F-4) | one project entry point, no invented format |
| Cross-platform runtime: freestanding core + compile-time shim + host personas (D24) | one VM on every platform; two ports are built today and nine more are planned (the status table below) |
| The core interprets bytecode; it does not generate native code (D104) | one image on every platform with no toolchain on the device; a faulty interpreted program is bounded by construction; timing is bounded per instruction. The condition is that the longest pass fits its period on the target, and that is unmeasured (unlock: the first `task.c` measurement run) |
| Two levels: an interpreted user level and a native environment level (D106) | native code reaches a program only as a function block linked at build time, used like a timer, and one block may have an interpreted and a native implementation behind one interface. D223 rules the versioned C ABI/static build registry/caller-owned or image-declared instance-state direction and hard-RT admission (declared/measured bound inside D196/D203 or explicit non-fitness profile); trusted code has no default time bound (D114); D211 requires the independent hardware safety supervisor for real outputs; details/tests owed |
| IEC 61131-3 alignment follows what the user can see (D105) | languages, the configuration hierarchy, global variables declared in a table that travels with the program (D123), cyclic and event-triggered tasks (D107), the monitor and force face. Not the execution model, scheduling or partitioning, which the standard does not prescribe. No conformance claim is made |
| Partitioning belongs to the operating system, not to this runtime (D102) | space partitioning needs an MPU and time partitioning a clock-reading scheduler; the core has neither on purpose. The runtime owes a partitioning OS a bound on its execution time, unmeasured today |
| Execution profiles U/P (D254): one logical model with explicit per-VM profile; Profile U unified core scheduler mainline; Profile P preserves D135 preemptive OS | `src/task.c` owns logical scheduling in U; U OS ports use one pinned OS thread per VM/core with step-boundary preemption/shared per-tick snapshot/cyclic order; P keeps one fixed pinned OS thread per IEC task with OS priority mapping/scheduling-point preemption/per-task snapshot. Image/task table profile-neutral; profile declared per VM in D204 manifest, fail-closed, no implicit switch; D255 multi-VM 4a/4b (4c deferred); D256 U native-block bounded/checkpoint+RTA admission; D257 schema owner. D254 amends/re-scopes D93/D103/D135/D146/D147/D152/D172 |
| Versioned contracts are the sole normative spec; decisions are rationale/history; architecture is informative; header/bindings are checked projections (D229) | v1 contract frozen v1-only; v2 contract is the sole normative v2 home; contract-sync gate/consolidation owed |
| Early v1 is an unsupported prototype reference; v2 is the sole mainline (D231) | no dual support or translator layer; backlog item R triggers the v1 cleanup prompt at the first v2 end-to-end mainline gate or before first public release |
| Simulator and steel run the same C89 core (D232), with the steel/Renode path a first-class gate leg (D233) | Rust interpreter is a test-only reference oracle; cross-target gate leg/CI job owed; D234 makes core-owned lifecycle zeroing mandatory |
| Host owns storage; core validates then performs lifecycle zeroing; failure is fail-closed/unarmed (D234/D221) | v1 load zeroes registers/signals after validation; v2 follows the D221 matrix and force-preserve/overlay order |
| Security, safety-stop, privacy and input boundaries are layered around a security-agnostic core (D238-D242) | threat model, key/session contract, safety-stop priority over gateway/audit blocking, redacted diagnostics/secure endpoints, untrusted-input/path/resource limits; implementations/tests owed |
| Standards/interoperability is layered and subset-declared, without conformance claims (D244) | standards-neutral C89 core; L1 IEC 61131-3/PLCopen XML/CNC and host/L5 OPC UA/fieldbus adapters; explicit subset profiles and interop tests owed |
| Safety supervisor and OTA policy stay active through all updates; NFR budgets and layered verification gate each target/slice (D245-D247) | supervisor acceptance/self-test/fault-injection contract, per-target NFR profile evidence, strict PR/nightly verification tiers; no certification claim |
| Documentation/community/product surface and delivery follow scale governance, release baseline and a slice DAG (D248-D257) | context/status budgets, generated/validated views, community/supply-chain files, Diataxis user docs/public status, dependency DAG with walking-skeleton first slice; D251 plan exists at `docs/plans/v2-runtime/PLAN.md` (rev 5, drafted/reviewed; N0/M0 contract text frozen; E0-2 traceability ledger/view, E0-3 strict gate/CI, E0-6 contract-sync gate/Phase 1 v2 sections, E0-10 runtime-limits contract/shared fixtures, E0-7 threat model/verification baseline and P1-3 N0/M0 scheduling contract gate landed; later execution not authorized); slice task cards/ledger rows/remaining owners and implementation remain owed with explicit approval; D252-D257 production-key/release rules and scheduling profile model/multi-VM/native-block/schema apply |

## Platform matrix (D24)

The runtime spans **one** freestanding C89 core and eleven platform directories, in three states.
The directories are the plan; the first row is what runs today.

| State | Ports | What exists |
|---|---|---|
| built and tested | `linux`, `arm-cm/none/gnu` | the four shim functions, a host, and tests: the goldens on x86, and g003 on a Cortex-M3 under Renode |
| README only | `win32`, `macos`, `freertos` | the D75 layout note and the D24 shim sentence; no shim, no host. Named in D24's original five; not scheduled |
| planned | `sylixos` (defined by D103), `zephyr`, `threadx`, `uc-os2`, `rt-thread`, `posix` | a README in the shape of the other ports, stating that the port is planned and what it owes; no shim, no host. (Until 2026-12-15 these were empty directories, which git does not track, so a fresh clone lost them.) |


```
core    src/vm.c sched.c hal.c      strict freestanding C89, zero OS calls, zero malloc
        src/task.c ring.c           task scheduler (D76) and the diagnostic ring (D35);
                                     opt-in by linking, zero cost when absent
shim    ports/<plat>/plat.c          compile-time-selected; D24 requires four functions
                                     (init, clock, signal array, signal count) plus the
                                     optional protection pair of D78, and a port may supply
                                     the task switch (D103)
        ports/arm-cm/none/gnu/       bare-metal: architecture / kernel / compiler (D75)
        ports/{linux,win32,macos,sylixos}/  OS-backed: one level, the OS decides the rest (D75);
                                     sylixos is defined (D103), not yet written
header  include/opendiads_plat.h      what a platform supplies
        include/opendiads_host.h      what a host supplies (bare-metal main, Linux main)
        include/opendiads_sync.h      core-port sync seam (D143, D173): single D24 exception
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
inside the hard-RT pass. That limit is about a call that LEAVES the runtime process, and
D106 keeps it: a function block compiled into the runtime does not leave it, so a native
block may run inside a hard-real-time pass.
Two levels (D106): the interpreted user level above, and a native environment level --
code compiled into the runtime in C. Native code reaches a program only as a function block
linked at build time, with inputs, outputs and per-instance state, used exactly like a
timer (D18's shape). A block that the build did not link is refused at load, as D41 rules
for an unregistered service. One block may have an interpreted and a native implementation
behind one interface; a program names the block and the build chooses the implementation, so
a block measured slow on the target can be rewritten in C without a program change. D223
rules the interface direction: a versioned C ABI (D176 pointer-passed structs, declared
inputs/outputs, caller/host-owned or image-declared instance state, tick/context/error
returns, reentrancy/thread/FPU rules), a build-time static block registry keyed by
block ID/version/type/signature (no runtime dynamic loading; missing/incompatible/
unregistered blocks rejected at load with D202 errors), and one shared interface/state
contract between interpreted and native implementations. Exact ABI tables/header/registry/
tests remain owed.
A native block has NO default time bound (D114): the runtime neither measures nor interrupts
one. Hard-real-time admission therefore requires the target profile/case matrix (D196/D203)
to declare the block and measure/analyse its worst-case execution and blocking contribution
inside `C_i`/response-time analysis; without such a bound the block is not admitted to a
task making the v2 fitness claim (explicit non-fitness/declared-risk profile only). On a
real-output port the independent hardware safety supervisor of D211 (with D148/D179
join-timeout handoff) owns the outer watchdog/safe-state path; it is ruled, not yet built.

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
is checked, not assumed: cross-target goldens (R-5) make simulator-vs-steel equivalence
a testable property (one golden, g003, has run on arm-cm under Renode; the steel run is not in
a gate yet), closing the roadmap risk "if the simulator ever gets its own engine, the tagline
becomes marketing".
```

## Architecture after D102-D251

Diagrams of the ruled system. What each box is allowed to do is fixed by the ruling named in it;
the rulings are in `.agents/memorys/decisions.md`, and this section only draws them. A box marked
NOT BUILT, NOT WRITTEN or OWED is a ruling waiting for code. The diagrams keep the
v1/bare-metal execution shape; later rulings amend it inline and in the per-ruling notes
under Open (D129-D251). Under D231 the v1/host shape below is an unsupported prototype
reference; v2 is the sole mainline and its implementation order is the D251 dependency DAG
with a walking-skeleton first slice. D232 removes the product role of the Rust interpreter:
simulator and steel execute the same C89 core (implementation/refactor owed).

### The stack: who owns what

```
+=======================================  1. USER LEVEL  ========================================+
|   USER LEVEL -- interpreted bytecode (D104). What the user writes and sees follows IEC         |
|   61131-3 (D105).                                                                              |
|   configuration > resource > task > program, written in the five IEC languages.                |
|   Logic that still changes lives here. One image runs on bare metal, SylixOS and Linux, with   |
|   no toolchain on the device. A faulty program is bounded: the bytecode has no memory          |
|   instruction and the loader range-checks every index.                                         |
|                                                                                                |
|   A task becomes READY two ways, and both are a release (D83, D107, D115):                     |
|     period release -- its period, a whole number of ticks, has elapsed                         |
|     event release -- an event bound to it was raised. The event carries NO data (D112);        |
|     the task reads what happened from the signal array                                         |
|   Either way the task is then an ordinary ready task. What raises an event is the host's       |
|   business.                                                                                    |
+================================================================================================+
          |
          v
+=========================  2. ENVIRONMENT LEVEL -- the runtime proper  =========================+
|   ENVIRONMENT LEVEL -- C compiled into the runtime (D106). Tailored by LINKING, see diagram    |
|   3 (D41).                                                                                     |
|                                                                                                |
|   +---------------+  +----------------+  +------------+  +-----------------+                   |
|   | task.c        |  | sched.c        |  | vm.c       |  | ring.c          |                   |
|   | WHO runs, WHEN|  | ONE pass       |  | 7 opcodes  |  | why it stopped  |                   |
|   | period, event,|  | step boundary  |  | one switch |  | a record ring   |                   |
|   | priority      |  | instruction    |  | dispatch   |  | (D35/D186/D225) |                   |
|   | (D76-D226)    |  | bound (D80/132)|  |            |  |                 |                   |
|   | not written   |  | DEFECT(budget) |  | written    |  | written         |                   |
|   +---------------+  +----------------+  +------------+  +-----------------+                   |
|                                                                                                |
|   +--------------------------------+   +-----------------------------------------------+       |
|   | STANDARD FUNCTION BLOCKS       |   | NATIVE FUNCTION BLOCKS (D106)                 |       |
|   | (D18/D223): SR..TOF + timer/   |   | versioned C ABI + static block registry D223  |       |
|   | counter/edge ops with explicit |   | caller/host-owned instance state; trusted     |       |
|   | instance state; v2 ruled,      |   | code; NO default time bound D114; hard-RT     |       |
|   | not built                      |   | admission needs D196/D203 bound; D211        |       |
|   |                                |   | supervisor owns real-output watchdog          |       |
|   +--------------------------------+   +-----------------------------------------------+       |
|                                                                                                |
|   +---------------+                                                                            |
|   | hal.c         |  the signal array: the ONE place where two tasks exchange values           |
|   +---------------+                                                                            |
|                                                                                                |
|   trusted code = it can reach any memory. The bound D104 gives covers interpreted code ONLY    |
|   (D106 item 6).                                                                               |
+================================================================================================+
          |
          v
+==========================================  3. PORT  ===========================================+
|   PORT -- one per platform, chosen at build time (D24, D75). This is THE SEAM (D103):          |
|   bare metal: task.c picks the ctx at a step boundary; OS port: one OS thread per task (D135). |
|                                                                                                |
|   every port supplies:  plat_init   tick clock (D134)   the signal array   the signal count    |
|   an optional protection pair (D78)   and the task SWITCH                                      |
|                                                                                                |
|   the switch: bare metal: choose another ctx, a pointer, no assembly (D103)                    |
|   an OS-backed port: one OS thread per task; the OS scheduler preempts (D135)                  |
|   bare metal may switch ONLY at a step boundary (D103 item 6)                                  |
|                                                                                                |
|                                                                                                |
|   arm-cm/none/gnu  bare metal, written     linux     written      win32     README only        |
|   freertos         README only            macos     README only                                |
|   sylixos          DEFINED, NOT WRITTEN (D103)                                                 |
+================================================================================================+
          |
          v
+=====================================  4. BELOW THE LINE  ======================================+
|   OPERATING SYSTEM, or bare-metal start-up. NOT this runtime's business (D102).                |
|                                                                                                |
|   SylixOS   Linux   FreeRTOS   Windows   macOS   none (bare metal)                             |
|                                                                                                |
|   the OS owns:  time and space partitioning  |  which CPU core the runtime gets  |  memory     |
|   protection                                                                                   |
|   a partitioning OS (Matrix653, VxWorks 653 class) hands the runtime a time window; inside     |
|   that window task.c schedules the tasks. The runtime owes such an OS a bound on its own       |
|   execution time. That bound is NOT measured yet.                                              |
+================================================================================================+
```

### One tick in the runtime

```
+==================== ONE TICK IN THE RUNTIME (ruled; task.c is not written) ====================+
|     TICK STARTS   the host paces ticks by the shim clock (D134); the core reads no clock (D83) |
|     |                                                                                          |
|     v                                                                                          |
|     1.  copy physical inputs into the signal array     NOT BUILT: the I/O image (D105 item 3)  |
|     2.  copy the signal array into the input snapshot    ONE snapshot per tick (D93 item 3)    |
|     |                                                                                          |
|     v                                                                                          |
|     +--------------------------------------------+                                             |
|     | task.c : what happens in one tick          |<-- events the host raised since              
|     | mark tasks ready:                          |                                             |
|     |   period elapsed               (D83)       |                                             |
|     |   bound event raised           (D107)      |   an event against a task that              |
|     |                                            |   is ready or RUNNING is counted            |
|     |                                            |   and DISCARDED, never queued               |
|     |                                            |   (D84's rule)                              |
|     | while a task is ready:                     |                                             |
|     |                                            |    (D92; equal priorities run in            |
|     |                                            |    task-table order, D115; how a            |
|     |                                            |    task became ready is no                  |
|     |                                            |    factor, D107)                            |
|     |   SWITCH to it      the PORT supplies this |--> bare metal: a pointer swap               |
|     |                        (D103)              |    OS ports: one OS thread per task (D135)  |
|     | run it in slices of N steps                  |   N is the quantum; NOT measured           
|     | at every STEP BOUNDARY:                      |                                            
|     |   fault  -> STOP the controller (D94)        |      unforced safe/0, forced hold D130/D169
|     |                                              |   a defined value, not a proven            
|     |                                              |   safe one (D100)                          
|     |   paused -> hold this task                   |   its outputs may be a PARTIAL             
|     |                                              |   frame (D100)                             
|     |   bound exceeded -> STOP (D80, D132)                                                     |
|     | when its slice of N steps ends:              |                                            
|     |   higher/equal-prio ready -> preempt         |   D93,D147; scheduler checks each slice end
|     |                                              |   one ONLY at the end of a slice,          
|     |                                              |   not at every step                        
|     | pass finished -> wait for the next release |                                              
|     +--------------------------------------------+                                             |
|     |                                                                                          |
|     v                                                                                          |
|     3.  copy the signal array out to physical outputs     NOT BUILT (D105 item 3)              |
|     |                                                                                          |
|     v                                                                                          |
|     TICK ENDS                                                                                  |
|                                                                                                |
|     a release that finds its task still running is SKIPPED and counted (D84).                  |
|     Outputs go to the LIVE array while a task runs; other tasks see them at the next           |
|     tick's snapshot (D93). One snapshot per tick: all tasks in a tick read the same            |
|     inputs; a pass that spans ticks reads each tick's snapshot (D117).                         |
+================================================================================================+
```

The tick diagram and the table below draw the bare-metal shape (D93). An OS-backed port runs each
IEC task in its own OS thread and the OS preempts; the differences are listed under
[OS-backed ports](#os-backed-ports-one-os-thread-per-task-d135). The snapshot copy (D117) is a host
duty that is not built yet (D135 amends its timing on OS ports; D139 adds the bus copy order).
D143-D170 refine this shape: the host runs one fixed I/O order per cycle and quiesces the bus
before the stop path (D153); the controller has one tick count (D151); event tasks read the next
input-image boundary snapshot (D150); OS ports use per-task I/O semantics with no default
controller-wide frame (D152); a stop writes each unforced signal's declared safe value or zero and
holds forced values, with one final port write and optional readback (D130, D153, D169); a
stop/join timeout hands off to the port outer watchdog (D148); and D104 evidence is an on-target
worst-case measurement, not the Linux host run (D170).

Second and third review amendments (D171-D226) refine this shape as follows. The v2 host I/O
cycle is a single per-controller tick-boundary transaction (D174/D216): tick advance, bus
copy plus D214 force overlay, atomic D213 bounded input-snapshot publish, and one indivisible
D215-bounded boundary transaction (D194 event pending consume in task-table order, D195
release collect/order/coalesce, counters) run before normal scheduling; events/timers reported
after publish or during the transaction belong to the next generation. OS timers/external
sources only report through the D173 `opendiads_sync.h` seam into bounded queues/bitmaps.
D215 makes every shared field use seam atomics or a bounded short critical section (no plain
shared reads/writes; field-access table normative; priority inheritance/ceiling or bounded
preemption control; port capability reject if unavailable). D210/D211/D220/D221 govern stop,
real-output supervision, stop-readback and lifecycle: stop has initiated/in-flight/stopped
phases with atomic single-winner primary/secondary cause arbitration, bus quiesce and bounded
join; normal joined stop does one final output write and one-shot stop-readback status
capture (D220); join timeout does no host fill/final write/readback and hands off to the
D211 independent hardware safety supervisor; D221 defines the authoritative lifecycle state
matrix and core-enforced zeroing of valid caller-owned state before arming. D218 moves
authoritative per-task state/progress into caller/host-owned `odi_task_state` under the D200
`odi_runtime` link; D213 pins immutable snapshot buffers; D214 makes force authoritative at
defined observation points while raw live is non-authoritative; D217 stores LTIME force as
complete adjacent slot pairs. D200/D176/D190/D198/D221 fix ABI ownership, exact-pair
versioning and zeroing; D222/D223/D224 fix the C89 representation contract, standard FB/
bounded CALL/native/61499/CNC layers, and strict numeric-fault/type-safety rules. D219
splits debug into published online views, authoritative paused/stopped snapshots and
API-only gateway mutation; D225 fixes diagnostic record kinds/timeline/loss APIs; D226
adds the ruling traceability ledger/gate. All are ruled direction; implementation is owed,
with Phase 0 enablers and v1 blocker fixes preceding the P1-1 D171 settled-ABI alignment as
the first ABI slice.

### Tailoring: what a build links

```
+===========================  TAILORING (D41, with task.c and D106)  ============================+
|   Tailoring is a decision about what to LINK when the runtime is built (D41).                  |
|   No #ifdef inside the core. No loading at run time. Declared once in platform.yaml;           |
|   the build consumes that declaration.                                                         |
|                                                                                                |
|   +===========================================================================+                |
|   | ALWAYS LINKED  --  the smallest runtime                                   |                |
|   |   vm.c   sched.c   hal.c     one program, one pass, one signal array      |                |
|   +---------------------------------------------------------------------------+                |
|   | LINK WHEN THE PROJECT HAS SEVERAL TASKS                                   |                |
|   |   task.c     periods, priorities, events       (D76-D226)   not written |                |
|   |                 nothing of it exists unless it is linked                  |                |
|   +---------------------------------------------------------------------------+                |
|   | LINK WHEN THE PROJECT IS DEBUGGED                                         |                |
|   |   ring.c        the diagnostic record ring (D35)                          |                |
|   |                 a build without it pays nothing                           |                |
|   +---------------------------------------------------------------------------+                |
|   | LINK WHEN THE PROJECT USES THEM  --  function blocks                      |                |
|   |   standard blocks   SR..TOF/timer/counter/edge  D18/D223, v2, not built   |                |
|   |   native blocks     C algorithms via C ABI      D106/D223; static registry|                |
|   |   a program that uses a block this build did not link is REFUSED AT LOAD  |                |
|   +===========================================================================+                |
|   | AROUND the runtime, on the host side  --  never inside the core           |                |
|   |   protocols   Modbus, HART, CAN, PROFINET, Ethernet                       |                |
|   |   services    motion (cnc), transport (amw), mapping (map), 61499 FB (fb) |                |
|   |               linked per tier, as the whitepaper's 4.1 library table does |                |
|   +===========================================================================+                |
|                                                                                                |
|   Result: a small controller links the smallest runtime; a CNC controller links the motion     |
|   service; a debug build links the ring. The core source is the same file in every case.       |
+================================================================================================+
```

### RTE features by status

Four states are used. **BUILT**: code is committed. **RULED**: a ruling exists and the code does
not. **DEFECT**: code is committed and known to be wrong. **MISSING**: neither a ruling nor code.
DEFERRED means a ruling says not now. Each line names the ruling that owns it.

```
+========================= RTE FEATURES: built, ruled, missing (RTE at 65246d5) =========================+
+==================  EXECUTION  ===================+  +========  SCHEDULING: task.c not written  ========+
| interpret bytecode       BUILT    D104           |  | several tasks, periods  RULED   D79              |
| one image, every platform        D24, D62        |  | preempt at step boundary RULED  D93              |
| many VMs in one process  BUILT    D23            |  | cooperative-only running DROPPED (D91)           |
| runaway pass bound       NOT BUILT   D80         |  | priority from the period RULED   D92             |
|   the count is per task, across                  |  | an event task states its priority                |
|   preemptions               RULED   D108         |  |                         RULED   D113             |
| bounded CALL/RET (image) RULED    D223 (v2)      |  | equal priorities run in                          |
| IEEE binary32 REAL       RULED    D183 (v2)      |  | task-table order        RULED   D115             |
| standard FBs/state ops   RULED    D18/D223 (v2)  |  | event-triggered tasks    RULED   D107            |
| native function blocks   RULED    D106/D223      |  |   an event carries no data      D112             |
|   no default bound D114; admission D203/D223     |  | late release skipped     RULED   D84             |
| retained variables       DEFERRED D90            |  | stuck = no progress      RULED   D116            |
| warm update (compat)     RULED   D199/D208      |  |   the host counts the skips                      |
+==================================================+  | the tick schedule        HOST     D109           |
                                                      | a paused task is out of the                      |
                                                      |   schedule until resumed     D111                |
                                                      | one core implemented     RULED   D82             |
                                                      | several cores            needs a target          |
                                                      | partitioning             NOT OURS D102           |
                                                      +==================================================+

+==================  PLATFORMS  ===================+  +==============  DEBUG AND RESTART  ===============+
| bare metal, Cortex-M3  BUILT                     |  | breakpoints, 8        BUILT   D36                |
|   clock: SysTick interrupt, 1 ms (D127)          |  | single step           BUILT                      |
|   vector table: all 16 entries (D127)            |  | pauses its own task   BUILT   D89                |
| linux                 BUILT                      |  |   pause is cleared every pass:                   |
| win32 macos freertos  README only                |  |   DEFECT                      D95                |
| sylixos               DEFINED, NOT               |  | force a variable      RULED   D37                |
|                        WRITTEN    D103           |  |   it holds until released; a                     |
| switch on bare metal: a pointer swap             |  |   program write is dropped    D118               |
| OS port: one OS thread per task   D135           |  | debug adapter BUILT; API D219/gateway D191        |
+==================================================+  | authentication        HOST GATEWAY D191          |
                                                      |                       local-trust mode   D191    |
                                                      | resume: continue from the stopped                |
                                                      |   step, at its own priority   D111               |
                                                      | a reload clears breakpoints,                     |
                                                      |   the pause and the counters  D111               |
                                                      | after a stop the runtime never                   |
                                                      |   restarts itself; the host must                 |
                                                      |   ask for a reload              D120             |
                                                      | the stop's record outlives the                   |
                                                      |   reload; a power cut still loses                |
                                                      |   it                      OWED     D120          |
                                                      +==================================================+

+===============  FAULTS AND STOP  ================+  +=================  DIAGNOSTICS  ==================+
| FOUR causes stop the controller:                 |  | record ring           BUILT   D35                |
|   a task fault                 D94               |  |   pass begin, pass end, fault                    |
|   the instruction bound        D80               |  | ring reader in Rust   BUILT                      |
|   a stuck task                 D116              |  | ring on bare metal    NOT WIRED                  |
|   a stop the host asks for     D119              |  | task id in a fault record  RULED   D186          |
| ONE stop, for every cause      D110              |  | a record kind for a stop with                    |
|   it takes effect at the step                    |  |   no fault              RULED    D119/D186       |
|   where the cause is seen;                       |  | log file, MCAP export RULED   D50                |
|   nothing else runs                              |  | audit of force, write RULED, NOT YET BUILT D207 |
|   unforced signals take declared safe/0,         |  | a tick index on a record  RULED   D186          |
|   forced hold (D130/D169); zero is a             |  | a late-tick count        HOST, NOT               |
|   DEFINED value, not proven safe  D100           |  |                         BUILT    D109            |
|   the cause is recorded first                    |  | a per-task counter       RULED, NOT              |
| a host stop: no grace period;                    |  |                         BUILT    D195/D218      |
|   a running pass is interrupted   D119           |  +==================================================+
| STUCK: no instruction executed                   |                                                      
|   across ten of its own releases   D116          |                                                      
| STARVED: ten releases with no                    |                                                      
|   finished pass while it still runs;             |                                                      
|   recorded in the skip count, no stop            |                                                      
| CPU fault handler     MISSING                    |                                                      
| independent watchdog  RULED    D211/D179        |
| per-signal safe value RULED    D169              |
| no tidy-up pass before a stop      D110          |                                                      
+==================================================+                                                      
```

Amended 2026-12-15 by the fourth panel's adjudications (D129-D142): a paused task is never stuck
(D129); a force outranks a stop (D130); the host reads task data through core accessors (D131);
the bound is checked every step (D132); a timer's time is ticks (D133); the shim clock is in the
platform tick with a declared unit (D134); OS ports run one OS thread per task (D135); the ctx
layout is frozen per pointer width (D136); image v2 has five 4-byte scalar types plus 64-bit LTIME (D137 amended by D161); the host loads
the boot image at power-up (D138); the latest value wins for bus inputs (D139); one output slot
is atomic, a frame is not (D140); a bus fault's value is the protocol's and `ODI_RING_BUS` is
kind 0x04 (D141); after a breakpoint a resume executes one step before it can hit again (D142).

Amended 2026-12-15 by the independent re-review's adjudications (D143-D170): the OS-port seam
supplies atomic word/barrier primitives plus a short critical section (D143); one shared ring
serialized through it (D144); controller-wide state in one host-owned control block (D145);
lossless OS priority mapping (D146) with equal-priority peer rotation at slice ends (D147); a
bounded stop/join deadline handing timeout to the port outer watchdog/safe state (D148); core-owned
per-task counters queried through D131 accessors (D149); event tasks read the next input-image
boundary snapshot (D150); one controller-wide tick count in the control block (D151); OS ports use
per-task I/O semantics with no default controller-wide frame (D152); host fixed I/O and stop
ordering with bus quiescence (D153); odd/even sequence handshake for multi-slot frames (D154);
persona-declared bus status/heartbeat slots with central allocation and stale rule (D155);
fixed-length versioned ring record v2 (~32 bytes) with overwrite-oldest newest-window snapshots
(D156); struct_size/abi_version header on every public struct with 48/64-byte context layout
(D157); categorized v2 error-code zones (D158); 65535-instruction code-segment cap (D159); v2
constant table and LOADK for wide constants (D160); TIME as IEC 32-bit ms plus v2 64-bit LTIME ns
(D161); IEEE 754 binary32 REAL with explicit typed conversions (D162); per-port capacities and
published RAM budget tables (D163); v2 extensible type/extension mechanism (D164); host-
orchestrated warm-update hooks (D165), defined by D199; reserved multi-core core-id contract
with core-0-only validation (D166); signed boot container/anti-rollback/dual-slot fallback and
boot-failure safe state (D167); force cleared on cold/reset paths with boot-token detection
(D168, D197); per-signal safe values and output readback (D169); on-target worst-case
measurement as D104 evidence (D170).

Amended 2026-12-15 by the second independent review's adjudications (D171-D199): authority-chain
alignment first (D171); OS-peer time slicing (D172); dedicated sync seam (D173); tick-boundary
host I/O cycle (D174); pure C89 two-word 64-bit types (D175); exact ABI size/version table
(D176); atomic control words plus short critical sections (D177); core force filter (D178);
join-timeout watchdog handoff (D179); 64-bit tick count (D180); unsigned TIME/LTIME (D181);
LTIME pair access and safe pairs (D182); fixed IEEE binary32 REAL and soft-float reference
(D183); whole-image checksum and constant table (D184); completed seqlock protocol (D185);
ring v2 self-describing record (D186); complete error-code identifiers (D187); strict TLV
extensions (D188); trusted safe-value/readback timing (D189); control-block accessor API
(D190); security gateway and audit boundary (D191); runtime caps and RAM budget (D192); bus
manifest and slot/direction table (D193); event latch and coalescing (D194); saturating
counters and release-report API (D195); WCET acceptance profile and 20% margin (D196); all
cold/reset paths clear force with reset cause and boot token (D197); read-only ctx view and
caller ownership (D198); whole-controller tick-boundary atomic warm update (D199).

Amended 2026-12-16 by the third independent review's adjudications (D200-D226): runtime
ctx link and legacy v1 boundary (D200); v1 contract frozen and v2 normative home (D201);
32-bit canonical errors with low-byte projection (D202); mandatory fixed-priority RTA
acceptance (D203); signed deployment manifest (D204); trial-window anti-rollback floor
(D205); warm-commit capability/fencing/durable audit (D206); two-channel audit split
(D207); compatible-layout warm update/resources/rollback epoch (D208); automatic warm-update
preservation and slot roles (D209); OS-stop phases and cause arbitration (D210); independent
hardware safety supervisor (D211); protected boot token/reset cause fencing (D212); bounded
input-snapshot pool/pins (D213); force observation points/live non-authority (D214); bounded-
blocking seam/sync memory model and field-access table (D215); single tick-boundary coordinator
transaction (D216); LTIME force pair storage (D217); task-state storage/authoritative STUCK
(D218); debug views/snapshots/API-only mutation (D219); stop-readback status capture (D220);
lifecycle state matrix/core-enforced zeroing (D221); C89 representation contract/bit-pattern
helpers (D222); standard FB/bounded CALL/native/61499/CNC layers (D223); strict numeric-fault
policy and type-safety boundaries (D224); diagnostic kinds/timeline/loss APIs (D225);
ruling-to-implementation/test traceability ledger and gate (D226).

### Three scheduling models, and which one is ours

```
+=================  MODEL 1  COOPERATIVE: a task runs until it chooses to yield  ==================+
|   a task runs its whole pass; a high-priority task waits until the pass ends                     |
|   the wait is as long as the slow task's pass: not bounded                                       |
|   cheapest model: nothing can stop a task in the middle, so an output frame is always complete   |
+--------------------------- OURS: no. Ruled by D91, superseded by D93. ---------------------------+

+============  MODEL 2  PREEMPTIVE BY AN OS/RT KERNEL: task-level preemption  =====================+
|   CODESYS (Linux) maps IEC task priorities to Linux thread priorities (SCHED_FIFO/SCHED_OTHER) |
|   OpenPLC spawns one SCHED_FIFO pthread per IEC task (in-repo source)                           |
|   TwinCAT uses its own RT kernel task contexts (stack + registers, basic-tick scheduling),      |
|   NOT one ordinary OS thread per IEC task (official pages read 2026-12-17)                     |
|   priorities are mapped to OS/RT levels; equal IEC priorities use OS/RT time slicing           |
+------------------ OURS: OS-backed ports, D135. Bare metal has no OS to do it. -------------------+

+=============  MODEL 3  PREEMPTIVE AT A STEP BOUNDARY: between any two instructions  =============+
|   a task may be interrupted after ANY interpreted instruction                                    |
|   the whole state of a task is one struct, so switching is a pointer swap: no assembly           |
|   what a task reads is consistent within a TICK: one read-only snapshot per tick (D93, D117)     |
|   a pass that spans ticks reads each tick's snapshot; a program reads an input once              |
|   into a variable if it needs it twice (D117 item 3)                                             |
|   what a task writes does not: a pause between two output writes leaves a partial frame (D100)   |
|   preemption, a fault, a breakpoint and a pause all land on this same boundary (D93 item 2)      |
|   how often a switch is allowed (the quantum) is a number of steps; it is NOT measured yet       |
+---------------- OURS: bare metal, D93. The scheduler task.c is not written yet. -----------------+

```

### Profile P: preemptive OS (D135 preserved by D254)

> D254 adopts the U/P profile model. The D135 OS-backed semantics in this section are
> **Profile P**, explicitly selected per VM; **Profile U** (unified core scheduler, semantic
> mainline) is defined in the execution-profiles section below and in the v2 contract
> D254-D257 section. There is no implicit switch or fallback between profiles.

Ruled 2026-12-15: an OS-backed port runs each IEC task in its own OS thread and the OS scheduler
preempts; bare metal keeps the step-boundary pointer switch of D93. Both shapes preempt; the
preemption point differs. The choice follows CODESYS-Linux and OpenPLC task-thread practice;
TwinCAT instead uses its own RT-kernel task contexts (stack + registers, basic-tick scheduling;
official pages read 2026-12-17). Pinning all task threads of one controller to one core is
D135 item 11's OpenDIADS single-core choice, not a CODESYS default. D135 amends the rows marked
D135 below.

| Question | OS-backed port (D135) | Bare metal (D93, unchanged) |
|---|---|---|
| execution | one OS thread per IEC task, own ctx and register block | one context, task.c pointer swap |
| preemption point | an OS scheduling point (between any two instructions) | a step boundary |
| priority | IEC 0 highest mapped to the OS priorities; different IEC priorities strict lossless order, loader rejects an unrepresentable image (D146); equal IEC priorities are peers and share one OS priority level, rotated by OS time slicing / round-robin with OS-defined order (D172) | priority 0 highest; equal priorities rotate in cyclic task-table order at slice boundaries (D115, D147) |
| release | per-task OS timer or dispatcher thread | host-paced tick (D83, D109) |
| input snapshot | one read-only snapshot per task, copied at its release from the latest published tick input boundary (D117 amended, D174); event tasks use the next input-image boundary snapshot after the change that raised the event (D150); per-task I/O semantics, no default controller-wide frame (D152) | one snapshot per tick shared by all tasks; event tasks use the next boundary snapshot (D150) |
| quantum N | not used; OS preemption replaces it (D121, D132 amended) | quantum of N steps |
| instruction bound | unchanged: checked every step in the task's own thread | unchanged |
| fault and stop | stop flag; each thread stops at its next step; host joins all threads then runs the zero fill only after every join; a join deadline timeout hands off to the port outer watchdog/safe state (D94, D110, D148, D211: independent hardware supervisor backs host hook and also covers host/CPU/clock/power/native-block hang; bare-metal real outputs same requirement) | stop at the step of the cause |
| native block | the OS may preempt it; the block is safe to preempt, or the port raises the thread's priority around the call (D114 amended); a hung block triggers the join-deadline outer-watchdog handoff, not thread kill (D148) | never interrupted by the runtime |
| cores | host pins task threads to one core (D82 stands; D135 item 11) | one core |

Priority mapping on an OS port is lossless for different IEC priorities (D146): every distinct
IEC priority maps to a distinct OS priority level in strict IEC priority order, with no collapse
between different priorities. Tasks of the same IEC priority are peers and share one OS priority
level; the OS's own time slicing / round-robin gives each a turn (D172, amending D146 item 1 and
D147 item 3 for OS ports). OS-port peer order is OS-defined rather than cyclic task-table order;
each port declares its OS time-slicing configuration (turn quantum) and peer support, and a port
that cannot provide shared-level time slicing supplies a declared equivalent turn mechanism or
rejects an image with equal-priority peers with a dedicated load error -- never silent starvation.
Each port declares its usable levels after reserved system/idle/timer slots and its mapping rule;
the loader rejects an image the port cannot represent exactly. Bare metal remains unchanged:
equal-priority ready peers rotate in cyclic task-table order at slice ends (D115, D147).


Task counters are core-owned (D149): the core task layer keeps every per-task counter (releases,
busy skips, pause skips, stuck/no-progress, overrun/starvation, per-pass instruction count and
dispatch mark); bare-metal hosts and OS port timers/dispatchers only report releases to the core;
the host reads counts through D131 core accessors under the D143 seam and keeps its own tick
schedule/late-tick counters (D109).

The port is an include shim, never a core fork (the QP/C lesson, qpc.md section 4).

#### Scheduling research notes (2026-12-17, informative)

Research evidence and URLs are recorded in
[`reference/plc-runtime-scheduling.md`](reference/plc-runtime-scheduling.md). Findings that
correct or bound the table above:

- **CODESYS (official pages):** IEC task priority 0..31; on one core a higher-priority task
  interrupts a lower-priority task, equal priorities round-robin time-slice; Linux mapping is
  IEC 0..15 -> `SCHED_FIFO` 56..41 and 16..31 -> `SCHED_OTHER` 0. Windows Control Win SL is
  documented as soft real-time, not hard real-time; Linux hard real-time requires RT kernel
  configuration/isolation/jitter validation. Without the Multicore feature the OS can
  distribute one application's tasks across cores; with Multicore, task groups bind tasks to
  dedicated cores. Blocking calls are explicitly offloaded to low-priority tasks (file access
  example); a watchdog overrun halts the task/application with an exception and resets outputs
  to defaults if configured. CODESYS priority inheritance is **withdrawn** as an earlier claim:
  no official page checked documents it.
- **TwinCAT (official pages):** its own real-time kernel (Windows/BSD kernel mode or Beckhoff
  RT Linux extension) schedules per-task RT contexts with their own stack and registers from a
  synchronous basic tick; per-core kernels are independent and support core isolation; the
  preemption point is an interrupt/scheduling point, and cycle overruns continue the old cycle
  into the next with an exceed counter. This is not CODESYS-style one OS thread per IEC task.
- **OpenPLC (in-repo source):** `.refinfo/openplc-runtime/core/src/plc_app/plc_state_manager.cpp`
  spawns one `SCHED_FIFO` pthread per IEC task, optional CPU affinity, Linux-only.
- **No-OS single-stack:** no primary mainstream-PLC vendor documentation was found for a
  strictly no-OS single-stack runtime; QP/C QV/QK source (`src/qv/qv.c`, `src/qk/qk.c`)
  provides class-level evidence of cooperative/preemptive single-stack kernels.
- **Pin choice:** pinning all task threads of one controller to one core is D135 item 11's
  OpenDIADS single-core choice (D82/D166), not a CODESYS default.

#### Execution profiles and deployment composition (D254-D257 adopted; N0/M0 contract freeze)

[`modules/runtime/execution-scheduling-design.md`](modules/runtime/execution-scheduling-design.md)
is the adopted design basis for D254-D257 (Design rationale; normative text lives in
[`contracts/opendiads-bc-v2.md`](contracts/opendiads-bc-v2.md) and
[`contracts/deployment-config-v1.md`](contracts/deployment-config-v1.md)). It separates one
shared logical model from two explicitly declared per-VM execution profiles:

```text
Deployment: VM list + profile (U | P) + execution groups (4a dedicated/shared cooperative 4b)
            + core/affinity; owned by platform.yaml/deployment.yaml schema owner (backlog L/H)
Logical VM/core: coordinator (tick/snapshot/release) + scheduler (priority/rotation/bounds)
                 + task contexts (ctx/regs/task_state), shared image/signal/control block
U profile (1-5): core-owned scheduler, step-boundary preemption, per-tick shared snapshot,
                 cyclic equal-priority order; providers: bare-metal CPU context, pinned OS
                 thread per VM/core, 4a/4b multi-VM, per-core multi-core (D166 later);
                 4c worker-pool leases deferred by D255 with explicit unlock
P profile (6):   D135 per-task pinned OS threads, OS priority mapping, arbitrary scheduling-
                 point preemption, per-task release snapshot, OS-defined equal-priority order
```

D254 adopts U mainline + P explicit; D255 adopts multi-VM 4a/4b and defers 4c; D256 requires
U native-block trusted bounded/non-blocking or cooperative-checkpoint metadata validated and
included in D196/D203 RTA (unbounded only P or declared non-hard-RT with outer-watchdog
dependency); D257 assigns profile/execution-group fields to the platform.yaml/deployment.yaml
schema owner with per-VM profile in the signed D204 manifest and no parallel YAML schema.
Profile validation is fail-closed with canonical errors 0xD0-0xD9 and no U<->P fallback.
The design includes six-scenario diagrams, ownership/lease invariants and staged nodes/
milestones N0-N7/M0-M6; plan rev5 maps them into D251 slices (N0/M0=P1-3 gate, N1=C1-13/14,
N2=C1-15, N3=C1-16 deferred unlock, N4=C1-17, N5=C1-18 D166 deferred unlock, N6=C1-19,
N7/M6=G3-1/G3-2/G3-3+R1-5/R1-6). P1-3 N0/M0 consistency gate
(`scripts/gate-scheduling-contract.sh`) and C0 negative fixtures enforce the frozen contract
text; header/layout/validators/tests remain owed with explicit approval; no implicit
implementation is authorized.

### Shared-state synchronization (D143, seam shape D173)

The OS-port shape needs a cross-thread rule: C89 has no threads and no memory model, so a plain
read or write of a shared field is undefined behavior. The port seam therefore supplies two
primitives: an atomic word load/store (with any needed read-modify-write) and a memory barrier,
plus entry and exit of a short critical section. D177 splits control state: per-task and
controller atomic control/stop words (32-bit, via `opendiads_sync.h`) give the per-step fast path
one atomic load per word with no lock; multi-field transitions, fault latch publication, host
accessors, task accounting and ring writes take the short critical section; a single 32-bit
signal slot uses the atomic word primitive (D140). The core
stays freestanding C89 and never calls an OS; a critical section never spans a pass or a VM step.
D173 fixes the seam shape: the core-port header is `opendiads_sync.h`, supplied by the port and
included/called only by the core; it exposes a 32-bit atomic load/store (plus any needed atomic
read-modify-write), a memory barrier, and short critical-section enter/exit. This is the single
exception to D24's core-calls-nothing rule: the core still never includes `opendiads_plat.h` and
never calls an OS. Before any code uses the seam, the contract/header publishes the field-access
table naming every shared field as task-private, atomic word, or short critical section; a
critical section never spans a pass or a VM step (D143 stands). Bare metal maps the seam to
volatile/compiler barriers and an interrupt mask; an OS port maps it to its native critical
section/atomic API. The seam header, field table, port mappings and fake-seam test double are
owed with `src/task.c`.

Control-state synchronization (D177): each task has a packed 32-bit atomic control/status word
(pause request, halted, fault-latched, breakpoint hit/resume-skip; exact bits and ownership in
the D173 field table), and the controller stop/request word is a 32-bit atomic word in the D145
control block owned by the host/port tick authority. Before each VM instruction/task step the
task performs atomic loads of its own control word and the controller stop word; if none needs
action it executes without a lock. If a relevant bit is set, it enters the short critical
section once to snapshot consistent state/cause/err, decides pause/stop/route, and exits before
executing or stopping. Multi-field transitions (fault publication, stop cause, breakpoint table,
counter/accessor reads) use the short critical section; detail is written before the status bit
with a release barrier and read after the bit with an acquire barrier. The per-task control word
is a new exact ABI layout pair (D176); existing v1 pairs stay unchanged. Per-step atomic-read
overhead is included in D170 measurement.

Tick timebase (D151, D180): the D145 control block holds the 64-bit `odi_u64` tick count
(start 0 at controller boot; reload does not reset it; power cycle/reset starts at 0). Exactly
one host/port tick authority increments it per declared tick boundary under the short critical
section; no OS per-task timer modifies it. Every reader (timer/program accessor, release
reporter, diagnostic/ring stamp, host accessor) copies the pair under the same short critical
section through `opendiads_sync.h`, so no torn lo/hi read occurs; no tick field is in
`odi_vm_ctx`. OS timer releases are stamped with the current tick at report time; same-tick
releases are ordered by priority then task-table order; late/skip/stuck accounting follows
D84/D109/D116/D149; OS timer drift appears as late/skip counts, never a second timebase.

Force filter (D118, D178): the D145 control block holds a 256-bit force-mark bitmap (eight
32-bit atomic words), forced values and the dropped-write count. Before a `SIG dir=1` write,
the VM/task write path atomically loads the signal's mask word through `opendiads_sync.h`; if
the bit is set it discards the write and increments the dropped-write count (atomic or short
section), otherwise it writes the live array slot through the atomic word. The host writes the
forced value and a release barrier before setting the mark bit; it applies forced values to all
forced slots (inputs and outputs) before the snapshot and before egress/final stop write. Every
attempted write to a marked signal increments the count. New control-block fields ride the
D176 ABI table and D173 field table; per-SIG-write atomic-mask-read overhead is included in
D170 measurement.

One shared diagnostic ring (D144): the scheduler, the host bus-fault writer (D141) and task
threads may all write it; every write and every snapshot copy takes the short critical section, so
readers see one consistent global order. The critical section covers only the ring operation, not
a pass or a VM step.

Multi-slot frames use the standard sequence handshake (D154, completed by D185): a 32-bit sequence
slot beside the payload, odd while a writer updates payload and even when stable, ordered by the
D143/D173 seam/barriers. Initialization/reinitialization writes payload, barrier, then an even
sequence (initial 0 or documented even value), barrier, before exposing the frame; writer uses
acquire-exclusive logical writer, odd sequence, payload writes, barrier, even sequence; reader
loads the even sequence (acquire), barrier, copies payload, barrier, reloads the same even value
or retries within a declared finite budget; exhaustion returns an explicit unavailable/stale
result, never infinite spin and never blocks the writer. At most one logical writer per frame at
a time; multiple producers serialize the whole odd-payload-even update under one D143 short
section or host lock. The 32-bit sequence wraps after 2^31 complete updates: each frame/port/
persona declares/argues update rate and worst-case copy time so fewer than 2^31 updates occur
between a reader's two sequence loads; frames that cannot prove this use D154's optional 64-bit
sequence (two slots) or explicit per-bus toggle/ack. Strict toggle/ack stays an explicit per-bus
mode, not the default; the host output image stays the D140 owed item with the first multi-slot
bus persona.

Host I/O ordering (D153, cycle boundary D174): each cycle the host runs (a) bus/protocol input
image copy into the signal array, (b) force overlay over all forced slots -- inputs and outputs
(force wins, D37/D118/D178), (c) snapshot and input-boundary publish (D150), (d) tasks run and
write live outputs, (e) host re-checks forced values before bus egress per D140/D152 (the core
drops every program write to a marked slot, so forced slots hold their forced value). On an OS
port the cycle boundary is the controller tick (D151) and
there is no task barrier: the host performs (a)-(c) at the tick boundary, tasks run
asynchronously during the tick under OS scheduling, and (e) egresses the live outputs at tick
end; a pass may still be in progress, so a multi-slot output can be partial (D100) and coherent
frames use the D140/D154 handshake. A port/persona declares its bus refresh cadence (every tick
or every N ticks) relative to that tick; the host publishes one input boundary per controller
tick tagged with the tick index. At a stop the host (a) quiesces the bus input copier and output
egress, (b) stops/joins task threads (D148), (c) zeroes unforced signals / holds forced ones and
the port writes and holds that final state once (D130/D169), (d) allows only status/fault records
afterward; no normal bus egress or input-slot write while stopped. If any task thread is not
joined by the deadline (D179), the host performs none of step (c) -- no safe-value/zero fill, no
final port write, no readback -- records the join-timeout cause, invokes the port outer
watchdog/safe-state hook (port/hardware owns outputs), and holds all runtime memory until reset;
see D179. A protocol persona must expose the quiesce hooks; the core calls no bus or OS.

OS ports use per-task I/O semantics (D152, boundary D174): an OS task released by its timer copies
its input snapshot from the latest published tick input boundary at release -- never from a live
array mid-copy; a release racing the tick's input copy uses the previous published boundary.
Event-triggered tasks read the next boundary after the change (D150). The host publishes one input
boundary per controller tick; publication and task snapshot copies use double buffering or the
D143/D173 seam so a task never sees a half-copied input generation. Tasks write live outputs;
there is no default controller-wide input or output frame and no global tick barrier. Cross-task/
bus coherent frames use the application handshake of D140 (payload slots then a stable/sequence
flag) or an explicit sync signal; bare metal keeps the shared tick snapshot (D93/D117). The
difference is documented so an OS-port program that needs all tasks on one tick adds an explicit
handshake.

Controller-wide control state lives in one host-owned control block (D145): force-mark storage,
the dropped-write count, the controller-wide stop request/flag and stop cause, and the single
controller-wide tick count advanced by the host/port tick authority (D151). Each program's
context appends one pointer to it; every field in it follows the D143 field/access rule.

### v2 runtime contracts added by D171-D226 (normative directions; implementation owed)

**Authority chain, ABI and ownership.** D171 makes the minimal settled-ABI alignment the
first slice; D157/D176 give pointer-passed public structs an exact `(abi_version, struct_size)`
header/table (64-bit fields are pure C89 two-word types D175); D190 adds control-block
layout/accessor API; D198 fixes `odi_vm_ctx` as a read-only execution-state view with all
mutation through core APIs and caller-owned buffers; D200 appends one `odi_runtime *` link
holding control block, snapshot, task-state/epoch links (legacy headerless v1 ctx only via
explicit v1 entries); D218 puts per-task state in caller/host-owned `odi_task_state`;
D221 adds the authoritative lifecycle state-transition matrix and makes v2 load/init/reload/
reset zero valid caller-owned register/signal/snapshot/readback/execution/task state before
arming, with force-preserve/overlay ordering on same-power-cycle reload. D212 adds protected
boot token/epoch/reset cause; D208 adds image/version epoch. D222 requires supported C89
targets to satisfy an explicit 32-bit binary two's-complement no-trap contract, checked by
compile-time/init assertions and implemented with centralized bit-pattern/64-bit helpers;
D26's bit-exact claim is scoped accordingly.

**Execution, language and tasks.** D137/D161/D175/D181/D183 define BOOL/INT/DINT/REAL/TIME/
LTIME slots and typed operations (REAL fixed IEEE binary32, soft-float reference, canonical
qNaN, explicit conversions; TIME u32 ms/LTIME u64 ns pair). D188 strict TLV extensions and
D184 whole-image checksum/constant table define v2 image extension/content rules; D159 caps
code at 65535 instructions; D202 replaces the v2 error identity with a canonical 32-bit code
whose low byte is the frozen `ctx->err` projection. D224 keeps integer DIV0 and REAL_RANGE as
strict fail-fast D94/D119 controller stops (no silent saturation) and defines type/bit-pattern/
conversion/force/safe/readback/debug validation boundaries (compiler/L1 trusted typed
emission; loader validates tables/descriptors/typed operands; untagged VM enforces memory/
bounds; production uses signed D167/D204 images, unsigned only non-production; typed APIs
reject illegal values with D202 errors). D223 puts standard FBs (SR/RS/R_TRIG/F_TRIG/CTU/
CTD/CTUD/TP/TON/TOF with explicit instance state in variable/instance tables or caller/host-
owned regions, tick-based timer semantics, no hidden static state), bounded image-local
non-recursive CALL/RET (static acyclic graph, caller-owned frames/depth, callee instructions
count toward D80/D108/D121 bound, never synchronous host/native/network calls), versioned
native-block C ABI/static registry/hard-RT admission, and 61499/CNC host/L5 layering in v2
core. D203 keeps on-target D196 measurement as input and adds mandatory fixed-priority
response-time analysis with `R_i * 1.20 <= T_i` per task including interference/blocking/
native budgets; unbounded native blocks are not fit.

**Time, scheduling and concurrency.** D180 makes the controller tick a 64-bit value in the
control block; D174 aligns the host I/O cycle to the tick boundary; D215 makes the sync seam
(`opendiads_sync.h`) normative for shared fields with bounded-blocking short critical
sections (priority inheritance/ceiling or bounded preemption control; port capability reject;
mandatory field-access table; seqlock/multiword rules); D213 replaces the single snapshot
with a bounded caller/host-owned pool of immutable generation/tick-tagged snapshot buffers
with reader pin/release and explicit lost/coalesced accounting; D216 makes one tick-boundary
coordinator execute the indivisible boundary transaction (tick advance, D194 pending consume
in task-table order, D195 release collect/order/coalesce, counters) with events arriving
after publish going to the next generation; D218 makes task state/progress authoritative for
STUCK/STARVED judgment; D223 separates 61499 event routing from D194 task-event latches via
an explicit host adapter.

**I/O, force, stop and safety.** D153/D174 fix host I/O order and stop quiescence; D189 fixes
trusted-manifest-only safe values/readback timing; D193 defines bus manifest/heartbeat/stale
rules; D214 makes force authoritative only at defined observation points (snapshot publish,
egress/final write/readback, stop, debug/audit reads) while the raw live array is a working
buffer, with gateway serialization and dropped-write semantics; D217 stores LTIME force as
complete adjacent 4-byte slot pairs under one bounded short section (control block stays
1KB/256-slot mask); D210 defines OS-port stop phases and atomic single-winner primary/
secondary cause arbitration; D211 requires an independent clock/power-domain hardware safety
supervisor on real-output ports (external watchdog/SBC/safe output stage) driving declared
safe outputs on heartbeat/host/CPU/clock/power/native-block loss, with cause persistence and
refusal to drive real outputs without it (not safety certification); D220 adds one-shot
stop-readback status capture after the final output write via a dedicated stopped-status API/
record (not a normal input snapshot; D179 timeout does no readback).

**Lifecycle, update, security and audit.** D197/D212 require every cold/reset path to clear
force, with boot token/epoch and reset cause from protected reset-surviving hardware storage
(token changes on every reset, stays only same-power-cycle reload; ambiguous causes unknown;
host/tool caches cleared and re-apply audited; stale debug/force fenced). D199/D208/D209
limit warm update to compatible layouts/roles with preallocated resource reuse, image/version
epoch, peak-RAM budget, automatic preservation of whole signal array/force/tick/boot token/
control fields, pinning of old image during D205 trial, and stop+full reload for incompatible
changes; explicit rollback is a controlled switch preserving current signals/force/tick, not
snapshot rewind. D204 makes the deployment manifest a signed artifact bound to image hash/
version/epoch through D167 trust; D205 adds independent security-version floor advanced only
after persisted trial health confirmation (rollback only in trial window; old lower images
rejected unless re-signed higher); D206 commits warm update through a single-use prepared
capability with revalidation/fencing, gateway serialization, immutable staging, and durable
write-ahead audit before swap/result after; D207 splits synchronous durable append-only
tamper-evident fail-closed privileged audit (never dropped; disk/fsync failure blocks ops;
host time + controller tick) from asynchronous RT-safe droppable diagnostic/telemetry (never
audit evidence; explicit loss counters/alerts). D191 places all privileged operations behind
the authenticated/authorized/replay-protected host gateway.

**Errors, observability, debug and traceability.** D202 canonicalizes v2 errors; D224 fixes
type boundaries; D186/D225 fix the 32-byte ring v2 record, append-only kind/domain/status/
payload registry with reserved partitions, explicit timeline/epoch markers plus host-side
tick-to-clock mapping metadata (core never reads wall clock), and layered loss accounting
(ring overwrite/truncation, per-reader gap, pre-ring source/adapter drops) with D176 snapshot/
accessor APIs; D207 keeps diagnostics separate from privileged audit. D219 splits debug access
into running published views/snapshots, authoritative PAUSED/STOPPED snapshots via API, and
API-only mutation through D191/D207 gateway/audit (raw ctx/live offsets authoritative only
suspended/stopped; complete public API/bindings/DAP surface listed; typed validation D224).
D226 adds one machine-readable ruling ledger keyed by D-ID plus `gate-traceability` with
status/implementation/test/evidence/docs/deferred-unlock fields, generated views and C0
negative proof, integrated with C0/C5/check.sh/CI; formal requirements tooling stays deferred.

### Governance, compliance and delivery contracts added by D227-D257 (informative; implementation owed)

The per-ruling notes under Open (D227-D257) are the detailed direction; this summary sets the
architecture-level boundaries so the design docs and implementation slices have one map.

- **Authority and licensing.** Versioned contracts (`contracts/opendiads-bc.md` v1,
  `contracts/opendiads-bc-v2.md` v2) are the sole normative specification; decisions record
  rationale/history, architecture is informative, and header/bindings are checked projections
  (D229). Main repo remains Apache-2.0 and `OpenDIADS-RTE`/vendored C89 stays MIT with
  attribution/NOTICE and fail-closed license/provenance gates owed (D228).
- **Product baseline.** v2 is the sole mainline; early v1 is an unsupported prototype reference
  with the cleanup trigger in backlog R (D231). The shipped simulator and steel target use the
  same C89 core via a safe wrapper; Rust `Interp` is test-only (D232). The steel/Renode
  cross-target leg is first-class in `check.sh` and required provisioned CI/release (D233).
- **Data ownership and lifecycle.** Host owns storage; core validates then owns lifecycle
  zeroing, fail-closed on validation failure (D234). D221's lifecycle matrix and force-preserve/
  overlay order govern v2; existing v1 code fixes remain owed.
- **Delivery gates.** Every gate leg is explicit `ok`/`skip`/`fail`, skips are never `ok`, and CI
  runs the same strict script with provisioned pinned tools, artifacts and C0 negative
  self-tests (D235). C4 fully generates host layers from `.agents/` with committed deterministic
  `.mcp.json` and fresh-clone checks (D236). Main repo and RTE stay separate repos coordinated
  by slices with a lockstep manifest and coupled contract/header/vendor/bindings/pin gates
  (D237). Traceability uses the versioned JSON ledger and stdlib gate (D230/D226); present state
  has one machine-readable source with generated/validated views (D227).
- **Security, safety and untrusted input.** The versioned threat model, key/session/auth/replay
  contract, safety-stop priority over gateway/audit blocking, diagnostic privacy/secure-by-default
  endpoints, and untrusted input/path/resource confinement are ruled in D238-D242. The independent
  safety supervisor acceptance contract and its active-through-OTA policy are D245; all of these
  stay outside the security-agnostic core and require host/port/gateway implementations and tests
  owed.
- **Quality and interoperability.** Per-target NFR budgets/profiles with evidence and admission
  gates are D246; layered verification tiers with sanitizer/static/Miri/32-bit/fuzz-smoke/
  hermetic/artifacts/C0 and nightly heavy tiers are D247; layered standards/interoperability
  with explicit subset profiles and no unsupported conformance claims is D244; only the C89 core
  is standards-neutral and L1 compilers/host adapters carry language/protocol profiles.
- **Docs, community and slices.** Documentation/context budgets, generated indexes, verse
  decision archive chunks and pruning are D248; community/release/supply-chain baseline is D249;
  audience-separated user docs plus public status are D250. Implementation proceeds by an
  explicit dependency DAG with a permanent walking-skeleton first slice, small owner-assigned
  self-contained slices, DoD/acceptance/rollback and D230 ledger rows; standards/host adapters,
  real-hardware NFR measurements and certification preparation may run parallel/deferred but must
  not block the walking skeleton (D251).

## 61499 execution model (D25)

ECC is a compile target, not a core mechanism. The compiler lowers each FB's ECC into the
plain instruction stream (transitions = CMP/JZ/JMP; action bodies = sequential code;
instance state = signal slots, the D18 precedent). The host scheduler routes events per
the D21 connection tables: an event becomes "enter at the target state's entry label, run
one pass to HALT" (M3 single-pass shape). The C89 core never grows ECC machinery (D223 confirms the core never implements ECC
execution/event routing/object tables); the MCU tier runs the same stream with a minimal
bare-metal router — routing is execution, not a management plane, so D17 holds. D223 places
61499 FB type/instance/event/data-connection/ECC object tables at host/L5 or a future
separately ruled v3/extension schema (D188 TLV or host config), with host event queues/routing
interacting with D194 task-event latches through an explicit adapter (no hidden shared
state).
Equivalence across the matrix is checked by cross-target goldens (R-5): the same `.hex`
must produce identical output on every tier (today g003 has run on arm-cm under Renode; the
script is not in a gate yet). "One program. Simulator and steel." is this
mechanism, not a slogan: the simulator persona and the steel persona run the same VM code.

## Scheduling model

Words in this section have one meaning each: tick, core, release and insertion order (D115).

Two schedulers, one per side of the line. The **core** scheduler (D76-D226, with D101 never
minted; C, `src/task.c`) decides which program runs next inside one controller; the **host** event
tier (D22, L5) decides which controller-level event runs next. The core scheduler is itself split
(D103): `src/task.c` decides **who runs**, and a port may supply **how execution moves** from one
task to another, because that differs between bare metal and an OS-backed port.

### Core task scheduler (D76-D226)

Ruled, not yet built: `src/task.c` does not exist yet. `src/sched.c` still runs one program's pass
from start to end; D93 item 5 ruled that it gains a step-limited loop, which `task.c` drives.
Nothing in this section is code yet.

| Question | Ruling |
|---|---|
| **TIME** | |
| What the scheduler counts | ticks, never a clock (D83). One call is one tick; a period is a whole number of ticks. A microsecond clock reading is a different thing and has its own name (D115). Bare-metal shape; on an OS port the task's period is timed by the OS (D135) |
| Who paces the ticks | the HOST (D109; bare-metal shape, OS ports use per-task OS timers, D135). It keeps a scheduled start and advances it by one tick length per tick, never from "now". After a stall it emits ONE tick, jumps the schedule forward and records how many were skipped; it never replays ticks. Bare metal polls the clock, FreeRTOS uses one high-priority host task, an OS host sleeps; the algorithm is the same. Each port owes `ports/<plat>/test_late_tick.c` The host header lists every duty the rulings give a host, in one comment (D125) |
| What a bare-metal clock is | a SysTick interrupt every millisecond and a handler's count; the shim clock adds the counter's fraction. It does not depend on how often it is read (D127), which withdraws D83 item 4's 233 ms limit for that port. The shim clock's unit is the platform tick, not microseconds: the shim declares the length of one count, and a microsecond port declares a length of 1 (D134) |
| What a timer's time is | TICKS, never a wall-clock timestamp (D133). There is ONE controller-wide tick count in the host-owned control block (D151) held as 64-bit `odi_u64` (D175, D180), advanced by a single host/port tick authority; bare-metal host tick pacing advances it per tick, OS per-task timers only release tasks and are not separate time bases (each release is stamped with the current tick at report time under the short section; same-tick releases ordered by priority then task-table order D115/D107). Every task and program reads the same count through the D143 seam; all readers copy the 64-bit value under the short critical section; no `odi_vm_ctx` carries a tick field. TIMER (TON/TOF) and any program-visible elapsed time convert it with the tick length (a v2 spec item; conversion overflow/negative rules under next timer-arithmetic ruling). The host supplies no timestamp and no port needs a microsecond clock for a timer. D18's `ctx->now` sentence is replaced |
| Two different counts | a late TICK is a host-level event, counted by the host (D109). A late RELEASE is a task-level event, skipped and counted per task (D84). Neither is replayed |
| **READY** | |
| What a task is | a list of one or more programs and a schedule (D122). The task runs its programs in task-table order, and one run through all of them is its pass. Every rule in this table is about the task as a whole: period, priority, preemption, the instruction bound and the stuck count. Each program keeps its own `odi_vm_ctx`. Within one pass a program does not see what the previous program of the same task wrote, because it reads the per-tick snapshot (D117); a value passed between two programs of one task inside one pass is owed (D122 item 8) |
| How a task becomes ready | two ways, and both are a RELEASE (D115): a period release, when its period has elapsed (D83), or an event release, when an event bound to it was raised (D107). Either way the task is then an ordinary ready task |
| What an event carries | nothing (D112). An event is a trigger only. The task reads what happened from the signal array, so a change that raised an event is visible no earlier than the next input-image boundary snapshot (D150; the next tick on bare metal), and a signal that changes twice inside one tick shows only its last value |
| An event while its task is ready, running or paused | counted and discarded, never queued and never kept until resume (D107; for a paused task, D111 item 3) |
| Event latch and counters | Each event-bound task has one `pending` bit (D177 control/status word or D176 event-state field) plus `events_raised`/`events_coalesced`/`events_discarded` counters (D149/D190 accessors); raise when not ready/running/paused sets pending (or coalesces if already set), raise while ready/running/paused only counts discard; no event payload (D112) and no per-task queue. At each input-image boundary the host publishes the snapshot then atomically consumes pending in task-table order: not-ready task clears pending and gets one event release; already ready/running/paused (including same-boundary period release) clears pending and counts discard; same-boundary period+event release yields one ready; events raised after boundary snapshot latch to next boundary; reload clears pending/counters, pause never retains, stopped raises rejected/ignored, power cycle clears (D194); the single D216 tick-boundary coordinator consumes pending atomically in task-table order during the boundary transaction with period releases; events arriving after publish/during the transaction go to the next generation; D223 keeps 61499 host event routing outside this latch |
| **ORDER** | |
| Priority | derived from the period by default (shorter period, higher priority); a declared number overrides it; **0 is highest**, range 0-48, out of range rejected rather than clamped (D92). An override forfeits the rate-monotonic bound, and the loader warns. On an OS port the port maps 0 to the OS's highest thread priority with lossless levels (D146) |
| Priority of an event task | stated, never derived (D113). An event-triggered task has no period to derive from, so an empty priority field is a load error that names the task. The editor may suggest a value, but it is written into the task table; the runtime holds no default |
| Equal priorities | task-table order decides initial and cyclic order (D115 item 5); at a slice end they rotate in cyclic task-table order, so peers cannot starve each other (D147). The loader must not reorder the table. On an OS port peers share one OS priority level and use OS time slicing / round-robin with OS-defined order; cyclic task-table order is a bare-metal guarantee (D172) |
| Cores | one CPU core implemented; every task's CPU core number is 0 and the loader rejects any other (D82). One scheduler per CPU core with no shared state is the model (D77), unbuilt. On a multi-core host the host pins every task thread to one core (D135) |
| Multi-core reservation | v2 task table keeps a core-id field (one task bound to one core at configuration; one scheduler per core; no runtime migration) (D77, D79, D166); today the implementation/loader accepts core 0 only and rejects non-zero with a load error (D82, D166); future multi-core shape reserved in docs (per-core task table/counters/clock/tick, per-core or serialized ring, cross-core signal writes default forbidden/port protection, start/stop/fault coordination and pinning by port/OS, partitioning owned by OS) (D78, D102, D135, D143, D144, D148, D149, D151, D166); enabling >0 requires a real target/port and uses D164 extension if extra descriptors are needed |
| **RUNNING** | |
| Preemption | at a **step boundary** (D93). Each task keeps ONE instruction count, per pass (D108 item 1); the steps since it was last dispatched are that count minus a mark written at dispatch (D121 item 2). When that difference reaches the quantum N the scheduler switches to a ready higher-priority task, or to the next ready equal-priority task in cyclic task-table order (D147; bare metal; OS ports use D172). Switching is choosing another `odi_vm_ctx`, so no assembly and no stack switch. N is a field of the task table (D121 item 4), a number of steps, and its value is not measured. Bare-metal shape; on an OS port the OS scheduler preempts at its own point and the quantum is not used (D135) |
| The switch | the PORT's (D103). On bare metal and in a single-threaded host it is a pointer swap; an OS port runs one OS thread per IEC task and the OS scheduler switches (D135). Bare metal switches only at the step boundary |
| What a running task reads | the host copies inputs into an immutable D213 snapshot buffer from the bounded host/caller-owned pool at the tick boundary after bus copy and D214 force overlay (D150/D174/D213); each task pins the latest published generation at release and releases the pin at pass end/next required boundary/fault/pause/stop/reload; a pass never sees a half-written input. If no buffer is free, the boundary is skipped/coalesced with lost/coalesced counters/status/ring, pinned snapshots stay valid, D194 pending waits for the next successful publish; bare metal keeps the single D93 snapshot. On OS ports each task copies/pins at its own release with per-task I/O semantics and no default controller-wide frame (D135/D152); the promise is per TICK, not per pass (D117); forced slots are overlaid at observation points (D214), and a task stopped between output writes leaves a partial live frame (D100) unless the program uses the D140/D154 handshake |
| What a running task writes | the live array, one signal at a time. Outputs are NOT made consistent by the snapshot: a task stopped between two output writes leaves a **partial frame** that other tasks read at the next tick (D100) Bus inputs: the host finishes copying the bus image before the snapshot; the latest value wins for every signal; the core defines no maximum input age (D139) A protocol persona reads this live array: one slot is single-store atomic, a multi-slot frame is not; a coherent frame is the program's handshake flag; a host output image is owed with the first bus persona that needs one (D140) |
| Event order on one step | fault, then breakpoint or pause, then preemption (D93 addendum 2): a pause is observable by a person, a preemption is not, so the visible stop wins and the preemption waits one quantum |
| Instruction bound | per task, per pass, and NOT reset by preemption (D108 item 1). Exceeding it sets `ODI_BC_ERR_WATCHDOG` and halts (D80, amending D27's time budget). It covers the whole pass, across all of a task's programs (D122 item 4), and is a last line against a task that never ends; the bound and the quantum are fields of the task table, and the loader rejects a bound that is not larger than the quantum N (D108 item 7, made checkable by D121 items 4-5). The bound is compared at EVERY step boundary, so the overshoot is zero; the quantum decides at the slice end (D132). On an OS port the quantum is not used and the bound is still checked at every step in the task's own thread (D135) |
| Release while still in pass | skipped, never queued and never abandoned; counted, with the first pass exempt (D84). The task finishes its current pass and waits for its next release |
| Stuck and starved | STUCK: across ten consecutive period releases of its own that do not find it paused, a task executed no instruction (D116, amended by D129). The D216 coordinator judges progress from authoritative D218 task state/progress across releases rather than a stale snapshot; STUCK requires interpreted opportunity/state confirmation and no authoritative progress increase across ten consecutive non-paused first-pass-exempt releases, then D119/D94 stops and names the task. Inability to confirm within the bound records the cause/fault-safe path and never guesses. Paused, READY-not-dispatched and native-block tasks are not false-stuck; busy/starved/unscheduled are distinct (D218). A release that finds the task PAUSED is not counted and reads nothing; a RESUME restarts the count at zero; a task that is paused and never resumed is never stuck (D129). STARVED: a task released ten times or more without finishing its pass while it IS still executing. That is a fault of the schedule, not of the task: it is recorded in the skipped-release count (D84) and the controller keeps running. The first pass of a task is exempt from both. Ten is the reference runtime's number, not measured here, and becomes one task-table field; D218 authoritative task-state/state values READY/RUNNING/IN_NATIVE_BLOCK/PAUSED/STOPPED/UNSCHEDULED and publish-request/ack semantics apply |
| **STOP AND FAULT** | |
| What stops the controller | four causes: a task fault (D94), an exceeded instruction bound (D80), a stuck task (D116), and a stop the host requests (D119). The stop itself is one, and every cause takes the same path (D110, D119) |
| One task faults | the controller stops on that tick, the task/error are recorded, and the D110/D210/D220 stop path runs: bus quiesce, stop/join (D148 deadline; D179 timeout leaves outputs to D211 supervisor), unforced signals take declared safe/zero + forced hold, one final write, one-shot stop-readback status (D220), then only status/fault/audit. A fault is never isolated to one task (D94, superseding D85 items 1-3). On an OS port a controller-wide stop flag is set; each thread stops at its next step; no thread is killed; host joins every thread (D135/D210) |
| The stop itself, for every cause | no new dispatch and no next-step execution after stop is observed (D110/D119, scoped by D210: OS ports have stop-initiated/in-flight-window/stopped phases, atomic primary/secondary cause arbitration, D153 bus quiesce so in-flight writes never egress, join/D179 final state). The tick ENDS at the step where the cause is observed: no other task is dispatched and a preempted task is not resumed. OS ports: another thread may execute further steps before it sees the stop flag; the end state is the same stopped state (D135). D210 defines stop-initiated/in-flight-window/stopped phases, immediate bus quiesce, atomic single-winner primary/secondary cause arbitration, next-step thread exit/native-block return and join; normal joined stop quiesces, stops/joins, writes unforced safe/zero and forced hold once, then captures one-shot D220 stop-readback status (past-D153 explicit status exception) and allows only status/fault/audit afterward. D179 join timeout does no host fill/final write/readback and hands to D211 supervisor. Stopped input snapshot/D213 pool/per-task/ctx state validity follows D221; cause and post-mortem counters survive until explicit reload/reset (D119/D120/D195); no tidy-up pass exists |
| A stop the host requests | the host asks between ticks; it takes effect at the first step of the next tick and no task runs in that tick. There is no grace period: a running pass is interrupted, because the core reads no clock (D83) and cannot wait. The hold time after the zero is decided when a port writes real outputs (D86 item 4, D119) |
| What zero means | a controller stop writes every signal WITHOUT a force mark to its declared per-signal safe value, default zero through the existing fill function (D86, amended by D130, D169); a forced signal keeps its forced value through the stop and same-power-cycle reload (D130; a power cycle clears force D168). Zero is a **defined** value, not a proven safe one: whether it is safe belongs to the machine; v2 declares optional per-signal safe values and output readback in the manifest, applied by host/port (D100, D169) |
| Load | v1 zeroes every signal through `odi_hal_signal_init` (D87). v2 load/init/reload/reset APIs zero all valid caller-owned state before arming per D221 matrix: signal array declared slots incl complete LTIME pairs, 16-entry register block, D213 snapshot pool entries/pins/validity, running/stop-readback validity, ctx execution state (pc/flags/err/halted/breakpoints/pause) and D218 task state/counters/pending/progress/control bits; host provides valid storage/lifetime and no longer must pre-zero v2 load buffers; rejected load stays un-armed with no partial mutation (D198/D221); frozen v1 legacy behavior unchanged |
| First pass | no mechanism; a program marks its own first pass with a signal that starts at 0 (D88). The first pass is exempt from the overrun count (D84) and from the stuck count (D108) |
| **PAUSE AND DEBUG** | |
| Breakpoint | pauses the task that hit it; every other task and the tick continue (D89). Its skipped releases go to a **separate** counter, never the overrun count, and only a resume clears `pause` (D95) After a hit and a resume the first step executes without a breakpoint check; the same address fires again only when pc leaves and returns (a pass start hits once per pass) (D142) |
| A paused task | is out of the schedule until resumed (D111). It does not run, cannot preempt, and is not preempted. Its period releases and its events are counted and gone; none is kept until resume |
| Resume | continues from the step where the task stopped, at its own priority, and finishes the pass it was in (D111). What it missed is not made up |
| Reload | clears every breakpoint, the pause flag and every per-task counter (D111 item 5). A reload is a new run, and breakpoints set against the previous run are not carried over. The reload does NOT clear the diagnostic ring/log/audit (D120/D221) and the force marks are NOT cleared: a forced signal stays forced across same-power-cycle reload until host releases it (D126/D130/D197); D221 resets signals/registers/execution state/counters/pending/snapshot/readback and host overlays forced values (complete LTIME pairs D217) before the first snapshot/egress. Warm update resets internals/counters but preserves whole signal array/force/tick/boot token/control fields when layout/roles match (D208/D209); boot token/epoch and reset cause come from protected storage and fence stale host caches (D212); power cycle/reset clears force and tick |
| Restart after a stop | the runtime never restarts itself. The controller stays stopped until the HOST reloads an image at an explicit request, which may come from a person or from the host's own policy; the runtime does not tell them apart. So whether a machine restarts by itself is a property of its host. A record that survives a power loss is owed with the first hardware port | D120 At power-up or reset the HOST loads the boot image (the last image loaded successfully) and starts it (D138); storage is the port's, owed with the first real hardware port; D120 item 1 covers a stop within a power cycle; D221 defines cold/reset/reload/stop/timeout/fault/warm/rollback state transitions; D167/D204/D205/D212 govern signed boot, deployment manifest, anti-rollback floor and protected boot token/reset cause; D211 hardware supervisor keeps outputs safe until explicit reset/recovery, no auto restart (D120) |
| **RULES THAT HOLD EVERYWHERE** | |
| Where the scheduler lives | `src/task.c`, in the core, beside `sched.c`; never in a port (D76). It makes no OS call. On an OS port the OS scheduler chooses the preemption order while the task table supplies periods, priorities and the instruction bound (D135). The HOST reads what it needs for its duties through accessor functions the core supplies: the task count, each task's period, priority, instruction count and pause state, and the releases of a tick; a host never parses the image's task table and the core never calls back into a host (D131). |
| Context layout | D157 header (`u32 struct_size`@0 + `u32 abi_version`@4) applies only to pointer-passed public ABI structs (ctx, control block, future public API option/request structs), with an exact `(abi_version, struct_size)` compatibility table: newer library accepts listed old pairs (known prefix, optional defaults, required-missing rejected), any unlisted/newer/larger/misaligned pair rejected with ABI error; serialized/storage/embedded structures (`odi_ring_record`, `odi_ring`, `odi_u64`/`odi_i64`) are excluded and keep their own format/value rules (D157, D176); D200 supersedes the D157 ctx sizes: the v2 ctx keeps this D157 header and fields, appends one `odi_runtime *runtime` pointer, and publishes exact new 32/64-bit sizes/offsets in the D171 layout table; runtime links (control block, input snapshot, per-task state/epoch) live in the separately versioned `odi_runtime` exact-pair struct; headerless v1 ctx is served only by explicit legacy v1 entries, never as a D176 pair; chosen by `target_pointer_width`; cross-width FFI out of scope (D38, D136, D157, D176, D200) |
| Task counters | Core task layer owns all per-task counters as `odi_u32` saturating counters (increment stops at 0xFFFFFFFF, no wrap; never decrease except reset scope): releases, busy skips, pause skips, stuck/no-progress window, overrun/starvation, per-pass instruction count, dispatch mark, events_raised/coalesced/discarded (D194); core state/control-block fields under D176/D177/D190, readable only via D190 accessors (latest published snapshot). Release-report API called by host/port timer/tick once per due release with task validation, executed under D143/D173 short section/atomic rule: atomically increments releases and applies D84 busy-skip, D95/D111 pause-skip, D116/D129 stuck/starved/overrun and ready/pending updates in the same order as dispatch; same-boundary reports in priority then task-table order (D115/D172); duplicate reports ordinary releases; stopped/not-loaded reports rejected D187 and no counter change; scheduler/dispatch never race increments. Executing task keeps authoritative local per-pass instruction count (D80/D132 bound uses local); publishes delta/absolute to shared count under seam at dispatch/slice boundary (bare metal), pass end, pause/fault/stop, each controller tick boundary while running, and when release/accessor path sets publish-request bit (observed at next step boundary); dispatch writes mark at dispatch; per-pass count/mark reset each pass. Accessors return latest published snapshot (granularity bounded by current step/slice/native-block window D114). Reload resets all counters/marks/events/publish state via core reset path D111; stop preserves counters for post-mortem until reload D119/D120; power cycle/control-block reset clears D190/D168; host keeps tick schedule/late-tick/skipped-tick counts host-owned (D109/D149, D195) |
| Control block | Public fixed layout under D176 (leading struct_size/abi_version exact pair): 64-bit `odi_u64` tick (D180), controller stop/request atomic word (D177), stop cause/status (D145/D179/D210), reset_cause + boot_token/boot_epoch (D197/D212), image/version epoch (D208), dropped-write count u32, 256-bit force-mask bitmap (8 x u32 atomic), forced values for 256 signals (1KB, D178), reserved zero; one host-owned block per controller, reachable through the ctx's D200 runtime pointer (control block attached to the `odi_runtime` struct; D145/D176/D200); host allocates/zero-initializes/init header/attaches before run, block outlives run/stop/same-power-cycle reload/join-timeout (D179), reload keeps force/tick while per-task counters clear, power cycle/reset clears via init/reset; NULL allowed only legacy v1 single-program mode not using v2 features, invalid/NULL header returns D187 ABI error and is never dereferenced. Core accessor/mutator API in `opendiads_bc.h` (no heap/callbacks/varargs, u8 status codes): init/reset/validate, tick get/advance, force mask/value/dropped-count access, stop request/cause get/set, D131 task count/period/priority/instruction count/pause/counters/release queries, release reporting (D149); each call self-synchronizes via D143/D173 seam (short section/atomic, 64-bit pairs consistent), thread-safe, short section never spans VM step/pass, no host callback, outputs written only on success (D131, D145, D190) |
| Shared signal | one writing CPU core by default, rejected at load otherwise; protection, if ever needed, comes from an optional port pair. The runtime core itself holds no lock (D78, D99) |
| Global variables | declared in a VARIABLE TABLE that is part of the image (format v2, with the task table). One row per global: name, type, signal index (the type code is one byte; the v2 list is BOOL, INT, DINT, REAL, TIME one 4-byte slot each plus LTIME two adjacent 4-byte slots/8-byte variable, D137 amended D161). The loader checks it in one pass: a name once, an index to one variable, a supported type. So two programs that put different variables on one index are refused at load. The debugger reads names from it; the core never reads it and keeps addressing signals by index (D123). The SIGNAL array stays host-owned and outside the image (D33): the table names its slots The contract lists the variable-table load rules as owed with format v2 (D124) |
| Types | image v2 supports BOOL, INT, DINT, REAL, TIME (one 1-byte type code, one 4-byte slot each; TIME is unsigned 32-bit milliseconds) plus LTIME (unsigned 64-bit nanoseconds, two adjacent 4-byte slots/8-byte typed variable; pair/range/overlap load-checked; shared LTIME signal accesses copy both words under the short critical section D182) (D137, D161 amended D181, D182); 64-bit values (LTIME, ring sequence, wide constants) are pure C89 two-word `odi_i64`/`odi_u64` types (two u32 fields lo/hi, low word first, 4-byte aligned, core helper operations; D175); no runtime type checking; REAL is IEEE 754 binary32 in its 4-byte slot/32-bit register with explicit typed opcodes, fixed round-to-nearest-even, no traps, canonical qNaN `0x7FC00000`, subnormals/signed zeros per IEEE, IEEE ordered/unordered comparisons and IEC 60559 conversions with `ODI_BC_ERR_REAL_RANGE` on NaN/out-of-range, no bank/tag; core pure C89 soft-float reference, hardware FPU ports must be bit-identical and save/restore FPU context (D162, D183); LREAL, STRING, DATE/TOD/DT, bit strings, arrays, structures and enums are v3. D224 keeps numeric faults strict fail-fast (integer DIV0 and REAL->INT/DINT NaN/Inf/out-of-range latch D202 errors and follow D94/D119 stop, no silent saturation) and fixes per-type valid values/conversions (BOOL canonical 0/1 handling, INT/DINT 2s-complement bit patterns, TIME u32, LTIME complete pairs, REAL any binary32 pattern preserving bits with canonical arithmetic qNaN, extension descriptors D188); loader validates tables/typed descriptors/slot widths/LTIME pairs/FB-native declarations/safe-readback-force types, typed debug/force/safe/readback APIs reject illegal values with D202 errors, untagged VM trusts signed/verified production images and trusted compiler (unsigned only explicit non-production simulation) |
| Capacity and RAM budget | Structural maxima fixed in contract: task_count u16 (max 65535), program_count/ programs_per_task u16, variable_count u16 (<=256), signal slots u16 (max 256, LTIME=2 slots), constant_count u32 capped <=65536, extension_count u32, task/program IDs u16, priority 0-48, ring capacity u32 host/platform-declared. Public `odi_runtime_caps` struct under D176 (struct_size/abi_version exact pair; fields max_tasks/max_programs_per_task/max_programs/max_variables/max_constants/max_extensions/max_signal_slots/max_ring_records + port priority/peer capability declarations) is obtained by the host from port/platform declaration and passed to v2 load/init; core never calls port; NULL only legacy v1 load, invalid/above-structural caps rejected. Loader validates all task/program/variable/constant/extension/signal-slot counts and priority/peer rules against structural maxima and caps with distinct D187 zone errors before arming ctx; ring capacity checked by host/port/deploy against max_ring_records. Each port publishes measured fixed+per-item RAM table (README/platform): fixed core/control block (D190 ~1KB+ forced values), optional output image, per program ctx (48/64B), per task (bare-metal ctx+snapshot+shared stack; OS ctx+snapshot+measured thread stack/TCB/TLS/FPU context), per signal slot 4B (LTIME 8B), per constant 4B, per extension byte, per ring record 32B (D186), protocol buffers -- measured/tool-derived numbers, no ~1KB stack guess; old 20KB board count replaced by formula example. Host/deployment tool computes fixed+sum(per-item) from platform.yaml and rejects over-RAM-budget before deployment separately; core allocates nothing. 256-signal cap/TIME-slot rules stand (D163, D192); D213 adds snapshot-pool size (pinned readers <= task_count, max one pin/task, plus publisher working/latest/spares) declared/validated in D192/platform/deployment; D223 adds standard-FB instance state, native-block state/registry and bounded CALL stack/frame storage per caps/table; D208 adds warm-update peak RAM (old+new image/tables+staging/preserve buffers); all measured/per-item figures owed |
| Format extension mechanism | Strict TLV extension section (D164, D188): type codes 0x01 BOOL, 0x02 INT, 0x03 DINT, 0x04 REAL, 0x05 TIME, 0x06 LTIME, 0x07-0x7F reserved standard scalars, 0x80-0xEF standard structured/extensions, 0xF0-0xFF vendor; v2 header `ext_off/ext_len/ext_count` (u32 LE, alignment 4, overflow-safe bounds/no-overlap, covered by image_sum, count/len consistent); records 4-byte aligned, sorted ascending unique tags, 8-byte header `tag u16 LE, flags u8=0, reserved u8=0, length u32 LE` (>=8, multiple of 4, total incl header), tag 0 reserved; unknown tag/type/version and undeclared vendor extensions rejected (vendor only via build/port registry with validator; no optional-skip in v2); base variable rows reference valid implemented extension descriptors; payload self-contained/no absolute pointers; D30 reserved opcodes stay rejected; D187 error codes; parser/registry/tests owed |
| Boot integrity / secure boot | Real hardware boots only a signed boot container (image + version/anti-rollback counter + signature) verified by the port/bootloader with a hardware root of trust (OTP/secure element/TPM public-key hash); updates authenticate/verify before applying, write inactive slot and switch after success with A/B last-good fallback; verification/load failure stays STOPPED in port safe state, no auto-retry, failure recorded, explicit recovery only; FNV remains accidental-corruption only, core does no crypto/OS; explicit unsigned non-production simulation mode (D100, D138, D167). D204 makes the deployment manifest a separately signed artifact bound to exact image hash/version/epoch and verified through this trust chain before applying declarations (unsigned only explicit non-production simulation); D205 adds independent monotonic security-version floor in protected storage, persisted trial window, health-confirmation-only floor advance, trial-window rollback to previous known-good slot, post-confirm rejection of lower security versions unless re-signed higher; D212 requires protected reset-surviving boot token/epoch and reset cause fencing stale capabilities/caches (ambiguous cause unknown), with hardware safety supervisor D211 keeping real outputs safe until explicit reset/recovery; boot/manifest/floor/token tests and port implementations owed |
| Online change / warm update | Host/L4a-orchestrated whole-controller update, never a persistent mixed old/new version across tasks or programs. D199/D208/D209: warm update is allowed only for layout/role-compatible images (same task/program/variable/signal/priority/stack/task-state/ctx layout, signal array shape/LTIME pair layout, compatible D193/D204 bus slot/direction table, same per-slot forceability/direction/readback/status/safe-target roles); incompatible topology/role rejects with a D202 error and falls back to stop+full reload (or explicit audited force clear), no per-slot preserve declaration. Prepare validates new image (D167 signature, D184 image_sum, D188 extension, D192 caps, D193/D204 manifest, D187 errors, auth D191) while old image runs; any pre-quiesce failure leaves old state untouched. Commit is a separate D191/D206 privileged request using a single-use prepared capability bound to image/manifest/old-image/version/epoch/boot-token/session/preserve/nonce/expiry, revalidating session freshness/revocation/replay/expiry and unchanged boot-token/old-image/epoch; gateway serializes privileged ops and blocks concurrent force/write/debug/stop/update; host/bus/ring/control are quiesced and a durable write-ahead `commit-intent` audit is confirmed before swap, `commit-result` after swap (failure enters stopped/port safe state). Resources are caller/host-owned and preallocated/reused (task slots/ctx/state/counters/event latches/register blocks/OS stacks/TBC/TLS/FPU contexts; no allocation/creation after quiesce); commit at one tick boundary pauses releases, quiesces/joins at safe step/pass boundaries (D148 deadline), swaps image/code/constants/variable/task/instance tables/state/image+version epoch in one short seam section; no pass at boundary; new image starts next tick. Compatible update automatically preserves whole signal array values, all same-power-cycle force marks/values (complete LTIME pairs), controller tick, boot_token/reset_cause and applicable control fields; task/program internals (pc/regs/flags/err/halted/breakpoints/pause/counters/event latches/D213 pool generation) reset; old image/tables pinned read-only through D205 trial/rollback decision. Pre-quiesce failure/abort leaves old untouched; quiesce/join timeout -> D148/D179/D211 stop-safe (no host fill/final write/readback, port/hardware supervisor owns outputs, memory held), not abort-to-old; post-commit fault follows D94 stop, no auto rollback; explicit rollback only in D205 trial window to previous known-good (or re-signed higher-security image) as another validated/fenced/audited controlled switch preserving current signals/force/tick/control fields, not snapshot rewind. D204 signed deployment manifest binds to exact image hash/version/epoch; D205 independent monotonic security floor advances only after persisted trial health confirmation, rejects lower-security old images unless re-signed higher; D212 boot token/epoch fences stale capabilities/caches. Core minimal hooks validate/swap/preserve-copy; hooks/declarations/checkers/peak-RAM formula/APIs/tests owed (D17, D165, D199, D204-D209, D212) |
| A forced signal | holds the value the host forced, until the host releases it. The host owns one force mark per signal and its forced value; a program's write to a marked signal is dropped and counted by the core SIG-write filter (256-bit atomic force-mask word in the D145 control block; D118, D178), never a fault; D214 makes force authoritative only at defined observation points (snapshot publication, bus egress/final write/readback, stop safe fill/final write, debug/monitor/audit reads, D213 snapshot readers): host writes forced value (complete LTIME pair D217) then release barrier then mark, reverses clear ordering, overlays every marked slot (incl complete LTIME pairs) before each observation point; raw live array is a task working buffer, not authoritative for forced slots, and raw direct reads are non-authoritative. Dropped-write count increments once per dropped SIG write observing mask set (race-past writes not counted); host/gateway serializes force ops with snapshot/egress/stop/commit. D217 LTIME force uses two adjacent 4-byte slots with both mask bits and both value words set/cleared/read/overlaid atomically under one bounded D215 short section; control block stays 1KB/256-slot mask; loader/API/debug/UI reject/flag half-pairs. D191/D207 require authenticated gateway + durable synchronous privileged audit for every force/clear (allowed or denied) with host time/controller tick/timeline correlation (D212/D225), ruled not built; D219/D224 debug/force APIs are typed and validate values. A reload does not release force (D126); a controller stop zeroes every unforced signal to declared safe/zero and holds forced values (D130/D169); cold/reset clears force (D168/D197/D212) |
| Force persistence | Every cold/reset path (power-on/power loss, external/hardware reset, watchdog reset, software reset, brown-out, controller restart) clears force marks/forced values via D190 control-block reset/init and starts with no force; only an explicit same-power-cycle image reload without control-block reset keeps force marks/values and continuous tick (D126/D168; per-task counters clear D111); stop holds forced outputs (D130); ports with retained/battery/NOV-RAM RAM still zero/reinit force storage on cold/reset (no persistence). Control block/D190 accessors expose port/init-provided `reset_cause` and `boot_token`/`boot_epoch` (unchanged across reload, changed on cold/reset; unknown/token mismatch -> conservative clear); host/tool compares token/reset cause and actual force mask on start/reconnect/periodic query, clears cached force UI/lists and requires explicit reapply via D191 gateway/audit, never auto-replays; D191/D207 durable audit logs reset-induced clear and explicit reapply; boot token/epoch and reset cause come from reset-surviving protected hardware/trusted-element storage and fence stale host/tool/debug caches and D204/D205/D206 capabilities (D212); ambiguous causes reported unknown, never guessed; software-only tokens only explicit non-production simulation; no persistent force storage v2; retained/fallback config separate ruling (D168, D197, D212) |
| Per-signal safe value / readback | v2 manifest optional 4-byte safe value per signal (default 0, typed bit pattern, loader-validated) and optional output-readback slot/reference; LTIME safe value/readback are mandatory 8-byte lo/hi pairs (default {0,0}; single 4-byte entry rejected, D182). Trusted-manifest-only (D189): host applies manifest safe values only after the image passed D167 verification/load and manifest validation (normal joined stop, post-load fault stop, post-manifest boot failure); pre-manifest boot verification/load failure uses port/hardware default safe state and never trusts manifest safe values; join-timeout branch performs no host fill/final write (D179). Normal joined stop (D153/D210/D220): quiesce bus input/output egress, stop/join threads (D148 deadline), apply unforced declared safe/zero + forced hold under short section for LTIME pairs, port writes final state once, then port samples actual outputs/readback after the final write within declared max readback time and captures one-shot stop-readback status via dedicated stopped-status API/record (stop cause/primary+secondary, tick/epoch, per-slot target/output identity, actual output/readback incl complete LTIME pair, safe/forced/actual status, validity/success/timeout/failure/stale reason, max-readback-time/no-readback-configured status, D211 passivation/supervisor status); this is a D153 status-only exception, not a normal input snapshot/D213 boundary and never written into program-visible input snapshot; one-shot only, no periodic updates while stopped; timeout/failure records status/ring/alarm and may passivate/trigger supervisor; D179 join timeout performs no host fill/final write/readback (timeout cause, port watchdog/hardware safe state, status only); D167/pre-manifest boot failure uses port/hardware default safe state and never manifest readback. Running-cycle readback slots are dedicated input-direction status slots: host/port-written, program-read-only, non-forceable (loader rejects force overlay), sampled after egress/final write and published at next input boundary (D150/D174) so no same-tick feedback; D220 state/readback validity follows D221; program reads readback as read-only typed/LTIME input; loader checks direction/overlap/duplicate/range/type and D224 types; core safety-agnostic, not safety certification; D211 requires independent hardware safety supervisor on real-output ports (D100, D114, D130, D150, D153, D167, D169, D174, D178, D179, D182, D187, D189, D210, D211, D220, D221) |
| Fitness evidence (D104/D170, acceptance D196) | Measured on-target only: declared target profile (MCU/board, clock, wait states/cache, compiler/flags, FPU/soft-float, RTOS/bare-metal, task table periods/priorities/quantum/bound, worst interrupt load); per-task/per-program worst-case case matrix covering every opcode/worst loop/DIV, max breakpoint table (8), per-step bound/quantum/stop checks, dispatch/switch, declared interrupt entry/exit/nesting, REAL soft-float/conversion when used, LTIME/SIG/constant/frame paths; measure each task's longest pass with DWT_CYCCNT (check NOCYCCNT/CYCCNTENA; optional 32-bit free-running, wrap accumulated in u64 via D175/D180 helpers) or port cycle counter, >=100 repetitions/case recording min/max/median, instrumentation overhead calibrated/included; convert max cycles with profile clock and require max_worst_case_time * 1.20 <= task_period_time for every task (>=20% engineering margin, stricter allowed never lower), no averaging/fastest-task masking; fail any task => D104 condition false. Linux host g001/g003 throughput reference only; Renode no timing evidence; no DWT requires port cycle counter or no v2 fitness claim; 20% is engineering margin not formal WCET/safety certification (formal static/hybrid WCET separate). tests/perf report stores commit/profile/case matrix/N>=100/overhead/max time/period/margin factor<=1.20/all tasks pass, validator checks fields; D203 adds mandatory system-level fixed-priority response-time analysis per core with declared interrupt/turn-quantum/critical-section/native-block blocking budgets and `R_i * 1.20 <= T_i` for every task (total utilization sanity only; unbounded native block makes task not v2-fit); report/validator records C_i, interference/blocking breakdown, R_i, period, utilization/margin; D104, D128 amended, D170, D196, D203 |
| A bus fault | the PROTOCOL LAYER declares what its input slots hold (hold, zero or a configured substitute) and keeps one status/heartbeat slot so a program can see the fault; a new append-only ring kind `ODI_RING_BUS` (0x04) records bus/slave id and error code, written by the host; D144 makes one shared ring with writes serialized by the bounded D215/D173 short critical section, so multiple producers share one global order (D141/D215) |
| Bus status slots | Manifest is versioned host/deployment config (deployment.yaml/platform.yaml or referenced bus-manifest file), not image: schema fields bus/device id, persona/protocol, slot indices/direction, status/heartbeat + optional per-slave/group slots, refresh period (us or controller ticks), stale threshold (ticks/refresh periods), heartbeat encoding, fault/substitute values, ODI_RING_BUS settings (D193). Host validator checks schema, uniqueness/no-overlap/range/direction, image variable table, D192 caps (<=256 slots, LTIME=2), D163 capacity, D189 readback/safe rules, non-forceability, then emits compact D176 slot/direction table passed as v2 load parameter; core never parses YAML, mechanically validates table entries and rejects program SIG/variable writes to read-only status slots with D187 errors (empty/absent table allowed for no-bus images). Host/protocol sole writer; program reads via snapshot; refresh/status written in bus copy before tick boundary snapshot (D153/D174). Heartbeat u32 increments mod 2^32 on successful refresh; liveness via change/modulo-delta/successful-refresh sequence, not equality; first refresh before any success is stale/not-ready; reset sets declared initial value/stale; stale threshold in controller ticks (D180 u64 delta via D175 helpers) sets stale/fault bits and applies persona fault/substitute behavior/ring record; recovery per persona declaration. Persona README declares refresh/heartbeat/stale/fault/ring; tests/schema/validator/table/core checks owed (D139, D141, D155, D193) |
| Diagnostic ring record | Fixed 32-byte self-describing v2 record (little-endian, 4-byte alignment): seq u64@0, tick u64@8, task_id u16@16, kind u8@18, error_domain u8@19, status u8@20, version u8@21 (=2), record_size u16@22 (=32), payload_a u32@24, payload_b u32@28; ring descriptor carries format_version=2/record_size=32 plus written/overwritten; overwrite-oldest retains newest; snapshot under the D144/D215 short section returns chronological newest window plus oldest/newest seq, truncated count and overwritten total; per-reader loss is seq gap from reader-owned last_seq; v2/(v1 16-byte adapter) dispatch by version/size, unknown rejected. D225 fixes append-only kind/domain/status/payload registry with reserved partitions (covering PASS_BEGIN/PASS_END/FAULT/BUS, D119 no-fault stop, timeline/lifecycle marker and diagnostic events), timeline/epoch identity (D212 boot token/epoch + D208 image epoch + reset cause) so records surviving resets/reloads/warm updates/rollback are attributed correctly, host-side tick-to-clock mapping metadata (controller tick at snapshot, host monotonic sample, optional wall-clock with source/calibration/skew/NTP-jump flags; core never reads wall clock D133/D180), and layered loss/drop accounting (D186 ring formulas plus pre-ring source/queue/coalescing/snapshot-pool/export adapter drops by source/channel/reason with monotonic/saturating counters and explicit diagnostic reset only; snapshots never mutate counters). Structured detail stays in fixed payload mappings or host-export schema (MCAP/DAP/log), never variable-length/pointer data in the RT record. Diagnostic channel is droppable per D207 and never privileged-audit evidence; D207 privileged audit is separate synchronous durable fail-closed tamper-evident storage with host time+controller tick (D156, D186, D207, D225) |
| A native function block | has NO default time bound (D114); trusted code D106. D223 defines a versioned C ABI (D176 pointer structs/signatures, caller/host-owned or image-declared instance state, declared inputs/outputs, tick/context/error returns, reentrancy/thread/FPU context rules per D135/D183/D198/D192) and build-time static block registry (block ID/version/type/signature to linked C implementation, no runtime dynamic loading; missing/incompatible/version-mismatched/unregistered/not-linked blocks rejected at load with D202 errors); interpreted and native implementations share one interface/state contract so build swaps implementation without program change; errors route through D94/D119/D202. Hard-real-time task admission requires target profile/case matrix declaring the block and measuring/analysing its worst-case execution/blocking inside D196/D203 `C_i`/RTA; without declared bound it is not admitted to tasks making v2 fitness claim (explicit non-fitness/declared-risk profile only). On an OS port the OS may preempt a native block; block must be safe when preempted or port raises priority around the call (D135). Outer watchdog/safe-output supervision on real-output ports is provided by the independent D211 hardware safety supervisor with D148/D179 join-timeout handoff; ABI tables/registry/tests owed |
Not measured, therefore not drawn: the quantum N (how many steps a task runs before a switch is
allowed; the bare-metal knob only, D135), the stuck threshold (ten is the reference runtime's
default, D108 item 6), the late-tick tolerance (D109 item 3), and the instruction bound's value. All
four come from the same measurement run. Settled and not open: priority direction (0 is highest,
D92), fault escalation (a fault stops the controller, D94), the order among ready tasks (priority,
then task-table order, D115), and what a task sees of another task's writes (one input snapshot per
tick: consistent within a tick, not within a pass that spans ticks, D93 and D117; on an OS port a
task copies its own snapshot at release, D135; outputs are live and may be a partial frame, D100,
D140).


### Host event tier (D22)

One programming model, two execution tiers. D22 wrote the model as "all events; a cyclic task is a
function block subscribed to a timer event". The core scheduler keeps its own two release paths
instead: a period counted in ticks (D83) and a raised event (D107). The two statements are
reconciled as follows: inside the controller, a cyclic task is released by its period and an
event-triggered task by its event, and D107 rules that case. The sentence below describes the
host tier, where alarms, state machines and 61499 chains are queued as events.

| Tier | Model | Real-time |
|---|---|---|
| Hard real-time | dedicated thread, PREEMPT_RT | bounded jitter, never the event scheduler |
| Event | priority queue: alarms, state machines, 61499 chains — ordered by (priority, insertion order), a total order (D22); host/L5 owns 61499 events/tables and bridges to D194 task-event latches via an explicit adapter (D223) | best effort |

## Documents

This file is the architecture entry point; [`docs/README.md`](README.md) is the canonical
audience-separated documentation index (D227/D250), and contracts are the sole normative spec.

| What | Where |
|---|---|
| Product positioning, scenarios, phasing | [`plans/product-roadmap/PLAN.md`](plans/product-roadmap/PLAN.md) |
| Audience-separated docs index (D227/D250) | [`README.md`](README.md) |
| Bytecode contract v1 (frozen v1-only; early prototype reference under D231) | [`contracts/opendiads-bc.md`](contracts/opendiads-bc.md) |
| Bytecode contract v2 (sole normative v2 home D229; v2 ruling index D157-D226 + D227-D257 related-rulings pointers + D202-D226 directions + D254-D257 N0/M0 scheduling/profile/native-block section; D157-D201 body consolidation owed) | [`contracts/opendiads-bc-v2.md`](contracts/opendiads-bc-v2.md) |
| Deployment/platform scheduling/profile schema section (D257; backlog L/H owner; no parallel schema) | [`contracts/deployment-config-v1.md`](contracts/deployment-config-v1.md) |
| Runtime input limits and canonical path/input policy (D242; E0-10 contract + shared fixture contract) | [`contracts/runtime-limits-v1.md`](contracts/runtime-limits-v1.md) |
| Threat model (D238; E0-7 assets/boundaries/STRIDE+ICS-OT catalogue/gaps/review triggers) | [`security/threat-model.md`](security/threat-model.md) |
| Verification baseline and tool matrix (D247; E0-7 tiers/commands/tools/hermetic/coverage/nightly skeleton) | [`plans/v2-runtime/VERIFICATION.md`](plans/v2-runtime/VERIFICATION.md) |
| RTE Phase-1 execution plan | [`plans/rte-phase1/PLAN.md`](plans/rte-phase1/PLAN.md) |
| Agent governance layer | [`plans/agent-governance-port/PLAN.md`](plans/agent-governance-port/PLAN.md) |
| Plant simulation and steel-target plan | [`plans/sim-plant-steel/PLAN.md`](plans/sim-plant-steel/PLAN.md) |
| v2-runtime implementation plan (rev5; D251-D257; N0/M0 contract-text freeze; P1-3 gate landed) | [`plans/v2-runtime/PLAN.md`](plans/v2-runtime/PLAN.md) |
| Module design docs (full index; donor pages non-normative reference scope D243) | [`modules/README.md`](modules/README.md) |
| Execution scheduling design (adopted design basis D254-D257; six scenarios, U/P profiles, 4a/4b, 4c deferred, N0-N7/M0-M6) | [`modules/runtime/execution-scheduling-design.md`](modules/runtime/execution-scheduling-design.md) |
| Reference corpus + source analysis (non-normative donor/reference scope) | [`reference/README.md`](reference/README.md) |
| PLC runtime scheduling research (caliber-tagged official docs/source; some claims derived/class-level, 2026-12-17) | [`reference/plc-runtime-scheduling.md`](reference/plc-runtime-scheduling.md) |
| Plans index (plan-state reconciliation and archive migration owed per D227/D243) | [`plans/README.md`](plans/README.md) |
| Decided rulings / rationale ledger | `.agents/memorys/decisions.md` |
| Outward-facing authority | `.refinfo/OpenDIADS-whitepaper.md` (read-only) |

## Modules

`docs/modules/` mirrors the reference module tree one-to-one: 41 translated design docs across
8 domains, plus our own `bc/` and `deploy/` layers. Per-layer rulings live in each
directory's `README.md`; the full index is [`modules/README.md`](modules/README.md). Under D243
these translated/donor pages are non-normative reference scope (their bare donor `D<n>` ids are
not local rulings); OpenDIADS ruling overlays at the top of design docs and directory READMEs
govern any conflict. Provenance banners, `REF-D<n>` collision mapping/errata and a tracked
provenance manifest independent of `.refinfo` remain owed.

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
is D76-D226 (above).

Ruled but unbuilt, with the gap named:

- **The task scheduler.** `src/task.c` does not exist; every row of the table above is a ruling
  waiting for code. It lands in two steps (D79): first against a task table handed over in memory,
  then with the table written into the image and validated at load.
- **Defects in committed code.** Three are open (two were closed by D127: the vector table and the
  bare-metal clock). (1) The instruction bound D80 rules is not implemented: `src/sched.c` still
  compares a time budget. On Linux the host re-reads the clock each pass, so that time bound can
  fire there, but it is the wrong bound (D80 item 2). (2) `src/sched.c:23` clears `pause` at every
  pass boundary, against D89 item 1 (D95 item 2 names it). (3) The caller-provided register block is
  never zeroed at load (D99 item 4).
- **The ring's threading rule is settled, not built** (D144, D215): one shared ring per controller;
  scheduler, host (bus fault records D141) and task threads may write; every write and snapshot
  takes a bounded port short critical section under the D173/D215 `opendiads_sync.h` seam with
  the normative D173 field-access table; plain shared reads/writes are forbidden. The seam calls,
  bounded-blocking port/PI/ceiling declarations and a concurrent multi-writer/snapshot test are
  owed with `src/task.c`; a future multi-core target may split per-source rings.
- **The ring record v2 is ruled, not built** (D156, layout/accounting D186, kinds/timeline/loss
  D225): fixed 32-byte self-describing record with seq/tick u64, task_id u16, kind/error_domain/
  status/version bytes, record_size u16=32 and two u32 payloads; ring descriptor
  format_version=2/record_size=32; overwrite-oldest and newest-window snapshots with written/
  overwritten/truncated/seq-gap loss accounting; v1 16-byte adapter and unknown-version
  rejection. D225 adds the append-only kind/domain/status/payload registry with reserved
  partitions, timeline/epoch marker records plus host-side tick-to-clock mapping metadata, and
  layered pre-ring/source/export drop counters with snapshot/accessor APIs; D207 keeps
  privileged audit separate (synchronous durable fail-closed, never dropped). The old 16-byte
  record is what runs today; kind table/timeline/loss API/tests are owed.
- **Not measured.** The quantum N (bare-metal only, D135), the stuck threshold (ten is the
  reference default, D108 item 6), the late-tick tolerance (D109 item 3), and the instruction
  bound's value wait on a measurement run once `src/task.c` exists. D104's target-fitness question
  needs an ON-TARGET worst-case measurement with declared worst-case coverage/case matrix and a
  documented safety margin of at least 20% against every task period, repeated >=100 times
  (DWT/port cycle counter, reproducible `tests/perf/` output; D196); the Linux host
  g001/g003 run is a throughput/relative reference only, not a target cycles-per-instruction
  figure (D128 amended by D170). Renode cannot supply these numbers: it runs instructions at the
  host's pace and its virtual time is a cycle count, not a target's clock (D128). Until the
  on-target run exists and meets the period with margin, D104's condition is unproven; D203 adds
  mandatory fixed-priority response-time analysis per core (interference, OS peer turn, declared
  interrupt/short-section/ring/accessor/native-block blocking budgets; `R_i * 1.20 <= T_i` every
  task; utilization sanity only; an unbounded native block makes the task not v2-fit) and D223
  requires native-block ABI/registry/declared bound for hard-RT admission; formal static WCET
  analysis is deferred to a safety-certification phase (D170).
- **Ruled direction, implementation owed (D223 and friends).** D223 fixes the native-block
  contract direction: versioned C ABI, caller/host-owned or image-declared instance state,
  build-time static block registry/version/signature/error rules, trusted code with no default
  time bound but hard-RT admission via D196/D203 measurement/analysis (or explicit non-fitness
  profile), interpreted/native interface equivalence, and D211 hardware supervisor for real-
  output hang/join-timeout cases. Exact ABI tables/header/registry/tests remain owed; unlock is
  the first implementation slice after D171 alignment. Event bindings in the task table (D107)
  still settle with D79 step 2; D194/D216 define the pending latch and boundary transaction
  consumption, D223 separates host/L5 61499 event routing via an adapter. The SylixOS port code
  (D135 fixes the switch shape: one OS thread per task; its priority mapping is port-defined)
  unlocks with a SylixOS target.
- **The I/O image is unbuilt** (D105 item 3): D93 gives each tick an input snapshot (on an OS port
  each task copies its own at release, D135), but the copy from and to the physical devices,
  which mainstream PLCs copy at task start, belongs to the host and does not exist. Unlock: the
  first port that drives real hardware.
- **The independent hardware safety supervisor is ruled, not built** (D211, with D148/D179/D114):
  a native function block that does not return still stops its task/controller and the core
  runtime itself does not detect a hung block. D211 requires every real-output port (bare metal
  or OS) to provide an independent clock/power-domain supervisor (external watchdog/SBC/safe
  output stage/safety relay) that drives declared safe outputs on heartbeat/host/OS/CPU/clock/
  power/native-block loss, declares safe states/max time bound/hardware-safeable outputs/refresh/
  self-test, refuses real outputs if missing/failed, and persists causes across reset until
  explicit recovery; the host D148/D179 hook is an early/idempotent trigger only. D223 requires
  a declared/measured bound for hard-RT native-block admission. Implementation/port schema/tests
  are owed; unlock is the first real-output port.
- **Security gateway boundary and audit (D191, 2026-12-15).** The core remains security-agnostic
  (no crypto/OS/accounts); all high-privilege operations (force/clear, variable write,
  pause/resume/step/breakpoints, stop/restart, reload, D165/D199 warm update, D167 boot update/switch)
  are classified and reach the core only through a host/transport security gateway: remote
  entries (DAP over TCP/WebSocket, AMW/zenoh, L4a, deployment/update tools) require authenticated
  identity (token/mTLS, no plaintext/hardcoded secrets), least-privilege roles (viewer/operator/
  engineer/admin matrix in deployment config), secure channel/integrity, replay/freshness/session
  controls, default-deny exposure; local same-process/stdio may use an explicit declared
  local-trust profile; unsigned/unauthenticated simulation mode is an explicit non-production
  flag. Every privileged operation (allowed or denied) produces an append-only host audit record
  (principal/role/session/source, action, target/before/after, host time + controller tick/
  timeline identity, result/reason) on the synchronous durable append-only tamper-evident
  fail-closed privileged-audit channel (D207: never dropped; disk/full/fsync/retention failure
  blocks operations and alarms; async droppable logs are diagnostics only and never audit
  evidence); warm-update commit uses D206 single-use prepared capability/fencing and durable
  commit-intent before swap/commit-result after; D204 signed manifest verification and D212
  boot token/cause fencing apply; no secrets logged; D167 signature verification stays port/
  bootloader-owned. Gateway interface/config schema, role matrix, DAP/zenoh/L4a integrations,
  audit implementation/schema/retention/tests are owed. A native function block is trusted code
  outside the D104 bound (D106 item 6).
- **Six gaps the third panel found that need work, not a ruling (2026-12-14).** Each is a fact about the
  present state, and each has a home where it is fixed. (1) `odi_vm_ctx` has no instruction-count field, so
  D80, D108 and D121 cannot be built without appending one to the frozen layout, which means a
  mirror-version bump under D38 and a regenerated binding; this is the first edit of the `task.c` work.
  (2) The ring record carries no task id and no tick index (the bullet above); both are owed with the
  stop-record kind of D119 item 7. (3) The main repo's gate runs the sub-repo's `check.sh` through
  `scripts/gate-p1-batches.sh` but discards its output, so skips inside the sub-repo gate are not
  counted and look green; the vendored copy and pin are checked separately. Owed: propagate the
  sub-repo skip/ok counts rather than hiding them. (4) The bare-metal start-up does not zero
  `.bss` (`ports/arm-cm/none/gnu/start.c`, its own comment), so on bare metal static signal/
  register storage holds whatever RAM held; D87's "zeroed at load" is false on that port until a
  zeroing loop is written (D221 makes v2 load/init/reload/reset explicitly zero valid caller-owned
  state before arming, but the port startup fix is still owed). (5) The simulator and the C core
  share no scheduling code and no test compares them on scheduling; owed with `task.c`. (6) Every
  multi-core ruling (D77, D78, D82, D99) is untestable until a multi-core target exists; D166
  reserves the core-id field but accepts core 0 only; registered, not actionable.
- **Owed from the 2026-12-15 rulings (D129-D170).** Host accessors (D131); the shim clock unit
  change (D134); the two execution shapes in `src/task.c` (D135); the 32-bit `abi_frozen` table
  (D136); the v2 type list (D137); the boot image storage (D138); the host's bus-copy order
  (D139); an output image when a bus needs one (D140); `ODI_RING_BUS` (D141); the breakpoint
  resume flag (D142); the port synchronization seam and field table (D143); the shared-ring
  serialization and concurrent test (D144); the control block, its pointer append and accessor
  functions (D145); the lossless OS priority mapping, port level declarations and load rule
  (D146); equal-priority rotation at slice ends and per-port peer turns (D147); the stop/join
  deadline and outer-watchdog handoff (D148); the core-owned task counters and D131 accessors
  (D149); the event input-image boundary snapshot (D150); the controller-wide tick count in the
  control block (D151); per-task OS-port I/O semantics and the documented no-global-frame rule
  (D152); host I/O ordering and stop bus quiescence (D153); the odd/even sequence handshake for
  multi-slot frames (D154); the declared bus status slot layout, central slot manifest and
  refresh/stale rule (D155); the fixed-length versioned ring record v2 and overwrite-oldest
  newest-window retention (D156); the struct_size/abi_version header and bumped 48/64-byte context
  layout (D157); the categorized v2 load/API error-code zones (D158); the 65535-instruction
  code-segment cap and overflow checks (D159); the v2 constant table, LOADK and register
  compare for wide DINT/TIME constants (D160); whole-image v2 checksum and constant-table
  descriptor/LOADK shape/bounds (D184); TIME as unsigned 32-bit milliseconds plus v2
  unsigned 64-bit LTIME nanoseconds (D161 amended by D181); IEEE 754 binary32 REAL semantics/conversions in existing slots
  (D162); per-port capacity declarations, structural count widths and published RAM budget table
  (D163); the v2 extension mechanism, partitioned type codes, extension-area descriptor and
  reserved opcode families (D164); the minimal host-orchestrated warm-update hooks defined by
  D199, with full online change deferred to L4a (D165); the v2 core-id field and reserved multi-core contract
  with core-0-only validation (D166); the signed boot container, anti-rollback, dual-slot fallback
  and boot-failure safe state (D167); force cleared by power cycle with same-power-cycle reload
  retention (D168); per-signal safe-value and output-readback manifest declarations applied by
  host/port (D169); on-target worst-case measurement with coverage/margin as the D104 evidence,
  with the Linux host run demoted to throughput reference (D170). Each has a row in the phase-1
  plan.
- **Whole-controller tick-boundary warm update (D199, 2026-12-15).** Host/L4a-orchestrated
  prepare/commit/abort: prepare validates new image (D167/D184/D188/D192/D193/D187), task/
  variable/type layout compatibility and preserve declarations while old image runs; any failure
  rejects old image untouched. Commit at one controller tick/input boundary pauses releases,
  quiesces/joins tasks at safe step/pass boundaries (D148 deadline), bus/egress quiesced, then
  atomically swaps image/tables/preserve-state/image version epoch in one short seam critical
  section; commit boundary runs no pass (brief pause, not cycle-preserving), new image starts next
  tick, old image retained for explicit rollback/diagnosis, no mixed-version tasks/programs.
  D199's original preserve-declaration shape is superseded/extended by D204-D209/D212 below:
  compatible layout/roles automatically preserve whole signal array/force/tick/boot token/
  control fields, incompatible changes fall back to stop+full reload, commit requires the
  D206 single-use prepared capability/fencing/durable write-ahead audit, D204 signed manifest
  and D205 trial floor/rollback apply, D208 adds peak-RAM/epoch/resources, D212 fences boot
  token/cause. Internals (pc/regs/flags/err/halted/breakpoints/pause/per-task counters/event
  pending, D111/D194) reset; explicit rollback is a controlled switch preserving current
  signals/force/tick, not snapshot rewind. Pre-commit failure aborts old state intact; quiesce/
  join timeout -> D148/D179/D211 stop-safe path (no mixed state); post-commit fault follows D94
  stop, no auto-rollback/ping-pong; hooks/checkers/tests owed.
The per-ruling direction notes for D171-D251 below complete this architecture ledger; exact
normative tables/headers/bindings/tests remain owed, are tracked once the D230 machine-readable
traceability ledger is authorized (D251 extends the backfill through D251), and no code/header/
script/contract-body/plan change lands without explicit approval. D227-D257 notes are ordered
newest first above the D171-D226 notes.
- **Deployment config schema ownership and profile declaration (D257, 2026-12-17).**
  Scheduling/profile fields (VM instances, per-VM profile U/P, core, execution_group, affinity,
  priority) belong to the existing planned platform.yaml/deployment.yaml schema owner
  (backlog L/H); no parallel scheduling/deployment YAML schema; Studio forms/CLI/Renode/CMake/
  deploy tooling are validated projections of the same schema (D31/D40). D204 signed
  deployment manifest carries per-VM profile plus validated config reference/hash/version;
  image/instruction/task format stays profile-neutral; loader/port rejects unsupported/
  mismatched/misdeclared profile fail-closed with D202 canonical error in D158 zone fixed in
  N0; no implicit U<->P fallback; warm update/rollback preserves profile or requires
  stop+full reload/ruled transition. D242 untrusted-input allowlist schema/conversion/path
  confinement/numbered limits/C-Rust parity/negative+fuzz tests apply. N0 defines minimal
  fields/version/ownership split/validation/error IDs; full v2-runtime plan revision after all
  four scheduling adjudications maps N0-N7/M0-M6 into D251 slices and updates profile-
  dependent slices; no code/contract changed.
- **Profile U native-block admission (D256, 2026-12-17).**
  U hard-RT execution accepts a native block only with trusted build/port metadata declaring
  it bounded/non-blocking or providing explicit cooperative checkpoints; loader/port validates
  the declaration against image/build registry; declared bound/checkpoint cost is included in
  D196/D203 RTA with the 20% margin; missing/invalid declaration, exceeded bound or missed
  checkpoint follows controller stop/supervisor fail-closed and records cause. Unbounded or
  non-checkpointed native blocks run only under explicit Profile P (D135 item 10 OS
  preemption/priority policy) or an explicitly declared non-hard-RT mode with the
  outer-watchdog dependency named and truthful non-hard-RT status; no silent U->P fallback or
  watchdog-only hard-RT claim. N0 fixes metadata/checkpoint ABI/validation/error IDs/build
  registry/profile matrices; no code/contract changed.
- **Profile U multi-VM host composition scope (D255, 2026-12-17).**
  Adopt Scenario 4a (dedicated pinned OS thread per VM/core) and 4b (several VMs
  cooperatively time-sliced on one shared thread) for Profile U; defer 4c worker-pool
  leases with a provider extension point and explicit unlock (concrete high-density host/
  simulator workload plus approved lease state machine/ownership fencing/no-TLS state rule/
  jitter RTA/fault-isolation matrix/test plan; reopening requires explicit ruling). One
  execution owner per VM/core at a time; lease handoff at step/tick boundary with barriers;
  worker/handoff jitter in RTA; no VM/port mutable state in thread-local storage; blocking/
  native calls never migrate mid-call; shared signals use explicit D140/D154/D213 or declared
  handoff; VM moves only at stop/reload quiescent boundary; shared-thread lease-loss/stall
  and sibling-VM isolation matrices defined in N0 under fail-closed D94/D210/D240 defaults.
  N4 accepts 4a/4b only; native-block admission and deployment/config schema ownership remain
  pending scheduling adjudications; no code/contract changed.
- **Execution profile model U/P (D254, 2026-12-17).**
  Adopt one logical execution model with explicit per-VM profiles: Profile U (unified core
  scheduler, semantic mainline) places scheduler decisions, tick/release/event collection,
  snapshot publication, instruction bound/quantum and fault/stop in the logical VM/core layer;
  preemption occurs at interpreted instruction-step boundaries; one read-only input snapshot
  per tick is shared by tasks (D117); equal-priority ready tasks rotate in cyclic task-table
  order (D147); execution providers report time/preempt/release through the seam; U OS ports
  use one pinned OS thread per VM/core, bare metal one CPU context per core, and future
  multi-core uses per-core scheduler/executor with core-id binding/no migration subject to
  D166 activation. Profile P preserves D135 explicitly: one fixed pinned OS thread per IEC
  task, OS priority mapping (D146/D172), OS preemption at scheduling points, per-task release
  snapshot (D152), equal-priority turn/load rejection, thread join/timeout (D148/D179).
  Profiles are declared per VM at deployment/load, fail-closed validation, never implicitly
  switched; image/task table stays profile-neutral. D254 amends/re-scopes D93/D103/D135/D146/
  D147/D152/D172 and requires N0 contract freeze reconciliation of related scheduling/
  lifecycle/native-block/manifest/schema rulings before scheduler/task behavior slices;
  multi-VM composition scope, U native-block admission and deployment schema ownership remain
  pending adjudications; no code or contract body changed.
- **Production-release hard gate and non-production preview channel (D253, 2026-12-17).**
  Production/public release (R1-5/R1-6) requires all T4/G3-1/G3-2/G3-3 heavy verification,
  target/HIL/safety-supervisor, NFR, supply-chain and release evidence green in the D230
  ledger; no production-release waiver is allowed. A separate explicit R1-7 channel may
  publish a clearly labeled `non-production preview/dev snapshot` with maintainer approval
  when production prerequisites are incomplete, but it uses no production signing keys/custody,
  makes no production safety/security/compliance/stability/SemVer claims, publicly lists
  missing evidence/risks/unlock conditions, cannot satisfy R1-5/R1-6 and cannot be silently
  relabeled as production release; D252 still governs production keys and R1-6.
  Adopted in `docs/plans/v2-runtime/PLAN.md` DAG, tier matrix, acceptance rules, Phase 5/6
  gates, R1-5/R1-6, new R1-7 preview slice, release approval template and Appendix A.
- **Single-maintainer review boundary and production-key/release dual control (D252, 2026-12-17).**
  Phase 0-2 and non-production development may proceed with the maintainer as sole accountable
  owner, fresh-context independent role reviewers as review triggers and maintainer approval
  (pause on unavailability; AI reviewers are not backup owners). Before production key
  issuance/custody (D239/D2-5) and public release publication (R1-6), a named human backup/
  key-custody deputy and recorded dual-control approval/recovery procedure are mandatory;
  otherwise development may continue non-production but no production keys/release. Adopted
  in `docs/plans/v2-runtime/PLAN.md` sections 1/2, D2-5, R1-6, release template and Appendix A.
- **v2 implementation slice DAG and walking-skeleton first slice (D251, 2026-12-17).**
  Create/maintain a v2 implementation DAG plan (slice ID, dependencies, ruling/contract
  section mapping, files/APIs/headers/bindings, accountable owner+backup/reviewer, in/out of
  scope, DoD/acceptance/evidence, security/NFR/verification requirements, rollback, D230
  ledger links; D227/D230 status; formal updates for DAG/scope/owner changes). Horizontal
  enablers land or gate slices: D171 settled-ABI alignment, D229 contract-sole/v2 bodies +
  contract-sync, D230 ledger/backfill, D235 gate tri-state/strict CI, D236 C4 generators,
  D237 lockstep slice workflow, D247 verification baseline; D238-D246/D243/D248-D250
  requirements apply inside slices. First business slice is a permanent production-habit
  walking skeleton: minimal typed ST -> v2 image -> C core load/validate/version/error/
  lifecycle zeroing -> host/CLI simulator -> outputs/diagnostics/stop, with tests/ledger
  evidence (no throwaway spike, no silent big-bang). Subsequent slices follow explicit
  dependency/risk layers (sync seam/field table/atomics -> snapshot/force/tick I/O/
  coordinator/task_state/counters -> stop/readback/supervisor/lifecycle/update/boot/
  security/audit/debug/observability -> FBs/CALL/native/REAL/TIME-LTIME/extensions/
  performance/certification inputs); D244 host adapters, real hardware D246/D247
  measurements and certification preparation may run parallel/deferred but must not block
  the walking skeleton or be claimed as core progress; D231 v1 cleanup remains pre-public-
  release trigger. Contract-first rule: no slice implements an unconsolidated ruling; each
  slice includes its normative contract section and coordinated D237 header/bindings/
  vendored/test update. Slices are small self-contained test-included changes (days not
  weeks, refactors separate); each has unique owner + named backup/reviewer (single-
  maintainer backup/external-review disclosed), commits/PRs reference slice/ruling IDs.
  DoD requires implementation, synchronized contract/header/binding/vendor/generator,
  reproducible acceptance tests/evidence, required negative/fuzz/static/sanitizer/CI,
  slice security/NFR evidence or non-production status, docs/status/plan, truthful D230
  ledger row with pointers/tests/evidence/docs/unlock, rollback path, no hidden regression;
  missing/over-budget evidence visible/not fake done. Gates run under D235/D247/D246/
  D238-D245/D237; periodic reconciliation via D227/D230. The DAG/phase/slice plan,
  walking-skeleton definition, owner/reviewer roles, DoD/acceptance/evidence/rollback and
  risk register now exist at `docs/plans/v2-runtime/PLAN.md` (drafted 2026-12-17; rev 5
  after 5-role expert panel review, D252-D257 post-panel adjudications and N0/M0 scheduling
  contract-text freeze; P1-3 gate/C0 fixtures landed); remaining slice task cards, D230 ledger
  rows, tools/scripts and implementation remain owed with explicit per-slice approval.
  D254-D257 scheduling profiles/multi-VM/native-block/schema normative sections are in
  `contracts/opendiads-bc-v2.md` and `contracts/deployment-config-v1.md`; design basis is
  `modules/runtime/execution-scheduling-design.md` (adopted, 4c deferred). No code, header,
  binding, script or contract body changed with the plan.
- **User documentation, onboarding and public status (D250, 2026-12-17).**
  Root README is concise and reader-facing (what/why/get started/help/maintainers/license)
  linking user docs, CONTRIBUTING/SECURITY/SUPPORT/LICENSE and public status; it stops
  pointing general users at `.agents/memorys/status.md`. Add audience-separated user docs
  structured by Diataxis: tutorials (setup, project.yaml+ST, build/run, sim.yaml plant/
  virtual clock, outputs/diagnostics, DAP basics, RTE/steel concepts with implemented
  status), how-to guides (config/plant/DAP/diag/tests/CMake/troubleshooting/FAQ), reference
  (CLI args/exit codes, project/sim schemas, ST subset, error codes, DAP limits, RTE C API/
  ABI, contract links not copied values), explanation (user architecture, simulator/plant/
  clock, steel/Renode, boundaries/non-goals, security/certification disclaimers);
  `docs/README.md` indexes user/contributor-governance/donor-reference-archive audiences;
  donor docs keep D243 scope and archived plans stay out of user path; explicit
  implemented/limited/planned labels per D248/D230. Expand `examples/` with runnable tested
  samples (g001 build/run, sim.yaml plant, DAP breakpoint, diag export, RTE C/CMake) and
  fresh-clone quickstart smoke where practical; each new user feature ships example/reference;
  planned features are never shown as shipped. Provide a public status surface generated/
  validated from D227 single source (phase, available/limited/planned, known limitations,
  roadmap/support links) without agent-internal notes; internal status/plans remain internal;
  historical status archived per D243. Docs link/currency/statement/example CI gates and C0
  negatives (broken link, planned-as-available, stale example, internal status as public,
  missing example CI) run under D235 strict CI. README/index/docs/examples/public status/
  gates/ledger rows remain owed with explicit approval; no files changed today.
- **Community governance, release and supply-chain baseline (D249, 2026-12-17).**
  Add root README product usage/status/support/license pointer, CONTRIBUTING (build/test/gate,
  coding/docs rules, issue/PR/commit process, DCO sign-off), CODE_OF_CONDUCT (Contributor
  Covenant/equivalent with reporting/enforcement contact), SECURITY (root private
  vulnerability reporting channel/response targets/coordinated disclosure; RTE points to it),
  SUPPORT, issue/PR templates, CODEOWNERS/maintainer roles (single-maintainer/backup reality
  disclosed), DCO inbound=outbound per D228 (CLA only future ruling), consistent
  license/NOTICE. Adopt SemVer with crates/version; Keep a Changelog-style CHANGELOG
  (Unreleased + Added/Changed/Deprecated/Removed/Fixed/Security; every release, first release
  per D61); signed/annotated protected tags and release checklist (all gates/CI green,
  license/NOTICE/SBOM, CHANGELOG/version alignment, D237 lockstep manifest/contract/RTE pin/
  ABI/image map, reproducible artifacts/checksums, rollback notes); actual tag/publish/release
  requires a separate explicit release approval. Fix CMake install/export/find_package for
  D46 C SDK and correct crate metadata/remote URLs/license pointers. Supply chain: CI actions
  SHA-pinned, least-privilege permissions, pinned/verified toolchains/downloads, fail-closed
  dependency/license/advisory gates, release SBOM (CycloneDX/SPDX), artifact signing and
  provenance/attestation (Sigstore/cosign/SLSA-compatible), checksums/immutable releases,
  least-privilege rotatable release credentials (D239), periodic OpenSSF Scorecard-style
  audits with tracked remediation. Governance docs follow D248 size/index and D243
  provenance rules; no secrets/keys in repo; vulnerabilities private until coordinated
  disclosure. Community files/templates/DCO/CHANGELOG/release setup/SBOM/signing/provenance/
  CI permissions/packaging/metadata/audits/ledger rows remain owed with explicit approval;
  no code, script, CI, tag or publish today.
- **Documentation/context scale governance (D248, 2026-12-17).**
  Set a hard always-on `instructions[]` budget initially 64 KiB and keep status under 8,000
  bytes; increasing requires explicit policy change. `AGENTS.md` becomes a compact entry map
  with generated index links; long rules (e.g. edit-safety) split into mounted core + on-demand
  detail tables; only essential rules stay mounted. Decisions remain append-only/immutable;
  completed historical entries archive verbatim into `.agents/memorys/decisions/` chunk files
  (size/entry caps, links preserved) while the active ledger + generated master index grow the
  newest entries; D230 JSON ledger supplies the searchable ID/status/topic/amends/tests/owed
  index; D226/D230/memory-digest scanners cover all chunks with unique IDs/no missing chunks
  and no default full-history load. Per D229 contracts are sole normative text; architecture
  is trimmed to informative structure/links, oversized docs split by topic with generated
  TOC/index, `docs/README.md` is the canonical index, generated summaries never hand-edited,
  stale plans archived per D243. Consolidate overlapping skills/triggers under one boundary
  map, archive/retire unused skills with pointer/alias, and publish an explicit always-on vs
  on-demand skills/rules owner table. Gates enforce instruction/status/hub/chunk budgets, ID
  uniqueness, index freshness, live/archive index and links; C0 negatives (over budget,
  status over cap, duplicate/missing ID/chunk, stale index) turn red under D235 strict CI;
  report sizes and review prune candidates periodically. History/provenance/proposals are
  never deleted; migrations/tooling/generated indexes/skills-rules pruning/gates/ledger rows
  remain owed with explicit approval; no code, script, CI or contract body today.
- **Layered verification baseline (D247, 2026-12-17).**
  Required per-change/PR tier: strict unit/integration/golden checks, C/Rust differential
  loader/execution tests (valid/malformed/error/fault/boundary), regression for every fixed
  bug, ASan+UBSan on host C/Rust tests, C static analysis (cppcheck/clang-tidy or equivalent)
  plus strict warnings, Miri on eligible Rust/unsafe tests with documented native-FFI
  exclusions, 32-bit pointer-width ABI compile/layout checks and available platform jobs,
  fuzz-smoke/corpus regression for parsers/config/images/DAP/ST, hermetic tests (unique temp/
  cleanup on panic/injected clock/no busy-spin/no missing-corpus silent success), uploaded
  logs/JUnit artifacts and C0 planted-negative gate self-tests; required CI runs with no
  skip-as-ok (D235). Nightly/release heavy tier: long fuzz/property campaigns, mutation
  testing (cargo-mutants/equivalent Rust, targeted C sabotage/mutation/fault injection),
  HIL/Renode/steel and D245 fault injection, D246 NFR target measurements/soak, expanded
  OS/compiler/platform matrix, linked to D230 ledger/release evidence. Coverage is measured
  (region/line/branch/function and MC/DC where supported) with baseline/ratchet and critical-
  path judgement (loader/parser/errors/safety/security/debug/update), not a blind percentage;
  missing coverage judged. Every new parser/format ships fuzz/property tests; bugs become
  corpus/regression cases; surviving mutants judged. Sanitizer/Miri/fuzz/coverage/mutation
  passage is not proof of zero bugs/UB/soundness or certification; limits documented; formal
  security/safety certification-grade coverage remains separate. Strategy/tool matrix/jobs/
  fuzz/property/coverage/mutation/HIL/NFR/hermetic/artifact fixes and ledger rows remain
  owed with explicit approval; no code, CI, test or contract body today.
- **Central NFR baseline and per-target profiles (D246, 2026-12-17).**
  Add a central NFR baseline policy/template and per-port/target profile tables covering:
  stack (static usage analysis + runtime high-water measurement, declared stack sizes,
  default at least 25% headroom unless stricter safety profile, canary/MPU/guard overflow
  detection, start-up/fault behavior; no unbounded/unmeasured stacks in production);
  CPU utilization (per-core worst-case measured/estimated including scheduler/diagnostics/
  comms/background, default ceiling at most 80% headroom-aligned with D203); boot/reset/
  update/rollback latency (measured power-on to safe-ready/first pass, bootloader/rollback,
  stop/restart/update/recovery timeouts consistent with D211/D245); memory (D192 RAM plus
  stack/host/task/snapshot accounting; no RT heap); persistent storage capacity/wear/
  endurance (audit/diagnostic/config/force/OTA slots capacity quota, worst-case write rate,
  retention/lifetime, rated flash/EEPROM cycles, wear leveling, reserve margin, full/write-
  failure/power-loss behavior: audit D207 fail-closed, diagnostics D225 droppable); and
  availability/fault recovery (detection-to-safe/recovery times, update/rollback failure
  recovery, comms/watchdog/native-block/power loss, soak/fault-injection plan; no invented
  MTBF/availability claims without measured hardware evidence). Each target profile
  provides measurement/calculation evidence; D235 strict CI checks machine-checkable
  declarations/tests; D230 ledger tracks status; simulator/host measurements are reference
  only, unmeasured/over-budget profiles are non-production/not admitted. Formal WCET/
  certification remains separate (D203/D238/D240/D245); key/retention policies stay
  D239/D241. NFR profile files/tooling/static-stack/watermark/guards/wear-endurance/soak/
  fault-injection tests/CI gates and ledger rows remain owed with explicit approval; no
  code, hardware or contract body today.
- **Safety supervisor acceptance and OTA interaction (D245, 2026-12-17).**
  Every real-output port defines/verifies an independent supervisor and declares heartbeat
  period/max gap/timeout and fault-to-safe-output response budget, safe-output truth table/
  pin mapping/default safe state, power-up/reset/power-loss/clock-loss behavior, persistent
  reset cause/safety events (D212/D220/D225), and explicit authorized recovery (no auto
  re-enable); missing/failing supervisor refuses real outputs; simulation/non-production
  cannot claim production safety. Startup and periodic self-tests include watchdog timeout
  functional test/reset-source verification (windowed/independent timebase where claimed)
  and fault-injection tests for heartbeat stop, host hang, OS starvation, CPU/clock/power
  loss, native-block hang, update power loss/rollback; results evidenced on target/HIL/bench
  with C0 negatives. Throughout bootloader/dual-slot/trial/warm updates (D167/D205/D206/
  D208/D209) the supervisor stays active and enforces safe outputs; never disabled or its
  safety timeout loosened for OTA; if update needs longer than heartbeat window use a
  fault-safe update-period liveness protocol or keep outputs safe; D240 safety stop preempts
  updates; donor watchdog-disabled-during-upgrade text is superseded/removed. After update/
  rollback/power loss, trial health confirmation and explicit authorized recovery precede
  real-output re-enable. D179 timeout stops hand off to the supervisor; D220/D225 record
  events. Port contracts/supervisor hardware/self-test APIs/fault-injection evidence/update
  protocol/doc cleanup/ledger rows remain owed with explicit approval; no code, hardware or
  contract body today.
- **Layered standards/interoperability roadmap (D244, 2026-12-17).**
  The C89 core stays standards-neutral (OpenDIADS bytecode/runtime + D223 FBs/CALL/native ABI;
  no OPC UA/fieldbus/PLCopen/61499 stacks in core). L1 tooling owns IEC 61131-3 staged
  languages and PLCopen XML/IEC 61131-10 import/export profiles mapped to project.yaml/ST/
  bytecode with declared subsets/unsupported-element rejection/round-trip and external-tool
  interop tests; CNC/G-code stays host/L5 motion service per D223. Host/L5/ports own OPC UA
  northbound gateway/profile (D239/D241 security), Modbus/HART/EtherCAT pluggable adapters via
  D193 bus manifest, hard-real-time/SoE/FSoE dedicated ports/hardware with conformance tests;
  planned modbus/hart/amw-zenoh crates are future slices. D223 controls 61499: L1 compiles
  ECC to bytecode, host/L5 owns event queues/routing/object tables via D194; v2 core stores/
  executes no 61499 tables/ECC; v1 61499 image-table text is historical under D231/D243;
  future 61499 host-config/v3-TLV model needs a separate ruling. No implementation forced
  immediately; candidate order PLCopen XML subset, host OPC UA gateway/Modbus adapter, then
  HART/EtherCAT on concrete hardware/partner/cert need. Every profile requires its own
  approved slice with declared version/subset/test vectors/interop/negative tests/CI gate and
  D230 ledger row; no "supports X" or IEC 62443/61508/13849 conformance claim without
  evidence (formal safety/security certification deferred to real need). Profiles/tests/adapter
  slices/doc cleanup/ledger rows remain owed with explicit approval; no code or contract body
  today.
- **Donor/reference docs namespace, scoping and history archive (D243, 2026-12-17).**
  Local ruling IDs stay immutable `D<n>`; donor/reference decision IDs in local docs must be
  prefixed/labelled donor (e.g. `REF-D119`) and linked from a complete collision table in
  `docs/reference/README.md` (D1-D22/D24/D92/D94/D99/D108/D113/D114/D117/D119 etc).
  `decisions.md` stays append-only: add erratum entry for earlier donor D119 references
  in D1/D48; fix mutable local docs/READMEs/architecture/indexes. Every translated/reference
  doc gets a standard top banner (source origin/commit/version/hash/line mapping,
  translation method, D228 license/attribution, reference/historical not-local-ruling
  statement, known outdated/conflicting claims marked superseded/scoped). Keep a tracked
  provenance manifest independent of gitignored `.refinfo`; gates verify manifest/files/
  hash/line counts without skip-as-ok. Archive delivered/superseded plans and old status
  pages via `git mv` with archived/historical banner and outcome links; live indexes list
  only current docs, never delete history. Extend doc gates with C0 negatives (missing
  banner, bare donor D-ID, manifest mismatch, archived listed live) under D235 strict CI.
  Banners/index/erratum, provenance manifest/gate, archive moves, scoping markers and
  ledger rows remain owed with explicit approval; no document edited/moved today.
- **Untrusted input/path confinement and resource limits (D242, 2026-12-17).**
  Project/ST files, `project.yaml`/`sim.yaml`, `.hex`/v2 images/manifests, DAP JSON/frames,
  CLI args/paths are untrusted until validated; local privilege is not file trust; updates
  require D167/D204 signature unless explicit non-production dev mode. Project paths are
  relative to workspace root; reject absolute/drive/UNC/NUL/CR/LF/control/overlong/`..`/
  non-canonical separators; decode/normalize once, canonicalize (realpath/symlink/reparse),
  verify resolved target stays inside canonical workspace root before I/O; prevent symlink/
  reparse escape/TOCTOU; allowlist names/extensions/lengths; errors redact sensitive paths.
  Strict allowlist schemas reject unknown/duplicate keys/tabs/anchors/wrong types; checked
  integer conversion/ranges; semantic checks; C/Rust loader validation parity (header/
  padding/checksum/cap/tables); ST/DAP/CSV/YAML/hex parser bounds and never-swallowed errors.
  Central numbered limits table checked before allocation; DAP launch confined with size caps
  and D191/D219/D239 for privileged actions; D241 secure transports. Tests/negative-property-
  fuzz cover traversal/symlink/Windows separators/Unicode, config malformed keys/edges,
  oversized/malformed images/frames, OOM/overflow and C/Rust parity under D235 strict CI.
  Policy/helpers/strict parsers/aligned loaders/tests and ledger rows remain owed with
  explicit approval; no code or contract body today.
- **Diagnostic data privacy/retention and secure-by-default endpoints (D241, 2026-12-17).**
  Classify diagnostic/telemetry/audit/export data (public/internal/sensitive/restricted);
  prohibit secrets, tokens, keys, auth headers/cookies, PII, credentials/connection strings
  in ring/log/exports/traces; raw payload capture only explicit protected debug mode; shared
  source/whitelist redaction across ring/MCAP/CSV/text/DAP; audit also excludes secrets and
  keeps restricted necessary identity/action/result fields; diagnostics remain droppable,
  never audit evidence. Protect logs/exports/ring dumps/audit from unauthorized read/write/
  delete with access control, bounded retention/rotation/deletion, optional at-rest
  encryption and resource-exhaustion limits. All optional listeners (metrics/Prometheus,
  WebSocket/Panel, RPC, diagnostic HTTP) default disabled or loopback-only; non-loopback
  requires explicit config + authentication + TLS/mTLS (D239 keys/certs) and size/rate/
  timeout limits; startup rejects insecure exposure unless explicit marked non-production
  override. Planned tests must verify default exposure, planted secret/PII absence, auth/TLS
  rejection, limits/retention/ACL and D207/D225 isolation (none exist today). Policy/endpoint
  matrix, scrubbers/adapters, listener defaults/limits/tests and ledger rows remain owed with
  explicit approval; no code or contract change today.
- **Safety-stop priority vs gateway/fail-closed audit (D240, 2026-12-17).**
  Safety-stop paths (physical E-stop/safety input, D211 independent supervisor, D148/D179
  join/watchdog timeout, strictly local stop-only control) unconditionally enter D210 stop,
  drive safe outputs and abort in-flight privileged ops; no auth/session/key/software config
  may delay/disable them. They must not depend on gateway reachability or key/audit
  writability; audit failure still executes stop and records alarm/independent safety event,
  D220 stop-readback/cause/tick/boot token and D225 timeline where available, never forging
  audit success; missing records reconciled after recovery. D207 fail-closed applies to
  privileged mutating ops; D191 gateway excludes safety-stop-only local input. Remote stop
  remains authenticated/authorized/audited; restart/re-arm/fault reset/force/write/load/
  warm/boot/config remain gateway-authenticated and fail-closed on audit failure (state
  unchanged). Ports implement independent physical/supervisor safe-output paths (D211).
  Rule/contract/threat-model text sync, stop-only surface/host hooks, tests/fault injection
  and ledger rows remain owed with explicit approval; no code or contract body today.
- **Unified security key/session/auth/replay contract (D239, 2026-12-17).**
  One versioned normative contract (`docs/contracts/security-key-session-v1.md` proposal)
  governs keys (purpose-separated hierarchy incl boot/image/manifest/session/audit/device/
  diagnostic/tool keys; CSPRNG generation, provision/enroll, protected hardware storage on
  production ports vs explicit non-production simulation, cryptoperiod/rotation, revocation/
  compromise, zeroization, backup/recovery, KEK/DEK and key/data separation; no keys in logs/
  ring/dumps; established standard primitives/libraries, no homegrown crypto) and sessions/
  authentication/replay/freshness (D191 gateway authn/authz, high-entropy tokens, directional
  nonce/sequence or standard equivalent with bounded replay window/tolerance, peer/connection/
  role binding, absolute/idle expiry, rotation/revocation of all related token generations,
  bounded caches, fail-closed on malformed/expired/replayed/misbound/auth failures; core
  remains security-agnostic and never reads wall clock; audit/timeline correlation). Feeds
  D167/D191/D204-D207/D212/D219/D225/D238; local emergency/safe-stop bypass is adjudication
  14. Contract tables/key inventory/algorithm+storage profiles/port declarations, test vectors/
  negative/fuzz/leak checks and ledger rows remain owed with explicit approval; no code or
  contract body today.
- **Versioned threat model and review triggers (D238, 2026-12-17).**
  Maintain a repository-owned versioned threat model (`docs/security/threat-model.md`
  proposal): assets (safety outputs/process, program/image integrity, force/stop/debug
  authority, boot token/keys/audit, config/diagnostics, supply chain), trust boundaries/
  data flows (untrusted project/config/images, CLI/DAP, host/RTE, future IPC/network/panel,
  boot/update/storage, supervisor, logs/exports, dev/supply chain), attacker assumptions,
  STRIDE + ICS/OT threat catalogue mapped to existing D controls, gaps, residual risk and
  owners, and explicit out-of-scope/assumptions. Update at architecture/trust-boundary/
  network/interface/update/debug/key/supply-chain changes, phase gates/pre-release,
  incidents/new rulings; lightweight change reminder/checklist (no heavy tooling). Feeds
  adjudications 13-16 and slices; formal IEC 62443/61508/13849 certification assessment
  remains deferred until real certification need; not a conformance claim. Document/
  diagrams/checklist/initial analysis/links/ledger rows remain owed with explicit approval;
  no code or contract change today.
- **Cross-repo coordinated slice and lockstep manifest (D237, 2026-12-17).**
  Main repo and OpenDIADS-RTE remain separate: main owns contracts/architecture/decisions/
  Rust toolchain/traceability; RTE owns C header/source/ports/CMake/tests; vendored c89 and
  bindings are never hand-edited. Contract/ABI/header/code changes are one coordinated slice:
  RTE commit(s) by maintainer per R10, then main contract/docs/commit pin + regenerated
  vendor/bindings/tests/manifest; C2 standalone bump preserved unless amended; master only
  accepts a gate-verified consistent pair. A machine-readable lockstep manifest records
  contract/RTE pin/vendored source/bindings input/hash/crate/ABI/image versions and last
  verified slice; gates check contract↔header↔bindings↔vendor↔pin consistency plus
  D229/D233/D235 checks; RTE standalone checks/corpora must not require main-repo tools or
  silently skip; releases/traceability record exact version/commit pairs. Manifest schema,
  helper/gates, vendor/bindings alignment, RTE tool decoupling and ledger rows remain owed
  with explicit approval; no code/script/gitlink change today.
- **C4 full generation and committed `.mcp.json` (D236, 2026-12-17).**
  `.agents/` is the single source; generators own `AGENTS.md` marked skill-directory/memory-
  digest regions, `CONSTRAINTS.md`, `SKILL.md`, `.opencode/opencode.json`, and `.mcp.json`;
  `targets.json` becomes truthful (no hand-maintained-hub contradiction). Generated outputs
  are deterministic and committed; `.mcp.json` leaves `.gitignore` as a generated base with
  no machine paths/secrets, while local/secret overlays stay in gitignored
  `.agents/mcp.local.json`/env. `sync` is idempotent; `check` validates all generated
  outputs on a fresh clone without sync and fails on drift/missing generators; CI checks
  before any sync; pre-commit validates the index without silently rewriting the worktree.
  C0 negative fixtures cover hand edits in every generated region/file and idempotence.
  Generators, config changes, hook/CI wiring, tests and ledger rows remain owed with
  explicit approval; no code/script/config/CI change today.
- **Gate tri-state protocol and strict CI equivalence (D235, 2026-12-17).**
  Every gate leg reports exactly one structured `ok`/`skip`/`fail`; `check.sh` counts statuses
  explicitly (exit 0 alone is not ok). Skips are allowed only for named optional environment
  preconditions with reason/fix and are never counted ok; zero collected tests, empty legs,
  missing required scripts/files/anchors, unknown legs/args and renamed anchors fail.
  CI runs the same `scripts/check.sh` in strict mode (`CI=1`/`--strict`): required legs
  must run and pass (required skip = fail), optional legs are an explicit whitelist;
  CI provisions/pins/verifies the required toolchain matrix, checks generated drift before
  any sync, runs commit-shape on PR/commit range, and stores logs/machine-readable results
  as artifacts. C0 negative self-tests (planted skip/zero-test/missing leg) are required.
  Local runs may show optional skips as a distinct non-green state; full-gate claims record
  skip count/list. Gate protocol/scripts/CI/artifacts/fixtures remain owed with explicit
  approval; no script/CI/test change today.
- **Core-owned lifecycle zeroing and v1 load fix (D234, 2026-12-17).**
  Caller/host owns storage allocation/lifetime/capacity; the core owns deterministic
  initialization/zeroing of accepted arrays and lifecycle state after complete validation.
  v1 `odi_vm_load` validates first, rejects fail-closed with caller arrays untouched and
  context un-armed (prior image not left armed), then zeroes caller registers/signals before
  arming; hosts may pre-zero but correctness does not depend on it; port startup still owns
  `.bss`/startup/clock environment. v2 follows D221 lifecycle matrix and preserve/overlay
  ordering (complete LTIME pairs, force/tick/boot token/reset cause). Planned tests must cover
  dirty prefill, rejected load, reload/reset/stop/force/overlay, LTIME pairs and same C core
  across host/simulator/steel (none exist today). C load fix, host-header wording, port
  startup fixes, contract sync and ledger rows remain owed with explicit approval; no
  code/header/test change today.
- **Steel/Renode cross-target gate (D233, 2026-12-17).**
  Implement the planned `scripts/gate-steel.sh`, `tests/steel/` corpus,
  `crates/opendiads-sim/tests/steel_x86.rs` and `steel` leg in `scripts/check.sh`:
  same image/pass count on x86 through the C core (D232) and ARM firmware under Renode,
  signals compared and mismatch red; local missing cross tools print visible skip counted
  as skip (never ok); CI has a dedicated provisioned/pinned cross-tool job that actually
  runs the gate and publishes artifacts, required before any public release/mainline gate
  green; Renode proves result parity only, not timing (D128). Gate mechanism survives the
  D231 v1 cleanup and stays reusable for v2 targets. Scripts, corpus, CI job, provisioning
  fixes, status/plan truth and ledger rows remain owed with explicit approval; no code/
  script/CI/test change today.
- **Single simulator engine: C89 core, Rust interpreter as test oracle (D232, 2026-12-17).**
  The shipped simulator (Session/plant loop, `opendiads run`, DAP/debug and any future host
  simulation) drives the same C89 runtime core as steel through the safe wrapper; no
  config-dependent engine switch and no second product engine. Rust `Interp` is a test-only
  reference oracle for differential/generative checks (or removed after parity) and must not
  define alternate product semantics. Cross-check tests expand to loader/error/fault/numeric/
  edge and later v2 host/typed/FB/CALL/stop/lifecycle behavior; C-core defects blocking
  parity must be fixed first. Refactor, oracle demotion, differential/negative tests, docs/
  ledger updates remain owed with explicit approval; no code/test change today.
- **v1 prototype status and v2-only mainline (D231, 2026-12-17).**
  v2 is the sole product mainline; there is no long-term v1 maintenance, dual-version
  runtime support, or v1->v2 translator commitment. Early-stage v1 code/tests/goldens may
  remain temporarily as reference/regression comparison with no support promise; D200
  legacy entries/D201 frozen v1 contract are historical boundaries. Backlog item R tracks
  a cleanup prompt triggered at the first end-to-end v2 mainline gate (D171 alignment +
  v2 runtime/host/toolchain with a v2 image in simulator and target/steel) or immediately
  before the first public release, whichever comes first; cleanup itself needs separate
  confirmation. Automatic gate wiring and actual removal/archival remain owed with
  explicit approval; no code/contract/header/script change today.
- **Traceability ledger implementation choice (D230, 2026-12-17).**
  The D226 ledger is a versioned JSON file at `docs/traceability/ledger.json` (one row per
  `## Dnnn`, ordered by ID, D226 fields/status enum), validated by a Python stdlib helper
  behind `scripts/gate-traceability.sh` and wired into `check.sh`/CI; deterministic generated
  Markdown `docs/traceability.md` carries the matrix and owed/deferred/defect summary; backfill
  covers D1-D230 honestly; no external YAML dependency (system python has PyYAML, pixi python
  does not). Ledger/schema doc/helper/gate/CI wiring/generated view/backfill/C0 negative
  fixtures remain owed with explicit approval; no code/script/ledger file changes today.
- **Contract-sole authority chain and D198/D200 amendment (D229, 2026-12-17).**
  Versioned bytecode contracts (`opendiads-bc.md` v1, `opendiads-bc-v2.md` v2, future
  version files) are the sole normative specification per version; decisions record
  rationale/history, architecture is informative, and header/bindings/constants are
  checked or generated projections. Pending consolidation, accepted D157-D201 decisions
  are incorporated by reference as normative direction and no implementation slice relies
  on an unconsolidated ruling. D200 is the later amendment to D198 item 5: v1 legacy
  48/64-byte layout freezes only v1; v2 uses the D171/D200 exact-pair ctx/runtime layout.
  v1 cleanup, v2 body consolidation, contract-sync gate (with C0 negatives), D171
  alignment and D198/D200 ledger links remain owed with explicit approval; no code,
  header, binding or script changed today. D229 is tracked by the D226 ledger once
  authorized.
- **Dual licensing and release compliance (D228, 2026-12-17).**
  Main repository stays Apache-2.0; OpenDIADS-RTE and its vendored C89 copy stay MIT; no
  relicense. Vendored/crate/release artifacts carry MIT license text and attribution;
  package metadata/README use the legal-confirmed combined SPDX expression where both
  licenses apply (e.g. `Apache-2.0 AND MIT`); NOTICE covers RTE/MIT, MIT skill ports, and
  donor/Apache provenance; license/deps/provenance gates become fail-closed over actual
  vendored/package contents with C0 negative fixtures. Files, metadata, NOTICE, release/
  SBOM checks, gate changes and stale attribution cleanup remain owed with explicit
  approval; legal wording needs legal confirmation. D228 is tracked by the D226 ledger once
  authorized.
- **Present-state single status source and documentation-currency gate (D227, 2026-12-17).**
  One machine-readable source owns present-state facts (phase/landed/unbuilt/deferred items,
  plan status, active plan, verification/gate results, derived counts); README/roadmap/plans
  index/PROVENANCE counts/status digest are generated or validated projections of it.
  `docs/README.md` becomes the canonical docs index/status pointer and competing status-source
  statements are removed. A fail-closed documentation-currency gate with C0 negative fixtures
  is wired into `scripts/check.sh`/CI and enforces the status <8000-byte cap. Schema/path,
  generator/validator, docs migration, gate and stale-state cleanup remain owed with explicit
  code/script approval; no gate/script exists today. D227 is tracked by the D226 ledger once
  authorized.
- **Ruling-to-implementation/test traceability (D226, 2026-12-16).**
  Single machine-readable ledger keyed by ruling ID: every `## Dnnn` entry in decisions maps
  to exactly one row/group keyed by stable ruling ID (sub-items only under that ID; no
  second numbering system), with status enum (`ruled-not-built`, `deferred`,
  `implemented`, `verified`, `superseded`), layer/slice, implementation pointers (files +
  symbols/APIs/headers; empty only where status allows), test pointers (test file/case
  names and/or command/gate leg), evidence (how verified/last gate/command identifier;
  never secrets/large outputs), doc pointers, deferred unlock condition/reason (required
  for `deferred`), supersedes/amends links; plain text YAML/TSV/JSON matching existing
  Python-gate style, no external service/tool account. Status discipline/bidirectional
  consistency: `ruled-not-built` may omit impl/tests but retains owed/decision/plan
  pointer and cannot disappear; `deferred` must name its unlock condition; `implemented`
  requires an existing implementation path/symbol and non-empty test pointer; `verified`
  requires existing named test/command/evidence and named verification path; any document/
  plan/decision claim of done/tested/implemented/verified must match a `verified` (or
  applicable implemented) ledger row with real evidence (extends C5 wording checks); every
  `## D` entry has exactly one ledger row; every ledger ruling ID resolves to an existing
  D entry; `superseded` links to an existing successor; duplicates/orphans/unknown status
  values fail the gate. Generated views/document reconciliation: ledger is source for a
  generated/bot-checked traceability matrix and owed/deferred/defect summary view (e.g.
  `docs/traceability.md` and/or generated PLAN/README regions), never hand-edited (C4);
  traceability gate reconciles PLAN/status/README owed/defect/deferred summaries with the
  ledger-generated view while `status.md` keeps its <8000-byte cap and links details to
  ledger/plan; `gate-ruling-evidence`, `gate-doc-recon`, `gate-memory-digest` remain
  complementary. Gate/workflow: add `scripts/gate-traceability.sh` (+ checker helper)
  wired into `scripts/check.sh` and CI; first backfill classifies D1-D226 honestly
  (`ruled-not-built` for v2 docs-only rules, `deferred` with unlock condition where
  applicable, existing v1 implemented behavior/tests/code pointers where real, never
  pretending v2 obligations are done); sabotage/negative fixtures observed red per C0
  (missing row, orphan ID, fake impl/test path, implemented/verified without test/command,
  deferred without unlock, contradictory done claim, duplicate row, generated view drift);
  every new ruling lands with its ledger row; implementation slices update the row and
  reference the ruling ID in commit/plan/test links; docs-only commits run affected fast
  gates, code/test verification still runs real check.sh/CI test legs (static ledger check
  does not replace test execution or certification-grade coverage); no external
  requirements SaaS/ReqIF tooling now; ledger is export source if a real certification/
  audit need appears later. Owed with explicit code/script approval: ledger schema/location,
  D1-D226 backfill, checker/gate script, CI/check.sh wiring, generated matrix/summary
  view, C5 extension/documentation, negative-proof fixtures/tests, plan/status/README
  generated region/link reconciliation, process note for implementation commits.
- **Diagnostic observability record kinds, timeline and loss APIs (D225, 2026-12-16).**
  Canonical append-only kind/domain/status/payload registry fixed in v2 contract/header
  before implementation: stable numeric IDs with reserved ownership partitions (core
  runtime reserved, host/system, vendor/experimental extension, reserved) covering
  existing PASS_BEGIN 0x01/PASS_END 0x02/FAULT 0x03/BUS 0x04, owed D119 no-fault stop kind,
  timeline/lifecycle marker kind, and diagnostic events (stop-readback success/failure/
  timeout D220, safety supervisor/watchdog D211/D179, dropped force writes D214/D178, event
  latch/coalescing/discard D194, snapshot-pool exhaustion/coalescing D213, coordinator late/
  skipped boundary D216, bus/protocol faults D141/D193, performance samples D170/D196,
  readback failures D189). Each kind defines error_domain namespace, status bits/values,
  payload_a/b meanings, task_id=0 host/controller rule, unused-field zeroing; D186 32-byte
  layout/version/record_size unchanged; unknown kinds passed through/ignored by layer never
  reinterpreted; structured details in fixed payload mappings or host-export schemas
  (MCAP/DAP/log schema/channel), never variable-length/pointer data in the RT ring record.
  Timeline/epoch identity and host-side clock correlation: controller tick remains sole
  authoritative core logical time (core never reads wall clock D133/D180); timeline segment
  identity = D212 boot token/epoch + D208 image epoch + reset cause; host/coordinator writes
  reserved timeline/lifecycle marker record(s) (task_id=0, payload carrying epoch/version/
  cause; exact encoding fixed in v2) and/or snapshot metadata exposes current timeline
  identity so records surviving cold reset (tick zeroed), reload, warm commit, rollback or
  image epoch change are attributed to correct segment. Snapshot/export APIs return
  clock-mapping metadata: controller tick at snapshot, host monotonic-clock sample, optional
  wall-clock sample with source/monotonicity/calibration/skew/NTP-jump flags; host maps tick
  to host monotonic/wall time for display/MCAP/logs while preserving original tick/seq/
  timeline/epoch and recording mapping method; wall time never written as core time;
  privileged audit host-time+controller-tick correlation D207 uses same timeline identity
  and deployment-declared method. Layered loss/drop accounting and API: keep D186 ring
  definitions (written, overwritten, surviving window oldest/newest seq, truncated,
  per-reader gap from reader-owned last_seq, never shared unconsumed counter). Add D176
  exact-pair snapshot metadata/status structures and accessors (D190/D218 style) exposing
  ring window/overwrite/truncation/seq range/current timeline identity/epoch and per-source/
  per-channel/per-reason pre-ring drops and adapter drops (disabled/zero-capacity ring,
  source queue full, coalescing/discard, snapshot-pool exhaustion, rate-limit/write-
  failure, host/OS/export/MCAP/DAP queue loss), with monotonic/saturating counter rules,
  lifecycle reset/retain per D221 and explicit diagnostic reset only (normal snapshots
  never mutate counters). Writes remain nonblocking, allocation-free, overwrite-oldest
  under D144/D215 short critical section; diagnostic loss counters/alerts/status queryable
  by host/tools/DAP/metrics, loss classes distinct (no double counting). Adapters preserve
  seq gaps/loss counters/timeline/epoch in exported data and report own drops back to
  diagnostic counters/status. Diagnostic channel remains droppable per D207 and never serves
  as privileged-audit evidence; privileged-audit loss/failure stays fail-closed per D207.
  Evidence/owed: tables/structures, timeline marker encoding/descriptor/snapshot metadata/
  version rules, clock-correlation API and MCAP/DAP/log/FFI mapping, loss-counter/status/
  alarm/reset APIs; tests for record layout/LE/version/size, unknown-kind pass-through,
  assigned kind payload/domain/status, timeline markers across cold reset/reload/warm
  commit/rollback/image epoch/tick reset, clock mapping sample/monotonicity/NTP-jump/
  uncalibrated flags, ring overwrite/truncation/per-reader-gap/pre-ring drops/disabled-ring/
  multi-source multi-reason counters, counter saturation/retention/reset, D207 diagnostic-
  vs-audit isolation, D215 seam multi-producer/snapshot concurrency, adapter gap/epoch/loss
  preservation, D170/D196/D203 overhead measurement.
- **Numeric fault policy and type-safety boundaries (D224, 2026-12-16).**
  Numeric faults remain strict fail-fast: integer division by zero latches
  ODI_BC_ERR_DIV_ZERO (0xA1) and follows D94/D119 controller stop; REAL->INT/DINT
  conversion of NaN, +/-Inf or out-of-range latches ODI_BC_ERR_REAL_RANGE (0xA5) and
  follows D94/D119 controller stop; no silent saturation, clamping, zero-substitution or
  truncation-to-sentinel. Integer ADD/SUB/MUL wrap modulo 2^32 two's complement and
  INT_MIN/-1 wraps to INT_MIN per D26/D222; REAL arithmetic/div-by-zero, NaN/Inf/sNaN/
  compare/rounding/canonical qNaN 0x7FC00000/conversions follow D183 IEEE binary32
  (REAL div-by-zero yields IEEE +/-Inf/NaN, no DIV_ZERO fault); TIME u32 ms/LTIME u64 ns
  two-slot pair wrap D181/D217; structural/memory/task/bound/stop/native safety faults
  follow D94/D119/D148/D179/D211; programs check range/NaN/compare before conversion to
  avoid stopping the controller (D105 visible IEC behavior, no conformance claim). Type/
  bit-pattern/conversion contract: exact per-type valid values/conversions/display rules
  for v2 variable/native/FB/debug/manifest surfaces: BOOL canonical 0/1 with non-0/1
  handling fixed per operation (typed conversions/logical/standard-FB/force/safe/readback/
  debug APIs reject or canonicalize per table; untyped raw SIG does not silently reinterpret
  as BOOL without a defined rule); INT/DINT any two's-complement bit pattern in declared
  width; TIME any unsigned 32-bit value; LTIME complete 8-byte lo/hi pair only (half-pair
  rejected D182/D217); REAL any binary32 bit pattern incl NaN/Inf/sNaN (copies/load/store/
  constant preserve bits; arithmetic canonicalizes NaN per D183; no trap/exception flags);
  extension types validated by extension descriptors D188; safe values/readback/force
  targets loader/API validate type/width/LTIME-pair/range/role per D189/D182/D214/D217;
  typed conversion opcodes round nearest-even/range-check per D183; exact integer/REAL/
  BOOL/TIME/LTIME conversion table and D202 error IDs fixed in v2 contract. Type-safety
  layers/trust boundary: compiler/L1 emits type-correct v2 typed opcode sequences/type
  references (no runtime type tags D137); loader validates variable table names/types/slot
  widths/LTIME pair layout, constant table type descriptors, extension type references
  D188, standard-FB/native block interface/instance-state declarations D223, safe/readback/
  force-target type rules, signal-slot caps/overlap, and all loadable typed-opcode operands
  referencing typed descriptors/widths; VM remains untagged and raw SIG/register operations
  trust the loaded image/compiler for type correctness (memory safety/bounds still
  enforced; malformed images that pass loader but mix raw bits cannot be fully detected by
  untagged VM). Production real-hardware/security-gateway deployments rely on D167/D204
  signed/verified images and trusted toolchain; unsigned/manual/debug-modified images are
  allowed only in explicit non-production simulation mode (D167/D191/D204/D100); raw
  scripts/FFI must use typed APIs. Debug/force/safe/readback/API surfaces
  (D189/D214/D219/D190/D218) are typed boundaries: validate target variable type/value/
  pair/range/BOOL/NaN rules, reject illegal values with D202 errors, never silently coerce;
  register/pc writes via D219 paused/stopped API are raw-bit except where a typed variable
  rule applies; D219 debug snapshots/display interpret values by variable type; D223
  native/FB inputs/outputs use the same type contract. Error/audit/measurement: every
  numeric/type fault or rejected typed access produces its D202 canonical identifier/
  cause/task/program/tick; controller stop records fault through D119/D210/D220/D207/D186
  as applicable; denied/illegal debug/force/write requests audited per D207/D191; D196/
  D203 case matrix/measurement includes loader/typed-access/bounds check overhead; D221
  lifecycle matrix includes error-latch/typed-state reset/preserve; future recoverable/
  saturating numeric policies or explicit safe-conversion error-handling opcodes require
  separate rulings/APIs and never change default semantics retroactively. Owed: complete
  per-type tables and opcode/error IDs; loader typed-table/descriptor/typed-opcode/FB-
  native/safe-readback-force validation; typed debug/force/write/read/safe/readback API
  validation and D219/D214 integration; unsigned non-production mode/trust-boundary docs;
  tests for DIV0/REAL_RANGE faults/stop/audit, integer wrap/INT_MIN/-1, REAL NaN/Inf/sNaN/
  rounding/div-zero, BOOL noncanonical, TIME/LTIME pairs, extension types, malformed/
  manual image untagged limitations, force/safe/readback/debug illegal value rejection,
  signed/unsigned mode, D196/D203 overhead.
- **Standard FBs, bounded CALL/RET, native blocks and host layers (D223, 2026-12-16).**
  Standard function blocks in v2 core: v2 defines SR, RS, R_TRIG, F_TRIG, CTU, CTD, CTUD, TP,
  TON, TOF and needed timer/counter/edge operations with explicit per-instance state layout
  (state bits/elapsed/edge/counter/output/status) held in image variable/instance/state table
  or declared caller/host-owned instance-state region via signal slots (no hidden static
  mutable state; T-2/multi-instance); compiler declares instances/state slots, loader
  validates layout/types/caps; exact opcode/instruction IDs/encodings/operands/semantics/
  error IDs fixed in v2 before implementation. Timer semantics use single controller tick
  and D180/D181 64-bit ceil/never-early helpers (threshold in ticks, preset 0 first
  evaluated tick, elapsed low bits/wrap, TIME/LTIME/REAL D181/D183); input uses released/
  input-boundary snapshot D150/D213/D216 with deterministic update/edge per tick/task
  release; FB instance state visible to D219 debug snapshots/monitoring, reset/preserved per
  D221/D208/D209 lifecycle, counted in D192 RAM/D196/D203 measurement; FB semantics
  separate from D194 task-event latch/D216 boundary event consumption. CALL/RET bounded
  image-local calls: only validated image/code segments with explicit calling convention;
  static call graph acyclic/non-recursive (loader/compiler rejects recursion/calls to
  missing/out-of-range targets); bounded max depth/stack size/frame layout declared in v2/
  caps; call stack/frames caller/host-owned task/runtime/ctx storage (no core heap/global
  state; validated pointers/state D198/D176); parameters/results use defined registers/
  signal/constant/stack layout fixed by v2; every callee instruction counts toward task
  D80/D108/D121 bound/D132 step check; CALL/RET never synchronously invoke host/native/
  network/CNC motion/slow-ring function tables inside a VM pass; invalid/overflow/recursive/
  unloaded targets return D202 errors; exact opcode encodings/frame format/error IDs/stack
  caps fixed before implementation. Native function blocks: v2 defines versioned C ABI
  (D176 pointer-passed structs/signatures for instance state, declared inputs/outputs,
  tick/context/error returns; instance state caller/host-owned or image-declared;
  reentrancy/thread/task/FPU context/save-restore D135/D183/D198/D192) and build-time static
  block registry mapping block ID/version/type/signature to linked C implementations (no
  runtime dynamic loading; loader rejects missing/incompatible/version-mismatched/
  unregistered block IDs and D41 linked-build absence with D202 errors). Native blocks remain
  trusted code D106 (may reach any memory), no default time bound D114: hard-RT task
  admission requires target profile/case matrix declaring block and measuring/analysing
  worst-case execution/blocking contribution within D196/D203 C_i/response-time analysis
  (D215 bounded critical-section/blocking rules; D148/D179/D211 safety paths on hang/error);
  without declared/measured bound block not admitted to tasks requiring v2 D196 fitness claim
  (explicit non-fitness/declared-risk profile only). Errors/returns stop/route via D94/D119/
  D202; interpreted and native implementation of same block share v2 interface/state
  contract so build swaps implementation without program change; native state/layout
  participates D221/D208/D209/D219. 61499 layer: core never implements ECC execution/event
  routing/object tables. D25 ECC/algorithms compile via L1 into ordinary v2 bytecode/
  instruction stream; host/L5 (D21/D22 event tier) owns event queues/routing and interacts
  with D194 task events through explicit host adapter (no shared hidden state; D194 latches
  task events for D216 boundary consumption; 61499 event buffers/queues stay host/L5). 61499
  FB type/instance/event/data-connection/ECC object tables are not v2 core tables; when
  concrete 61499 lands they are carried in separately ruled v3/extension schema (D188 TLV/
  extension or host/L5 config; not mixed into v1/v2 standard-FB variable-table rows) with own
  version/layout/validation/tests. CNC/G-code layer: D42 G-code motion-FB service calls are
  host/L5 hard-RT thread/pass-external service calls (host function table/D43 slow-ring/
  event-ring rules or host-side service API), not VM synchronous CALLs inside a task pass;
  G-code compilation to bytecode + signal/service boundaries belongs to L1 opendiads-gcode/
  P3 CNC design with own versioned service interface/table, unlocked with P3 CNC demand
  (currently deferred); core gains no CNC/network/motion opcodes or hidden host callback;
  CALL/RET remain image-local only; D43 external function tables remain host-side slow-ring/
  event-ring never inside hard-RT pass. Lifecycle/caps/evidence: all standard-FB/native/CALL
  state included D221 matrix, D192 per-instance/per-block/call-stack RAM/caps tables, D208/
  D209 warm-update layout compatibility/preserve (FB instance counts/state layout/native
  table changes -> stop+full reload; compatible resets/preserves per matrix), D219 debug
  snapshots, D202 errors and D196/D203 case matrix/RTA/measurement. FB state layouts/
  opcodes/semantics/tests, CALL/RET frame/stack/call-graph/cycle/depth/instruction-bound/
  compiler support, native ABI/registry/version/signature/state/thread-FPU/error/admission/
  WCET tests, 61499 host adapter/extension deferral boundary, CNC service boundary/P3 unlock
  spec, compiler/bindings/toolchain/D192/D221/D208/D209/D219 docs/tests owed.
- **Representation contract and bit-pattern conversion helpers (D222, 2026-12-16).**
  Supported C89 targets must satisfy: `CHAR_BIT == 8`; exact-width `odi_i8`/`odi_u8`,
  `odi_i16`/`odi_u16`, `odi_i32`/`odi_u32`; binary two's-complement signed representation
  with no trap representations for `odi_i16`/`odi_i32`/`odi_i8`; sign extension/negation/
  bit patterns matching two's complement; little-endian image/ring serialization independent
  of host byte order; no reliance on arithmetic right shift of negative signed values;
  supported compiler/target matrix documented (all current GCC/Clang/ARM/x86 and C23-
  conforming compilers expected); non-two's-complement hosts unsupported (no "every C89
  host" promise). C89-compatible compile-time static assertions (typedef char/negative
  array-size constant expressions, no C11 `_Static_assert`) check widths and two's-
  complement representation (e.g., `-1 & 3 == 3` vs ones' complement/sign-magnitude) and
  constant-expressible bounds/trap assumptions; failing targets fail the build; port/init
  runtime self-check returns D202 error/refuses initialization if assumptions fail; negative
  build/test cases simulate non-two's-complement checks and prove C0 gate red. Centralized
  bit-pattern helpers provide unsigned<->signed reinterpretation, sign extension/narrowing,
  `ODI_I32_MIN`/mask constants, negation/division edge handling, D175 two-word 64-bit
  arithmetic/compare/shift/convert exact semantics; replace implementation-defined casts/
  assumptions in vm.c/sched.c/hal.c/ring.c/asm.c/tests: ari_wrap/add/sub/mul/div INT_MIN
  constant, rd_i16, comparisons/sign extension, REAL/typed ops D183/D162, constant-table
  decode D160/D184, tick/LTIME pair conversions D180/D182; no signed overflow/negative
  signed shift/out-of-range signed casts outside helpers. D26 wording scoped to "supported
  two's-complement C89 hosts satisfying this representation contract" (not every C89 host);
  v1 image/opcode/API/ABI remain frozen (clarification/helpers land in v2 spec/shared header/
  docs as applicable). Table-driven boundary/negative tests cover i8/i16/i32/u32 INT_MIN/
  0x80000000/-1/0xFFFF/0xFFFFFFFF, sign extension/narrowing, unsigned wrap, INT_MIN/-1
  division, compare/order, 64-bit two-word carry/borrow/compare/shift/convert, REAL bit
  patterns/typed conversions, ring/image/constant decoding, helper optimization, compile-
  time non-two's-complement negative proof; D196/D203 measures helper overhead if not
  optimized away; asm literal parsing/emission/strtol range assumptions and C library/
  char-width assumptions audited; future non-two's-complement targets require separately
  ruled bit-pattern API/implementation; header helpers/assertions/port-init check/error ID/
  rewrites/matrix/tests/docs owed.
- **Lifecycle state-transition matrix and core-enforced initialization (D221, 2026-12-16).**
  The v2 contract includes a normative matrix of state elements x lifecycle operations with
  exact actions: rows include signal array (all declared slots including complete LTIME
  two-slot pairs), input snapshot/D213 pool entries/pins/validity, force mask/forced values/
  dropped-write, 64-bit tick, control block stop/request/status/cause/reset cause/boot
  token/epoch/image epoch, D218 task_state/control word/counters/event pending/local progress/
  publish request/execution state, ctx register block/pc/flags/err/halted/breakpoints/pause,
  image/old image/tables/epoch, running readback slots/validity, D220 stop-readback status
  record, diagnostic ring/log/audit, debug session/epoch, D90 retained vars deferred;
  columns include cold power-on, external/hardware reset, watchdog/brown-out/clock/software
  reset, same-power-cycle reload, normal joined stop, D179 join-timeout stop, D94 post-
  commit fault stop, D199/D208/D209 warm-update commit, D205/D208 explicit rollback, pause/
  resume/fault/restart, load/init/teardown; each cell names action zero/reset/keep/overlay/
  pin/read-only/clear/record and ruling refs. Before arming/resuming, v2 load/init/reload/
  reset APIs enforce the matrix by zeroing valid caller-provided storage: 16-entry register
  block, signal array for declared signal_count/layout (including complete LTIME two-slot
  pairs bounded by caps), input snapshot/D213 pool entries/pins/validity, running readback/
  stop-readback status validity, ctx execution state (pc/flags/err/halted/breakpoints/pause),
  D218 task_state execution/counters/event pending/progress/state/control bits as applicable,
  declared baseline; core does not allocate/free/copy buffers (zeroing is explicit API write
  to valid caller-owned storage allowed by D198); host/caller provides valid storage/lifetime
  and no longer must pre-zero v2 load buffers; host.h/D87/D99 docs/headers updated. Frozen
  v1 contract/legacy v1 load keep v1 behavior (host-zero obligation documented there).
  Rejected load leaves un-armed/no partial mutation (D198). Operation semantics: cold/
  power-on/reset clears force mask/values/dropped-write, tick=0, new boot token/epoch, reset
  cause from protected port storage, signals/registers/input snapshot/readback/stop-readback
  validity/task counters/event pending/progress/breakpoints/pause/fault latch, retains ring/
  log/audit per policy, invalidates debug sessions, D211 hardware safe state until explicit
  reset/recovery, no auto restart D120. Same-power-cycle reload zeroes/resets signals/
  registers/execution state/counters/event pending/progress/breakpoints/pause/fault latch/
  input snapshot/readback validity/stop-readback status per matrix; preserves force marks/
  values, continuous tick, boot token, reset cause (reload not reset), control force fields;
  after zero baseline host overlays forced values onto all marked slots (complete LTIME
  pairs) before first input snapshot/egress (D130/D153/D178/D214/D217); retains ring/stop
  record/audit per D120/D207; epoch/image updated, old buffers released per rules; host/tool
  force UI valid because token unchanged (D212). Normal joined stop: D153/D169/D189/D220
  safe/zero/forced final write + one-shot stop-readback status; input snapshot/D110/D210
  stopped state/readback validity per matrix; preserve fault/stop cause/primary+secondary
  causes/per-task counters/event/task status post-mortem (D119/D120/D195); breakpoints/pause
  per matrix not silently carried to next run; no execution/egress/input writes after
  stopped; explicit reload/power cycle to run. D179 join-timeout stop: no host fill/final
  write/readback; timeout cause; port outer watchdog/D211 supervisor owns outputs; hold
  runtime memory/control block/stacks until reset; input snapshot/program stopped per
  matrix; force/marks persist until reset/reload per D197/D168; no mixed state. D94 fault
  stop: err latch preserved until reload; signals safe/zero/forced final write + stop-
  readback D220; counters/post-mortem preserved; stopped until explicit reload/power cycle;
  no auto rollback. Warm update/rollback D199/D205/D208/D209: compatible commit preserves
  signal array/force/tick/boot token/applicable control fields/declared slots, resets
  internals/counters/event pending/progress/input snapshot pool/D213 generation/epoch/
  readback validity/stop-readback status per matrix; old image/tables pinned read-only;
  rollback controlled switch preserving current signals/force/tick/control fields, resetting
  internals/counters/events, not snapshot rewind; epoch increments; incompatible topology/
  role fallback stop+full reload. Ordering: reload zeroing before new pass/input snapshot/
  egress; preserved force values/marks never lost (control block, re-applied after baseline
  clear before first snapshot/egress; forced slots return forced value, unforced baseline
  zero/initial); LTIME pairs complete D217; readback/status/stop-readback validity cleared
  until sampled; readback slots read-only non-forceable; D212 token/cause/UI/reapply + D207
  audit apply; D220 stop-readback only valid stopped/cleared/overwritten per next lifecycle.
  Table-driven dirty-buffer/cold-reset-reload-stop-timeout-fault-warm-rollback/LTIME/force/
  binding tests and load/reload/reset zeroing cost measurement (startup+load profiles, D196/
  D203 if included) owed; v1 old entry unchanged. Matrix/APIs/header/bindings/zeroing/
  host.h-D87-D99-D220 sync/tests owed.
- **Stop-readback status capture and D153 status exception (D220, 2026-12-16).** Normal
  joined stop order: quiesce bus input copy/output egress -> stop/join tasks (D148/D179) ->
  unforced safe/zero values + forced hold -> one final port output write -> port samples
  actual output/readback after final write within declared max readback time/port bound (no
  readback declarations -> record no-readback) -> writes one-shot stop-readback status
  capture -> thereafter only status/fault/audit records; no program execution/normal bus
  egress/normal input writes after stopped. Dedicated stop-readback status API/record (not
  normal input snapshot/D213 generation): stop cause/primary+secondary causes (D210), tick/
  epoch, per readback slot/target output identity, sampled actual output/readback value
  (LTIME complete lo/hi pair; D182/D217), safe/forced/actual status, validity/success/
  timeout/failure/stale reason, max-readback-time/no-readback-configured status, port
  passivation/safety-supervisor status where applicable (D211). Not written into program-
  visible input snapshot as a running input boundary; programs stopped/cannot read;
  D110/D210 input snapshot zeroing and D213 running pool uncontaminated. Host/tool/DAP/
  MCAP/log read via stopped-status/debug snapshot API (D219) or ring/status/log record.
  D153 after-final-write status-only rule explicitly includes this single final stop-
  readback status capture as status/diagnostic record, not normal input update/bus write;
  no other input writes/egress/program steps; one-shot (no periodic updates while stopped;
  new stop/reset cycle may replace per declared rules). Failure/timeout/no-readback/join
  timeout: readback not reaching expected/safe/forced within declared max readback time or
  sampling/driver failure -> record failed/timeout/stale reason/status/ring/alarm (D202
  error where applicable; port may passivate/trigger hardware safety supervisor per D211/
  declaration), remain stopped, no automatic restart/retry beyond declared one-shot
  sampling; D179 join timeout performs no readback (timeout cause/port watchdog/hardware
  safe state/status only); D167/pre-manifest boot failure uses port/hardware default safe
  state no manifest readback; running-cycle readback stays D189/D174 next-boundary behavior.
  Consistency/ownership: stop/readback status writes/reads use D143/D215 seam/bounded
  short section/field table; readback slots remain dedicated program-read-only/non-
  forceable input status slots (D189); LTIME/readback pairs complete atomic D182/D217;
  privileged stop/readback requests/authorization via D191/D207 gateway/audit; readback
  API returns consistent snapshot with validity/tick/epoch; D190/D218 task state remains
  post-mortem preserved (D119/D120/D195); D208 warm-update stop/rollback paths follow
  D210/D199; core no OS/crypto calls. Public API/record schema/D176 pair if pointer struct,
  port hooks/max-readback-time/passivation, D153/D110/D189/D210/D219 text, ring/MCAP/DAP/
  UI/audit integration, tests (normal/failure/timeout/no-readback/join-timeout/pre-manifest/
  LTIME pair/force/slot/port hardware interaction/D202 errors/D196-D203 if included) owed.
- **Debug access model: published views, paused snapshots and API-only mutation (D219,
  2026-12-16).** While a task is RUNNING debugger/DAP/monitor reads only published views/
  API snapshots, never raw ctx fields/raw live signal: D190 accessors + D218 `odi_task_state`
  consistent snapshots (state/control/progress/counters/generation/tick/stale tags), D213
  input snapshot views, D214 force-overlaid authoritative signal views (marked slots return
  forced value with source/stale tags, never raw live as valid). Core read/snapshot API
  returns consistent copies with markers; cross-task/multi-slot strong consistency needs
  D140/D154 handshake or explicit pause/stop. Pause/resume/step/stop requests go through
  D191/D207 gateway + core APIs; pause/step takes effect at safe step boundary (D96/D111/
  D142; native block waits return/D148/D179; D89 pause affects owning task only unless
  controller stop D119/D210). After pause/stop ack/quiesce, debug snapshot API returns
  consistent pc/flags/err/halted/16-register block/breakpoint table+count/pause/state/
  task-ctx identity/tick/epoch/D218 state+progress. Raw `odi_vm_ctx` offset reads are
  authoritative only when task suspended/stopped or controller stopped (D38/D198 offset view
  for that case); while running direct offset reads of ctx fields/raw signal slots are
  non-authoritative/prohibited (debugger/DAP/bindings use snapshot/published-view APIs).
  Step executes one instruction then pauses with D142 resume-skip; breakpoint add/remove/
  clear/list applies under D215 field/seam rules visible next step boundary; all privileged
  debug requests (allowed/denied) produce D207 durable audit (principal/role/session/source,
  target/result/reason, no secrets). API-only mutation: public core APIs + regenerated
  bindings/DAP for pause request/resume/single-step/controller stop request/status/cause
  (D119/D210)/breakpoint add-remove-clear-list/consistent debug snapshot/register-pc write/
  variable-signal write/required accessors; every API validates pointers/D176 pair/loaded/
  armed/task/index/bounds/state, returns D202 errors, outputs only on success (D198).
  Register/pc/execution-state writes only while task PAUSED/STOPPED or declared safe
  quiescent point; signal/variable writes while running use D191/D214/D215 privileged write/
  force observation rules (force overlay authority/audit), never direct raw memory writes
  by debugger/binding; D125 direct host control-face writes remain API-only. Warm-update/
  reset/epoch changes invalidate stale debug snapshots/requests (D208/D206/D212); debugger
  refreshes epoch/state and re-acks; no blind write across epoch change. Shared debug/
  accessor/snapshot fields follow D173/D215 field table (task-private never read directly
  by debugger; shared via seam atomic/short section; snapshots copied only under safe/
  paused state or published atomic/seqlock-consistent copies with explicit staleness);
  debug APIs never race task execution/stop/warm-update; D216 coordinator supplies
  consistent tick/state; D213/D214/D218 only running read paths; D196/D203 includes debug
  snapshot/API overhead if enabled; DAP/FFI/Rust/C bindings expose only safe APIs (no direct
  field writes; const reads only suspended/stopped snapshots). APIs/prototypes/coherence/
  source tags/pause-step ack/native-block wait/breakpoint atomic/write validation/epoch/
  gateway roles/audit/negative+concurrency tests owed.
- **Per-task state storage and authoritative STUCK judgment (D218, 2026-12-16).**
  Public `odi_task_state` layout (D176 exact pair/version; exact fields/offsets/alignment/
  static assertions in v2/D171 table) is host/caller-owned array of `task_count` entries
  (<= D192 caps.max_tasks/structural limit; loader/deployment validates), attached via
  D200 `odi_runtime` task-state pointer/task_count/ctx-task mapping. Core allocates/frees
  nothing/has no file-scope mutable state; host zero-initializes/keeps valid through load/
  run/stop/reload/D179 join-timeout/teardown (D198/D179); D192 RAM/per-task size/platform
  tables include it, caps/size mismatch rejects load/deploy (D202 error); reload resets
  all counters/pending/progress/state via core reset path D111/D195, stop preserves for
  post-mortem D119/D120, power cycle/control-block reset clears D190/D168/D197. Fields:
  D177 packed 32-bit atomic control/status word (pause/halted/fault-latched/breakpoint/
  resume-skip/execution-state bits; exact bits in D173/D215 field table); task identity/
  index/task_id; D195 saturating u32 counters (releases,busy_skips,pause_skips,stuck_window,
  overrun_starved,published instruction count,dispatch_mark,events_raised/coalesced/
  discarded,publish_request,optional race/overflow); D194 pending bit; execution state
  READY/RUNNING/IN_NATIVE_BLOCK/PAUSED/STOPPED/UNSCHEDULED; task-private local per-pass
  instruction count/dispatch mark (owning task only, no lock) plus authoritative progress
  generation/last-published-progress and publish-request/ack fields. Task-private fields
  not shared without seam; shared control/counters/pending/published/state transitions only
  per D173/D215 field table via bounded short section/atomic seam. Progress publication:
  local count updated per instruction/pass; published to shared task-state under seam
  release/acquire at dispatch/slice boundary/pass end/pause/fault/stop/each tick boundary
  while running/when release-accessor-coordinator sets publish_request (serviced next step
  boundary). D190 accessors return consistent latest published snapshot without task
  running; D216 coordinator boundary/release uses shared state + publish-request/ack
  handshake. STUCK/STARVED: coordinator performs accounting in boundary transaction from
  authoritative progress/execution state, not old shared count; D129 paused never stuck/
  reads nothing; first pass exempt D108/D116; if task RUNNING/IN_NATIVE_BLOCK or unserviced
  publish_request, coordinator sets request and waits up to declared bounded window for
  publication/ack before judging (never STUCK from old snapshot); native block (D114/
  D148/D179) not declared stuck on interpreted-instruction no-progress—handled by D148/
  D179 join-deadline and D211 supervisor paths; READY-but-not-dispatched/starved accounted
  busy/starved/unscheduled per D116/D195 distinct from no-progress stuck; STUCK only when
  task had interpreted execution opportunity/state confirmation and across ten consecutive
  own period releases (non-paused/non-first-pass) authoritative progress did not increase,
  then single D119/D94 stop path; inability to confirm within declared bound (missing ack
  outside declared native-block state) records cause and follows declared fault/safe-stop
  path (D148/D179/D211/D202), never guess. D195 release API applies D84/D95/D111/D116/
  D129/D194/D216 accounting in dispatch-consistent order; D208 compatible warm update
  keeps same task/state layout (incompatible stop+full reload); D210 stop phases/cause
  arbitration; D190 accessor snapshots; core no callbacks/OS. Exact layout/offsets/static
  assertions/bindings/D192 table/progress-state machine/APIs/loader/error codes/ring/
  native-block enter-exit hooks/coordinator logic/D116-D195 text/tests (slow slice/native
  block/OS preemption/paused/unscheduled/first pass/true infinite loop/ten releases/
  publish-request-ack timeout/native hang D148-D179/D211 safe stop/accessor consistency/
  concurrent query-release/D203 RTA overhead) owed.
- **LTIME force pair storage and operations (D217, 2026-12-16).** D190 control block stays
  1KB forced values (256 x 4-byte words indexed by 4-byte signal slot) + 256-bit force
  mask (one bit per slot); no size/ABI pair growth. LTIME occupies two adjacent signal
  slots (lo at base, hi at base+1; D175/D181/D182/D192); loader validates both slots exist/
  adjacent/non-overlapping/in-range/typed LTIME; 256 slots means max 128 LTIME variables
  (mixed layouts bounded by slots; D192 RAM per slot stays 4B, LTIME 8B across two slots).
  LTIME force set/clear/read/overlay operates on complete 8-byte pair in one D182/D215
  bounded short critical section/seam transaction: both mask bits and both 4-byte value
  words atomic as pair; never one bit/word alone. Host writes forced lo/hi with release
  order then sets both mark bits (or updates complete pair inside short section); clear/
  update reverse safe order; no reader sees inconsistent mark/value. Core LTIME SIG write
  filter checks both bits in same short section, treats pair as forced/drops whole LTIME
  write and increments dropped-write once per attempted pair write if either/pair marked;
  half-marked/half-valued pair is invalid state API/loader/overlay/accessor reject or
  fail-closed protect (never produce; diagnostics flag). Force APIs target 4-byte scalar
  slot or typed LTIME variable/base slot with pair width; invalid width/pair/adjacency/
  misalignment/half-pair returns D202 error; loader/variable table identifies LTIME pairs.
  Debug/monitor/FFI/UI on marked LTIME return complete 64-bit lo/hi or stale/non-
  authoritative marker (D214), never torn half; UI pair force/clear uses pair op; safe/
  readback remain 8-byte lo/hi pairs (D182/D189) same slot mapping; D213 snapshots/D214
  overlays copy complete LTIME pairs atomically; D209 warm-update retention validates LTIME
  type/width/pair adjacency/role and both mask/value words, rejecting/requiring explicit
  clear on mismatch. dropped-write increments once per discarded LTIME pair write, optional
  per-slot/race counters don't replace semantics; concurrent force/LTIME write/snapshot/
  egress-stop overlay/debug/readback/warm-update serialized/atomic per D214/D215/D182;
  fake seam tests prove no half-marked pair observable/no mixed lo-hi read on marked LTIME/
  API-loader reject half targets/pair clear-set order/128-LTIME capacity/warm-update/
  debug marker/D196-D203 overhead. Pair-index/alignment/helpers/loader/UI/D202 errors/
  filter-overlay-accessor pair semantics/tests owed.
- **Single tick-boundary coordinator and boundary transaction (D216, 2026-12-16).** Each
  controller (each core in future multi-core) has one tick-boundary coordinator (bare
  metal host tick authority/pacing; OS port tick authority/dispatcher thread/hook) owning
  tick advance (D180), input snapshot publication (D213), D194 event pending consumption,
  D195 period release collection/ordering/coalescing and boundary counters. Boundary
  transaction fixed order: (a) determine/advance boundary tick/generation (single 64-bit
  tick authority; D213 generation/tick tag); (b) host bus input copy + force overlay for
  boundary complete before publication (D153/D178/D214; preparation may be outside short
  section but ordered before publish); (c) atomically publish D213 snapshot buffer/
  generation/tick; (d) same indivisible boundary transaction under D215 bounded-blocking
  short-section/seam rules (per-task flags/bitmaps/queues/counters only, no signal
  snapshot copy): consume D194 pending in task-table order (not-ready clear+one event
  release; already ready/running/paused or same-boundary period release clear+discard
  count; same-boundary period+event coalesce one ready), collect period release reports
  for boundary, order priority then task-table (D115/D172), apply D84/D95/D111/D116/D129
  busy/pause/stuck/starved/overrun and D194/D195 counters in dispatch-consistent order,
  record releases/ready/coalesced/discarded/overflow; (e) tasks become ready/dispatched
  normally. Events/timers arriving after snapshot publish or during transaction belong to
  next boundary generation; report linearization point atomically defined so no double/
  lost attribution between snapshot publish and pending consume. OS timers/external event
  sources/persona producers do not directly mutate ready/pending/counters; via D215 seam
  they register release/event requests (atomic pending bit/sequence/bounded queue entry
  with captured tick/generation or next-generation marker) drained/applied at boundary;
  duplicate reports D195 ordinary-release; bounded queue/bitmap/coalescing capacity/
  overflow counters/errors/ring declared. D213 no-free-buffer skipped boundary postpones
  D194 pending/timer requests to next successful boundary with lost/coalesced counters/
  alerts, no silent loss; D213 overflow and D194 pending/discard align. Boundary transaction
  is sole linearization point; same-boundary coalescing and same-tick priority/table
  ordering guaranteed by coordinator order, not wall-clock race; tick stays single 64-bit
  D180 authority; timer jitter/drift/late/skip/stuck per D84/D109/D116/D195; OS peer
  time-slicing D172 remains dispatch policy; skipped boundary does not consume pending/
  period requests and leaves tick/gap detectable; later successful boundary consumes with
  generation attribution. D210 stop-initiated prevents new boundary publish/dispatch; stop
  pending/ready follows D194/D111/D120/D210; D202 errors; D208 compatible warm update
  reuses coordinator/buffers; D213 reset/stop/reload releases pins; no task barrier for
  ordinary execution (only short boundary/state transaction; D174 stands). Coordinator
  dispatch/timer enqueue-drain/boundary worst-case/queue-bitmap capacity/interrupt masking/
  blocking bounds (D215/D203) declared and included in D196/D203 case matrix/RTA incl event
  tasks; D192 RAM includes metadata; bare-metal host-paced ticks implement same order
  synchronously. APIs/state machine/queue/generation capture-clear/error IDs/ring records/
  tests (concurrent timers/events before-after-during boundary/same-boundary period+event/
  tick wrap/D213 skip/overflow/priority+table order/stop/no duplicate-lost/no task barrier/
  OS fixture) owed.
- **Sync seam, bounded blocking and C89 memory model (D215, 2026-12-16).** `opendiads_sync.h`
  normatively defines 32-bit aligned single-copy atomic load/store, atomic RMW/test-and-
  set/CAS where required, release/acquire/full barriers (compiler+hardware), and short
  critical-section enter/exit with pairing/nesting/IRQ-or-task-context rules; sections
  never block/allocate/call OS/host callbacks/span a VM step or pass. Ports declare
  capabilities; a port unable to provide bounded-blocking sections/required atomics rejects
  multi-thread/OS images needing them or explicitly runs declared single-task/non-
  production mode (D202 error). OS port short critical sections must use provably bounded
  blocking: priority-inheritance mutex, immediate/priority-ceiling protocol, or port-
  declared bounded preemption-control mechanism (bounded preemption/scheduler lock or IRQ
  masking with declared window); plain unprotected blocking mutex/semaphore is forbidden.
  Ports declare (measure/analyze) each section's worst-case hold duration, worst-case
  blocking bound including PI chains/ceiling blocking/preemption-disabled windows/IRQ
  masking and nesting depth; D196/D203 case matrix/RTA includes blocking budgets and seam/
  atomic/barrier/section overhead for every task; bounds failing R_i*1.20<=T_i make the
  image/port not v2-fit. The D173 field-access table is mandatory before core/port use: it
  classifies every shared field (control/stop words, tick, force mask/values, counters,
  event latch, control block, accessors, ring descriptor/records, seqlock payload, LTIME
  pairs etc.) as task-private/atomic-word/short-critical-section with owners/writers/
  readers/task-or-IRQ context/alignment/width/call sites/order; all shared accesses follow
  the table via seam; raw plain shared reads/writes forbidden in core/ports; 64-bit/LTIME
  pairs use declared pair/short-section rules (D180/D182); core never calls OS/includes
  opendiads_plat.h. Seqlock/multi-word memory model: every shared payload 32-bit word uses
  seam atomic load/store (or entire copy inside short section); version RMW/odd-even uses
  atomic RMW; writer order version-odd/claims/atomic payload stores/release barrier/even;
  reader acquire version/atomic copy/barrier/re-check equal/finite retry/explicit stale;
  no memcpy/plain struct copy/ordinary shared payload reads/writes; ABA/2^31 proof or
  64-bit seq/toggle-ack (D185); LTIME pairs D182 short section; ring v2/shared ring
  D144/D186; explicit barrier/atomic evidence required. Fake seam test double + bare-
  metal/OS mappings; barrier/order sabotage tests, OS priority-inversion fixture (low task
  in section preempted by medium while high waits bounded by ceiling/inheritance/budget),
  nested/IRQ rules, seqlock/retry/ABA/toggle-ack, LTIME/ring/accessor/control consistency,
  D196/D203 report inclusion of blocking/overhead terms owed; C0/C5 require executable
  named tests (no timing flake without capture).
- **Force observation points and raw-live non-authority (D214, 2026-12-16).** The signal
  array written by SIG dir=1 is a task working buffer, not the authoritative view for
  forced slots. A marked slot is authoritative only at force observation points: input-
  boundary snapshot publication (D213/D153/D174/D150, host applies forced values to all
  marked slots first); bus egress/one final port write/readback (D153/D174/D178/D189, host
  re-applies immediately before egress/final write and readback samples resulting output);
  stop safe/forced-hold fill/final write (D130/D169/D178/D189); debug/monitor/host/audit/
  diagnostic reads of a marked slot (return forced value or mark live stale/non-
  authoritative, never raw live as valid); D213 snapshot readers read force-overlaid
  published snapshot. Host writes forced value (complete LTIME lo/hi under D182 short
  section/seam), release barrier, then sets mark; clear/update reverse safe order so readers
  never see inconsistent mark/value. All force ops go through D191/D206 gateway serialized
  with snapshot publication/egress/final write/stop/commit; host applies forced values to
  every marked slot incl complete LTIME pairs before each observation point/no marked slot
  skipped. Per-SIG path remains lock-free (D178/D143/D173 atomic mask test+atomic slot
  write; LTIME pair short section); D196/D203 includes it. dropped-write counts SIG writes
  that observed mask set and were discarded; a write reading mask=0 before mark set is not
  counted; optional race/secondary stats don't replace semantics; correctness doesn't
  depend on undoing racing write because next observation overlay overwrites it and raw
  live is non-authoritative. Raw direct reads not authoritative; DAP/monitor/ring/log/
  audit/FFI/direct-host readers use forced overlay view or consult mark+forced value and
  tag stale/forced source; new authoritative readers use overlay/API; caller-owned raw
  arrays stay (D198), same-process tampering remains D100/D191 trust boundary. D209 validates
  force roles/width/LTIME pairs; D210 in-flight writes never egress because bus quiesced
  and final output overlaid; D213 snapshots overlaid before publication; D189 readback
  slots remain separate non-forceable inputs; no writeback to readback/status. Overlay
  helper/no-skip check, gateway serialization, debug/monitor source tags, raw-array docs,
  counters/interleaving tests/overhead measurement owed.
- **Input-boundary snapshot pool, reader pins and bounded loss policy (D213, 2026-12-16).**
  OS-port input boundaries use a host/caller-owned fixed bounded snapshot buffer pool
  (D198; core no alloc/free/copy): each buffer is a complete immutable signal snapshot of
  declared slot shape/types (full LTIME lo/hi pairs) plus tick index/generation/epoch/
  valid/loss metadata. Pool size = max concurrent pinned task readers (each task holds at
  most one pin; <= task_count) + publisher working/latest/spare buffers, exact formula in
  v2/D171 layout and D192/platform RAM budget/deployment validation; over-budget rejects. A
  bare-metal single shared tick snapshot (D93/D117) stays unchanged (may reuse pool with one
  shared reader/equivalent immutable snapshot). After bus copy + force overlay (D153/D178),
  host fills a free buffer and atomically publishes latest index/generation/tick via
  D143/D173 seam with release/acquire barriers, ordered with D150/D194 event boundary and
  D189/D174 readback visibility; never blocks waiting for readers and never overwrites a
  buffer with non-zero reader pin; only unpinned retired buffers reused. At release/
  declared acquisition (D152/D174/D150/D194) a task atomically reads latest index/generation
  and pins that buffer, reads/copies complete consistent immutable snapshot, releases at
  end of pass/lifetime/next required tick boundary switch (D117 rule declared per port; max
  one pin per task at a time) and on every fault/pause/stop/teardown/reload path; D210
  stop-initiated quiesces further publication; in-flight readers finish/release; D208
  compatible warm update reuses pool shape, incompatible topology stop+reload; pin/release/
  publication overhead in D196/D203 measurement. If no free buffer exists when publishing,
  host must not block or overwrite pinned buffers: it skips/coalesces that boundary per
  declared policy and increments lost/coalesced counters/status/alarm/ring diagnostic
  (D186/D202); pinned snapshots stay valid, latest published boundary remains previous,
  D194 pending latch stays pending for next successfully published boundary (events not
  lost solely from a dropped boundary), tasks detect tick/generation gap/stale boundary; a
  dropped boundary alone does not fabricate fault/controller stop unless declared; normal
  publication resumes when pins release. D194 consumes pending only after successful
  publication; skipped boundary does not consume; D189 readback visible at next successful
  input boundary; D117 pass-spanning tick refresh releases prior pin/acquires next at
  declared boundary (max one pin/task; otherwise retains prior pinned snapshot); D150
  event tasks read next successfully published boundary after change. Pool layout/pin APIs/
  sizing formula/counters/errors/D194 interaction/release paths/tests/overhead measurement
  owed.
- **Protected boot token and reset cause (D212, 2026-12-16).** Every port provides a
  reset-surviving, application-software-unwritable/tamper-evident boot token/epoch source
  (protected monotonic boot counter/secure element/TPM NV counter/tamper-protected backup
  domain/trusted RTC/OTP lifecycle information or equivalent); every cold/reset path
  (power-on/loss, external/hardware, watchdog, software, brown-out, clock/lockup, controller
  restart) produces a different token/epoch (monotonic or fresh unpredictable nonce); only
  explicit same-power-cycle reload without control-block reset/reinit keeps it unchanged;
  software reload/init must not fake reload; hardware incapable of guaranteed changed/
  unique token reports unknown and host conservatively clears force. Reset cause: port reads/
  snapshots reset registers/PMIC/watchdog/software records, clears/records prior flags per
  chip requirements before next reset contamination, classifies as far as hardware reliably
  distinguishes, and reports unknown/ambiguous (with raw/aux info where available) when
  hardware cannot distinguish (e.g., no flag = power-on or brown-out); never guess. Token/
  epoch, reset cause and D211 safety causes live in the same class of reset/power-surviving
  protected port storage; next boot/host reads, records/audits (D207/D202), then safely
  clears/updates; loss/corruption/unverifiable reports unknown/new token and conservatively
  clears. Token/epoch participates in D204 manifest binding/D205 trial/D206 prepared-
  capability old-state fencing so reset after prepare invalidates stale capability; reset/
  clear/reapply audited. Host/DAP/UI cached force lists are untrusted UI only: start/
  reconnect/periodic query compares token/epoch, reset cause, actual force mask/values and
  old-image epoch; change/unknown/ambiguous/storage fault clears cache/UI, disables old-
  force display/actions and requires explicit D191/D206 gateway re-application audited by
  D207; never auto-replay force; unchanged-token same-power-cycle reload keeps force UI
  valid (D126/D168/D130/D197); no secrets logged. Software-only token/no-token only explicit
  non-production simulation flag with visible warning; not for production/real outputs/
  safety claims. Core stays OS/hardware/crypto-free; port/trusted element owns storage/
  capture/D211 supervision/D167 keys (N22 details owed); port contract/schema/host-DAP-UI/
  fencing fields/tests owed.
- **Independent port/hardware safety supervisor (D211, 2026-12-16).** Real-output ports
  require a safety supervisor independent of the main CPU/host clock and power domain
  (external watchdog IC/SBC/FPGA/hardware safe output stage/safety relay with independent
  clock/supply monitoring). Healthy path refreshes within a declared window/heartbeat; loss
  of refresh due to host hang/crash/suspension, OS lockup, CPU fault, clock failure,
  brown-out/power loss or native-block hang (D114/D148) makes the supervisor itself drive
  physical outputs to the declared safe state without any host call. The D148/D179 host
  hook remains an early/graceful, idempotent trigger of the same safe-state path from
  constrained/interrupt context independent of stopped threads, not the sole dependency;
  hook failure is covered by supervisor timeout. Port/platform declares per output/class
  hardware-achievable safe state, maximum time bound (watchdog+output stage/driver/relay
  release/discharge), hardware-safeable output list, watchdog/window/heartbeat/refresh
  policy and self-test; deployment/platform validator checks; missing/failed self-test/
  uncovered-output real-output ports refuse real output drive or are explicitly
  simulation/non-safety-only; bare-metal real output has the same requirement (no D114
  exception); OS/non-output/simulation ports may declare no-supervisor/non-production
  mode. Normal join stop follows D153/D169/D189 final fill/write/readback while supervisor
  is armed and transitions to stopped-safe/disabled-output without fighting final write;
  D148/D179 timeout hook early-triggers with supervisor backup; D189/D167 boot/pre-manifest
  failure uses same port/hardware safe state. Safety-trigger/timeout cause/reset cause/boot
  token persist in reset/power-surviving port storage and are read/recorded/audited
  (D197/D207/D202), not only volatile control block; outputs stay disabled until explicit
  reset/recovery/authorization (D167/D189/D197/D191), no auto re-enable. Not a functional-
  safety certification claim; port schema/validator/normal-stop coordination/nonvolatile
  storage/recovery/port implementations/tests owed.
- **OS-port stop phases and atomic cause arbitration (D210, 2026-12-16).** Every controller
  stop has stop-initiated (atomic CAS on controller stop/request word records primary
  cause/trigger task/error/tick before output action; no new release/dispatch), in-flight
  window (OS threads check atomic stop word every step boundary D177 and exit before next
  instruction; native blocks wait for return D114; host immediately quiesces bus input/
  egress per D153/D148 so in-flight writes never reach physical outputs; in-flight live
  signal/counter/ring updates are tagged as in-flight, not final outputs; no thread kill
  D148/D179), and stopped (after all join: D130/D153/D169/D189 safe/zero fill, forced hold,
  one final port write/readback; on D148 deadline D179 branch: no host fill, no final port
  write/readback, port outer watchdog/hardware safe-state hook owns outputs, memory held
  until reset; only status/fault/audit records after stopped). Primary cause/status is
  atomically won by first CAS; later concurrent faults/requests (including host stop vs
  task fault/bound/stuck) never overwrite it and are recorded as secondary causes/counters/
  trigger task+error+tick in control block/D119 stop record/D186 ring/D202 codes/audit;
  cause recorded before final state; one D119 stop path. D110/README "nothing else runs"
  scoped to no new dispatch/no next instruction after stop word observed; OS ports have
  bounded in-flight window (one step boundary or native-block return, bounded by D148/
  D179) with bus egress quiesced; deterministic final stopped state only after join/D148
  deadline per D153/D179; bare-metal step-boundary semantics unchanged. Control-block stop
  phase/primary+secondary fields/APIs, D119 stop record kind/payload, egress-quiesce/test
  hooks and fake-seam/OS-fixture tests are owed.
- **Warm-update automatic preservation and manifest slot roles (D209, 2026-12-16).**
  D208 layout compatibility additionally requires the same per-slot forceability,
  direction, readback/status and safe-value target roles as the running image/manifest;
  code/constants/TLV extensions/layout-conforming values/safe-value contents may change
  only while those roles stay compatible. A forceable->readback/status/non-forceable
  change, direction/readback/status role change, or type/width/LTIME pair layout change
  rejects prepare with a D202 canonical error and falls back to stop+full reload (or a
  compatible manifest). On a compatible update, preservation is automatic with no per-slot
  preserve declaration: whole signal array values, all same-power-cycle force marks/values
  (role/type/width and complete LTIME lo/hi pair validated), controller tick/boot_token/
  reset_cause and applicable control-block fields are preserved (D180/D182/D197/D199/
  D208); task/program internals (pc/registers/flags/err/halted/breakpoints/pause/counters/
  event latches) reset (D111/D194); rollback uses same automatic preservation of current
  signals/force/tick/control fields, not snapshot rewind. Never silently drop/remap/coerce
  force and never force readback/read-only/status slots (D189) or write past the new array;
  explicit force clear is a D191/D206 gateway privileged operation durably audited (D207)
  then re-prepare. Retire D199 per-slot declared-retained-slots/D176-struct-in-TLV for v2
  warm update; D176 stays pointer-passed public API structs, D188 stays serialized image
  TLV; retained variables beyond signal slots remain D90 deferred; future layout-changing/
  state-migration online update needs a separate ruling with D188 TLV or D176 API schema.
- **Warm-update layout compatibility, resources, epoch and rollback semantics (D208,
  2026-12-15).** Warm update is restricted to layout-compatible images: same task count/IDs/
  periods/priorities/core-ids, program count/list and task-program binding, ctx/stack/task-
  state layout, variable table names/types/slots, signal array shape/type/LTIME pairs and
  compatible D193/D204 bus slot table; code/constants/TLV extensions/layout-conforming
  safe/readback declarations/signed manifest/image and security versions may change.
  Incompatible topology/layout rejects prepare (D202 error) and falls back to stop+full
  reload (D165/D199). All buffers remain caller/host-owned (D198), core no alloc/free/copy;
  task slots/ctx/task state/register blocks/OS stacks/TCBs/TLS/FPU contexts are preallocated
  and reused across warm update, with no creation/deletion/allocation after commit quiesce
  begins (preallocated port re-creation prepared during prepare; failure old untouched).
  D192 RAM budget/deployment validator adds warm-update peak: old image+tables + new image+
  tables + preserve/staging/validation buffers + declared port overhead (stacks/threads not
  doubled due compatible layout); over-budget rejects. Old image/tables pinned read-only by
  host through D205 trial/rollback decision and reclaimed only on explicit trial end/cleanup/
  re-sign. Staged outcomes: prepare/validation/auth/layout/budget failure or abort before
  quiesce -> old continues untouched/discard shadow; commit quiesce/join timeout -> D148/
  D179 stop-safe (controller stops, no host safe-value/fill, no final port write/readback,
  port watchdog owns outputs, memory held until reset; not abort-to-old; no old resume; no
  mixed state; recorded/audited); successful swap -> new image next tick, old pinned
  read-only, new-image fault D94 stop no auto rollback; explicit rollback (D205 trial window
  or authorized re-signed higher-security version) is another validated/fenced/audited
  switch, not snapshot rewind: whole signal array values, force, tick and control fields
  keep current values when layout/roles are compatible (D209), task/program internals/counters/event latches reset (D111/D194/
  D199), prior side effects remain; obeys D204/D205/D206/D148/D179; no auto rollback. Add
  public image/version epoch in D190 control block/D200 runtime exact layout, updated in
  the same short seam critical section as successful swap/rollback, readable/compared by
  host/port/tools with D204/D205/D206 fencing to detect mixed views/stale capabilities.
  Layout table, epoch field/API, peak RAM formula/platform table, port thread park/reuse
  or preallocated join/recreate protocol and tests owed.
- **Two-channel audit: durable privileged audit vs async diagnostic telemetry (D207,
  2026-12-15).** Every D191 privileged operation produces a synchronous durable append-only
  audit record before effect/completion (D206 warm-update intent/result is the reference;
  other operations declare their pre-effect/result ordering); durability failure rejects the
  operation fail-closed with state unchanged (or applicable D148/D179/D167 safe stop).
  Privileged audit records are never overwritten/dropped/truncated while unarchived,
  tamper-evident (hash chain/Merkle/WORM or equivalent with verification/optional external
  anchor/remote replication), read-only for authorized auditors, timestamped with host time
  and controller tick (D180/D186), cover allowed and denied operations, and log no secrets;
  disk-full/write/fsync/retention failure blocks new privileged operations and alarms.
  Diagnostic/telemetry logs remain asynchronous RT-safe (ring/log/MCAP, drop-oldest with
  explicit loss counters/alerts, batched fsync allowed) and are never privileged-audit
  evidence. This supersedes the privileged-audit/async-fsync parts of
  `audit-logging-design.md`; its generic diagnostic ideas stay reference input. Explicit
  local-trust/unsigned non-production simulation mode may declare non-durable audit only
  when visibly non-production. Core stays crypto-free; audit backend/storage/anchor/read-only
  access/retention and schema/tests are owed.
- **Warm-update commit capability, fencing and durable audit (D206, 2026-12-15).** Prepare
  returns a short-lived single-use prepared-update ID/capability bound to canonical image
  identity/hash/signature/version/epoch/security version/D204 manifest hash, old image/
  version/epoch and boot_token/reset_cause, principal/role/session/source, preserve
  declaration and expiry/nonce. Commit is a separate D191-gateway privileged request that
  re-validates principal/role/session freshness/revocation, nonce/replay/single-use/expiry,
  and boot-token/old-image/epoch/manifest unchanged since prepare; mismatch/expiry/
  revocation/reset rejects with old state untouched and requires re-prepare (or D148/D179/
  D167 safe-stop). Staging is immutable/write-protected or commit re-verifies/recomputes
  hash/signature on the same buffer/handle/path against the prepared digest; active
  manifest matches exact new image; no mixed state. Gateway serializes privileged ops
  across prepare/commit/abort, blocking concurrent force/write/pause/step/breakpoint/DAP/
  stop/reload/other updates/privileged reads during the transaction and quiescing host/
  bus/ring/control per D199. Privileged commit requires synchronous durable append-only
  audit `commit-intent` confirmed before swap (all identities/versions/epochs/preserve/
  quiesce/join/decision, no secrets); failure rejects old-untouched; after swap a durable
  `commit-result` is appended; post-swap append failure enters stopped/port safe state with
  durable failure marker, never normal operation; audit records never dropped/overwritten;
  this durable privileged-audit path overrides best-effort async diagnostic logs and
  applies to all D191 privileged ops. Capability schema/store, revocation/fencing, staging/
  rehash, audit backend/schema and tests are owed.
- **Anti-rollback trial window and security-version floor (D205, 2026-12-15).** Production
  images carry an independent monotonic security version; the device floor lives in
  port/hardware-protected monotonic storage and never decreases. Update/commit enters a
  declared trial window without advancing the floor; persisted trial state records
  candidate/previous known-good/confirmation deadline. Before confirmation, explicit
  rollback to the previous known-good slot/image is allowed (D199 prepare/commit or
  stop+reload, D191 auth/audit, signed image + matching D204 manifest). Health confirmation
  (port/profile/host criterion) advances the floor to the new image's security version and
  is recorded/audited; power loss/boot failure in trial follows D167 dual-slot/known-good
  fallback or stopped port/hardware safe state with trial state preserved and no premature
  advance. After floor advance lower-security-version images are rejected even if signed;
  old images are diagnostic/reclaim only unless re-signed as a new image with security
  version >= floor; no signed override bypasses the floor; D199 rollback is scoped to the
  trial window or re-signed higher-security-version image; D202 errors/D191 audit apply.
  Trial state/confirmation hooks/floor storage/tests are owed.
- **Signed deployment manifest and configuration integrity (D204, 2026-12-15).** The v2
  deployment manifest (safe values, readback declarations, bus/device slot/direction and
  deployment-level declarations) remains outside the image (D193) but becomes a signed
  artifact with versioned schema, signer/key identity/roles and cryptographic binding to
  the exact image identity (image hash/`image_sum`, image version/epoch, D167
  anti-rollback/version fields coordinated with rollback ruling). Production boot/load
  verifies D167 image container and manifest signature/binding/schema/semantics/freshness
  through the hardware-root-anchored chain before applying any manifest declaration;
  port/bootloader verifies on real hardware, host/deployment tools verify before deploy;
  D191 gateway auth/audit governs who deploys but never replaces manifest integrity; core
  stays crypto-free. Missing/bad signature/key, image mismatch, schema/semantic/freshness
  failure rejects the manifest with none of its declarations applied; pre-manifest failure
  stays stopped with port/hardware default safe state (D189), failure recorded/audited
  (D191/D202). Production Linux/edge without hardware/platform trust anchor must declare
  trust configuration or run only explicit non-production/local-trust mode; unsigned only
  under explicit non-production simulation flag. Keys/lifecycle belong to host tooling and
  device provisioning (D167/N22); schema/canonicalization/verifiers/failure tests owed.
- **System-level response-time acceptance (D203, 2026-12-15).** D196's on-target per-task
  worst-case measurements (`C_i`, >=100 reps, overhead calibrated, declared profile/case
  matrix) remain the input; acceptance adds mandatory fixed-priority response-time analysis
  per core for every task set: `R_i` includes own `C_i`, higher-priority task interference,
  equal-priority OS peer turn-slice wait per declared quantum (D172), and declared interrupt/
  short-critical-section/ring/accessor/native-block blocking budgets; priority overrides/OS
  mapping use declared configuration. Require `R_i * 1.20 <= T_i` for every task (stricter
  allowed; total utilization reported as sanity only); a task with an unbounded native block
  (no declared accepted hard bound) is not v2-fit. Perf report/validator schema, analysis
  tool, port declarations and passing/failing tests are owed; Linux host remains throughput-
  only, Renode gives no timing, 20% margin is engineering evidence not formal WCET/safety
  certification.
- **Canonical 32-bit v2 error codes and registry (D202, 2026-12-15).** v2 rules use a
  canonical 32-bit unsigned extended error code as the single identity from one
  machine-checkable registry; low 8 bits are the compatibility projection carried by the
  frozen one-byte `ctx->err` view (v1 codes map high-zero/unchanged), upper 24 bits carry
  domain/class/severity/rule detail/reserved expansion space. Exact bit allocation/typedef/
  API/registry format are fixed in the v2 contract before implementation; full codes are
  returned/stored by v2 APIs, runtime/control-block/accessors, ring v2, logs/audit and
  bindings; legacy v1 entries keep one-byte behavior; gate checks unique values/names,
  no wildcards/duplicates, complete rule mapping and frozen v1 values.
- **Versioned contracts and v2 normative home (D201, 2026-12-15).** `opendiads-bc.md` is frozen
  as the v1-only contract; `opendiads-bc-v2.md` is the sole normative home for the complete
  v2 byte-level/runtime contract (D157-D200 plus later third-review rulings). The v2 file is a
  normative scaffold until its sections and exact layouts are populated; no v2 implementation
  slice lands until the D171 header/bindings/layout-table sync. v1 header/image/opcodes/goldens
  stay unchanged; embedded v2 rows in the v1 contract are provisional pointers and lose to the
  v2 contract for v2. v3+ opens another versioned contract file; gates check version pointers
  and prevent new v2 tables being appended to v1.
- **Runtime context link and legacy v1 boundary (D200, 2026-12-15).** `odi_vm_ctx` keeps its
  D157 header and read-only execution-state role, and appends one `odi_runtime *runtime`
  pointer; the runtime struct has its own exact pair and carries the control-block, input
  snapshot, per-task state/control word/counters/event-latch and image/version/epoch links
  (D145/D177/D190/D194/D195/D199). New v2 entries validate ctx then runtime before dereferencing;
  callers own both and all linked storage through teardown (D198/D179). Exact new 32/64-bit ctx
  and runtime layouts/offsets/static assertions are fixed in the D171 table; the D157 48/64
  sizes are superseded for the v2 ctx. The committed headerless v1 ctx has no pair header and is
  served only by explicit legacy v1 entries/adapters, never as a D176 pair; v1 images/opcodes/
  goldens stay unchanged. Owed with code approval: header/runtime type, layout table, bindings,
  vendored copy, wrapper/legacy adapters, tests.
- **Read-only ctx view, API-only mutation and caller ownership (D198, 2026-12-15).** Public
  frozen ctx layout (D38/D136/D157/D176) is a read-only execution-state view for debugger/FFI
  offset reads; host/debugger may read pc/flags/err/halted/reg/code/signal/breakpoint fields but
  all writes go through core load/step/breakpoint/pause/scheduler/control-block/accessor APIs
  (D125 direct control-face writes now API-only). Every entry validates pointers, D176 exact
  header pair (legacy v1 pairs allowed), bp_count<=8, code_len range/multiple/<=D159 cap, pc
  range, loaded/armed state, task/index/caps; invalid returns D187 error without deref/OOB and
  rejected load leaves ctx un-armed/no partial writes. Caller owns image buffer/signal array/
  register block/control block/task stacks and keeps them valid from load through run/stop/
  reload/join-timeout/teardown; core never alloc/free/copy; bindings encode ownership/borrowing
  (Rust wrapper keeps Boxes); no opaque handle in v2, same-process malicious writes remain
  D100/D191 trust-domain; validation/const API/error IDs/tests owed.
- **Reset cause, boot token and no-force-after-reset (D197, 2026-12-15).** All cold/reset paths
  (power-on/loss, external/hardware, watchdog, software, brown-out, restart) clear force via D190
  reset (retained RAM residue cleared too); only explicit same-power-cycle reload keeps force and
  tick; control block/D190 accessors expose port/init reset_cause + boot_token/epoch (unchanged
  reload, changed reset; unknown -> conservative clear); host/tool compares token/cause/actual
  force mask on start/reconnect/query, clears cached force UI/lists, requires explicit reapply
  via D191 gateway/audit, never auto-replays; audit records clear/reapply; field/API/port
  sources/host integrations/tests owed.
- **WCET acceptance profile, repetition and 20% margin (D196, 2026-12-15).** Declared target
  profile + per-task worst-case case matrix (all opcodes/worst loops/DIV, max 8 breakpoints,
  per-step checks, dispatch/switch, interrupt injection, REAL soft-float/conversions, LTIME/SIG/
  constants/frames); on-target DWT_CYCCNT (presence/enable check, 32-bit wrap accumulated via
  u64 helpers) or port cycle counter; each task's longest pass >=100 reps max/min/median;
  instrumentation overhead calibrated/included; max_worst_case_time * 1.20 <= task_period_time
  for every task (>=20% floor, stricter allowed, failure = D104 false); Linux host throughput
  only, Renode no timing, no DWT -> port cycle counter or no v2 fitness claim; 20% engineering
  margin not formal WCET; tests/perf schema/validator and target profiles/case matrix owed.
- **Task counter widths, release reporting and local step-delta publication (D195, 2026-12-15).**
  All core per-task counters are u32 saturating (no wrap) in D176/D177/D190 fields read via
  D190 accessors; release-report API under seam increments releases/applies busy/pause/stuck/
  starved/overrun in dispatch-consistent order, same-boundary reports priority/table order,
  stopped rejected; local per-pass instruction count/mark updated by task thread, published via
  seam at slice/pass/fault/pause/tick boundary or publish-request bit (release/accessor) with
  documented snapshot granularity (native block exception D114); reload resets, stop preserves,
  power cycle clears; host tick/late counts host-owned; API/layout/tests/overhead owed.
- **Event latch, coalescing and boundary consumption (D194, 2026-12-15).** One pending bit per
  event task + events_raised/coalesced/discarded counters (D176/D177 field placement, D190
  accessors); raise sets/coalesces or discards per ready/running/paused rule; at input boundary
  after snapshot publish atomically consume pending in task-table order: not-ready -> one event
  release, already-ready/running/paused/same-boundary period release -> discard count and clear;
  same-boundary period+event yields one ready; pre-boundary change latched to that boundary
  snapshot, post-boundary raises to next; reload clears pending/counters, pause no retain,
  stopped raises rejected/ignored, power cycle clears; no queue/payload; API/tests owed.
- **Bus/device manifest and slot/direction table (D193, 2026-12-15).** Versioned host/deployment
  manifest schema (not image) + host validator emits compact D176 slot/direction table passed to
  v2 load; host checks uniqueness/overlap/range/direction/image tags/caps/LTIME 2-slot/readback/
  non-forceable; core never parses YAML, mechanically validates table and rejects program writes
  to read-only status slots (D187); host/protocol sole writer, refresh before tick snapshot;
  heartbeat u32 mod-wrap via change/modulo-delta, first refresh stale, stale threshold in
  controller ticks sets stale/fault/substitute and ring BUS record; schema/validator/table/
  heartbeat helper/tests owed.
- **Runtime capacity caps and measured RAM budget table (D192, 2026-12-15).** Public `odi_runtime_caps`
  struct under D176 passed by host to v2 load/init (max tasks/programs/variables/constants/
  extensions/signal slots/ring records + port priority/peer capability, NULL legacy v1 only,
  invalid/>structural rejected); loader enforces counts/slots (LTIME=2)/priority against
  structural maxima and caps with D187 errors before arming ctx; ring capacity checked by
  host/port/deploy. Per-port measured fixed+per-item RAM table (bare-metal vs OS stack/TCB/TLS/
  FPU, control block ~1KB+, output image, per signal/constant/extension/ring 32B) replaces ~1KB
  stack guess; host/deployment tool computes fixed+per-item from platform.yaml and rejects over
  budget separately; field/API/bindings/per-port tables/tests owed.
- **Security gateway and audit boundary (D191, 2026-12-15).** Core security-agnostic; privileged
  operation list + host/transport security gateway: remote faces require token/mTLS
  authentication, least-privilege roles, secure channel, replay/freshness/session controls,
  default-deny; local-trust/simulation profiles explicit and declared in deployment/platform;
  append-only audit records for every allowed/denied privileged op, remote fail-closed on audit
  failure, no secrets in logs; D167 crypto stays port/bootloader; gateway/roles/audit schema,
  integrations and tests owed.
- **Control-block layout and accessor API (D190, 2026-12-15).** Public fixed control-block struct
  under D176 (header + u64 tick + stop/request word/cause/status + dropped count + 8-word
  force-mask + 256 forced values, static assertions) with core accessor/mutator functions in
  `opendiads_bc.h`: init/reset/validate, tick/force/stop/counters/task descriptors/release
  reporting, all self-synchronized via D143/D173 seam, no heap/callback/varargs, u8 D187 errors,
  output only on success. Host allocates/initializes/attaches per controller, block lives through
  run/stop/reload/join-timeout, same-power-cycle reload keeps force/tick, NULL only legacy v1
  mode and invalid pair rejected; field table/API/bindings/RAM budget/tests owed.
- **Trusted safe-value/readback boundary and timing (D189, 2026-12-15).** Manifest safe
  values/readback apply only after D167 verification + successful load + manifest validation;
  pre-manifest boot failure uses port/hardware default safe state (never unverified manifest
  values); normal joined stop writes unforced safe/zero + forced hold under short section (LTIME
  pairs) then one final port write (no controller-wide instant-atomic claim; multi-slot D154
  coherence; timeout D179 no host fill). Readback slots are dedicated host/port-written,
  program-read-only input slots, excluded from force/safe targets (loader rejects declarations),
  LTIME 8-byte pairs; readback sampled after egress/final write and visible at next input
  boundary (no same-tick feedback); stop readback collected after final write before status-only
  records; manifest/loader/port/host tests owed.
- **Strict TLV extension section (D188, 2026-12-15).** Type codes 0x01-0x06 fixed, header
  extension descriptor `ext_off/ext_len/ext_count` validated under D184 image_sum with
  4-byte alignment/no-overlap/count-length consistency; records 4-byte aligned, tag-sorted unique
  8-byte header tag u16/flags=0/reserved=0/length u32 (>=8, multiple of 4); unknown tags/types/
  versions and undeclared vendor extensions rejected (no optional-skip; vendor only via declared
  port/build registry + validator); variable type references checked; boundaries/error codes/
  parser/registry/tests owed.
- **Complete error-code identifiers (D187, 2026-12-15).** One-byte D158 zones stay; 0x8A is
  `ODI_BC_ERR_LOAD_SIZE` (D159 cap/header-length overflow); 0xA2 canonical name is
  `ODI_BC_ERR_INSN_BOUND` with `#define ODI_BC_ERR_WATCHDOG` alias (same value); all ruled
  v2/task/variable/bus/API/constant/extension/port rules get unique identifiers/values in
  their zones (0x90-0x9F, 0xB0-0xBF, 0xC0-0xCF, 0xD0-0xEF, 0xF0-0xFF) before implementation, one
  per rule/no shared generic code; contract/header/bindings/negative tests owed.
- **Ring v2 self-describing record and loss accounting (D186, 2026-12-15).** Fixed 32-byte v2
  record layout with version=2/record_size=32 inside each record and format_version/record_size
  in the ring descriptor; explicit `written`/`overwritten`, window oldest/newest seq, snapshot
  `truncated`, and per-reader seq-gap lost accounting (no single-consumer "unconsumed" count);
  v1 16-byte adapter, unknown version rejection, append-only kind/domain/status tables, FFI/log/
  MCAP migration and tests are owed; 64-byte? no, 32-byte fixed capacity/RAM (D163) stays.
- **Seqlock protocol completion (D185, 2026-12-15).** 32-bit odd/even seqlock default: init
  payload->barrier->even seq->barrier; writer odd/acq, payload, barrier, even; reader even
  acquire, barrier, copy, barrier, re-read equal else retry finite budget returning explicit
  unavailable/stale; one logical writer per frame (multi-producer serializes full update under
  D143 short section/host lock), writer sections short/non-blocking; per-frame ABA proof
  (<2^31 updates between reader's two seq loads) or use optional 64-bit seq/toggle-ack; per-bus
  declarations/tests/helper owed.
- **Whole-image v2 checksum and constant-table layout (D184, 2026-12-15).** v2 header adds
  `image_sum` FNV-1a 32 over all v2 image bytes (header/code/constants/variable/task/
  extensions; self field excluded) verified before decoding (v1 keeps `code_sum`); constant
  descriptor `const_off/const_len/const_count` validates alignment 4, length=count*4 overflow-
  safe, in-bounds/non-overlap, count <=65536 and port capacity; entries are raw 32-bit LE words
  (LTIME pair lo/hi); LOADK is 4 bytes opcode+rd+idx16 LE in D30 0xC0-0xDF segment with
  register/index bounds checks; dedicated D158 load error identifiers; loader/compiler/tests
  owed.
- **Fixed REAL semantics and soft-float reference (D183, 2026-12-15).** REAL binary32 operations
  use fixed round-to-nearest-even, no traps/exception flags, subnormals and signed zeros per
  IEEE, canonical qNaN `0x7FC00000` for arithmetic NaN results, bit-preserving copies, IEEE
  ordered/non-NE comparisons and IEC 60559 conversions with `ODI_BC_ERR_REAL_RANGE` (0xA5) for
  NaN/out-of-range REAL->int; REAL division by zero yields IEEE Inf/NaN (integer DIV fault
  unchanged). Explicit typed opcodes in D30 0xC0-0xDF segment; pure C89 integer-soft-float core
  reference; hardware FPU ports must be bit-identical, round-nearest-even/no-FTZ/no-FMA,
  save/restore state per task; compiler flags forbid fast-math/contraction; opcodes/encoder/
  test vectors/FPU conformance are owed.
- **Shared LTIME pair access and 8-byte safe values (D182, 2026-12-15).** Every shared LTIME
  signal read/write (VM opcodes, snapshot, force, normal-stop safe value, readback, debugger)
  copies/writes both 32-bit words under the D143/D173 short critical section; task-local LTIME is
  lock-free; bus transfer uses D154 handshake; D169 safe value/readback for LTIME are mandatory
  8-byte `{lo,hi}` pairs (default {0,0}), single 4-byte entries rejected by loader; no extra
  guard slot added; manifest/loader/helper/tests are owed.
- **Unsigned TIME/LTIME semantics (D181, 2026-12-15).** TIME is unsigned 32-bit milliseconds
  (0..~49.7 days), LTIME unsigned 64-bit nanoseconds (0..~584 years), matching CODESYS/TwinCAT;
  literals out of range are compile errors; arithmetic wraps modulo 2^32/2^64 using D175 helpers;
  timer thresholds use 64-bit `ceil` helpers with `tick_us` non-zero and fire the first tick at
  or after preset (never early); elapsed output truncates low bits and wrap does not affect
  firing; old signed D161 wording is superseded; compiler/opcode/helper/tests are owed.
- **64-bit controller tick count and read protocol (D180, 2026-12-15).** Control block stores
  `odi_u64` tick (start 0 at boot; reload keeps it; power cycle/reset starts 0); one authority
  increments under short critical section; all readers copy lo/hi under the same section via
  `opendiads_sync.h`; OS per-task timers only report releases stamped with current tick,
  same-tick releases ordered by priority then task-table order; late/skip accounting per
  D84/D109/D116/D149; no tick field in ctx; field/accessor/release API and tests are owed.
- **Join-timeout stop branch (D179, 2026-12-15).** If a task thread is not joined by the stop
deadline, the host performs no safe-value/zero fill, no final port write and no readback (an
unjoined thread may still write); it records a join-timeout cause, invokes the port outer
watchdog/safe-state hook, keeps the controller stopped and holds all runtime memory/control block/
stacks until reset/process exit; real-output OS ports must provide the hook and declare its safe
state/time bound; simulation ports record timeout only and claim no physical safe output. Normal
joined-stop order (D153/D169) stands; timeout status/error code and hook interface are owed.
- **Core-side force filter and host forced-value overlay (D178, 2026-12-15).** D145 control block
  carries the 256-bit atomic force-mask bitmap, forced values and dropped-write count; every
  `SIG dir=1` write atomically tests its mask bit and drops/counts if marked, otherwise writes
  the live slot; host applies forced values to all forced slots before snapshot and before
  egress/stop, writing value + barrier before setting the mark bit; fields ride D176/D173 tables
  and per-write atomic read is measured in D170.
- **Control-state atomic words and fast-path step checks (D177, 2026-12-15).** Per-task packed
  atomic control/status word plus controller atomic stop word in the D145 control block; per-step
  atomic loads with no lock, short critical section only for multi-field transitions/fault
  latch/breakpoint table/accessors; release/acquire publication order; new exact ABI layout pair
  under D176; field table, call-site changes, fake-seam and OS-fixture tests and D170 overhead
  measurement are owed.
- **Exact ABI size/version table (D176, 2026-12-15).** D157's leading `struct_size`/`abi_version`
  header is limited to pointer-passed public ABI structs (ctx, control block, public option/
  request structs); each struct publishes an exact `(abi_version, struct_size)` table, newer
  libraries accept listed older pairs, and unlisted/newer/larger/misaligned pairs are rejected
  (no silent tail ignore). Serialized/storage/embedded structures (`odi_ring_record`, `odi_ring`,
  `odi_u64`/`odi_i64`) are excluded and keep their own version/value rules (D156, D175).
  Compatibility tables, validation helpers and per-pair layout tests are owed.
- **C89 two-word 64-bit types (D175, 2026-12-15).** `odi_u64`/`odi_i64` are pure C89 two-word
types (two `odi_u32` fields `lo` then `hi`, 8 bytes, 4-byte alignment, low word first) with core
helper functions for arithmetic/compare/convert; no `long long`, `<stdint.h>` or compiler
extension in header/core; serialized values store low then high word; strict C89 gate unchanged.
The type definitions, helper API/tests, bindings and layout assertions are owed.
- **Tick-boundary host I/O cycle (D174, 2026-12-15).** OS ports use the controller tick (D151) as
the host I/O cycle boundary with no task barrier: each tick the host copies bus inputs (per the
port/persona declared refresh cadence), overlays force, publishes one tick-indexed input boundary,
and egresses live outputs at tick end (partial frames possible, D100; coherent frames use
D140/D154); OS tasks snapshot the latest published boundary at release. Bare-metal within-tick
order and D153 stop order stand. OS host loop, atomic boundary publication, port/persona
refresh declarations and fake-tick/OS-fixture tests are owed.
- **Core-port sync seam (D143, D173, 2026-12-15).** The seam is the dedicated header
  `opendiads_sync.h` (atomic 32-bit load/store/RMW, barrier, short critical-section enter/exit),
  the single exception to D24's core-calls-nothing rule; the core still never includes
  `opendiads_plat.h` or calls an OS. A normative field-access table (task-private / atomic word /
  short critical section, with owners and call sites) lands in contract/header before any core
  use, including `vm.c` signal-slot accesses; bare-metal/Linux mappings and a fake-seam test
  double are owed.
- **OS-port peer slicing (D172, 2026-12-15).** OS ports share one OS priority level per equal
  IEC priority and use OS time slicing / round-robin with OS-defined order; different IEC
  priorities stay lossless (D146); bare metal keeps cyclic task-table order (D147). Ports
  declare their time-slicing configuration/peer support, and a port without shared-level time
  slicing supplies a declared equivalent turn mechanism or rejects equal-priority-peers images
  with a load error; OS-fixture fairness/no-false-stuck tests are owed.
- **Authority-chain alignment (D171, 2026-12-15).** Before any D143-D199 implementation slice
  lands, one minimal alignment updates the settled ABI pieces (leading `struct_size`/`abi_version`,
  D200 ctx layout with appended `odi_runtime *` plus exact new 32/64-bit ctx/runtime layout
  table, existing error codes/zones, 32/64-bit layout assertions, regenerated
  bindings and vendored copy/pin chain) and clears stale normative sentences already settled by
  existing rulings (D130/D169 stop safe values, D23 pointer register file, D162 REAL, D160
  register compare, D28 remnants, IEC compiler count); unsettled v2 fields stay out of the
  header. Thereafter each ruling that touches ABI/header/contract lands header, bindings,
  contract and its layout/behavior evidence in the same slice. See D171 in `decisions.md` and the
  phase-1 plan.
- MISRA/GJB: licensed tooling or an explicitly abandoned compliance gate.
