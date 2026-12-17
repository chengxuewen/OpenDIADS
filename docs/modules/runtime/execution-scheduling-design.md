# Execution scheduling design — profiles, deployment composition, and roadmap

> Status: **adopted design basis for D254-D257 (informative rationale; normative text in
> `docs/contracts/opendiads-bc-v2.md` and `docs/contracts/deployment-config-v1.md`)**. This
> document records the scheduling design discussion and verified research from 2026-12-17.
> **Adjudication outcome (D254-D257, 2026-12-17):** D254 adopts the U/P profile model (Profile
> U unified core scheduler mainline; Profile P explicitly preserves D135; profile-neutral
> image/task table; per-VM profile in D204 manifest); D255 adopts multi-VM 4a/4b and defers
> 4c worker-pool leases with explicit unlock; D256 adopts strict U native-block admission
> (trusted bounded/non-blocking or cooperative-checkpoint metadata + RTA; violations fail
> closed; unbounded only P/declared non-hard-RT); D257 assigns scheduling/profile fields to
> the existing platform.yaml/deployment.yaml schema owner (backlog L/H) and forbids a parallel
> scheduling YAML schema. The N0/M0 contract text is frozen in those contracts; plan rev5
> maps N0-N7/M0-M6 into D251 slices (N0/M0=P1-3 gate; N1=C1-13/14; N2=C1-15; N3=C1-16
> deferred unlock; N4=C1-17; N5=C1-18 D166 deferred unlock; N6=C1-19;
> N7/M6=G3-1/G3-2/G3-3+R1-5/R1-6). P1-3 gate/C0 negative fixtures/header/layout/tests and
> all implementation remain owed with explicit approval; no code is authorized by this
> document.
>
> Verified source notes: [`../../reference/plc-runtime-scheduling.md`](../../reference/plc-runtime-scheduling.md).

## 1. Goal and scope

Implement all six scheduling scenarios:

1. Shared layered model (deployment layer, logical VM/core layer, execution provider).
2. Bare-metal execution: one CPU context per core, timer interrupt sets flags, scheduler
   switches task contexts at bytecode step boundaries.
3. OS unified execution: one OS thread per VM/core, pinned to the configured core, running the
   logical scheduler; OS timer/port reports tick/release/preempt requests through the seam.
4. Multi-VM host composition:
   - 4a dedicated thread per VM;
   - 4b several VMs cooperatively time-sliced on one shared thread;
   - 4c worker pool with per-VM/core leases.
5. Multi-core VM (D166 future shape): per-core scheduler and executor; task bound to a core at
   configuration time; no runtime migration; cross-core signal protection required.
6. Explicit preemptive OS profile (D135 shape): one fixed OS thread per IEC task, OS priority
   mapping, OS preemption, per-task release snapshot, port-declared turn mechanism for
  equal-priority peers (D172).

The proposal keeps one logical model (VM/controller + per-core scheduler + task contexts) and
two explicit execution profiles. Profiles are declared per VM at deployment/load time and are
never switched implicitly.

## 2. Terms

| Term | Meaning |
|---|---|
| VM / controller instance | One image, signal array, control block, runtime state, task table, tick coordinator |
| Core (logical) | One scheduling domain with one logical scheduler instance; today core 0 only per D82/D166 |
| IEC task | Scheduler unit inside a VM: table entry with period/event, priority, program list, own ctx/register/task_state |
| Program | Code unit called by a task; not a scheduling unit |
| OS thread | Port execution resource; not a VM and not a task |
| Execution profile | Declared execution semantics for one VM: `U` (unified core scheduler) or `P` (preemptive OS) |
| Execution provider | Port mechanism carrying execution: bare-metal CPU context, pinned OS thread, shared thread, pool lease |

A VM is not one thread and not one task. One VM may contain several task contexts; multiple
contexts are not multiple VMs.

## 3. Verified research inputs (2026-12-17)

Detailed sources, URLs, and caliber are in
[`../../reference/plc-runtime-scheduling.md`](../../reference/plc-runtime-scheduling.md). Summary:

| Fact | Evidence caliber |
|---|---|
| CODESYS tasks: priority 0..31; higher priority interrupts lower on one core; equal priority round-robin; multiple tasks bound to one core behave as single core | official-page |
| CODESYS Linux IEC priority 0..15 maps to Linux `SCHED_FIFO` 56..41; 16..31 to `SCHED_OTHER` 0 | official-page |
| CODESYS Windows Control Win SL is soft real-time (ms to tens of ms jitter), not hard real-time | official-page |
| CODESYS Linux hard real-time requires RT kernel/PREEMPT_FULL, isolation, RT throttling off, jitter validation | official-page |
| CODESYS Multicore: without feature OS can distribute tasks across cores; with Multicore task groups bind tasks to dedicated cores | official-page |
| CODESYS official guidance: offload blocking calls to low-priority tasks; no blocking file/socket calls in bus task; watchdog halts task/app with exception and resets outputs if configured | official-page |
| TwinCAT: own real-time kernel extension, basic-tick-driven scheduler, task contexts with own stack/registers, preemptive multitasking, per-core independent kernels, core isolation, cycle-overrun behavior | official-page |
| OpenPLC Runtime: one `SCHED_FIFO` pthread per IEC task, optional CPU affinity, Linux-only | in-repo-source |
| QP/C QV: single-stack event loop without preemptive task context switch; QK: scheduler-lock ceiling + preemption activation | in-repo-source |
| CODESYS priority inheritance for sync primitives | withdrawn (no supporting official documentation) |
| Mainstream no-OS single-stack PLC vendor behavior | no primary vendor evidence found; class-level inference + QP/C evidence only |

Corrections carried into this design:
- TwinCAT is not ordinary one-OS-thread-per-IEC-task; it uses vendor RT task contexts.
- CODESYS does not always pin all tasks of one controller to one core; OpenDIADS D135 item 11
  pinning is an OpenDIADS single-core choice.
- OS preemption does not cancel blocking native calls; CODESYS explicitly offloads blocking
  calls and uses watchdog halt/exception as fallback.

## 4. Proposed logical architecture

```text
+------------------------------- Deployment / host runtime -------------------------------+
| VM instance table + profile declaration (U / P) + execution groups (threads/pool)       |
| + core/affinity/priority policy + host service threads (bus/protocol/file/network)      |
+------------------------------------------+----------------------------------------------+
                                           |
+------------------------ Logical semantics (shared, per VM per core) --------------------+
| VM / controller: image, signal[], control block, task table, snapshot pool             |
|  +-- tick-boundary coordinator (one per controller/core, sole tick authority)          |
|  +-- logical scheduler (one per core: ready set, priority, rotation, bounds, preempt)  |
|  +-- task contexts A/B/C: ctx/regs/task_state; shared VM state                        |
+------------------------------------------+----------------------------------------------+
                                           | execution provider (port)
+------------------------------------------v----------------------------------------------+
| U-profile providers (scenarios 2-5):                                                    |
|   bare metal: one CPU context per core + timer ISR -> step-boundary task ctx switch     |
|   OS:         one pinned OS thread per VM/core -> scheduler loop -> step-boundary swap   |
|   multi-VM:   4a dedicated thread; 4b shared cooperative thread; 4c pool lease          |
|   multi-core: one scheduler + one executor per core; task bound to core-id              |
| P-profile provider (scenario 6):                                                        |
|   one pinned OS thread per IEC task + mapped OS priority; OS preemption                 |
+-----------------------------------------------------------------------------------------+
```

### 4.1 Profile U — unified core scheduler (scenarios 1-5)

- Scheduler decisions, tick/release/event collection, snapshot publication, instruction bound,
  and fault/stop decisions live in the logical VM/core layer.
- Preemption occurs at interpreted instruction-step boundaries.
- Input snapshot is one read-only snapshot per tick shared by tasks (D117); equal-priority
  ready tasks rotate in cyclic task-table order (D147); quantum/instruction bound belongs to the
  scheduler.
- Execution providers only carry execution and report time/preempt/release requests via the
  port seam (D143/D173/D215).
- Native blocks must be bounded/non-blocking or provide declared cooperative checkpoints and
  enter the response-time analysis budget; blocking I/O belongs to host/service threads at
  tick boundaries (consistent with D153/D174 host I/O duties).
- Requires proposed rulings to amend/re-scope D146 and to amend D135/D152/D172 for the
  U-profile semantics while keeping P-profile as the D135 shape (D146's per-task distinct OS
  priority requirement becomes P-profile-only; U-profile OS ports run one OS thread per VM/core).
