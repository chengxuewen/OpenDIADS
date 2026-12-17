# L3 — Machine Model

> Status: design doc. The normative v1 machine model is contract §4; v2 normative direction is
> in `docs/contracts/opendiads-bc-v2.md`, the accepted D-rulings and `docs/architecture.md`.
> This document is synchronized with the v2 rulings through D257; implementation is owed.

> **D227-D251 ruling sync (2026-12-17, informative; implementation owed):** D229 makes the
> versioned v2 contract the sole normative home for machine-model/ABI details (D171 alignment
> first); D231 makes v2 the sole mainline and v1 an unsupported prototype reference; D232 uses
> the same C89 core for simulator and steel; D234 makes core-owned lifecycle zeroing after full
> validation mandatory and fail-closed/unarmed on invalid input, with v2 following D221's matrix;
> D242 treats image/config/CLI inputs as untrusted with bounds/path confinement/checked
> conversions and C/Rust loader parity; D244 keeps the core standards-neutral; D247 verifies
> numeric/negative/differential cases and D251 sequences implementation by slice after D171.
> **D254-D257 scheduling/profile sync (2026-12-17, informative; implementation owed):** one
> logical execution model with explicit per-VM profile U (unified core scheduler mainline;
> step-boundary preemption, shared per-tick snapshot, cyclic equal-priority order, one pinned
> OS thread per VM/core for U OS ports) or P (D135 preemptive OS per-task threads/priority/
> scheduling-point preemption/per-task snapshot); image/task table profile-neutral; profile
> declared per VM in D204 signed manifest; fail-closed validation/error IDs 0xD0-0xD9; multi-VM
> 4a/4b only (4c deferred); U native blocks require trusted bounded/non-blocking or
> cooperative-checkpoint metadata validated + included in RTA, unbounded only explicit P/
> declared non-hard-RT+outer-watchdog; no parallel scheduling YAML schema. Normative text:
> `docs/contracts/opendiads-bc-v2.md` D254-D257 section and `docs/contracts/deployment-config-v1.md`.
> No v2 byte layouts are invented in this document.

## 1. Registers

16 registers, `r0`..`r15`, each `i32`. The register file lives in `odi_vm_ctx`, not in
file-scope mutable state (T-2).

Register type is `i32` in Phase 1. Integer arithmetic follows the D26/D222 baseline: wrap on
overflow in the supported C89 binary two's-complement/no-trap contract, DIV truncates toward
zero, division by zero is a defined runtime fault (DIV_ZERO -> D94/D119 controller stop;
D26/D224), and REAL-to-integer NaN/Inf/out-of-range raises REAL_RANGE without silent
saturation (D183/D224). Out-of-range/negative signed conversions, sign extension, narrow
loads and two-word 64-bit helpers go through the D222 centralized bit-pattern helpers.
REAL values are IEEE 754 binary32 bit patterns in the existing 32-bit registers with explicit
typed opcodes, round-to-nearest-even, no traps/flags, canonical qNaN and IEC 60559 conversions
(D162/D183); no tagged or banked register file is added (D137/D162). D224 fixes the
per-type/BOOL canonical/conversion/type-boundary rules. Timer time is the scheduler tick,
never a wall-clock timestamp: one controller-wide 64-bit tick count lives in the host-owned
control block and is advanced by the single host/port tick authority (D133/D151/D180); TIME is
unsigned 32-bit milliseconds and LTIME is unsigned 64-bit nanoseconds in v2 (D161 amended by
D181), arithmetic wraps, no wall clock in core. The runaway bound moved off the clock by D80:
it is an instruction count supplied by the caller, checked at every step boundary (D132).
Profile U (D254 mainline): tasks preempt at interpreted instruction-step boundaries (bare
metal one CPU context per core; U OS ports one pinned OS thread per VM/core; shared per-tick
snapshot D117; cyclic equal-priority order D147). Profile P (D254 explicit, preserves D135):
each IEC task runs in its own fixed pinned OS thread and the OS scheduler preempts at OS
scheduling points; per-task release snapshot D152; OS priority mapping/turn D146/D172.
The instruction count bounds one pass per task (D80), checked at every step boundary (D132).
Ruled, not implemented -- `src/sched.c` still compares a time budget and `src/task.c` is absent.

