# Runtime — L3/L4

> Status: reference ported + our design docs. The runtime executes L2 bytecode; the C89 core
> lives in the separate `OpenDIADS-RTE` repo, wired as a pinned submodule (S-1 resolved
> 2026-12-10).

## Our design docs (L3)

| File | What it covers |
|---|---|
| [`design-rationale.md`](design-rationale.md) | Why the runtime is split from the toolchain; the T-2 invariant |
| [`machine-model.md`](machine-model.md) | Registers, `odi_vm_ctx`, address space, `odi_vm_step` |
| [`source-layout.md`](source-layout.md) | The T3–T8 files the RTE repo will own |

## Ported reference docs (8)

| File | Lines | What it covers |
|---|---|---|
| [`alarm-management-design.md`](alarm-management-design.md) | 47 | ISA-18.2 alarm lifecycle, priorities |
| [`audit-logging-design.md`](audit-logging-design.md) | 521 | JSONL -> SQLite WAL, SHA-256 hash chain |
| [`hardware-requirements.md`](hardware-requirements.md) | 402 | 3-tier hardware, PREEMPT_RT, isolcpus |
| [`ipc-security-design.md`](ipc-security-design.md) | 495 | UDS SO_PEERCRED, HMAC token, mTLS, RBAC |
| [`observability-design.md`](observability-design.md) | 567 | Health endpoints, Prometheus, structured logs |
| [`panel-architecture-design.md`](panel-architecture-design.md) | 856 | Panel 5-layer, SignalBridge |
| [`recipe-management-design.md`](recipe-management-design.md) | 40 | TOML recipe, signal mapping |
| [`upgrade-strategy.md`](upgrade-strategy.md) | 282 | SemVer, hot-swap, brownout, rollback |

All eight are full translations (brand normalised to OpenDIADS).

**Reference placement (D24/M4)**: the panel and observability docs are reference
input for the simulator persona's P2 observation UI (never a separate engine — the
simulator runs the same C89 core, D24). The audit/ipc/hardware/upgrade/alarm/recipe docs
describe the reference design's Linux edge-management persona, not this repo's runtime core.

## Machine model (summary)

| Item | Value |
|---|---|
| Registers | 16, `r0`..`r15`, each `i32` |
| Register file | lives in `odi_vm_ctx`, never in file-scope mutable state |
| Signals | host-owned in-process array; 8-bit index |
| Program counter | instruction index, not byte offset |
| Iteration | `odi_vm_step` executes one instruction; no recursion |
| Startup | single-threaded first (D3); thread pool deferred to L4/L5. OS ports run one OS thread per IEC task and the OS preempts (D135) |

## Rulings