- The v2 implementation plan has an explicit pending-proposal impact note: C1-13/C1-14 are not
  frozen for execution until M0 resolves the U/P profile semantics (see section 4.3).

### 4.2 Profile P — preemptive OS (scenario 6)

- Preserves current D135 semantics: one fixed OS thread per IEC task, own ctx/register block,
  OS priority mapping (D146/D172), preemption between any two instructions at OS scheduling
  points, per-task input snapshot at release (D152), port-declared turn mechanism for
  equal-priority peers or load rejection if the port cannot provide it (D172),
  per-task timers/dispatchers, thread join stop with timeout handoff (D148/D179).
- All task threads pinned to the configured core (D135 item 11; today core 0).
- Native blocks may be preempted by the OS or protected by port priority policy (D135 item 10);
  blocking calls remain a blocked task/cycle overrun until watchdog/exception, matching
  documented CODESYS blocking-offload/watchdog guidance and TwinCAT cycle-overrun behavior;
  OpenPLC source verifies the per-task pthread shape only (no watchdog claim).
- Deployment/load must declare `P`; an image deployed as `U` must not assume `P` semantics.

### 4.3 Ruling and contract impact map (N0 prerequisite)

The following rulings/contract sections are affected by this proposal and must be resolved in
N0 before implementation slices change scheduler/task behavior:

| Ruling / contract area | Impact under proposal | Required N0 decision / edit |
|---|---|---|
| D93/D103/D135/D146/D147/D152/D172 (execution profiles, priority map, preemption point, snapshot, equal-priority order) | U changes OS-port model to core scheduler + one OS thread per VM/core, step-boundary preemption, per-tick shared snapshot, cyclic equal-priority order; P preserves D135 per-task threads and arbitrary scheduling-point preemption | Explicit ruling creating U/P profiles; D146/D135/D152/D172 re-scoped or split; loader/port capability declaration updated |
| D115/D117/D150/D174/D214/D216/D218/D109/D194/D195 (task/event order, snapshots, force, coordinator, late tick, task state) | Coordinator tick authority/order and task-state ownership must be defined for U single executor and P per-task threads; shared-thread/worker-pool runs need one authoritative tick order per VM/core | Contract sections: snapshot `opendiads-bc-v2.md:477`, task-table order `:613`, stop/join `:366-371`, warm-update preallocation `:296-305,:329`, coordinator `:599-601,:634`; define U/P order and shared-thread/pool tick-authority rules |
| D82/D77/D78/D79/D144/D149/D151/D166/D213 (cores, multi-core reservation, per-core scheduler/tick/signals) | Scenario 5 activates D166 later: core-id binding, per-core scheduler/coordinator/tick, no migration, cross-core signal protection, per-core rings/counters | N5 unlock condition: real multi-core target/port; loader accepts non-zero core-id only for declared multi-core profile; cross-core handshake/protection contract |
| D148/D179/D210/D219/D220/D221/D240/D241/D211/D130/D153 (lifecycle, stop/join, debug, safety/security, stop order) | U and multi-VM profiles need pause/breakpoint/step, fault/stop phases, lease-loss/stall/sibling-VM isolation, safety-stop bypass/auth/audit, status capture and debug snapshots; P inherits thread join/timeout rules | Add profile-by-profile lifecycle/debug/fault/stop matrices and shared-thread/lease failure tests to N0/N2/N4/N6 |
| D114/D223 (native blocks, bounded CALL, admission) | U requires bounded/non-blocking or declared cooperative-checkpoint native blocks; P allows OS preemption/priority protection; unbounded trusted native block cannot enter U hard-RT admission | Define native-block checkpoint/admission contract (who declares/validates WCET, violation handling, outer-watchdog dependency); reconcile D114/D223 text with U/P |
| D158/D187/D202/D204/D206/D208/D209 (errors, signed deployment manifest, warm update) | Profile must be declared per VM in deployment manifest, fail-closed validated by loader/port; unsupported/misdeclared profile rejected with canonical error code/zone; warm update/rollback profile-change rules needed | Fix profile field in D204 manifest section, loader validation error ID/zone, D206/D208/D209 profile compatibility/change rules and tests |
| D236/D227/D242/D248 and backlog L `platform.yaml` / H `deployment.yaml` | Scheduling/deployment YAML in section 6 is illustrative; must not create a parallel configuration schema | Assign schema ownership to existing planned deployment/platform manifest work or explicitly rule a new versioned shared schema; keep config untrusted-input validation and doc budgets |

