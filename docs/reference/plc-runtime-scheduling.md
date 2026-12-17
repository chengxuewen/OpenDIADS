# PLC runtime scheduling — research notes (verified sources)

> Status: non-normative research note, English. This is not a product claim and not a local
> ruling (D243 scope). It records what third-party official documentation and source trees say
> about task scheduling, threads, cores, blocking calls, and native C code, as checked on
> 2026-12-17. It is maintained next to the architectural reading in
> [`../modules/runtime/execution-scheduling-design.md`](../modules/runtime/execution-scheduling-design.md).

## 1. Evidence caliber

| Caliber | Meaning in this note |
|---|---|
| official-page | Vendor documentation page or PDF section opened/indexed on 2026-12-17; claims below quote or paraphrase that page |
| in-repo-source | Third-party source under `.refinfo/` read directly in this workspace (read-only; no code copied) |
| search-snippet | Only a search-engine excerpt was visible; not used as a load-bearing claim here |
| withdrawn | An earlier claim not supported by official material; retained only to prevent reuse |

Vendor documentation is cited for factual research; no vendor code or documentation is copied
into OpenDIADS. OpenPLC's cited file declares `GPL-3.0-only` in its SPDX header and QP/C is
GPL-or-commercial; they were read only for architectural evidence, not copied into this
Apache-2.0 repository.

## 2. CODESYS

### 2.1 Task priority, preemption, and cores (official-page)

Sources:
- Object: Task —
  https://content.helpme-codesys.com/en/CODESYS%20Development%20System/_cds_f_reference_task.html
- Multi Core —
  https://content.helpme-codesys.com/en/CODESYS%20Development%20System/_cds_multi_core.html
- Task Groups —
  https://content.helpme-codesys.com/en/CODESYS%20Development%20System/_cds_obj_task_config_task_groups.html

Verified statements:
- Task priority range is 0..31; 0 is highest. On one CPU core, a higher-priority task
  interrupts a running lower-priority task. Tasks with equal priority execute sequentially by
  round-robin time slicing. Multiple tasks bound to the same core behave as on a single core.
- Without the Multicore feature, the OS scheduler distributes multiple tasks; tasks can run on
  different CPU cores. With Multicore, task groups are bound to selected processor cores by
  the group's `Core` assignment.
