# L3 — Source Layout

> Status: design doc; the file list below records the committed v1 surface and is partially
> out of date as history. Written against the RTE Phase-1 task graph (T3–T8); §1, §5, §8 and
> §9 reflect D75-D90 and later rulings through D257. The submodule is wired and pinned
> (S-1 resolved 2026-12-10). §9 and the D-ruling notes at the end of §9 record the v2
> implementation surface/contract directions that remain owed (no code/header changes in
> rulings D143-D226); `docs/contracts/opendiads-bc-v2.md` is the v2 normative home.

> **D227-D251 ruling sync (2026-12-17, informative; implementation owed):** D229 requires
> contract-first slices with header/bindings/vendored copies checked as projections; D230/D251
> require traceability rows and slice-ID/ruling references; D232 removes the product role of
> the Rust interpreter and targets one C89 core for simulator/steel; D234 fixes core-owned
> lifecycle zeroing (v1 load fail-closed and v2 D221 matrix; `sched.c`/zeroing defects remain
> open); D237 adds the lockstep manifest/coordinated slice workflow; D242 adds untrusted
> loader/path/resource-validation obligations and C/Rust parity tests; D247/D248 add
> verification tiers and doc/context budgets. D171 minimal settled-ABI alignment remains the
> first implementation slice; no new source files/headers/bindings landed in this pass.
> **D254-D257 scheduling/profile sync (2026-12-17, informative; implementation owed):** the
> v2 contract adds the D254-D257 execution-profile/scheduling/native-block section and
> `docs/contracts/deployment-config-v1.md` is the N0/M0 scheduling/profile schema section for
> the existing platform.yaml/deployment.yaml owner (backlog L/H); U mainline/P explicit D135,
> multi-VM 4a/4b (4c deferred), native-block metadata/checkpoint/RTA admission, profile error
> IDs 0xD0-0xD9, profile-neutral image/task table, no parallel scheduling YAML; plan rev5 maps
> N0-M6 into slices P1-3/C1-13..C1-19; exact header/binding/layout files remain owed with
> explicit approval (no source/header change here).

## 1. Files

| File | Task | Content |
|---|---|---|
| `include/opendiads_bc.h` | T3 | transcribed from the contract: opcode enum, layout, version, error codes, `extern "C"` guard |
| `include/opendiads_plat.h` | plant-steel 7 | the shim contract: four required functions (init, clock, signal array, signal count) plus the optional protection pair of D78; the core never includes it |
| `include/opendiads_host.h` | plant-steel 7 | what a host supplies: `host_run_image`; included by a bare-metal `main` and a Linux `main`, never by a shim |
| `include/opendiads_ring.h` | P1-6 | the D35 ring: record kinds, the writer, the tear-discard reader |
| `include/types.h` | T4 | folded into `opendiads_bc.h` (D38); see §3 |
| `src/vm.c` | T5 | `switch` dispatch + sectioned helpers + `odi_vm_ctx` |
| `src/sched.c` | T6 | how one program runs one pass: the D32 boundary and the D80 instruction bound |
| `src/task.c` | D76 | which program runs next and when: tick counting (D83; one controller-wide tick count in the host-owned control block, D151), step-boundary preemption with a tick snapshot (D93; OS ports run one OS thread per task, D135), priority (D92), skip on a late release (D84), stop on a fault (D94), breakpoint scope (D89). Ruled, not yet written |
| `src/hal.c` | T7 | in-process signal array backend, including the load-time zeroing of D87 |
| `src/ring.c` | P1-6 | the D35 ring implementation; D144 makes it one shared ring with writes/snapshots under the D143 short critical section; D156 upgrades the record to fixed-length versioned v2 (~32 bytes), overwrite-oldest, newest-window snapshot with truncation/loss counts |
| `tools/asm.c` | T8 | C89 assembler, host-only (R-4) |
| `ports/arm-cm/none/gnu/` | D75 | bare metal: architecture / kernel / compiler. `plat.c`, `start.c`, `main.c`, the linker script, `build.sh`, `run_steel.sh` |
| `ports/<os>/plat.c` | D24 | OS-backed shim, one level (D75): `linux` (with `host.c` and `host_main.c`), `win32`, `macos`, `freertos`. Compile-time-selected, never a function-pointer table |

## 2. `include/opendiads_bc.h` (T3)

The one header every side includes (D38: the single include -- asm.c, vm.c, FFI all
include exactly this). Contents:

- Opcode enum (`ODI_BC_OP_*`), matching contract §5.
- Image layout constants (12-byte header fields).
- Version constant (`ODI_BC_VERSION`).
- The struct declarations (D38; D157 adds a leading `u32 struct_size`@0 + `u32 abi_version`@4 header checked at every entry API): `odi_vm_ctx` (frozen-layout ABI, append-only field
  evolution; D200 appends one `odi_runtime *runtime` pointer; D157 48/64-byte sizes superseded for the v2 ctx with exact new 32/64-bit sizes/offsets published in the D171 layout table), `odi_runtime` (separately versioned exact-pair struct carrying control-block, input-snapshot, per-task state/control word/counters/event-latch and image/version/epoch links), `odi_ts`, `odi_signal`, and the minimal fixed-width set with width
  assertions (the former types.h content folded in).
- Error codes (R5, re-zoned after D30; D158 adds categorized zones): a separate number space from opcodes —
  `0x81-0x8F` v1 load errors (loader rejects, ctx never enters run state; one per
  contract §6 rule 1-6, incl. the checksum mismatch), `0x90-0x9F` v2 task-table load, `0xB0-0xBF` variable/bus-manifest load, `0xC0-0xCF` ABI/API header, `0xD0-0xEF`/`0xF0-0xFF` reserved, and `0xA1-0xAF` runtime faults (`ODI_BC_ERR_DIV_ZERO` D26,
  `ODI_BC_ERR_WATCHDOG` D27, unknown-opcode hit). The gap keeps error and opcode
  literals never confusable (opcode space per D30 owns 0x00-0xFF in its own map;
  error codes live in their own enum). Single-value `odi_err` in ctx: first fault
  halts; the ctx is left un-cleaned (pc at the faulting instruction, registers intact)
  for post-mortem read by the four debug primitives (R4). v2 adds codes to the runtime
  segment only; the API shape never changes.
- `extern "C"` guard so C++ hosts can include it. Proven, not asserted: the RTE
  `check.sh` leg 4 compiles the header as C++98 and C++17 under the pixi `cxx-spike`
  environment (a C++ compiler is deliberately not in the default toolchain).

Transcribed from the contract, not invented. Once it lands, the contract becomes a pointer
and the header becomes the authority (T-3).

## 3. `include/types.h` (T4) — folded into `opendiads_bc.h` (D38)

The former minimal-width home is dissolved: the fixed-width set (with compile-time width
assertions, `typedef char assert_x[(cond)?1:-1];`, whitepaper 4.3), `odi_ts`, and
`odi_signal` live in `opendiads_bc.h` now -- one include header, no second include for
any side. No `stdint.h` (C89 baseline). The widths are asserted, not assumed.
`types.h` as a file may still exist as an internal convenience include of the umbrella,
but the public face is bc.h alone.

## 4. `src/vm.c` (T5)

The executor. Contains:

- `odi_vm_ctx` and the step function.
- The `switch` dispatch (nested for `ARI`).
- Sectioned helper functions (one per opcode group).
- Load and validate (D33): `odi_vm_load(code, code_len, signal, signal_count)` -- six
  MUSTs incl. the FNV-1a checksum; signal count and watchdog budget are host-passed
  parameters (V5 binding layer owns the count), never globals (T-2).

No file-scope mutable state (T-2). Every function takes a ctx.