### 4.4 Profile validation, manifest, and config ownership

- `U` and `P` are explicit per-VM profile identifiers in the D204 signed deployment manifest
  (image/instruction format stays profile-neutral; task table keeps periods/priorities/bounds).
- The port publishes capability declarations (U backend kind, P priority/turn support, core
  count, blocking bounds). The loader/port rejects an unsupported or mismatched profile
  fail-closed with a D202 canonical error code in a D158 zone (ID fixed in N0), never silently
  falling back between U and P.
- Warm update/rollback preserves or requires the same profile; changing profile is an explicit
  stop+reload or a separately ruled transition (D206/D208/D209).
- Profile/execution-group/core fields belong to the existing planned deployment/platform
  configuration schema owner (backlog L/H), subject to D242 untrusted-input validation; do not
  add an unowned second YAML schema.

### 4.5 Lifecycle, safety, debug, and native-block checklist (N0)

- For each profile (`U`, `P`) and each execution composition (bare metal, OS core thread,
  multi-VM shared/pooled, multi-core), define: pause/breakpoint/single-step; fault/stop phases
  and cause arbitration (D210); D179 join/slice timeout; D220 stop-readback; D218 authoritative
  task state; D219 debug snapshots; D211 supervisor handoff; D130/D153 stop output order;
  D240/D241 safety-stop/auth/audit behavior; D109 late tick; D150 event release ordering;
  D147/D172 equal-priority turn behavior; D216 tick authority.
- Shared-thread/worker-pool additions: lease-loss/stall behavior, sibling-VM fault/stop
  isolation, no cross-VM state on worker thread-local storage, and explicit ownership fencing.
- Native-block admission: U allows only declared bounded/non-blocking or checkpointed blocks
  (declared by trusted build/port metadata, validated against the image, included in D196/D203
  RTA; violation follows the controller stop/supervisor path); P uses D135 item 10 OS
  preemption/priority policy. Unbounded trusted native blocks remain outside U hard-RT
  admission, with the outer-watchdog dependency named.

## 5. Six scenario diagrams

### Scenario 1 — layered model

See section 4. Deployment layer configures VM/profile/execution groups; logical layer owns
scheduling semantics; execution provider is replaceable per port.

### Scenario 2 — bare metal (U)

```text
CPU core 0
+-- SysTick / timer ISR: tick, release, preempt flags (bounded ISR)
+-- single execution context: scheduler0
    +-- task A step -> check preempt/release -> task B step -> task C step
        context pointer swap at step boundary; native block bounded/checkpointed
```

### Scenario 3 — unified OS port (U)

```text
Linux/RTOS, isolated core 0
+-- OS thread T_VM (pinned core 0, RT priority): scheduler0 loop
|   +-- coordinator (tick/snapshot/release)
|   +-- task A/B/C context switch at step boundary (no per-task OS threads)
+-- port timer/seam -> tick/release/preempt requests
+-- host service threads (blocking file/network/bus I/O) -> snapshot/signal at tick boundary
```

### Scenario 4 — multi-VM composition (U)

```text
4a dedicated:   thread T0 -> VM A/core0       thread T1 -> VM B/core0
4b shared:      thread T_shared -> lease VM A slice -> VM B slice -> VM C slice
4c worker pool: W0/W1 -> lease VM/core slice; never two workers on same VM/core at once
```

Rules: lease granularity is VM/core; release/acquire at step/tick boundary with barrier;
state must live in instance objects, not worker thread-local storage; handoff/queueing jitter
counts in response-time analysis; blocking/native calls do not migrate mid-call.

### Scenario 5 — multi-core VM (U, future D166 activation)

```text
VM with task core-id field
+-- core 0: executor E0 -> scheduler0 -> tasks {A, B} (core-id=0, never migrate)
+-- core 1: executor E1 -> scheduler1 -> tasks {C, D} (core-id=1, never migrate)
    cross-core signal writes forbidden by default unless port declares protection/handshake
```

Requires real multi-core target/port; loader rejects non-zero core-id until enabled.

### Scenario 6 — preemptive OS profile (P, D135)