| Question | Ruling | Decision |
|---|---|---|
| Startup thread model | Single-threaded first; OS ports: one OS thread per IEC task (D135) | D3, D135 |
| `odi_vm_ctx` register layout | Pointer to a caller-provided array | D4, superseded by D23 |
| Capability table | Static declaration | D5 |
| Execution semantics | Single-pass VM; cyclicality is outside the VM. The core interprets bytecode and never generates native code; the bound on a faulty program covers interpreted code only | D24 (M3), D104, D106 |
| 61499 ECC | Compiled into the instruction stream; host routes events | D25 |
| Task scheduler location | The decision (`src/task.c`) is core, beside `sched.c`, never a port; how a task is switched to is the port's | D76, amended by D103 |
| Task to core | One core per task at configuration time; one scheduler per core | D77, narrowed by D82 |
| Shared signal writes | One writing core by default, rejected at load; protection from the port only | D78 |
| Task table | Part of the image, validated with the code; in-memory table first | D79 |
| Global variables | Declared in a variable table in the image (format v2): name, type, signal index per row; the v2 types are BOOL, INT, DINT, REAL, TIME (one 4-byte slot each) plus LTIME (signed 64-bit ns, two adjacent 4-byte slots/8-byte type; D137, D161). The loader checks it, the debugger reads names from it, and the core never reads it. The signal array itself stays host-owned (D33) | D123, D161 |
| Context layout | D157 header (`u32 struct_size`@0 + `u32 abi_version`@4) applies only to pointer-passed public ABI structs (ctx, control block, public option/request structs) with an exact `(abi_version, struct_size)` compatibility table: listed old pairs accepted, unlisted/unknown/newer/larger/misaligned rejected with ABI error; serialized/storage/embedded structures (`odi_ring_record`, `odi_ring`, `odi_u64`/`odi_i64`) excluded and keep their own version/value rules (D156, D175); frozen per pointer width: 32-bit 48 bytes (signal@36, code@40, code_len@44), 64-bit 64 bytes (signal@40, code@48, code_len@56); cross-width FFI out of scope | D38, D136, D157, D176 |
| Breakpoint resume | After a breakpoint hit a resume (or a single step) executes one step before the same breakpoint can fire again; a breakpoint on instruction 0 hits once per pass | D36, D111, D142 |
| OS-port synchronization | Core-port seam is the dedicated header `opendiads_sync.h` (32-bit atomic load/store/RMW, memory barrier, short critical-section enter/exit); D177: per-task packed atomic control/status word + controller atomic stop/request word in control block; each step does atomic loads with no lock, short critical section only for multi-field transitions/fault latch/stop cause/breakpoint table/accessors/counters/ring, one 32-bit signal slot atomic; release/acquire publication order; per-task control word is a new exact ABI layout pair under D176; core calls no OS and never includes `opendiads_plat.h`; `opendiads_sync.h` is the single D24 exception; field-access table owed before use | D143, D173, D177 |
| Diagnostic ring | One shared ring; the scheduler, host bus-fault writer and task threads may write; every write and snapshot takes the port's short critical section and shares one global order (D35 single-writer sentence amended) | D35, D143, D144 |
| Control block | One host-owned control block for controller-wide state: force marks, dropped-write count, stop request/flag/cause; each program context appends one pointer to it; host accessors stay core functions | D118, D130, D131, D145 |
| Bus faults | The protocol layer declares what a faulty bus writes into its slots (hold last, zero or a configured substitute) and keeps one status/heartbeat signal slot; a new append-only ring kind `ODI_RING_BUS` (0x04) records bus/slave id and error code, written by the host | D141 |
| Bus status/heartbeat layout | Each persona declares status layout: at least one per-bus status/heartbeat word (u32 heartbeat per successful refresh + bus state bits), optional per-slave/group words; host/protocol writes, program reads; central bus/device manifest allocates slot indices (loader checks uniqueness/no overlap/range/direction); persona README declares refresh period, heartbeat encoding, stale threshold, fault/substitute values; per-slave details in `ODI_RING_BUS` | D139, D141, D155 |
| Diagnostic ring record v2 | Fixed-length versioned record (~32 bytes): 64-bit sequence, task id, tick index, kind, error-domain/status byte, two 32-bit payload words; overwrite-oldest keeps newest; snapshot returns newest window chronological with truncation and overwrite-loss counts; Rust reader/FFI/.odiag logs migrate by version; MCAP export maps fields (D50) | D156 |
| Error-code zones | Existing 0x80-0x89 v1 load and 0xA1-0xAF runtime codes unchanged; v2 task-table 0x90-0x9F, variable/bus manifest 0xB0-0xBF, ABI/API header 0xC0-0xCF, 0xD0-0xEF / 0xF0-0xFF reserved; one identifier per rule; error code remains one byte | D47, D124, D158 |
| Code size limit | A code segment is capped at 65535 instructions (262140 code bytes); loader rejects larger segments and overflowing header arithmetic with a v1 load error code from 0x8A-0x8F; pc and jump targets stay 16-bit; pc increment must not wrap | D159 |
| Wide constants (v2) | Image v2 constant table (read-only 32-bit entries, loader-validated bounds/alignment/index) + `LOADK r, idx16` + register compare path; DINT/TIME and future REAL bit patterns exact; instructions stay 4 bytes, pc/jump 16-bit, D159 cap unchanged; v1 stays i16-limited | D160 |
| TIME and LTIME | TIME is IEC signed 32-bit milliseconds (±24.8 days; T#5s=5000; out-of-range literal compile error; signed 32-bit wrap); LTIME is signed 64-bit nanoseconds (±292 years) in v2 occupying two adjacent 4-byte slots/8-byte type; tick length stays declared whole microseconds; TIME timers compare ms*1000 vs elapsed_ticks*tick_us overflow-safe, fire first tick elapsed>=preset never early; LTIME uses ticks*tick_us*1000 ns same rule; elapsed→TIME truncates ms; no wall clock | D133, D137, D161 |
| 64-bit types | Pure C89 two-word `odi_i64`/`odi_u64` (two u32 fields lo/hi, low word first, 8 bytes, 4-byte alignment) with core helper operations; no long long/stdint/compiler extension in header/core; serialized values store low then high word; strict C89 gate unchanged; coherent shared access uses seam/handshake | D156, D160, D161, D175 |
| REAL semantics | IEEE 754 binary32 bit pattern in one 4-byte slot/32-bit register, no runtime tags/banks; explicit typed opcodes; +,-,*,/ round-to-nearest-even, NaN/Inf/div-zero per IEEE; comparisons IEEE ordered/unordered; INT/DINT/BOOL↔REAL explicit, REAL→int nearest-even (IEC 60559), NaN/out-of-range raises dedicated runtime error; C89 soft-float/port float path; constants via D160 | D137, D162 |
| Capacity and RAM budget | v2 count fields have defined widths (structural maxima); each port declares actual max tasks/programs/constants/ring capacity/signal limit and publishes a RAM budget table (signals 1KB, control block, optional output image ~1KB, per task ctx+stack+snapshot ~1KB, per program ctx, ring×32B); loader rejects over-capacity image with D158 zone code; 256-signal cap stays v2; 20KB board task count recomputed from table | D163 |
| Format extension mechanism | v2 type-code partitions (0x00-0x7F scalars, 0x80-0xEF future structured, 0xF0-0xFF vendor); image-header extension-area descriptor (tag/offset/length or table ref); tagged/length-delimited extension records loader-checked for bounds/overlap/duplicate/unknown (unknown rejected, never ignored); base variable rows stable and may reference extension type descriptors; D30 opcode family IDs reserved for future typed/structured ops; extension optional now | D164 |
| Online change / warm update | Full cycle-preserving online change is an L4a host/tool feature, not a v2 core guarantee; v2 reserves only safe-boundary image/program switch, explicit state-preserve declaration (signals/force marks/retained vars; internals reset otherwise), incompatible-layout rejection (D158 error) with fallback stop+full reload; hooks via D164 extension/D145 control block; no diff/symbol migration in core | D17, D165 |
| Multi-core reservation | v2 task table keeps core-id field (one task bound to one core at configuration, one scheduler per core, no migration) (D77, D79); today loader/implementation accepts core 0 only, rejects non-zero (D82, D166); future shape reserved: per-core counters/clock/ring, cross-core signal writes forbidden unless port protection (D78), start/stop/fault coordination/pinning by port/OS, OS owns partitioning (D102, D135, D148, D149, D151); extra descriptors via D164; >0 needs real target/port | D77, D82, D166 |
| Boot integrity / secure boot | Real hardware boots only a signed boot container (image+version/anti-rollback+signature) verified by port/bootloader with hardware root of trust (OTP/secure element/TPM key hash); authenticated updates write inactive slot, verify, switch with A/B last-good fallback; failure stays STOPPED in port safe state, no auto-retry, failure recorded, explicit recovery only; FNV only accidental corruption; core no crypto/OS; explicit unsigned non-production simulation mode | D100, D138, D167 |
| Force persistence | Power cycle/power loss clears all force marks and forced values; same-power-cycle reload keeps them (D126) and stop holds forced outputs (D130); after power-up no force restored; host/tool clears stale force state and requires explicit reapply; no persistent force storage in v2; future fixed fallback values are retained/fallback config | D126, D130, D168 |
| Per-signal safe value / readback | v2 manifest optional per-signal safe value (default 0; typed, loader-validated) and optional readback slot/reference (central allocation, loader checks conflict/range/direction); host applies unforced safe value at stop/boot failure per D153 (forced hold D130), port writes/holds final state and collects readback into input/status slot/ring; program reads readback as input; core safety-agnostic; not safety certification | D100, D130, D153, D169 |
| Authority-chain implementation order | Before any D143-D170 implementation slice, one minimal alignment updates the settled ABI pieces (leading struct_size/abi_version header, 48/64-byte ctx layout, existing error codes/zones, 32/64-bit layout assertions, regenerated bindings and vendored copy/pin chain) and clears stale sentences settled by existing rulings; unsettled v2 fields are not guessed; thereafter each ruling syncs header/bindings/contract/layout evidence in the same slice | D171 |
| Fitness evidence | D104 target fitness needs on-target worst-case measurement (DWT/port cycle counter, reproducible tests/perf output) covering DIV, breakpoint paths, per-step bound/quantum/stop checks, dispatch/switch, interrupt entry/exit, soft-float, declared worst cases and a documented safety margin; Linux host run is throughput reference only; measured upper bound + margin, not formal WCET; static WCET deferred to certification | D104, D128 amended, D170 |
| The host's duties | Eight duties the rulings give a host, listed once in the host header `opendiads_host.h` as a comment: a zeroed load, one snapshot and the tick schedule per tick, the force marks applied, no write to a task's EXECUTION STATE mid-pass (pause and the breakpoint table are the host's own control face and are written by design), every output without a force mark held at zero after a stop (a forced signal keeps its value, D130), a reload only on request, and at power-up loading the boot image and starting it (D138). The host gets the task data these duties need from accessor functions the core supplies, never by parsing the image (D131). The core does none of them, and no gate catches a host that skips one until `tests/test_task_release.c` exists | D125, D130, D131 |
| What a task is | A list of one or more programs and a schedule; the task runs them in task-table order and one run through all of them is its pass. Each program has its own VM context. Every scheduling rule is about the task | D122 (amends D76 item 4) |
| Runaway pass | An instruction count, not a time budget; per task, not reset by preemption. The bound and the quantum are task-table fields, and the loader rejects a bound not larger than the quantum (D121). The bound is checked at every step boundary; the quantum decides at the slice end (D132). OS ports: the quantum is not used, the bound is still checked every step (D135). Ten releases without a finished pass and without a pause is stuck (a paused task is never stuck, D129); the host counts | D80 (amends D27), D108 |
| Preemption | At a step boundary: ONE count per task per pass, and the steps since dispatch are that count minus a mark (D121); the switch at the quantum is performed by the port (D103 item 2) and may happen only there (item 6). OS ports: one OS thread per IEC task, the OS scheduler preempts at its own point (D135); bare metal keeps this step-boundary shape | D93 (supersedes D91 item 1), D103, D135 |
| Bus inputs | The host finishes copying the bus image into the signal array before the snapshot (at tick start or at each task's release); the latest value wins for every signal; the core defines no maximum input age, the protocol layer declares its refresh period | D139 |
| Host I/O and stop ordering | Per cycle host does bus input copy -> force overlay (force wins) -> snapshot/boundary -> tasks -> egress (D140/D152); on OS ports the cycle boundary is the controller tick (D151) with no task barrier: one tick-indexed input boundary published per tick, tasks snapshot latest published boundary at release, egress at tick end reads live outputs (partial frame allowed D100; coherent frames D140/D154; bus refresh cadence declared). At stop host quiesces bus input copy and output egress first, then stop/join (D148), then zero unforced/hold forced (D130) with one final port write/hold, then only status/fault records; no normal bus egress or input write while stopped; persona exposes quiesce hooks | D37, D118, D130, D139, D140, D148, D153, D174 |
| Output frame consistency | A protocol persona reads the live array: one 32-bit slot is atomic, a multi-slot value or related group is not. Standard handshake (D154): a 32-bit odd/even sequence slot beside payload (seqlock), writer unique per frame and odd before/even after through the D143 seam, reader requires even equal sequence on two reads and retries within budget; 32-bit wrap bound documented; toggle/ack only as explicit per-bus mode; an output image is owed with the first real bus persona | D100, D140, D154 |
| Input consistency | The host copies the signal array into a read-only snapshot at tick start; a pass reads the snapshot and writes the live array. OS ports: one snapshot per task at its release from the latest published tick input boundary (D135, D174) | D93, D135, D174 |
| Scope of input consistency | Within a tick, not within a pass: a pass that spans ticks reads each tick's snapshot. A program reads an input once into a variable if it needs it twice. OS ports: per-task snapshot at release (D135); no default controller-wide frame, per-task I/O semantics (D152) | D117 (narrows D93 item 3), D135, D152 |
| Time/space partitioning | Not this runtime's: an operating-system property (Matrix653, VxWorks 653). The runtime owes a partitioning OS a time bound, not measured yet | D102 (supersedes D93 item 8, D98 items 1-2) |
| Cores implemented | One; every task's core number is 0, the loader rejects others | D82 |
| How the scheduler tells time | Counts ticks, never reads a clock; a period is whole ticks; one controller-wide tick count lives in the host-owned control block, advanced by the single host/port tick authority; every task/program reads the same value through the D143 seam; no tick field in `odi_vm_ctx` | D83, D133, D151 |
| Late ticks | The host counts them: a scheduled start advanced one tick at a time; after a stall the start jumps to the next boundary at or after now, one tick is emitted and the skipped count is recorded | D109 (re-owns D84 item 3) |
| Where priority comes from | Period-derived by default, overridable; 0 is highest, 0-48, out of range rejected | D92 |
| Equal priorities | Bare metal: task-table order sets initial and cyclic order; at a slice end ready peers rotate in cyclic task-table order (D147). OS ports: peers share one OS priority level and use OS time slicing / round-robin with OS-defined order (D172); the loader must not reorder the table. A period release and an event release are both a release | D115 item 5, D147, D172 |
| OS priority mapping | Different IEC priorities: lossless strict order, no collapse, loader rejects unrepresentable image (D146); equal IEC priorities: peers share one OS priority level and rotate by OS time slicing/round-robin with OS-defined order (D172); ports declare time-slice/peer support, and a port without shared-level time slicing supplies an equivalent turn mechanism or rejects equal-priority peers at load; bare metal keeps cyclic task-table order (D147) | D135, D146, D147, D172 |
| Priority of an event task | Stated, never derived: an event-triggered task has no period, so an empty priority field is a load error. The editor may suggest a value, but it is written into the task table | D113 |
| Release against a busy task | Skipped, not queued, not abandoned; counted | D84 |
| Task counters | All per-task counters live in the core task layer (releases, busy skips, pause skips, stuck/no-progress, overrun/starvation, per-pass instruction count); hosts/ports only report releases; host reads via D131 core accessors under the port seam; tick schedule/late-tick counts stay host-owned | D84, D116, D129, D131, D149 |
| Event-triggered tasks | A task type beside the cyclic task: an event makes a task ready, priority alone orders ready tasks, and an event against a ready, running or paused task is counted and discarded (D107; a paused task, D111) | D107 |
| Event data | None. An event is a trigger only; the task reads what happened from the signal array, so an intermediate value inside one tick is invisible | D112 |
| Event input boundary | The host publishes an input-image boundary after input/bus update and snapshot; an event raised between boundaries latches to the next boundary snapshot; the triggering change is absent from the previous snapshot and present in the next; event tasks on OS ports use that boundary snapshot rather than a live copy at wake; bare metal tick boundary is the same rule | D107, D112, D150 |
| IEC 61131-3 alignment | Where the user sees it: languages, the configuration hierarchy, cyclic and event tasks, monitor and force. Not the execution model (D104), scheduling (D103) or partitioning (D102). No conformance claim | D105 |
| Forcing | A forced signal holds its value until the host releases it. The host owns one force mark per signal; a program's write to a marked signal is dropped and counted, and the core only reads the marks. At a controller stop a forced signal keeps its forced value and every signal without a mark goes to zero; the force survives the reload (D130) | D118 (completes D37 item 2), D130 |
| A reload and a force | A reload clears breakpoints, pause and counters (D111 item 5) and keeps the force marks: a forced signal stays forced until the host releases it (D126) | D126 |
| The bare-metal clock | A SysTick interrupt every millisecond; the handler counts, `plat_now_us` adds the counter's fraction. It does not depend on how often it is read, and a firmware proof (`run_clock.sh`, sub-repo gate leg 6) checks 1500 ms without a read. The shim clock's unit is the platform tick with a declared length, not microseconds; the host converts (D134) | D127, D134 |
| Native code | Only as a function block linked at build time, used like a timer; one block may have an interpreted and a native implementation. A native block is trusted code | D106 |
| Time bound on a native block | None, by decision: the runtime neither measures nor interrupts one. On an OS port the OS may preempt a native block; the block is written to be safe when preempted, or the port raises the thread's priority around the call (D135). A hung native block goes to the D148 stop-join deadline handoff, not thread kill. A block is admitted by code review; an outer watchdog is owed | D114, D135, D148 |
| One task faults | The controller stops, the faulted task and its code are recorded, all signals zero | D94 (supersedes D85 1-3) |
| The stop itself, for every cause | Nothing else runs: the tick ends at the step where the cause is observed, every signal without a force mark and the input snapshot go to zero (a forced signal keeps its value, D130), the cause is recorded first, and no tidy-up pass exists | D110, D119 |
| Stop-join deadline (OS ports) | Normal zero fill runs only after every task thread has joined; if a thread (for example a native block that never returns) does not join by the port/host deadline, the controller stays stopped and the port outer watchdog/safe state takes over, recording the timeout; no thread is killed mid-code; simulation records timeout and stays stopped | D148 |
| What stops the controller | A task fault, an exceeded instruction bound, a stuck task, or a stop the host requests. One stop path for all four | D119 |
| A stop the host requests | Asked between ticks; it takes effect at the first step of the next tick, with no grace period. The hold time after the zero is decided when a port writes real outputs | D119, D86 item 4 |
| Stop outputs | Controller stop zeroes every signal without a force mark; a forced signal keeps its value; zero is defined, not proven safe | D86, D100, D130 |
| Paused task's outputs | May be a **partial frame** if the pause lands between two writes | D100 |
| Signal values at load | Zeroed through `odi_hal_signal_init` | D87 |
| First pass | No mechanism; a program marks its own first pass | D88 |
| Breakpoint scope | Pauses its own task only; the tick and other tasks continue | D89 |
| Resume and reload | On resume a task continues from the step where it stopped, at its own priority, and takes no part in the schedule while paused; a reload clears every breakpoint, the pause flag and the counters | D111 |
| Restart after a stop | The runtime never restarts itself. The controller stays stopped until the host reloads at an explicit request, from a person or from the host's own policy. The diagnostic ring is not cleared by a reload, and the host must not clear it when it reloads after a stop. At power-up or reset the host loads the boot image (the last image loaded successfully) and starts it; the storage is the port's (D138) | D120, D138 |
| Paused-task accounting | Its skipped releases count separately from overruns; only a resume clears pause; a release that finds the task paused does not enter the stuck count, a resume restarts it, and a task never resumed is never stuck | D95, D129 |

| Retained variables | Not built; the reference's three-call shape is recorded | D90 |

## Dependencies

`bc` (the contract), and nothing else.