**Debug face (R4, 2026-12-09)**: the core exposes four primitives only — step (already
the API), ctx read/write (state already lives there), breakpoint = pc equality stop
(ctx holds a u16 breakpoint table the host writes; the step compares, no callback —
GJB no-function-pointer discipline), and a pause/resume flag. DAP protocol, breakpoint
list management, and symbol tables are host-persona work (Rust `opendiads-dap-adapter`,
an L5 extension); debug info (variable-to-register/signal maps) is a compiler-emitted
metadata artifact shipped beside the `.hex` (the DWARF split: info is metadata, not a
runtime mechanism). MCU-tier debugging uses the same four primitives over a small
serial stub (the GDB-stub pattern). Watchpoints wait for v2 typed ops; replay personas
disable breakpoints by construction.

**Protocol stack (D34, 2026-12-10)**: the wire protocol is per-tier, the core stays
protocol-agnostic. IDE tier speaks DAP (control plane) -- Theia consumes it natively; MCU
tier speaks GDB RSP over the serial stub; mid-scan variable reads ride the observability
ring (data plane), never stop-read-resume. The DAP subset maps one-to-one onto the
primitives:

| DAP request | Core primitive |
|---|---|
| `stepIn` / `next` | step (one instruction) |
| `scopes` / `variables` | ctx read (registers, signals via the ring) |
| `setVariable` | ctx write |
| `setBreakpoints` | pc-equality table (source line -> pc via compiler debug info) |
| `pause` / `continue` | the pause flag |
| `stackTrace` | constant one frame in v1 (no call stack) |

Watchpoints (DAP `dataBreakpoint`) arrive with v2 typed ops -- the protocol choice
pre-pays both versions.

**Mechanism face (D36, 2026-12-10)**: the breakpoint table is a fixed 8-slot u16 array in
`odi_vm_ctx` (host writes, step compares pc -- the R4 shape); a full table is an explicit
error, never silently ignored. Single step is `odi_vm_step` itself; the run loop is
host-side (step until pause/halt/fault). Pause is a ctx flag that takes effect at the next
**step boundary** (D96, withdrawing D36's pass-boundary sentence: that prohibition existed to
protect D28's window, and D93 made the INPUT atomic through a tick snapshot, so a mid-pass stop
tears nothing). `src/vm.c:293` sets the flag on a breakpoint match and `:280` returns on it -- the
code is what the ledger now says. The host/DAP side discovers a hit by polling the pause bit and pc
at human pace (~10Hz) -- no callbacks, no function pointers (GJB), no blocking primitives. The
finite count is the hardware-breakpoint norm (x86 debug registers ship 4).
**Acceptance criterion (D36, command lands with the S-1 breakpoint implementation)**:
load a golden with a breakpoint set on pc N -- the VM MUST stop with pc=N **at the next step
boundary** and the pause bit set; a 9th breakpoint write MUST return an explicit error, never a
silent ignore.

**Monitor face (D37, 2026-12-10)** — the three-layer IEC debug form, all host-side:
- **Monitor (IEC monitor mode)**: online reads ride the D35 ring + host snapshot at scan
  cadence; the compiler symbol table (variable -> register/signal, the DWARF split) is
  the single source for variable access -- the IDE asks by name, the adapter resolves
  the index.
- **Forcing (IEC force)**: the host pins a signal by writing the array at the start of the tick
  (V5/D28); force wins over the physical input, applied by the binding layer's load step. A
  forced signal also wins over the PROGRAM (D118): the host owns one force mark per signal, and
  `SIG dir=1` to a marked signal is dropped and counted, so the forced value holds until the host
  clears the mark. The core reads the marks and never sets or clears one. Force/write operations
  are audit-logged (engineer accountability); that audit is still unbuilt (D100 item 5).
- **Breakpoints/single-step**: the D36 mechanism, unchanged.
The 61499 query face (instance enumeration, event counters) is the v2 growth point
(D21 tables + D22-derived counters); v1 has no in-program FORCE opcode -- forcing is a
host discipline, never contract surface.
**Acceptance criterion (D37, D118; P2 with the sim monitor face)**: a forced signal MUST win
over the physical input AND over the program's own write, from the tick in which the force is set
until the host releases it, and every dropped write MUST be counted; a force/write operation MUST
appear in the audit trail with engineer identity -- assertable in the sim's host tests at P2.

## 5. `src/sched.c` (T6)

How **one** program runs **one** pass. Not the task scheduler — that is `src/task.c`, D76.

**Execution semantics (M3, 2026-12-09)**: the VM is single-pass — one run executes the
instruction stream until `HALT` or `pc` leaves range (contract-frozen). Cyclicality is
outside: the host loop runs one pass per tick, a 61499 event runs one pass per event (RTC
shape), never VM-internal state. The read/compute/write phase split is a compiler output
convention (reference material), not core behavior. Cross-pass state lives in the host-owned
signal array by construction; register re-initialisation is the program's own `LOAD`
prefix.
**Pass boundary (D32, 2026-12-10)**: the outer loop resets `pc`/`Z`/`halted` at each pass
start; registers and signals persist; `err` latches — a faulted ctx runs no further pass, and
the only recovery is the host re-loading the image. The runtime never reloads on its own: after a
stop it stays stopped until the host reloads at an explicit request (D120).

**Bound (D80, 2026-12-11)**: a pass is bounded by an **instruction count supplied by the
caller**; exceeding it sets `ODI_BC_ERR_WATCHDOG` and halts. It guarantees termination, not
real time — a count is not a duration. D27's clock rules (µs u32 monotonic, wrap-safe
difference) stand for everything else that uses a clock, but the time budget no longer carries
the runaway guarantee. The count is per task and is not reset by preemption (D108 item 1), so an interleaved pass
still terminates.

**Known defect in the shipped file**: `src/sched.c` still compares the D27 time budget, not an
instruction count, so the bound D80 rules is not implemented. On Linux the host re-reads the
clock each pass (`ports/linux/host.c:75-78`), so the time bound CAN fire there; on bare metal
the clock itself is wrong (PIT-12), so the time bound is not reliable. A time bound is the
wrong bound either way: a pass of cheap instructions can run long without reaching it (D80
item 2). The repair is not made yet.

## 6. `src/hal.c` (T7)

In-process signal array backend. Backs `SIG` reads and writes against the host array. No
external protocol (that is L5).

## 7. `tools/asm.c` (T8)

C89 assembler, host-only (R-4). Emits the `.hex` from `.asm`. No Python, no Rust. The gate
regenerates `.hex` from this and diffs.

**Immediate writing (V3, 2026-12-09)**: signed decimals are written directly
(`CMP r0, -5`); the assembler sign-extends and encodes the i16 complement (`strtol`
handles the sign natively — zero cost). Hex literals stay available for bit-pattern work;
the human-facing default is the signed decimal.

## 8. Platform shims (D24, D75)

One shim directory per platform. **Depth follows what nothing else decides for it** (D75):
`ports/arm-cm/none/gnu/` carries three levels because a bare-metal port has no OS and no
compiler choice standing behind it; `linux`, `freertos`, `win32` and `macos` carry one level
because their platform API has already decided architecture and compiler.

The contract (`include/opendiads_plat.h`) is four required functions — `plat_init`,
the shim clock (working name `plat_now_ticks`; its unit is the platform tick and the shim declares
the length of one count, D134), `plat_signal_array`, `plat_signal_count` -- plus an optional critical-section
pair that no port supplies yet (D78). A shim supplies no scheduling POLICY: which task runs next
is decided in core code (`src/sched.c` for one pass, `src/task.c` for many tasks). A port MAY
supply the task SWITCH -- how execution moves from one task to another -- because that differs by
platform (D103). That is still why the bare-metal second level is `none` and not a kernel name.
The `sylixos` port is defined by the same seam (D103): four shim functions plus the switch.
D135 resolves the switch shape: an OS port runs one OS thread per IEC task and the OS preempts;
bare metal keeps the step-boundary pointer switch of D93.

