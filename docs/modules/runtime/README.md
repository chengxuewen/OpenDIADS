# L3 — Runtime

> Status: not started. The only place that executes L2 bytecode.
>
> Authority split: the byte format belongs to [`contracts/opendiads-bc.md`](../../contracts/opendiads-bc.md)
> (L2); this module owns the **execution** side. The C89 core lives in the separate
> `OpenDIADS-RTE` repo (blocked on S-1: the submodule is wired manually by the maintainer).

## Machine model (contract §4, absorbed)

| Item | Value |
|---|---|
| Registers | 16, `r0`..`r15`, each `i32` |
| Register file | lives in `odi_vm_ctx`; never in file-scope mutable state (T-2) |
| Signals | host-owned in-process array; 8-bit index into it |
| Program counter | instruction index, not byte offset |
| Zero flag `Z` | single flag, written by `CMP` only |
| Halt | `HALT` opcode, or `pc` leaves `[0, code_len/4)` |
| Iteration | `odi_vm_step` executes exactly one instruction; no recursion (GJB 5369) |

Register type is `i32` in Phase 1; `f32`/`f64` need a tagged or banked file and are Phase 2.

## The T-2 invariant (the one rule that shapes everything)

**No file-scope mutable state in the C runtime.** Every byte of VM state lives behind an
`odi_vm_ctx *` that the caller owns. Consequences:

- Multiple VM instances can coexist in one process.
- The Rust side can hold a context without the C side holding a global.
- No hidden init order, no global lock.

Any patch that introduces a file-scope `static` mutable variable is a defect by definition.

## Source layout this module will own (RTE repo, from the RTE Phase-1 task graph)

| File | Task | Content |
|---|---|---|
| `include/opendiads_bc.h` | T3 | transcribed from the contract: opcode enum, layout, version, error codes, `extern "C"` guard |
| `include/types.h` | T4 | minimal fixed-width set + `odi_ts` + `odi_signal` slot; width assertions (whitepaper 4.3) |
| `src/vm.c` | T5 | `switch` dispatch + sectioned helpers + `odi_vm_ctx` |
| `src/sched.c` | T6 | cycle scheduler skeleton |
| `src/hal.c` | T7 | in-process signal array backend |
| `tools/asm.c` | T8 | C89 assembler, host-only (R-4) |

Dispatch is a `switch` with nested `switch` for the `ARI` sub-op — **no function-pointer
arrays** (R-7, GJB). That is why `ARI` folds four operations behind a sub-selector byte
instead of four opcodes.

## Responsibilities

- Load and validate bytecode (reject unknown major version, enforce the five loader rules).
- Execute, manage the register file and signal access, report errors.
- Declare the host-capability table that L5 plugs into.

## Not responsibilities

- No source parsing (L1).
- No built-in business extensions: modbus, hart, zenoh, agent all enter through L5.
- No persistent scheduling (L4/L5).

## Scheduler model (from architecture.md, not yet implemented)

One programming model (all events; a cyclic task is a function block subscribed to a timer
event), two execution tiers:

| Tier | Model | Real-time |
|---|---|---|
| Hard real-time | dedicated thread, PREEMPT_RT | bounded jitter; never the event scheduler |
| Event | priority queue: alarms, state machines, 61499 chains | best effort |

R-10 asks only for a **cycle scheduler skeleton** in Phase 1. The event tier, WCET
annotations, and 61499 chains are explicitly deferred.

## Dependencies

`bc` (the contract), and nothing else.

## Acceptance

```
# RTE repo, strict C89, warnings are errors
gcc -std=c89 -pedantic -Wall -Wextra -Werror -Iinclude -c src/vm.c -o /dev/null
gcc -std=c89 -pedantic -Wall -Wextra -Werror -Iinclude -c src/sched.c -o /dev/null
gcc -std=c89 -pedantic -Wall -Wextra -Werror -Iinclude -c src/hal.c -o /dev/null
# behaviour: both goldens byte-exact
ctest --output-on-failure
# rejection: a tampered version byte -> explicit load error, no execution
```

## Open questions (these block `bc.h` transcription)

1. **`odi_vm_ctx` layout**: register file inline in the struct, or a pointer to a
   caller-provided array? Decided together with the signal-table shape.
2. Single-threaded or thread-pool start (lean: single-threaded, correctness first).
3. Capability table: static declaration, or startup-injected (lean: static).