```text
VM / core 0, profile = P
+-- IEC task A <-> fixed OS thread T_A (mapped OS priority) --+
+-- IEC task B <-> fixed OS thread T_B (mapped OS priority) --+-- OS preemption/time slicing
+-- IEC task C <-> fixed OS thread T_C (mapped OS priority) --+
    semantics: arbitrary scheduling-point preemption, per-task release snapshot,
               D172 port-declared equal-priority turn (or load reject), thread join/stop timeout
```

## 6. Deployment configuration model (conceptual, not a contract yet)

```yaml
# Illustrative only; no schema exists in the contract today.
vm_instances:
  - name: controllerA
    image: controllerA.bc
    profile: U                 # U = unified core scheduler; P = preemptive OS
    core: 0
    execution_group: group_fast
  - name: controllerB
    image: controllerB.bc
    profile: P
    core: 0
    execution_group: group_rt
execution_groups:
  - name: group_fast
    mode: dedicated            # dedicated | shared_cooperative | worker_pool
    affinity_cpus: [0]
    priority: RT
  - name: group_rt
    mode: dedicated
    affinity_cpus: [1]
    priority: RT
```

Invariants:
- One execution owner per VM/core at a time (U profile); P-profile task threads are internal to
  the VM and pinned to its configured core.
- No VM may be driven by a host thread and its internal threads simultaneously.
- Profile `P` requires D135 semantics; profile `U` requires the proposed unified semantics.
- VMs on separate execution groups/cores are independent; shared signals need explicit handoff
  protocols (D140 handshake, D154 seqlock, D213 snapshots or equivalent declared protocol).
- Moving a VM between execution groups/threads only at stop/reload quiescent boundary; hot
  migration is out of scope.

## 7. Staged delivery: nodes and milestones

D254-D257 adopt the profile/multi-VM/native-block/schema decisions above; the staged phases
remain implementation proposals mapped to D251 slices in plan rev5. No code lands without
explicit authorization; each phase ends with a gate that can fail.

```text
N0 contract freeze (M0)
 +-- N1 logical scheduler + coordinator (M1)
      +-- N2 bare-metal port (M2a)
      +-- N3 unified OS port (M2b)
      |    +-- N4 multi-VM host composition (M3)
      +-- N5 multi-core VM (M4)
      +-- N6 preemptive-OS profile (M5)
                   +-- N7 full matrix verification/release (M6)
```

| Phase / node | Deliverables | Exit milestone |
|---|---|---|
| P0 / N0 Contract freeze | New rulings and contract sections plus the 4.3 impact map, 4.4 profile validation/manifest/config ownership, and 4.5 lifecycle/debug/safety/native-block matrices: scheduler authority, U/P profile definitions, preemption/snapshot/order semantics, tick/coordinator, ownership, deployment manifest fields, D166 activation rules; update conflicting D93/D115/D117/D135/D146/D147/D150/D152/D166/D172/D174/D204/D206/D208/D209/D214/D216/D218-D223 text for U/P split; traceability entries | **M0**: docs/contract consistency gate green; negative C0 checks observed red then green; no code; profile validation error IDs and v2-plan slice impact recorded |
| P1 / N1 Logical core | `task.c`, task table/state, control block, snapshot/tick coordinator, instruction bound, fault/stop, event tasks, counters; pure model tests | **M1**: scheduling unit tests green (priority, rotation, step-boundary preempt, snapshot, fault, event coalescing, bounds); deterministic trace |
| P2 / N2 Bare-metal port | Scenario 2: CPU context, timer ISR, pointer switch, on-target RTA/WCET measurement hooks, native-block admission/checkpoint contract, supervisor handoff | **M2a**: bare-metal single-VM multi-task deterministic run; measured interrupt/switch latency; overrun/blocking safety tests |
| P2 / N3 Unified OS port | Scenario 3: pinned OS thread per VM/core, timer/seam integration, host service threads, stop/join/fault propagation, RT Linux/RTOS port | **M2b**: same image gives matching trace on bare metal and OS port; jitter/response-time evidence; strict gate with no skip-as-ok |
| P3 / N4 Multi-VM composition | Scenario 4a/4b/4c: deployment schema, execution groups, cooperative loop, worker lease state machine, ownership assertions, cross-VM signal handoff tests | **M3**: mixed deployments pass; lease contention/same-VM concurrency negatives rejected; stress/long-run tests |
| P4 / N5 Multi-core VM | Scenario 5: enable core-id validation when declared; per-core scheduler/executor; per-core tick/coordinator rules; no migration; cross-core protection and stop/fault coordination; multi-core port target | **M4**: one VM across cores works with isolation; cross-core race/illegal-write negatives pass; multi-core RTA evidence |
| P5 / N6 Preemptive-OS profile | Scenario 6: per-task pinned OS threads, priority mapping, arbitrary scheduling-point preemption, per-task snapshot, join timeout/outer watchdog, native-block preemption policy, profile declaration/loader rules | **M5**: P-profile test matrix passes (priority preempt, blocking native, per-task snapshot, stop timeout, watchdog); mixed/misdeclared profile rejected |
| P6 / N7 System verification/release | All six scenarios in strict tri-state gate; sanitizer/static/fuzz/32-bit verification baseline per D247; WCET/RTA evidence per D196/D203; docs/examples per D250; traceability closure per D226/D230 | **M6**: full six-scenario matrix green with no skips; release review approved; rollback path documented; release separately authorized per D249 |