The build selects the shim at compile time; the core sources never see a platform branch and
never include `opendiads_plat.h`. A new platform = a new shim directory + build config, never
a core edit (the QP/C lesson).

## 9. The task scheduler (D76-D226, D101 never minted) — ruled, not written

`src/task.c` does not exist yet. What it owns is settled: the OS-port seam of D143 supplies
atomic word/barrier primitives plus a short critical section; a stop join has a bounded deadline
and hands a non-stopping thread to the port outer watchdog/safe state per D148; the core task
layer also owns every per-task counter and exposes it through the D131 accessors while hosts and
ports only report releases (D149). The independent re-review's later rulings add:

- D144 shared ring; D145 controller control block; D146 lossless OS priority mapping;
  D147 equal-priority rotation at slice ends; D150 event input-image boundary snapshot;
  D151 one controller-wide tick count in the control block; D152 OS per-task I/O semantics;
  D153 fixed host I/O and stop ordering; D154 seqlock sequence handshake for multi-slot frames;
  D155 persona-declared bus status slots with central manifest and stale rule; D156 ring record
  v2; D157 ABI struct_size/abi_version header; D158 categorized error-code zones; D159
  65535-instruction segment cap; D160 v2 constant table/LOADK; D161 TIME ms + LTIME ns;
  D162 IEEE binary32 REAL; D163 per-port capacities and RAM budget table; D164 v2 extension
  mechanism; D165 host-orchestrated warm-update hooks; D166 multi-core core-id reservation;
  D167 signed boot container/anti-rollback/fallback; D168 force cleared on power cycle;
  D169 per-signal safe values/readback; D170 on-target WCET evidence (host run throughput only).
- D171 authority-chain implementation order: one minimal settled-ABI alignment (struct header,
  48/64 ctx layout, existing codes, both-width layout assertions, regenerated bindings/vendored
  copy) comes before any D143-D170 implementation slice; each later ruling syncs
  header/bindings/contract/tests in the same slice; unsettled v2 fields stay out of the header.
- D226 ruling traceability ledger/gate: machine-readable ruling-ID ledger with
  status/impl/tests/evidence/docs/deferred-unlock fields, generated matrix/summary views,
  gate-traceability wired into check.sh/CI, C0 sabotage negatives, honest D1-D226 backfill;
  scripts/ledger/generated views/fixtures/process note owed; code unchanged.
- D225 diagnostic observability kinds/timeline/loss: append-only kind/domain/status/payload
  registry with reserved partitions, timeline/lifecycle marker records/epoch identity,
  host-side tick-to-clock mapping metadata, layered ring/pre-ring/adapter loss counters and
  snapshot/accessor APIs; D186 32-byte layout and D207 audit/diagnostic split preserved;
  tables/APIs/adapters/tests/overhead owed.
- D224 numeric fault policy/type-safety boundaries: strict fail-fast DIV0/REAL_RANGE stop
  with no silent saturation; per-type bit-pattern/conversion table, BOOL noncanonical,
  REAL NaN/Inf/sNaN, LTIME pairs, extensions; compiler/loader/untagged VM trust boundary,
  typed debug/force/safe/readback APIs, signed trusted production vs explicit unsigned
  non-production; tables/validators/tests/overhead owed; v1 frozen.
- D223 standard FBs/CALL/native/61499/CNC layers: FB instance state explicit in
  variable/instance table, v2 opcodes/tick semantics; bounded image-local non-recursive
  CALL/RET with caller/host-owned frames/depth/instruction-bound; native C ABI/build
  registry/trusted unbounded admission requires D196/D203 bound or non-fitness profile;
  61499 ECC compiled bytecode/host event routing/tables future extension; CNC motion
  service host/L5 pass-external not VM CALL; lifecycle/RAM/warm/debug/error integration;
  specs/compiler/tests owed.
- D222 representation contract/helpers: supported C89 targets binary two's complement/no traps/
  exact widths/CHAR_BIT8; compile-time assertions + port/init check/negative build proof;
  centralized bit-pattern/sign-extension/INT_MIN/64-bit conversion helpers replacing
  implementation-defined casts/constants in vm/sched/hal/ring/asm; boundary/negative tests/
  helper overhead; D26 scoped to supported two's-complement C89 hosts; v1 ABI frozen.
- D221 lifecycle matrix/core zeroing: normative state-element/lifecycle-operation matrix;
  v2 load/init/reload/reset APIs clear caller register/signal arrays (incl LTIME slots),
  snapshots/readback/stop-readback validity, ctx/task execution state before arming;
  reload preserves force/tick/token then overlays forced values before first snapshot/
  egress; cold/reset/stop/timeout/fault/warm/rollback semantics; host only valid storage/
  lifetime; v1 legacy unchanged; table-driven tests/load cost owed.
- D220 stop-readback status capture: normal joined stop final output write then port
  samples actual output/readback within declared max readback time -> dedicated one-shot
  stop-readback status API/record (not normal input snapshot/D213 boundary): stop cause/
  primary+secondary, tick/epoch, readback slots/targets, actual values incl LTIME pair,
  safe/forced/actual, validity/success/timeout/failure/stale, passivation/supervisor status;
  D153 status exception; D179 timeout no readback; failures recorded/remain stopped;
  program stopped cannot read; ring/DAP/log/MCAP integration/tests owed.
- D219 debug access model: running monitor only published views (D190/D218/D213/D214
  force-overlaid, tags); paused/stopped authoritative snapshot API (pc/flags/err/halted/
  regs/breakpoints/state/tick/epoch) via D191/D207 gateway/audit; raw ctx offsets
  authoritative only suspended/stopped; running raw reads prohibited; complete API-only
  mutation (pause/resume/step/stop/breakpoint add-remove-clear-list/register-pc/variable-
  signal write/snapshot) validation/D202/audit/epoch guards; field table/D215 seam;
  bindings/DAP safe APIs; tests/API specs owed.
- D218 per-task state/STUCK authority: caller/host-owned `odi_task_state` array
  (D176 exact pair/layout bounded by task_count/caps) via D200 runtime pointer;
  control word/counters/pending/state/local progress/publish-request-ack; task-private
  local count + shared published progress under D215 seam; D216 coordinator STUCK from
  authoritative progress/state/confirmation, native-block/paused/unscheduled not false
  stuck; D148/D179/D211 hang paths; D192 RAM/API/loader/error/tests owed.
- D217 LTIME force pair: control block stays 1KB/256-slot mask; LTIME two adjacent
  slots/8B pair; both mask bits/both 4-byte value words atomic set/clear/read/overlay in
  one D182/D215 short section; loader/API/debug/UI reject or flag half-pairs; debug marked
  LTIME complete 64-bit or stale; safe/readback pair same mapping; D209 warm-update pair
  validation; dropped-write once per pair write; tests/helpers owed.
- D216 tick-boundary coordinator/transaction: single per-controller/per-core coordinator
  owns tick advance, D213 snapshot publish, D194 pending consume (task-table order), D195
  period release collection/order/coalesce (priority+table), counters; fixed boundary
  transaction order; OS timers/events report via seam to bounded queue/bitmap with
  captured tick/generation, later arrivals next generation no double/lost; D213 skipped
  boundary postpones pending/reports with counters no silent loss; boundary sole
  linearization point; stop/D208/D213 pin rules; latency/blocking bounds in D196/D203
  RTA; tests/API/queue/generation capture-clear/error IDs/ring owed.
