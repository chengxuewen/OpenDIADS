# L3 — Runtime

> Status: design docs. The runtime executes L2 bytecode; the C89 core lives in the separate
> `OpenDIADS-RTE` repo (blocked on S-1: submodule wired manually).

## The two artifact kinds

| Kind | Home | Nature |
|---|---|---|
| Byte format | [`docs/contracts/opendiads-bc.md`](../../contracts/opendiads-bc.md) | Frozen spec (L2). |
| Execution | this directory | Design docs (L3). Explains the machine model and execution. |

## Design documents

| File | What it covers |
|---|---|
| [`design-rationale.md`](design-rationale.md) | Why the runtime is split from the toolchain; the T-2 invariant |
| [`machine-model.md`](machine-model.md) | Registers, `odi_vm_ctx`, address space, `odi_vm_step` |
| [`source-layout.md`](source-layout.md) | The T3–T8 files the RTE repo will own |
| [`runtime-analysis.md`](runtime-analysis.md) | Donor runtime's 8 domains vs our contract; what we take |

## Machine model (summary)

| Item | Value |
|---|---|
| Registers | 16, `r0`..`r15`, each `i32` |
| Register file | lives in `odi_vm_ctx`, never in file-scope mutable state |
| Signals | host-owned in-process array; 8-bit index |
| Program counter | instruction index, not byte offset |
| Iteration | `odi_vm_step` executes one instruction; no recursion |
| Startup | single-threaded first (D3); thread pool deferred to L4/L5 |

## Responsibilities

- Load and validate bytecode (reject unknown major version, enforce the five loader rules).
- Execute, manage the register file and signals, report errors.
- Declare the host-capability table that L5 plugs into.

## Not responsibilities

- No source parsing (L1).
- No built-in business extensions (L5).
- No persistent scheduling (L4/L5).

## Dependencies

`bc` (the contract), and nothing else.

## Rulings (open questions resolved)

| Question | Ruling | Decision |
|---|---|---|
| Startup thread model | Single-threaded first; thread pool deferred | D3 |
| `odi_vm_ctx` register layout | Inline in the struct (one malloc) | D4 |
| Capability table | Static declaration | D5 |