### 7.1 D251 slice governance, deferred unlocks, and verification ownership

- Every node above becomes a D251-style slice with: owner and backup, DoD, automated
  acceptance/evidence, rollback plan, and a D230 ledger row `D230:<slice-id>`; a slice cannot
  be accepted before its ledger row exists. D251 currently names the repository maintainer as
  plan owner; D252 requires a named human backup/key-custody deputy for production-key and
  release steps, and AI/role reviewers are review triggers, not accountable owners.
- C0 negative proof is required for every slice gate (not only M0): plant a sabotage that
  makes the slice's named check red, observe red, restore, observe green.
- Deferred/unlock conditions (parallel-deferred per D251): N3 unified OS port waits for an RT
  Linux/RTOS target or simulator with seam/clock support; N5 multi-core waits for a real
  multi-core target/port plus explicit D166 activation ruling. Neither blocks N1/N2/N4/N6
  simulation/development work; neither may be presented as landed before its unlock.
- Verification ownership per gate leg: N1/N2/N3/N4/N5/N6 each own their named unit/concurrency/
  fault-injection tests; N7 owns the D247 layered verification baseline (strict, sanitizer,
  static, fuzz-smoke, 32-bit, hermetic), D196/D203 WCET/RTA evidence, D250 docs/examples and
  D226/D230 traceability closure; fixtures live under the corresponding test tree/slice card.
- Plan integration (rev5): `docs/plans/v2-runtime/PLAN.md` maps N0/M0 to P1-3 (contract-text
  freeze recorded; gate/C0/ledger owed) and N1-N6 to C1-13..C1-19, with 4c, N3 and N5
  deferred/unlock states recorded; implementation remains explicitly unauthorized.

## 8. Risks and guardrails

- U-profile cannot preempt an unbounded blocking native block; enforce bounded/non-blocking
  or checkpointed native blocks in admission/RTA, or choose P-profile when OS preemption of
  blocking/long native calls is a requirement.
- P-profile doubles semantic test surface (snapshots, preemption points, equal-priority order,
  stop/join); both profiles must have independent test matrices and declared deployment rules.
- Worker pools risk cross-VM state corruption if worker thread-local state leaks; instance
  objects must own all VM/port mutable state and lease handoff must enforce ownership.
- Multi-core adds cross-core signal races and coordination complexity; do not enable before a
  real target/port exists; prefer multiple VMs per core where isolation suffices.
- CODESYS priority inheritance is withdrawn from the evidence base; do not rely on it as a
  scheduling guarantee for P-profile or U-profile.

## 9. Final conclusion

Implement all six scenarios in staged order, with **Profile U as the semantic mainline**
(shared step-boundary task semantics across bare metal, OS core-thread, multi-VM, and
multi-core) and **Profile P as an explicit declared OS profile** preserving D135 behavior for
deployments needing OS-preempted native/blocking task threads. This keeps one logical task
model, makes simulation/bare-metal/OS behavior comparable, bounds thread count for U to
VMs/cores rather than tasks, and leaves multi-core and preemptive-OS as additive, tested
profiles instead of hidden forks. Contract/semantic changes require explicit rulings before
implementation; this document is the proposal baseline for that adjudication.