- D215 seam/blocking/memory model: `opendiads_sync.h` atomic/barrier/short-section exact
  semantics; OS short sections bounded blocking (PI/ceil/bounded preemption/IRQ mask)
  declared hold/block budgets included in D196/D203 RTA; mandatory field-access table;
  seqlock payload words atomic via seam or short section, no plain shared reads/writes/
  memcpy, version/PI/barrier/retry/ABA rules; fake seam/OS fixture/barrier sabotage/
  priority-inversion/consistency tests and overhead measurement owed.
- D214 force observation points: raw live array working-only; force authoritative at
  snapshot publish, egress/final write/readback, stop safe fill/final write, debug/monitor/
  audit reads, D213 snapshot readers; host forced value->release barrier->mark ordering and
  reverse clear; gateway serializes force ops with publish/egress/stop/commit; all marked
  slots incl LTIME pairs overlaid no skip; per-SIG path lock-free; dropped-write counts
  observed mask-set drops not race-past writes; raw reads non-authoritative; debug/monitor
  source tags; tests/overhead owed.
- D213 input-boundary snapshot pool: host-owned bounded pool of immutable complete signal
  snapshots + tick/generation metadata; pool sizing max pinned readers + publisher/spares
  into D192/platform/deployment validation; atomic publish via seam/barriers without
  blocking readers/never overwriting pinned buffers; task pin latest at release/declared
  acquisition, release at pass end/next tick boundary/fault/pause/stop/teardown/reload (max
  one pin/task); no free buffer -> skip/coalesce boundary with lost counters/ring/status,
  D194 pending stays to next successful boundary, old pinned snapshot valid, task detects
  tick/generation gap; D196/D203 measurement includes overhead; tests owed.
- D212 protected boot token/reset cause: reset-surviving software-unwritable/tamper-evident
  hardware/trusted-element token/epoch source changing every cold/reset path, unchanged only
  explicit same-power-cycle reload; reset-cause snapshot/clear/classify with hardware-
  ambiguous reported unknown (never guess); shared reset/power-surviving protected port
  storage with D211 safety causes, read/audit/clear; storage failure -> unknown/conservative
  clear; D204/D205/D206 fencing; host/DAP/UI cached force untrusted, compare/clear/disable/
  explicit audited D207 reapply no auto-replay; software-only token only explicit
  non-production simulation flag; core OS/hardware/crypto-free; port contract/schema/tests owed.
- D211 independent hardware safety supervisor: real-output ports require independent
  clock/power-domain supervisor (external watchdog/SBC/safe output stage) driving declared
  safe outputs on heartbeat loss/host/OS/CPU/clock/power/native-block hang; host hook is
  early idempotent trigger only; port declares safe states/max time bound/hardware-safeable
  outputs/refresh/self-test, deployment validator refuses real output otherwise (explicit
  simulation/non-safety mode); normal stop coordinates supervisor; causes persist across
  reset in port storage, audited/disabled until explicit recovery; not safety certification;
  schema/implementations/tests owed.
- D210 OS-port stop phases: stop-initiated atomic CAS primary cause/trigger task/error/tick
  no new dispatch; in-flight window threads check atomic stop word each step, native block
  waited, host quiesces bus egress so in-flight writes never egress; stopped after join
  safe/zero fill+forced hold+final write/readback or D148 deadline D179 no fill/final
  write/readback+watchdog safe state+memory held; primary cause single-winner CAS never
  overwritten, secondary/concurrent/host-stop causes recorded; "nothing else runs" scoped;
  fields/APIs/stop record kind/hooks/tests owed.
- D209 warm-update auto-preservation: compatibility includes identical manifest slot roles
  (forceability/direction/readback/status/safe-target); compatible update auto-preserves
  whole signal array/force/LTIME pairs/tick/boot token/control fields with no per-slot
  preserve declaration; internals reset; rollback same preservation not snapshot rewind;
  role/type/width/LTIME mismatch rejects prepare -> stop+full reload/compatible manifest;
  never silently drop/remap force or force readback/status slots; explicit force clear via
  D191/D206 audited (D207) then re-prepare; retire D199 preserve-declaration wording (D176
  vs D188 roles separate; D90 retained vars deferred).
- D208 warm-update layout/resources/epoch/rollback: layout-compatible only (topology
  changes reject -> stop+full reload); preallocated reusable task/thread resources (no
  alloc/creation after quiesce); D192 warm-update peak RAM (old+new images/tables +
  preserve/staging/validation buffers, stacks/threads not doubled) and old pinned
  read-only through D205 trial; staged failures (prepare fail old untouched; quiesce/join
  timeout D148/D179 stop-safe not abort-to-old; post-swap fault D94; explicit rollback is
  controlled switch not snapshot rewind preserving current signals/force/tick, resetting
  internals/counters/events); add image/version epoch field in D190/D200 layout updated
  same critical section as swap/rollback for mixed-view/stale-capability checks.
- D207 audit channels: privileged audit synchronous durable append-only tamper-evident
  fail-closed before effect/completion (D206 ordering reference); never dropped/overwritten;
  hash chain/WORM/external anchor/read-only auditor access; time+tick; allowed/denied/no
  secrets; failure blocks new privileged ops; diagnostic/telemetry async RT-safe droppable
  with loss counters and never privileged evidence; explicit non-production local-trust
  mode; supersedes privileged-audit parts of audit-logging-design; backend/schema/tests owed.
- D206 warm-update commit security: prepare issues short-lived single-use capability bound
  to image/manifest/epoch/boot token/session/preserve/expiry; commit revalidates session
  freshness/revocation/nonce/replay/single-use/expiry and old-image/epoch/token/manifest
  fencing; staging immutable or commit rehash/signature check same buffer; gateway
  serializes privileged ops and blocks concurrent mutation/debug/update; durable sync
  append-only audit commit-intent before swap (fail-closed), commit-result after swap
  (failure -> stopped/port safe state + durable marker), overrides async diagnostic logs
  for privileged ops; capability/revocation/fencing/audit schema/tests owed.
- D205 anti-rollback trial window: independent monotonic security version/floor advanced
  only after health confirmation; persisted trial state; pre-confirmation rollback to
  previous known-good allowed (D199/D191/D204); post-confirm lower-security rejected unless
  re-signed higher version; no override bypass; trial/failure shows D167 fallback/safe
  state without premature advance; hooks/tests owed.
- D204 signed deployment manifest: manifest outside image (D193) but signed with versioned
  schema/signer roles and bound to image hash/version (D167 anti-rollback fields);
  port/bootloader verifies on hardware, host/deploy tool verifies before deploy; D191
  gateway auth/audit never replaces manifest integrity; failure rejects manifest/all its
  declarations, pre-manifest failure stays stopped hardware safe state (D189); production
  Linux/edge needs declared trust anchor or explicit non-production mode; unsigned only
  explicit simulation flag; schema/keys/verifier/tests owed; core crypto-free.
- D203 system-level acceptance: D196 on-target per-task worst-case measurements (`C_i`,
  >=100 reps) remain input; add mandatory fixed-priority response-time analysis per core with
  higher-priority interference, OS peer turn quantum, declared interrupt/short-section/
  native-block blocking budgets and `R_i * 1.20 <= T_i` for every task (utilization sanity
  only; unbounded native block not v2-fit); perf report/validator/tool/port inputs/tests owed.
- D202 v2 error model: canonical 32-bit unsigned extended error code from one registry;
  low 8 bits = frozen one-byte `ctx->err` compatibility projection (v1 codes high-zero/
  unchanged); upper 24 bits = domain/class/severity/rule detail/reserved expansion;
  full code in v2 API/runtime/control-block/ring/log/audit/bindings; legacy v1 entries
  keep one-byte behavior; bit layout/typedef/API/registry/gates owed; v1 header/contract
  unchanged.