## 2. `odi_vm_ctx` structure

The context holds:

| Field | Purpose |
|---|---|
| `struct_size`, `abi_version` | leading header at offsets 0/4 (D157); caller initializes, every entry API validates and applies prefix compatibility; exact `(abi_version, struct_size)` pairs D176; D200 keeps this header and appends one `odi_runtime *runtime` pointer with exact new 32/64-bit sizes/offsets in the D171 layout table (old v1 48/64 sizes are legacy v1 entries, not a D176 pair) |
| `reg *` | pointer to the caller-provided 16-entry register block (D23) |
| `pc` | `u16` instruction index; code segment capped at 65535 instructions (D159) |
| `flags` | `Z` and future flags |
| `halted` | pass halted flag |
| `pause` | host pause/breakpoint flag (D95/D96) |
| `err` | single-value frozen one-byte compatibility projection of the D202 canonical 32-bit v2 error code (first fault latches; legacy v1 values high-zero/unchanged); post-fault ctx left un-cleaned for post-mortem read, with task/stop/audit state per D119/D195/D218/D220/D221 |
| `signal` | the host-owned signal array (pointer) |
| `code` | the bytecode (pointer) |
| `code_len` | for bound checks |
| `bp_table`/`bp_count` | host-written breakpoint slot table (D36/D142) |

D200 replaces the old "instruction count/control-block pointer in ctx" sketch: the v2 ctx
keeps the D157 header/fields, appends one `odi_runtime *runtime` link to a separately
versioned D176 exact-pair struct holding the control block, input-snapshot link, per-task
state/epoch links (D218 `odi_task_state`), and image/version epoch (D208). The tick count is
NOT in the context -- it is controller-wide in the host-owned control block (D151/D180).
D198 makes this public frozen ctx layout a read-only execution-state view: all mutation goes
through core APIs and callers own image/signal/register/task/control storage lifetime.

