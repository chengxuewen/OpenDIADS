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
are wrap-safe differences, a single-pass watchdog halts with an error code; uptime
(u64) and wall-clock are host-side only.

## 2. `odi_vm_ctx` structure

The context holds:

| Field | Purpose |
|---|---|
| `reg[16]` | the register file |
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