- D201 versioned contracts: `docs/contracts/opendiads-bc.md` is frozen as the v1-only
  contract; `docs/contracts/opendiads-bc-v2.md` is the sole normative home for the complete
  v2 byte-level/runtime contract (normative scaffold now; content/layout consolidation
  owed); image/runtime version 1 maps to v1, version 2 to v2; v3+ opens another file;
  header/bindings cite the matching contract version; v1 images/opcodes/goldens unchanged.
- D200 runtime context link: ctx D157 header/fields + one `odi_runtime *` pointer; runtime
  exact-pair struct holds control block (D145/D190), input snapshot (D93/D117/D150/D174),
  per-task state/control word/counters/event latch (D177/D194/D195), image/version/epoch
  (D199); new v2 entries validate ctx then runtime; callers own ctx/runtime/linked storage
  through teardown; headerless v1 ctx only through explicit legacy v1 entry adapters, never a
  D176 pair; exact 32/64-bit layout table/static assertions/bindings owed.
- D172 OS-port equal IEC-priority peers share one OS priority level and rotate by OS time slicing
  (OS-defined order); different IEC priorities stay lossless (D146); cyclic task-table order
  remains bare-metal-only (D147); ports declare time-slice/peer support and loader rejection for
  unsupported equal-priority peers.
- D173 the core-port synchronization seam is the dedicated header `opendiads_sync.h` (atomic
  32-bit load/store/RMW, barrier, short critical-section enter/exit), the single D24 exception:
  the core still never includes `opendiads_plat.h` or calls an OS; a normative field-access table
  (task-private / atomic word / short critical section with owners and call sites) is owed before
  core use; bare-metal/Linux mappings and a fake-seam test double are owed.
- D174 the host I/O cycle on OS ports is the controller tick boundary with no task barrier: each
  tick the host copies bus inputs (port/persona declared refresh cadence), overlays force,
  publishes one tick-indexed input boundary and egresses live outputs at tick end (partial frame
  possible, D100; coherent frames D140/D154); OS tasks snapshot the latest published boundary at
  release; bare-metal within-tick order and D153 stop order stand.
- D175 64-bit values are pure C89 two-word types (`odi_i64`/`odi_u64`: two u32 fields `lo` then
  `hi`, 8 bytes, 4-byte alignment, low word first) with core helper operations; no long long,
  stdint or compiler extension in header/core; serialized values store low then high word;
  strict C89 gate unchanged; type/helper/bindings/layout tests are owed.
- D176 D157's leading `struct_size`/`abi_version` header applies only to pointer-passed public ABI
  structs (ctx, control block, public option/request structs) with an exact `(abi_version,
  struct_size)` compatibility table; listed old pairs accepted, unlisted/unknown/newer/larger/
  misaligned rejected; serialized/storage/embedded structures (`odi_ring_record`, `odi_ring`,
  `odi_u64`/`odi_i64`) excluded and keep their own version/value rules (D156, D175).
- D177 control state uses a per-task packed atomic control/status word and a controller atomic
  stop/request word in the control block; each step does atomic loads with no lock, short
  critical sections only for multi-field transitions (fault latch, stop cause, breakpoint table,
  accessors, counters, ring); detail writes precede status bit with release/acquire ordering; the
  per-task control word is a new exact ABI layout pair (D176); field table/tests/overhead
  measurement are owed.
- D178 core `SIG dir=1` write filters through the D145 control block's 256-bit atomic force-mask
  bitmap: marked bit discards the write and increments dropped-write count (atomic/short
  section), unmarked writes the live slot atomically; host writes forced value + release barrier
  before setting mark bit, applies forced values to all forced slots before snapshot and before
  egress/stop, clears mark on release; new control-block fields ride D176/D173 tables; per-write
  atomic-read overhead measured in D170.
- D179 join-timeout stop branch: no host safe-value/zero fill, no final port write/readback
  (unjoined thread may still write); host records timeout cause, invokes port outer watchdog/
  safe-state hook (port/hardware owns outputs), stays stopped and holds runtime memory/control
  block/stacks until reset; real-output OS ports must implement hook and declare safe state/time
  bound; normal joined-stop order (D153/D169) stands.
- D180 controller tick count is 64-bit `odi_u64` in the control block (start 0 at boot; reload
  keeps it; power cycle/reset starts 0); single tick authority increments under the short
  critical section; all readers copy lo/hi under the same section via `opendiads_sync.h`; OS
  per-task timers only report releases stamped with current tick, same-tick releases ordered by
  priority then task-table order; late/skip accounting per D84/D109/D116/D149; no tick field in
  ctx; field/accessor/release API and tests owed.
- D181 TIME is unsigned 32-bit milliseconds (0..~49.7 days), LTIME unsigned 64-bit nanoseconds
  (0..~584 years), matching CODESYS/TwinCAT; out-of-range literals compile errors; arithmetic
  wraps modulo 2^32/2^64; timer thresholds use odi_u64 ceil helpers with tick_us nonzero and
  fire first tick at/after preset never early; elapsed output low 32/64 bits; D161 signed
  wording superseded; compiler/opcode/helper/tests owed.
- D182 shared LTIME signal access reads/writes both 32-bit words under the D143/D173 short
  critical section via opendiads_sync.h (task-local LTIME lock-free; bus uses D154 handshake);
  D169 safe value/readback for LTIME are mandatory 8-byte lo/hi pairs (default {0,0}), single
  4-byte entries rejected by loader; slot layout stays two 4-byte slots (no guard slot);
  manifest/loader/helper/tests owed.
- D183 REAL binary32 uses fixed round-to-nearest-even, no traps/exception flags, subnormals and
  signed zeros, canonical qNaN 0x7FC00000 for arithmetic NaN results, bit-preserving copies,
  IEEE ordered/Nan comparisons and IEC 60559 conversions with ODI_BC_ERR_REAL_RANGE on
  NaN/out-of-range; explicit typed opcodes in D30 0xC0-0xDF; pure C89 soft-float reference
  normative; hardware FPU ports only if bit-identical, nearest-even/no FTZ/no FMA, per-task FPU
  context save/restore; host-float flags disable fast-math/contraction; opcodes/tests owed.
- D184 v2 images use whole-image FNV-1a checksum `image_sum` covering header/code/constants/
  variable/task/extensions (self field excluded), verified before parsing; v1 keeps `code_sum`;
  constant descriptor const_off/len/count (alignment 4, len==count*4 overflow-safe,
  in-bounds/no-overlap, count<=65536 and port capacity); entries raw 32-bit LE (LTIME pair
  lo/hi); LOADK 4-byte opcode+rd+idx16 LE in D30 0xC0-0xDF with reg/index bounds checks; loader/
  compiler/tests owed.
- D185 32-bit odd/even seqlock default completed: init payload->barrier->even seq->barrier before
  exposure; writer odd/payload/barrier/even via D143 seam; reader even acquire/barrier/copy/
  barrier/same even else finite declared retry budget returning explicit unavailable/stale; one
  logical writer per frame (multi-producer serializes whole update under D143 short section/host
  lock), update short/non-blocking; per-frame ABA proof (<2^31 updates between reader loads) or
  optional 64-bit sequence/toggle-ack; declarations/tests/helper owed.
- D186 ring v2 record is fixed 32-byte self-describing (seq/tick u64, task_id u16, kind/
  error_domain/status/version u8, record_size u16=32, two u32 payloads LE/aligned 4); ring
  descriptor format_version=2/record_size=32 + written/overwritten; snapshot returns newest
  window chronological with oldest/newest_seq/truncated/overwritten; per-reader loss = seq gap;
  v1 16-byte adapter, unknown version rejection, append-only kind tables; FFI/log/MCAP/tests
  owed.