- Task-local variables are cycle-consistent (one writer, readers see the defined cycle's copy);
  CODESYS documents that tasks can be interrupted by other tasks or run simultaneously, and on
  multicore systems priority cannot be used for task synchronization. Cross-core access uses
  synchronization/atomic barriers as configured (`__MemoryBarrier()` is documented for memory
  reordering effects).

Consequence: CODESYS supports both multi-task-per-core execution and multi-core execution of
one application; it does not always pin every task of one controller to one core. The
single-core pinning in OpenDIADS D135 item 11 is an OpenDIADS choice for its single-core
semantics, not a CODESYS default.

### 2.2 Linux thread priority mapping (official-page)

Source: Mapping of Task Priorities on a Linux System —
https://content.helpme-codesys.com/en/CODESYS%20Development%20System/_cds_task_mapping_in_the_linux_system.html

Verified table:
| IEC task priority | Linux priority (default) |
|---|---|
| 0 (highest real-time priority) | 56 (`SCHED_FIFO`) |
| 15 (lowest real-time priority) | 41 (`SCHED_FIFO`) |
| 16 (no real-time priority) | 0 (`SCHED_OTHER`) |
| 31 (no real-time priority) | 0 (`SCHED_OTHER`) |

The Performance Optimization (Linux) page also labels its mapping table "Mapping of IEC task
priorities and Linux thread priorities", with runtime priorities 0..255 and Linux
`SCHED_FIFO`/`SCHED_OTHER`/`SCHED_IDLE` rows.

### 2.3 Hard real-time depends on the OS configuration (official-page)

Source: Performance Optimization (Linux) —
https://content.helpme-codesys.com/en/CODESYS%20Control/_rtsl_performance_optimization_linux.html

Verified points:
- Use a real-time kernel; the page lists PREEMPT_FULL and kernel options such as `isolcpu`,
  `rcu_nocbs`, `rcu_nocb_poll`, `nosoftlockup`, disabled `irqbalance`, and
  `/proc/sys/kernel/sched_rt_runtime_us` settings.
- Disable CPU frequency scaling/SMT where possible, disable RT throttling, use `cyclictest`
  to validate changes, and monitor task jitter/CPU load in the Task Configuration Monitor.
- Split long-running tasks into smaller tasks; the highest-priority task's maximum cycle time
  should never reach its configured cycle time.

Source: Performance Optimization (Windows) —
https://content.helpme-codesys.com/en/CODESYS%20Control/_rtsl_performance_realtime_windows.html

Verified point: CODESYS Control Win SL is described as "soft real-time", not equivalent to
hard real-time PLC requirements; latencies/jitter are milliseconds, exceptionally tens of
milliseconds, and it is unsuitable for typical Motion applications.

### 2.4 Blocking calls and watchdog (official-page)

Sources:
- Fieldbus Devices and I/O Drivers —
  https://content.helpme-codesys.com/en/CODESYS%20Development%20System/_cds_device_fieldbus_devices_io_driver.html
- Object: Task — link above.

Verified points:
- The bus cycle task is the IEC task context where an I/O driver executes. Some drivers use a
  high-priority real-time task for I/O transfer and a low-priority task for diagnostics/acyclic
  services.
- A bus task must not execute file access or blocking socket functions; avoid blocking calls
  such as memory allocation or semaphores there.
- Official guidance: "Always offload blocking calls to low-priority tasks. Access to the file
  system is a blocking call, for example."
- Normal watchdog: when a task exceeds its watchdog time, the task is halted with an error
  status (exception); the application containing it and its child applications are halted;
  outputs are reset to configured default values if Update I/Os is enabled. Sensitivity
  controls consecutive/single timeout behavior. An "Omitted Cycle" watchdog covers a task that
  never starts. `CmpIecTask` provides `IecTaskDisableWatchdog`/`IecTaskEnableWatchdog` per
  cycle.

This confirms that blocking behavior is a programming/configuration responsibility plus
watchdog consequence, not something the runtime can safely cancel mid-call.

### 2.5 External libraries and task context (official-page, derived)

Sources:
- External Libraries —
  https://content.helpme-codesys.com/en/LibDevSummary/external.html
- Function Block — Calling Functions or Methods with External Implementation —
  https://content.helpme-codesys.com/en/CODESYS%20Development%20System/_cds_calling_fb_function_method_with_external_implementation.html
- IecTaskGetCurrent —
  https://content.helpme-codesys.com/en/libs/CmpIecTask/Current/IecTaskGetCurrent.html

Verified points:
- A CODESYS external library can generate C source/interface headers (`<LibraryName>Itf.h`,
  `<LibraryName>.c`) as the base for a runtime component; the component is included into the
  runtime system.
- External implementation POUs link to a runtime implementation and execute when called.
- `IecTaskGetCurrent` is documented as returning the current IEC task handle ("get own task
  handle").

Combined with the official IEC-task-to-Linux-thread priority mapping, this establishes that
on Linux an external C implementation executes as part of the calling task's execution on that
IEC task's thread. CODESYS documentation does not state the thread identity in one standalone
sentence; the conclusion is a composition of the official facts above.

### 2.6 Withdrawn / not documented

- **Priority inheritance:** an earlier claim that CODESYS runtimes implement priority
  inheritance for synchronization primitives is withdrawn. No CODESYS official page checked
  (Task, SEMA, IEC semaphore troubleshooting, External Libraries, Linux performance) states it.
  Official pages checked only say SEMA and similar function blocks are implemented in a
  non-blocking way and manage limited resources in a multi-tasking environment. Do not rely on
  or cite priority inheritance for CODESYS.

## 3. Beckhoff TwinCAT (official-page)

Sources:
- TwinCAT 3 Real-Time —
  https://infosys.beckhoff.com/content/1033/te1010_tc3_realtime_monitor/6828869003.html
- Tasks —
  https://infosys.beckhoff.com/content/1033/tc3_grundlagen/17677068555.html

Verified points:
- TwinCAT 3 Real-Time is a real-time extension running under Windows/BSD kernel mode (or
  Beckhoff RT Linux user-mode real-time extension with special network drivers). It is not
  "one ordinary OS thread per IEC task".
- Program blocks are assigned to real-time tasks; the scheduler invokes tasks with configured
  cycle time and priority; automatic priority management derives priority from cycle time
  (rate-monotonic) and can be overridden.
- Preemptive multitasking: on an interrupt (e.g. a higher-priority task) the current state
  (CPU and floating-point registers) is saved; scheduler selects the next task by priority;
  the interrupted task's context is restored and it continues later.
- Each task has a shared address space/memory and an additional stack for nested calls/local
  variables; task state is that stack plus current machine registers; context changes save and
  restore that state. Task stack size is configurable.
- All real-time kernels are triggered by a synchronous basic tick; scheduling on each core is
  computed independently; real-time tasks on different cores do not interfere unless
  explicitly interlocks are programmed. Core isolation from the guest OS is supported.
- On cycle-time overrun: the old cycle continues into the next cycle, the task exceed counter
  increments, and the system then immediately tries to start the current cycle's tasks.

Correction to the earlier "TwinCAT schedules task threads from an interrupt" shorthand:
TwinCAT schedules its own RT task contexts (stack + registers) from a basic-tick-driven
real-time kernel; higher-priority tasks interrupt lower-priority contexts at scheduling points.
The implementation is not CODESYS-style one OS thread per IEC task.

## 4. OpenPLC Runtime (in-repo-source)

Source: `.refinfo/openplc-runtime/core/src/plc_app/plc_state_manager.cpp`
- Header lines 4-6: "spawns one SCHED_FIFO pthread per IEC task ... Linux-only."
- Lines 413-460: `plc_task_body` sets `SCHED_FIFO` priority via `pthread_setschedparam` and
  optional CPU affinity via `pthread_setaffinity_np`.
- Lines 465-480: crash recovery uses a task-local `jmp_buf`/signal recovery path.

This verifies the Linux one-pthread-per-IEC-task shape in the reference source tree. Its cited
file declares `GPL-3.0-only` in the SPDX header; read-only, no code copied.

## 5. QP/C single-stack kernels (in-repo-source)

Source: `.refinfo/qpc/`
- `src/qv/qv.c:94-163`: QV kernel event loop consumes a ready set and dispatches active
  objects synchronously; there is no preemptive task-context switch in the loop. A blocking or
  unbounded handler inside one dispatch blocks the whole loop.
- `src/qk/qk.c`: QK kernel provides scheduler lock ceiling and `QK_sched_()`/`QK_activate_()`
  preemption activation; single-stack preemptive kernel shape.

This is class-level evidence for cooperative/single-stack bare-metal kernels; it is not a PLC
vendor statement. QP/C is dual-licensed GPL/commercial; read-only, no code copied.

## 6. Boundaries and unverified items

- **No-OS single-stack PLC vendor behavior:** no primary vendor documentation was found for a
  mainstream PLC runtime that is strictly no-OS single-stack. CODESYS is OS-hosted/RTOS-hosted;
  TwinCAT is an RT kernel extension on Windows/BSD/RT Linux; OpenPLC Runtime uses Linux
  pthreads. Statements about no-OS single-stack blocking are architectural inferences from the
  execution model plus the QP/C QV evidence above, not a claimed mainstream PLC vendor fact.
- **FreeRTOS documentation page:** the live page was client-rendered and could not be extracted
  as text; no FreeRTOS claim is load-bearing in this note.
- **CODESYS priority inheritance:** withdrawn as described in section 2.6.
- **Exact external-C thread identity sentence:** CODESYS does not state it in one standalone
  sentence; the conclusion in section 2.5 is derived from official pages.

## 7. Implications for OpenDIADS (informative)

The verified facts show two real mainstream execution shapes:

1. Task-level preemption through an OS/RTOS or a vendor real-time kernel, with IEC tasks
   mapped to OS threads (CODESYS Linux, OpenPLC) or to vendor RT task contexts (TwinCAT),
   plus watchdog/exception handling for overruns and an explicit rule to offload blocking
   calls to low-priority tasks.
2. Single-stack cooperative/step-boundary kernels (bare metal, QP/C QV class), where
   preemption is limited to defined boundaries and a blocking call stalls the whole context.

The OpenDIADS execution-profile proposal in
[`../modules/runtime/execution-scheduling-design.md`](../modules/runtime/execution-scheduling-design.md)
keeps both shapes explicit instead of hiding the difference: a unified core-scheduler profile
for deterministic bare metal / OS-core-thread / multi-VM / multi-core deployments, and an
explicit preemptive OS profile preserving D135 semantics where OS preemption of blocking or
long native calls is required.
