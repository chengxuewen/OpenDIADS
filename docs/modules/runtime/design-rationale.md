# L3 — Design Rationale

> Status: design rationale. Explains why the runtime is split from the toolchain, and why
> the T-2 invariant holds.

## 1. Why a separate C89 runtime

The toolchain is Rust; the runtime core is C89. Why not one language?

- **C89 is the portable substrate.** The runtime must run on toolchains with no Rust, no
  build system, no OS — microcontrollers. C89 is the floor.
- **The two halves evolve independently.** The contract freezes the bytes; once frozen, the
  Rust emitter and the C89 executor are free to evolve on opposite sides.

This mirrors the reference design's split (Rust toolchain emitting, C runtime executing), but the
reason is our own: the C89 core is the thing that must be portable.

## 2. The T-2 invariant

**No file-scope mutable state in the C runtime.** Every byte of VM state lives behind an
`odi_vm_ctx *` that the caller owns. Why:

- **Multiple VM instances per process.** The signal-table shape and the register file must
  not be global, or two VMs cannot coexist.
- **No hidden init order.** A global would impose an initialization order across
  translation units; the ctx pointer makes it explicit.
- **Thread-safety by construction.** No global means no global lock, no race on init.

Any patch that introduces a file-scope `static` mutable variable is a defect by definition.
The over-arching rule: if a function touches VM state, it takes a ctx.

## 3. Why `switch` dispatch, not function pointers

The VM dispatches with a `switch` on opcode, plus a nested `switch` on the `ARI`
sub-selector. Why:

- **GJB-compliant.** The standard forbids function-pointer arrays; a switch is the portable
  idiom.
- **No relocations at load.** A jump table of addresses would need relocation; a switch
  compiles to a jump table in the compiler's control.
- **Debuggable.** A switch is steppable and settable in a debugger without symbol games.

The cost: adding an opcode means editing the switch. That cost is accepted; v1 is small
(7) and frozen; contract v2 grows the set to ~12-14 (D18/D19) — the switch grows with it.

## 4. Why the runtime owns the capability table

L5 extensions (modbus, hart, zenoh, agent) need to know what the runtime can do without
linking to runtime internals. The runtime publishes a capability table; L5 reads it and
declares what it needs. This keeps L5 free of reverse dependencies on L3 internals (T-2
spirit: one-way dependency).

The table's architecture-level content is now dissolved (2026-12-09): the ctx IS the
capability surface — step, ctx read/write, the signal array (host-owned, D28 between-pass
write discipline), the debug face (R4 four primitives), the error face (R5). What remains
is the concrete C struct/function list, which is T-3/T-5 header design landing with
S-1 — an RTE-repo work item, not an open architecture question.