- D187 one-byte error codes stay in D158 zones: 0x8A `ODI_BC_ERR_LOAD_SIZE` (D159 cap/overflow;
  0x8B-0x8F reserved), 0xA2 canonical `ODI_BC_ERR_INSN_BOUND` with legacy
  `ODI_BC_ERR_WATCHDOG` alias; all ruled v2/task/variable/bus/API/constant/extension/port rules
  get unique identifiers/values in zones before implementation, no shared generic codes;
  contract/header/bindings/negative tests owed.
- D188 v2 extension mechanism is a strict TLV section: type codes 0x01-0x06 fixed, header
  ext_off/ext_len/ext_count validated under D184 image_sum; 4-byte aligned sorted unique-tag
  records with 8-byte header (tag u16, flags/reserved zero, length u32 >=8 multiple of 4);
  unknown tag/type/version and undeclared vendor extensions rejected (vendor only via declared
  port/build registry+validator; no optional-skip); variable type references checked; parser/
  registry/tests owed.
- D189 safe values/readback trusted-manifest-only (after D167 verify/load + manifest validation;
  pre-manifest boot failure uses port/hardware default safe state; D179 timeout no host fill);
  normal stop unforced safe/zero + forced hold under short section for LTIME pairs then one
  final port write, multi-slot D154 coherence, no global instant-atomic claim; readback slots are
  dedicated host/port-written program-read-only input status slots, excluded from force/safe
  targets (loader rejects); sampled after egress/final write, visible next input boundary; stop
  readback after final write before status-only records; manifest/loader/ports/tests owed.
- D190 control block public fixed layout under D176 (struct_size/abi_version header, u64 tick,
  stop/request word/cause/status, dropped count, 8x u32 force mask, 256 forced values, reserved
  zero) + core accessor/mutator API in opendiads_bc.h (init/reset/validate, tick, force, stop,
  task descriptors/counters, release reports; no heap/callback/varargs; D187 u8 errors;
  self-synchronized via D143/D173 seam); host owns/initializes/attaches per controller, block
  lives through run/stop/reload/timeout; NULL only legacy v1 mode, invalid pair rejected;
  field/API/bindings/RAM budget/tests owed.
- D191 high-privilege operations (force/clear, variable write, pause/resume/step/breakpoint,
  stop/restart, reload, warm update, boot update/switch trigger, security config) sit behind a
  host/transport security gateway: remote faces token/mTLS auth, least-privilege roles, secure
  channel, replay/freshness/session controls, default-deny; local-trust/simulation profiles
  explicit/declared; append-only audit record for every allowed/denied op, remote fail-closed
  if audit fails, no secrets logged; core security-agnostic; D167 crypto stays port/bootloader;
  gateway/roles/audit/integrations/tests owed.
- D192 runtime capacity via public odi_runtime_caps struct under D176 passed by host to v2
  load/init (structural maxima task/program/variable/signal/constant/extension widths fixed;
  caps <= structural; NULL legacy v1 only; invalid/>max rejected); loader enforces counts,
  LTIME 2-slot, priority/peer rules with D187 errors before arming; ring cap checked host/port/
  deploy; ports publish measured fixed+per-item RAM budget tables (OS stack/TCB/TLS/FPU measured,
  control block ~1KB+, output image, signal/constant/extension/ring32B); host/deploy computes
  fixed+per-item from platform.yaml and rejects over-budget separately; field/API/bindings/
  per-port tables/tests owed.
- D193 bus/device manifest is versioned host/deployment config (not image) validated by host
  validator emitting compact D176 slot/direction table passed to v2 load; host checks
  uniqueness/overlap/range/direction/image tags/D192 caps/LTIME2/D189 readback/non-forceable;
  core never parses YAML, mechanically checks table and rejects program writes to read-only
  status slots (D187); host/protocol sole writer, refresh in bus copy before tick snapshot;
  heartbeat u32 mod-wrap via change/modulo-delta, first refresh stale, stale threshold in
  controller ticks sets stale/fault/substitute + ring BUS; schema/validator/table/helper/tests
  owed.
- D194 event tasks: one pending bit + events_raised/coalesced/discarded counters (D176/D177
  field placement, D190 accessors); raise sets/coalesces if not ready/running/paused, discards
  otherwise; at boundary after snapshot publish atomically consume pending per task-table order
  (not-ready -> one event release; already ready/running/paused/same-boundary period -> discard
  count + clear; same-boundary period+event -> one ready); pre-boundary changes latch to that
  boundary, post-boundary raises next; reload clears pending/counters, pause no retain, stopped
  raises rejected/ignored, power cycle clears; no queue/payload; API/tests owed.
- D195 core per-task counters u32 saturating (no wrap) in D176/D177/D190 fields read via D190
  accessors; release-report API under seam increments releases/applies busy/pause/stuck/
  starved/overrun and ready/pending in dispatch order, same-boundary priority/table order,
  stopped rejected; local per-pass instruction count/mark published by task thread at slice/
  pass/fault/pause/tick boundary or publish-request bit, accessor snapshot granularity bounded
  by native-block window D114; reload resets via core reset, stop preserves, power cycle clears;
  host tick/late counts host-owned; API/layout/tests/overhead owed.
- D196 D104/D170 acceptance: target profile + per-task worst-case case matrix; on-target
  DWT_CYCCNT (presence/enable, 32-bit wrap u64) or port cycle counter; each task longest pass
  >=100 reps min/max/median; overhead calibrated/included; max_worst_case_time * 1.20 <=
  task_period_time for EVERY task (>=20% floor, failure = D104 false); Linux host throughput
  only, Renode no timing, no DWT -> port counter or no v2 claim; 20% engineering margin not
  formal WCET; tests/perf schema/validator/profiles/matrix/harness owed.
- D197 every cold/reset path (power-on/loss, external/hardware, watchdog, software, brown-out,
  restart) clears force via D190 control-block reset (retained/battery/NOV-RAM residue zeroed);
  only explicit same-power-cycle reload keeps force/tick; control block/D190 accessors expose
  port/init reset_cause + boot_token/epoch (unchanged reload, changed reset; unknown/mismatch
  conservative clear); host/tool compares token/cause/actual force mask on start/reconnect/
  query, clears cached force UI/lists, requires explicit reapply via D191 gateway/audit, never
  auto-replays; audit records reset clear/explicit reapply; fields/API/port sources/host
  integrations/tests owed.
- D198 public frozen ctx layout is read-only execution-state view (debugger/FFI offset/const
  reads); all writes go through core APIs (load/step/pass reset/breakpoint/pause/scheduler/
  control block/accessor/release; D125 control face API-only). Every entry validates pointers,
  exact header pair (legacy v1 pairs allowed), bp_count<=8, code_len multiple/range/<=D159/header
  match, pc range, loaded/armed state, task/index/caps -> D187 error no deref/OOB, rejected load
  un-armed/no partial writes. Caller owns image/signal/reg/control block/stacks through load-
  run-stop-reload-D179 timeout-teardown; core no alloc/free/copy; bindings encode ownership;
  no opaque handle in v2, same-process malicious writes remain D100/D191 trust domain; tests/
  const APIs/error IDs owed.
