# L1 — Toolchain

> Status: not started. Source -> L2 bytecode; the producer of diagnostics.
>
> This page states what is **ruled**, what is **missing**, and which decision unlocks each
> gap. It does not invent design: L1 has rulings but no per-compiler design yet.

## What is ruled

| Item | Ruling | Source |
|---|---|---|
| Six IEC 61131-3 compilers + G-code compiler live in this repo under `crates/` as `opendiads-*` | yes | roadmap §6 L1, §7 P1 |
| The DAP debug adapter is part of L1 | yes | architecture.md overview |
| Output is L2 bytecode only; L1 never executes | yes | contracts §1 |
| `project.yaml` single file with an `includes` hook is the project entry point | F-4 | decisions D2 |
| CLI verbs `build` / `run` | yes | roadmap §7 P1 |
| No LSP in Phase 1; Phase 2 adds ST hover/goto/diagnostic only | F-5 | decisions D2 |
| Rust workspace: edition 2024, MSRV 1.85, Apache-2.0, single workspace version | yes | `Cargo.toml` |
| Donor Rust code is not ported in; the algorithms are re-derived | F-2 | decisions D2 |

The six IEC languages named in the donor: ST, IL, LD, FBD, SFC, plus G-code as the CNC
language. (Six IEC compilers include ST/IL/LD/FBD/SFC; G-code is tracked separately.)

## What is missing, and what unlocks it

| Gap | Blocking? | Unlocked by |
|---|---|---|
| Per-compiler internal design (AST, IR, lowering to L2) | no for P0 | starting the compiler crate; nothing upstream blocks it |
| Diagnostic error-code numbering scheme | no | a small ruling before the first compiler emits codes (proposal: 1xxx/2xxx/3xxx by phase) |
| Whether `--emit-ast` exists for debugging | no | P1 UX decision |
| How LD/FBD/SFC graphical models lower to a bytecode meant for straight-line + branch flow | **yes, for those three languages** | an adjudication: graphical-to-IR lowering strategy |
| G-code compiler scope (which G/M codes) | no | P2/P3 with the CNC track (F-3 defers CNC) |

The honest state: **only ST is obviously expressible** in the current 7-opcode contract
(assignment, four arithmetic, compare, if, while). LD/FBD/SFC lowering is an open
architecture question, not a missing detail. Do not paper over it.

## Dependencies

`bc` (reads the contract; emits bytes). L1 does not depend on L3.

## Not responsibilities

- No execution, no profiling.
- No awareness of the target environment's resource limits (L4).
- No knowledge of the runtime's internal context struct (that is L3; L1 only emits bytes).

## Acceptance (when a compiler exists)

```
cargo run -p opendiads-st -- project.yaml -o out.bc
diagnostics: error codes stable; same input -> same output (no timestamp, no RNG ordering)
gate: the emitted .bc must load under the L3 loader's five rules
```

## Open questions

1. Graphical-language (LD/FBD/SFC) lowering to the linear bytecode — the real L1 design problem.
2. Diagnostic code numbering.
3. One crate per language, or one crate with language backends (lean: per language, matches donor).