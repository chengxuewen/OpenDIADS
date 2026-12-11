# L3 — Machine Model

> Status: design doc. The normative machine model is contract §4; this expands it.

## 1. Registers

16 registers, `r0`..`r15`, each `i32`. The register file lives in `odi_vm_ctx`, not in
file-scope mutable state (T-2).

Register type is `i32` in Phase 1. `f32`/`f64` need a tagged or banked register file and
are Phase 2. Arithmetic follows the D26 baseline: wrap on overflow (bit-exact
everywhere), DIV truncates toward zero, division by zero is a defined fault (ctx error
code + halt). Saturate/checked policies are v2 typed-op sub-selector variants, not v1.
Time follows D27: the core tick is µs u32 monotonic (shim-injected), timer comparisons
are wrap-safe differences; uptime (u64) and wall-clock are host-side only. The runaway bound
moved off that clock by D80: it is an instruction count supplied by the caller. Tasks preempt each
other at a step boundary (D93), so the count has two jobs -- it bounds one pass (D80) and it marks
the point where the scheduler may switch tasks. Per task, not global. Ruled, not implemented --
`src/sched.c` still compares a time budget.

## 2. `odi_vm_ctx` structure

The context holds:

| Field | Purpose |
|---|---|
| `reg *` | pointer to the caller-provided 16-entry register block (D23) |
| `pc` | instruction index |
| `flags` | `Z` and future flags |
| `err` | single-value error enum (R5): first fault writes it and halts; post-fault the ctx is left un-cleaned for post-mortem read (pc at the faulting instruction, register snapshot intact) |
| `signal` | the host-owned signal array (pointer) |
| `code` | the bytecode (pointer) |
| `code_len` | for bound checks |

The layout (register file inline vs pointer to a caller array) is ruled: the register file
lives in a caller-provided array (D23, superseding D4's inline form), so one `odi_vm_ctx`
addresses a shared register block and multiple VM instances coexist. See D23. This is the
enabler for the D24 host personas: the desktop simulator runs N virtual PLCs in one host
process; the edge management plane addresses one instance; the bare-metal main loop owns
one instance outright. Same core, per-persona instance counts.

**Pass-boundary reset table (D32)** — what resets, what persists, per pass start:

| Item | Per-pass | Why |
|---|---|---|
| `pc` | reset to 0 | every scan re-executes from program entry (IEC scan model) |
| `Z` | reset to 0 | a stale flag read before any CMP is a latent bug amplifier |
| `halted` | reset to 0 | the previous pass's HALT is not the next pass's business |
| registers | persist | cross-pass accumulation lives here (M3 LOAD-prefix convention) |
| signal array | persist | the scan-exchange medium itself (D28) |
| `err` | latch | a faulted ctx runs no further pass; recovery = host re-load (cold restart) |

**Home header (D38, 2026-12-10)**: this struct is declared in `opendiads_bc.h` -- the one
include header (asm.c, vm.c, and the FFI all include exactly this). The layout is frozen
ABI: append-only field evolution (new fields at the tail, e.g. the v2 watchpoint table);
a reorder/removal is a minted decision plus a version bump.
**Acceptance criterion (D38, command lands with the FFI)**: the bindgen run over
`opendiads_bc.h` MUST be byte-identical on two consecutive generations (no layout
drift), and the FFI's `ctx->pc` offset read MUST match the C layout -- assertable at
the rte-sys crate's first build.

**Load API (D33, 2026-12-10)**: `odi_vm_load(code, code_len, signal, signal_count)` --
the signal count is a host-passed parameter (the binding layer declares it, V5), never an
image field; the loader recomputes the FNV-1a 32 `code_sum` and rejects on mismatch (six
MUSTs, contract SS6). Watchdog budget takes the same parameter discipline.

## 3. Address space

- **Instructions**: `pc` is an instruction index. `pc < code_len / 4`.
- **Signals**: `S[0..n]`. `SIG dir=0` reads `r <- S[sig]`; `dir=1` writes `S[sig] <- r`.
- **Immediate**: `i16`, sign-extended for `LOAD`.

## 4. Execution step

`odi_vm_step` executes **one** instruction. No recursion, no tail call (GJB 5369).
The step:

1. Fetch `code[pc]`, decode opcode.
2. Dispatch on opcode (switch).
3. Advance `pc` unless the opcode is a jump.

Bounds are checked **once** at load against `code_len`; the step trusts the validated code.

## 5. Zero flag

Single flag `Z`, written by `CMP` only. `Z <- (r[ra] == imm)`. `JZ` reads it. No other
instruction writes `Z`, so the flag is unambiguous.

## 6. Halt

`HALT` stops the program and marks it halted. The VM also halts if `pc` leaves
`[0, code_len/4)` — that is the safety net for a missing `HALT`.

## 7. Signals

Host-owned in-process array. The image carries **no** signal table (contract §4). The
8-bit signal index is within the array. Signal **read** and **write** are tested separately
(two goldens). Concurrency is the D28 discipline: one pass is one atomic observation
window — host writes land between passes, VM writes publish at pass end; the core has no
lock or barrier, the persona picks the implementation (double buffer, dirty flag, lock).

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
- **Value plane** (signal array): analog values arrive as engineering units (the
  binding layer does raw->engineering conversion and range clamping host-side;
  the program sees i32 x10 fixed-point), bus scans deliver slave data into signal
  slots (the reference corpus's IoImageTable is exactly this shape).
- **Service plane** (host API): communication sessions, file/diagnostic, PWM and
  device control — the VM never issues device instructions; needing a service from
  ST goes through FB native instructions in v2/v3 (the TIMER precedent: state in a
  signal slot, the service in the host).
- **Program side gains zero new surface**: v1 unchanged; every new peripheral class
  = a new FB instruction family + a host backend, core untouched (32-slot family
  segments ready per D30).
Honest v1 boundary: before FBs land, a program cannot talk to a device directly —
the host can pre-poll into signal slots (a real but ugly workaround; the v1 envelope
has no I/O semantics by ruling).