- D199 host/L4a whole-controller warm update prepare/commit/abort, no mixed old/new versions:
  prepare validates new image (D167/D184/D188/D192/D193/D187) and layout/manifest-role
  compatibility while old runs; failure rejects old untouched. Commit at one tick/input
  boundary pauses releases, quiesces/joins tasks safe step/pass boundaries (D148 deadline), bus/
  egress quiesced, swaps image/tables/preserved state/version epoch in one short seam section;
  no task pass at boundary (brief pause not cycle-preserving), new starts next tick, old kept
  for explicit rollback. D209 supersedes the old preserve-declaration shape: compatible layout
  + compatible manifest roles auto-preserve the whole signal array, same-power-cycle force
  state (D130/D168/D197), tick/boot token/control fields (no per-slot preserve declaration;
  incompatible role/type/width/LTIME rejects to stop+full reload); reset all task/program
  internals (D111/D194), no mid-pass migration; force/readback new manifest (D178/D189);
  pre-commit fail aborts old; join timeout D148/D179 stop-safe no mixed state; post-commit
  fault D94 stop no auto-rollback; explicit rollback D191 auth/audit; hooks/checker/version/
  tests owed.

- **Tick counting, never a clock** (D83): one call is one tick; a period is a whole number of
  ticks; the host paces ticks against the shim clock (D134: the platform's tick, its unit
  length declared by the shim; D127 gives the bare-metal clock an interrupt count that does
  not depend on how often it is read).
- **The tick schedule is the host's** (D109): the host, not the scheduler, keeps a scheduled
  start, advances it by one tick length per tick, counts a late tick, and after a stall emits
  one tick and records the number skipped. Bare metal polls, FreeRTOS uses one high-priority
  host task, an OS host sleeps; the algorithm is the same. Each port owes
  `ports/<plat>/test_late_tick.c`, which no port has yet.
- **Stuck and starved** (D116; amends D108 item 3; counters D149): STUCK means a task executed no
  instruction across ten consecutive period releases of its own; the core task layer owns the
  per-task counters and the host reads them through D131 accessors (the per-pass instruction count
  of D108 item 1, never the per-slice count of D93 item 1); D129 keeps a paused task out of the
  stuck count. At ten the
  controller stops through D94 and names the task. STARVED means a task has been released ten times
  or more without finishing its pass while it is still executing; that is a fault of the schedule,
  recorded in the skipped-release count (D84), and the controller keeps running. The first pass of a
  task is exempt from both. Ten is the reference runtime's number, not measured here, and becomes a
  task-table field (D79 step 2). The loader rejects an instruction bound that is not larger than the
  quantum N (D108 item 7).
- **Every stop is one stop** (D110, D119): four causes stop the controller, a task fault, an exceeded
  instruction bound, a stuck task, and a stop the host requests. The stop takes effect at the step where
  the cause is observed, or at the first step of the next tick for a host request: no other task is
  dispatched, a preempted task is not resumed, and there is no grace period or tidy-up pass. Every
  signal without a force mark is written to its declared per-signal safe value or zero (D169/D130),
  a forced signal keeps its value, the input snapshot goes to zero, and the host/port performs one
  final write after bus quiesce and thread join (D148/D153); the cause is recorded before the fill.
- **Global variables are declared in the image** (D123): a variable table, added with the task table in image
  (its type column holds the v2 list of D137 amended by D161: BOOL, INT, DINT, REAL, TIME one 4-byte slot each plus LTIME two adjacent 4-byte slots/8-byte type)
  format v2, has one row per global variable with its name, its type and the signal index it occupies. The
  loader checks it in one pass: a name once, an index to one variable, a supported type. The debugger reads
  names from it. The core never reads it and keeps addressing the signal array by index, so the table costs
  image space and no run-time RAM. The signal array itself stays host-owned and outside the image (D33).
- **Preemption at a step boundary** (D93, superseding D91 item 1; bare-metal shape, OS ports
  run one OS thread per IEC task and the OS preempts, D135): a task keeps ONE instruction
  count, per pass (D108 item 1). At each dispatch the scheduler writes down the count's value; the
  steps the task has run since then are the count minus that mark (D121 item 2). When that
  difference reaches the quantum N the scheduler switches which `odi_vm_ctx` the next
  `odi_vm_step` gets: a ready higher-priority task, or the next ready equal-priority task in
  cyclic task-table order (D147; bare metal; OS ports follow D172). No assembly and no stack switch, because the VM keeps all its state in the
  ctx (`vm.c` has no file-scope variables). Preemption, a fault, a breakpoint and a pause all land
  on that one boundary. There is no second counter.
- **Input snapshot** (D93 item 3, narrowed by D117; OS ports copy one snapshot per task at its
  release from the latest published tick boundary (D135, D152, D174) and use per-task I/O semantics
  with no default controller-wide frame; the host publishes one input-image boundary per tick
  boundary after bus copy, D150/D174): on bare metal the host copies the
  signal array into one read-only snapshot at tick start; `SIG dir=0` reads the snapshot, `SIG dir=1`
  writes the live array. The snapshot is consistent
  within a TICK: every task running in a tick reads the same inputs. It is NOT consistent within a pass. A
  preempted pass finishes later (D84) and may span ticks; in each tick it reads that tick's snapshot. A
  program that needs one input more than once reads it once into a variable (D117 item 3). Both directions
  share one field today (`src/vm.c:219-223`), so this needs an input/output **pair** or a per-tick flag,
  not "one more pointer" (D93 addendum 3); either way it is a tail addition under D38. RAM cost 1 KiB.
- **`sched.c` changes after all** (D93 item 5): `odi_sched_run_pass` resets `pc` at entry and loops
  to `HALT`, so it cannot deliver a slice. It gains a step-limited variant returning "still in the
  pass" separately from "halted". D76's "no change to `sched.c`" is withdrawn.
- **An event task states its priority** (D113): it has no period to derive one from, so an empty
  priority field on an event-triggered task is a load error that names the task. The editor may
  suggest a value, but the value is written into the task table; the runtime holds no default.
- **One meaning per word** (D115): a tick is one call of the scheduler. The shim clock's
  unit is the platform tick with a declared length, not microseconds (D134). The core is the C runtime; a processor's core is a CPU core. A
  release is either a period release or an event release. Insertion order belongs to the host
  event queue only (D22). Two ready tasks with the same priority run in task-table order, so the
  loader must not reorder the table.
- **Priority** (D92): derived from the period by default, so a shorter period outranks a longer
  one; a declared number overrides it. 0 is highest, range 0-48, out of range rejected rather
  than clamped. An override forfeits the rate-monotonic bound, so the loader warns naming the
  task. The derivation runs once at start-up, never per tick. On an OS port different IEC
  priorities map losslessly (D146): one distinct OS priority per different IEC priority,
  port-declared usable and reserved levels, loader rejects an unrepresentable image. Equal IEC
  priorities are peers: on OS ports they share one OS priority level and rotate by OS time slicing
  with OS-defined order (D172); on bare metal they rotate in cyclic task-table order at slice ends
  (D147).
- **Release against a busy task** (D84): skipped, never queued, never abandoned; counted, first
  pass exempt.
- **An event carries no data** (D112): it is a trigger and only makes its task ready. The task reads
  what happened from the signal array, from the tick's input snapshot, so a change that raised an
  event latches to the next input-image boundary snapshot (D150; same rule on OS ports and bare
  metal), so a change that raised an
  event is visible no earlier than the next tick, and a signal that changes twice inside one tick
  shows only its last value. A message or an interrupt that has no signal slot must be put into
  one by the host that raises the event.
- **Two ways to become ready** (D83, D107): a task's period has elapsed, or an event it is bound
  to was raised. An event only makes the task ready; from there the ready task is an ordinary one
  and priority alone orders it against the others. What raises an event is the host's business,
  and `task.c` gains an event input for it. How a task names its event is part of the task-table
  byte layout (D79 step 2).
- **An event against a ready or running task** (D107): counted and discarded, never queued, which
  is D84's rule applied to events. An event never starts a new input snapshot, so its effect on
  inputs is seen at the next input-image boundary snapshot (D150).