The layout (register file inline vs pointer to a caller array) is ruled: the register file
lives in a caller-provided array (D23, superseding D4's inline form), so one `odi_vm_ctx`
addresses a shared register block and multiple VM instances coexist. See D23. This is the
enabler for the D24 host personas: the desktop simulator runs N virtual PLCs in one host
process; the edge management plane addresses one instance; the bare-metal main loop owns
one instance outright. Same core, per-persona instance counts.

**Pass-boundary reset table (D32, v1 shape)** — what resets, what persists, per pass start;
v2 lifecycle transitions (cold reset, hardware reset, reload, normal/fault/timeout stop, warm
commit, rollback, load/init/teardown) follow the authoritative D221 matrix and zero/keep state
per operation (including 16-entry register block, signal array/LTIME pairs, D213 snapshot pool,
readback validity, ctx execution state and D218 task state) before arming:

| Item | Per-pass | Why |
|---|---|---|
| `pc` | reset to 0 | every scan re-executes from program entry (IEC scan model) |
| `Z` | reset to 0 | a stale flag read before any CMP is a latent bug amplifier |
| `halted` | reset to 0 | the previous pass's HALT is not the next pass's business |
| registers | persist | cross-pass accumulation lives here (M3 LOAD-prefix convention) |
| signal array | persist | the scan-exchange medium itself (D28) |
| `err` | latch | a faulted ctx runs no further pass; recovery = host re-load (cold restart) |

**Home header (D38/D157/D176/D200, 2026-12-16)**: the struct is declared in
`opendiads_bc.h`; later rulings also expose `opendiads_ring.h`, `opendiads_host.h`,
`opendiads_plat.h` and the dedicated sync seam `opendiads_sync.h` (D173). Every
pointer-passed public ABI struct starts with `u32 struct_size` + `u32 abi_version`; the
caller initializes the header and every entry API validates the exact D176
`(abi_version, struct_size)` compatibility pair (listed old pairs accepted; unlisted/newer/
larger/misaligned rejected). Serialized/storage structures (`odi_ring_record`, `odi_ring`,
`odi_u64`/`odi_i64`) keep their own version/value rules. The frozen layout is per pointer
width (D136; v1 48/64-byte ctx sizes are superseded for v2 by D200 ctx plus `odi_runtime`
exact pairs published in the D171 layout table). Append-only/versioned evolution is the rule;
a reorder/removal is a minted decision plus a version bump. D198 fixes read-only view /
API-only mutation and caller ownership; D221 defines core-enforced zeroing on load/init/reload/
reset.
**Acceptance criterion (D38, command lands with the FFI)**: the bindgen run over
`opendiads_bc.h` MUST be byte-identical on two consecutive generations (no layout
drift), and the FFI's `ctx->pc` offset read MUST match the C layout -- assertable at
the rte-sys crate's first build.

**Load API**: the frozen legacy v1 entries keep `odi_vm_load(code, code_len, signal,
signal_count)` with host-passed signal count (never an image field) and v1 FNV-1a 32
`code_sum` verification (D33, v1 frozen D201). The v2 load/init path is a public exact-pair
API (D171/D176/D192/D198/D200/D221): validates signatures/`image_sum` (D167/D184/D204),
strict TLV extensions (D188), runtime caps/RAM budget (D192), bus manifest table (D193),
variable/task/instance tables and typed operands (D224/D223), then zeroes valid caller-owned
state per D221 before arming; invalid/rejected loads stay un-armed with no partial mutation
and return D202 canonical errors.

## 3. Address space

- **Instructions**: `pc` is an instruction index. `pc < code_len / 4`.
- **Signals**: `S[0..n]`. `SIG dir=0` reads `r <- S[sig]`; `dir=1` writes `S[sig] <- r`.
- **Immediate**: `i16`, sign-extended for `LOAD` in v1; v2 adds a read-only 32-bit constant table
  plus `LOADK` for wide DINT/TIME/REAL constants (D160).

## 4. Execution step

`odi_vm_step` executes **one** instruction. v1 has no recursion or tail call (GJB 5369).
v2 D223 admits bounded image-local CALL/RET only: the static call graph must be acyclic/
non-recursive (loader/compiler rejects recursion/missing/out-of-range targets), maximum depth/
stack/frame layout is declared in v2/caps, frames are caller/host-owned task/runtime/ctx
storage, and every callee instruction counts toward the task's D80/D108/D121 instruction bound
and D132 step check; CALL/RET never synchronously invokes host/native/network/CNC motion/
slow-ring functions inside a VM pass. The step:

1. Fetch `code[pc]`, decode opcode.
2. Dispatch on opcode (switch).
3. Advance `pc` unless the opcode is a jump.

Bounds are checked **once** at load against `code_len`; the step trusts the validated code. A code
segment is capped at 65535 instructions / 262140 code bytes and overflowing header length
arithmetic is rejected (D159).

## 5. Zero flag

Single flag `Z`, written by `CMP` only. `Z <- (r[ra] == imm)`. `JZ` reads it. No other
instruction writes `Z`, so the flag is unambiguous.

## 6. Halt

`HALT` ends a pass and marks it halted; it never ends the run (D72). The VM halts if `pc`
leaves `[0, code_len/4)` (safety net for missing `HALT`). A runtime fault (integer DIV0,
REAL_RANGE, instruction bound, illegal opcode/operand/state, etc.) latches the D202 canonical
error and follows the one D94/D119/D210 stop path (task/controller stop, D218 task state,
D220 stop-readback status, D221 lifecycle); D224 keeps DIV0/REAL_RANGE fail-fast with no
silent saturation; D183 REAL arithmetic div-by-zero yields IEEE +/-Inf/NaN, not DIV_ZERO.

## 7. Signals

Host-owned in-process array. The image carries no signal table in v1; v2 variable table names
typed slots (max 256 slots; LTIME occupies two adjacent 4-byte slots D161/D175/D182). Signal
**read** and **write** are tested separately (two goldens). Concurrency follows the current
rulings, not the withdrawn D28 atomic-pass model: inputs come from host/caller-owned immutable
D213 snapshot-pool buffers tagged with tick/generation; tasks pin the latest published
generation at release and release at pass end/next required boundary/fault/pause/stop/reload;
no free buffer skips/coalesces with lost/coalesced counters/status/ring; pinned snapshots stay
valid (bare metal keeps one D93 snapshot). The D216 single tick-boundary coordinator advances
tick, performs bus copy + D214 force overlay and publishes the snapshot atomically, then runs
the indivisible D215-bounded boundary transaction (D194 pending consume in task-table order,
D195 release collect/order/coalesce, counters). On OS ports each task pins inputs at release
with per-task I/O semantics and no default controller-wide frame (D135/D152). `SIG dir=1`
writes the live working array; forced slots are authoritative only at defined observation
points (snapshot publish, egress/final write/readback, stop safe fill/final write, debug/
monitor/audit reads), with raw live non-authoritative (D214); LTIME pairs are read/written
under one bounded D215 short section (D182/D217). Shared fields/accesses use the
`opendiads_sync.h` seam atomics/barriers or bounded short critical sections per the mandatory
D173 field-access table; single 32-bit slots are atomic through seam, coherent multi-slot
frames use D154/D185 seqlock/toggle handshake; safe values/readback are trusted-manifest-only
(D189), stop-readback is one-shot status via D220, and D224 types/BOOL/REAL rules apply. The
core holds no lock on the signal path (D99) outside the declared bounded seam sections.

**I/O binding (V5, 2026-12-09)**: the program stops at the 8-bit index — which index
maps to which physical point (Modbus register, EtherCAT channel, analog input) is
host-side per persona: bare-metal compiles a const table, the simulator wires via UI,
the edge tier reads a deploy artifact. One program, rewired without recompiling the
program (compile target vs deploy platform is the D31 cut applied to I/O). The v2
typed binding (D19) is the program-side layer ("S[3] is temperature") — two layers
that never collide. A toolchain dehydration step (yaml binding -> const-array C
source) is the identified bridge for representation drift, ruled with the P1-exit
toolchain verbs.

**The three planes (V6, 2026-12-09)** — how everything beyond digital I/O enters:
- **Value plane** (signal array): v2 defines typed BOOL/INT/DINT/REAL/TIME/LTIME slots
  (D137/D161/D181/D183) and typed conversion rules (D224); host-side binding converts raw to
  engineering units as before; bus scans deliver slave data into signal slots under D174/D193.
- **Service plane** (host API): communication sessions, file/diagnostic, PWM and device
  control — the VM never issues device instructions or synchronous host/native/network calls
  (D223). Standard FB operations (SR/RS/R_TRIG/F_TRIG/CTU/CTD/CTUD/TP/TON/TOF) live in v2 core
  with explicit instance state and tick-based semantics; native blocks use the D223 versioned
  C ABI/static registry/trusted-code admission rules; host/L5 owns 61499 ECC-table/event
  routing (compiled ECC instruction stream via adapter) and CNC motion services outside the
  VM pass.
- **Program side gains no hidden surface**: v1 remains frozen (D201); new v2 features use
  declared image tables/opcodes/extensions (D30/D188/D223) and explicit state in caller/host-
  owned or image-declared regions, never hidden file-scope/static state (T-2, D221).
Honest v1 boundary: before FBs land, a program cannot talk to a device directly —
the host can pre-poll into signal slots (a real but ugly workaround; the v1 envelope
has no I/O semantics by ruling).