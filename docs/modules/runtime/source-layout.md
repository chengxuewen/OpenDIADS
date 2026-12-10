# L3 — Source Layout

> Status: design doc. Lists the files the RTE repo will own, from the RTE Phase-1 task
> graph (T3–T8). The RTE repo is blocked on S-1 (submodule wired manually).

## 1. Files

| File | Task | Content |
|---|---|---|
| `include/opendiads_bc.h` | T3 | transcribed from the contract: opcode enum, layout, version, error codes, `extern "C"` guard |
| `include/types.h` | T4 | minimal fixed-width set + `odi_ts` + `odi_signal` slot; width assertions (whitepaper 4.3) |
| `src/vm.c` | T5 | `switch` dispatch + sectioned helpers + `odi_vm_ctx` |
| `src/sched.c` | T6 | cycle scheduler skeleton |
| `src/hal.c` | T7 | in-process signal array backend |
| `tools/asm.c` | T8 | C89 assembler, host-only (R-4) |
| `ports/<plat>/plat.c` | D24 | platform shim, one per platform (D24): init, clock/tick, signal-backend hooks; compile-time-selected, never a function-pointer table |

## 2. `include/opendiads_bc.h` (T3)

The one header every side includes (D38: the single include -- asm.c, vm.c, FFI all
include exactly this). Contents:

- Opcode enum (`ODI_BC_OP_*`), matching contract §5.
- Image layout constants (12-byte header fields).
- Version constant (`ODI_BC_VERSION`).
- The struct declarations (D38): `odi_vm_ctx` (frozen-layout ABI, append-only field
  evolution), `odi_ts`, `odi_signal`, and the minimal fixed-width set with width
  assertions (the former types.h content folded in).
- Error codes (R5, re-zoned after D30): a separate number space from opcodes —
  `0x81-0x8F` load errors (loader rejects, ctx never enters run state; one per
  contract §6 rule 1-6, incl. the checksum mismatch) and `0xA1-0xAF` runtime faults (`ODI_BC_ERR_DIV_ZERO` D26,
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
host-side (step until pause/halt/fault). Pause is a ctx flag: a paused VM finishes the
current pass and stops at the pass boundary (never mid-scan -- tearing the D28 window is
forbidden). The host/DAP side discovers a hit by polling the pause bit and pc at human
pace (~10Hz) -- no callbacks, no function pointers (GJB), no blocking primitives. The
finite count is the hardware-breakpoint norm (x86 debug registers ship 4).
**Acceptance criterion (D36, command lands with the S-1 breakpoint implementation)**:
load a golden with a breakpoint set on pc N -- the VM MUST stop with pc=N at the pass
boundary and the pause bit set; a 9th breakpoint write MUST return an explicit error,
never a silent ignore.

**Monitor face (D37, 2026-12-10)** — the three-layer IEC debug form, all host-side:
- **Monitor (IEC monitor mode)**: online reads ride the D35 ring + host snapshot at scan
  cadence; the compiler symbol table (variable -> register/signal, the DWARF split) is
  the single source for variable access -- the IDE asks by name, the adapter resolves
  the index.
- **Forcing (IEC force)**: the host pins a signal by writing the array in the
  between-passes load phase (V5/D28); force wins over the physical input, applied by the
  binding layer's load step (a per-signal force bit is the V5 shape itself). Force/write
  operations are audit-logged (engineer accountability).
- **Breakpoints/single-step**: the D36 mechanism, unchanged.
The 61499 query face (instance enumeration, event counters) is the v2 growth point
(D21 tables + D22-derived counters); v1 has no in-program FORCE opcode -- forcing is a
host discipline, never contract surface.
**Acceptance criterion (D37, P2 with the sim monitor face)**: a forced signal MUST win
over the physical input within one pass boundary; a force/write operation MUST appear in
the audit trail with engineer identity -- assertable in the sim's host tests at P2.

## 5. `src/sched.c` (T6)

Cycle scheduler skeleton only. R-10 asks for the skeleton, not the event tier. WCET
annotations and 61499 chains are deferred.

**Execution semantics (M3, 2026-12-09)**: the VM is single-pass — one run executes the
instruction stream until `HALT` or `pc` leaves range (contract-frozen). Cyclicality is
the host's outer loop (scan = one pass per tick; 61499 event = one pass per event, RTC
shape), never VM-internal state. The read/compute/write phase split is a compiler output
convention (reference material), not core behavior. Cross-pass state lives in the host-owned
signal array by construction; register re-initialisation is the program's own `LOAD`
prefix.
**Pass boundary (D32, 2026-12-10)**: the outer loop resets `pc`/`Z`/`halted` at each pass
start; registers and signals persist; `err` latches — a faulted ctx (watchdog timeout
included) runs no further pass, and the only recovery is the host re-loading the image.
The watchdog linkage is closed end-to-end: timeout -> err latch -> host decision.

**Watchdog (D27)**: the scheduler skeleton carries a single-pass timeout — a pass that
exceeds its budget halts with `ODI_BC_ERR_WATCHDOG`. The clock is the shim-injected µs
u32 monotonic tick (D27); timeouts compare with wrap-safe differences. Uptime and
wall-clock never enter the core.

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

## 8. Platform shims (D24)

One shim directory per platform (bare-metal, freertos, linux, win32, macos), each a small
C file supplying the same 4-6 entry points: `plat_init`, clock/tick source, and the
signal-backend hooks. The build selects the shim at compile time; the core sources never
see a platform branch. A new platform = a new shim + build config, never a core edit
(the QP/C lesson).

## 9. What is NOT here

- No protocol drivers (L5).
- No event tier, no WCET (deferred).
- No MCU-specific fork: a port is a build configuration, never a source fork.