- **The switch is not `task.c`'s** (D103): `task.c` decides which task runs on bare metal; how
  execution moves to it belongs to the port, because a pointer swap on bare metal and an OS thread
  per task on an OS-backed port are different pieces of code (D135). Bare metal switches only at
  the step boundary above. The `sylixos` port is defined by this seam and is not written.
- **Breakpoint resume** (D142): after a hit and a resume the first `odi_vm_step` runs without
  a breakpoint check; the same address fires again only when pc leaves it and returns.
  Needs one debug flag in the ctx, owed with `task.c`.
- **Bus faults** (D141, refined by D155): the protocol layer declares what a faulty bus writes
  into its slots and declares its status/heartbeat layout (at least one per-bus status/heartbeat
  word, optional per-slave/group words); one central manifest allocates the status slots with
  load-time checks and the persona README declares refresh period/heartbeat/stale rule; `ODI_RING_BUS`
  (0x04) is an append-only ring kind written by the host; lands with the first real bus persona.
- **Output frame consistency** (D140, refined by D154): outputs are written live, one slot at a
  time; a slot is atomic, a multi-slot frame is not; the standard handshake is the D154 32-bit
  odd/even sequence slot (seqlock) ordered by the D143 seam, with toggle/ack only as an explicit
  per-bus mode. An output image with a commit boundary is owed with the first bus persona that
  needs a multi-slot frame.
- **Power-up is the host's** (D138, trust D167): the host loads the boot image (the last image
  loaded successfully) and starts it; real hardware boots only a signed boot container verified
  by the port/bootloader with a hardware root of trust, anti-rollback and dual-slot fallback;
  verification/load failure stays stopped safe, no auto-retry, recorded; storage is the port's,
  owed with the first real hardware port.
- **Fault scope** (D94, superseding D85 items 1-3; stop output D130/D153/D169): a faulted context
  latches (`sched.c:17-19`) and the CONTROLLER STOPS on that tick, naming the task and its code;
  after bus quiesce/thread join the unforced signals get their declared safe value or zero and
  forced signals hold (D153/D169).
  There is no fault counter and no threshold -- the disposal is binary, as the reference runtime's
  is. An overrun is the other half and stays per task: skipped and counted (D84), machine keeps
  running.
- **Stop outputs** (D86), **load zeroing** (D87), **first pass** (D88, no mechanism),
  **breakpoint scope** (D89, pauses its own task only).
- **A pause can hold a partial output frame** (D100): `SIG dir=1` writes the live array at once
  (`src/vm.c:222`), so a task paused between two writes leaves an inconsistent frame that other
  tasks read at the next tick's snapshot. D89 item 4's "outputs hold their last values" describes a
  hold, not a coherent set. The mitigation -- a coherent write group or a commit boundary -- is
  named and unbuilt.
- **A paused task is out of the schedule** (D111): it does not run, cannot preempt and is not preempted.
  Its releases and its events are counted and gone; none is kept until resume. On resume it
  continues from the step where it stopped, at its own priority. A reload clears every
  breakpoint, the pause flag and the counters; it does not clear the diagnostic ring, so the
  record of why the controller stopped survives the reload (D120).
- **Paused-task accounting** (D95): two counters per task. A release that finds the task paused
  increments a pause-skip count, never the overrun count, so the overrun figure describes the
  program and not the debugger. `pause` is cleared only by a resume -- `src/sched.c:23` clears it at
  every pass boundary today, which contradicts D89 item 1 and must go.
- **A reload keeps the force marks** (D126): D111 item 5 clears every breakpoint, the pause flag
  and every per-task counter, and the force marks are not among them. The host owns the marks (D118
  item 2), so a forced signal stays forced across a reload until the host releases it, and what the
  new program writes to it is dropped and counted. A host may still clear the marks itself at
  reload; D125's duty list is where it says so.
- **What it may assume**: a task is a list of one or more programs and a schedule (D122). Each
  program keeps its own `odi_vm_ctx` (D23), and the task runs them in task-table order; one run
  through all of them is the task's pass. The per-task instruction count of D121 is the task's and
  keeps counting across its programs. It adds no opcode and changes no bytecode.

Landing in two steps (D79): the in-memory table first, the image format class second.

### 9.1 v2 implementation surface owed (D143-D226; no code/header changed yet)

| Surface | Owning rulings | Responsibility (owed) |
|---|---|---|
| `include/opendiads_sync.h` | D143, D173, D177, D215 | port-provided 32-bit atomics/RMW/CAS, release/acquire/full barriers, bounded short critical-section enter/exit; mandatory D173 field-access table; capability declarations and rejection rules |
| `include/opendiads_bc.h` v2 | D157, D171, D176, D190, D198, D200, D202, D208, D218, D221 | exact-pair public structs (ctx/runtime/control block/caps/snapshot/task-state/stop-readback/status), canonical 32-bit error registry, typed APIs, zeroing lifecycle hooks, read-only ctx view; D222 compile-time/init representation checks/helpers |
| `src/task.c` scheduler/coordinator | D76-D135, D143-D195, D203, D210, D213-D218, D221 | core scheduler + single tick-boundary coordinator/transaction, D213 snapshot pool/pins, D218 task_state/progress/STUCK, D194 pending consume, D195 counters/release API, D210 stop phases/join; port task switch seam |
| `src/sched.c` / `src/vm.c` | D80/D132/D222/D223/D224 | fix v1 bound/pause/zeroing defects; D222 helper conversions; v2 typed opcodes/REAL/TIME/LTIME/standard FB/timer/counter/edge ops, bounded image-local non-recursive CALL/RET/frames; strict numeric faults/type rules |
| `src/hal.c` / signal/force/snapshot accessors | D169, D178, D189, D213, D214, D217, D220 | D214 force observation overlays, D217 LTIME force pairs, D213 snapshot pool, D189 trusted safe/readback, D220 stop-readback capture; no hidden state/heap |
| `src/ring.c` / `include/opendiads_ring.h` | D35, D141, D144, D156, D186, D207, D225 | shared ring under bounded seam section, 32-byte v2 self-describing record, append-only kind/domain/status/payload registry, timeline/epoch markers, loss/drop counters + snapshot/accessor APIs; D50/MCAP/DAP/FFI adapters; privileged audit stays host/gateway durable D191/D206/D207 |
| host/port boundary `opendiads_host.h` + personas | D131, D148, D153, D170, D174, D179, D189, D191-D225 | host tick authority/I/O cycle/force overlay/quiesce/join/stop-readback, gateway auth/privileged ops/audit, D211 hardware safety supervisor contract, D212 protected boot token/reset cause, D204-D209 update orchestration, D219 debug API, D223 native registry/admission, D225 clock correlation/loss reporting, D226 traceability ledger/gate (host/tool side) |
| bindings/FFI/Rust crates | D171, D198, D200, D219, D222, D226 | regenerate from D171 exact layout; safe typed API/ownership borrows; stop/debug/snapshot/ring v2/readback adapters; traceability ledger backing gate/CI; tests and sabotage negatives |

These surfaces are ruled direction only; exact tables/opcodes/headers/bindings/validators/
measurements/tests remain owed and are tracked by the D226 machine-readable ledger once
authorized. Phase 0 enablers and v1 blocker fixes precede the P1-1 D171 minimal settled-ABI
alignment as the first ABI slice.

## 10. What is NOT here

- No protocol drivers (L5).
- No event tier in the core (host/L5 owns event tier; D194/D216/D223 define the adapter/
  boundary). No WCET certification; D196/D203 measurement/RTA evidence is target-owned.
- No MCU-specific fork: a port is a build configuration, never a source fork.
- No retained variables across a power loss (D90, deferred with an unlock condition).