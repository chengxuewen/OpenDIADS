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

## 2. `include/opendiads_bc.h` (T3)

The one header every side includes. Contents:

- Opcode enum (`ODI_BC_OP_*`), matching contract §5.
- Image layout constants (12-byte header fields).
- Version constant (`ODI_BC_VERSION`).
- Error codes (load errors).
- `extern "C"` guard so C++ hosts can include it.

Transcribed from the contract, not invented. Once it lands, the contract becomes a pointer
and the header becomes the authority (T-3).

## 3. `include/types.h` (T4)

Minimal fixed-width types plus the two runtime structs:

- Fixed-width set with compile-time width assertions
  (`typedef char assert_x[(cond)?1:-1];`, whitepaper 4.3).
- `odi_ts` — the timestamp type.
- `odi_signal` — the signal slot.

No `stdint.h` (C89 baseline). The widths are asserted, not assumed.

## 4. `src/vm.c` (T5)

The executor. Contains:

- `odi_vm_ctx` and the step function.
- The `switch` dispatch (nested for `ARI`).
- Sectioned helper functions (one per opcode group).
- Load and validate.

No file-scope mutable state (T-2). Every function takes a ctx.

## 5. `src/sched.c` (T6)

Cycle scheduler skeleton only. R-10 asks for the skeleton, not the event tier. WCET
annotations and 61499 chains are deferred.

## 6. `src/hal.c` (T7)

In-process signal array backend. Backs `SIG` reads and writes against the host array. No
external protocol (that is L5).

## 7. `tools/asm.c` (T8)

C89 assembler, host-only (R-4). Emits the `.hex` from `.asm`. No Python, no Rust. The gate
regenerates `.hex` from this and diffs.

## 8. What is NOT here

- No protocol drivers (L5).
- No event tier, no WCET (deferred).
- No MCU-specific fork: a port is a build configuration, never a source fork.