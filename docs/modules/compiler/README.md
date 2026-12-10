# Compiler — L1 Toolchain

> Status: reference ported. Source -> L2 bytecode; the producer of diagnostics.

## Documents

| File | Source | What it covers |
|---|---|---|
| [`compiler-pipeline-design.md`](compiler-pipeline-design.md) | reference `compiler/compiler-pipeline-design.md` | Six languages, two lowering paths (direct vs via IL) |
| [`hal-ir-design.md`](hal-ir-design.md) | reference `compiler/hal-ir-design.md` | HAL IR: machine model, FlatBuffers schema, execution model |

Both files are full translations of the reference design docs (brand normalised to OpenDIADS),
not summaries.

## Our rulings

| Item | Ruling | Decision |
|---|---|---|
| Five IEC 61131-3 compilers + G-code (six frontends) under `crates/` | yes | roadmap §6 |
| Output is L2 bytecode only; L1 never executes | yes | contracts §1 |
| `project.yaml` single file + `includes` | F-4 | D2 |
| v1 schema = five fields (name/version/opendiads_version/target.runtime/paths), no platform dimension | D31 | D31 |
| No LSP in Phase 1 | F-5 | D2 |
| Phase 1 ships ST only; LD/FBD/SFC deferred | D9, corrected by D15 | D9, D15 |
| Error codes phase-segmented (1xxx/2xxx/3xxx) | D10 | D10 |
| No `--emit-ast` in Phase 1 | D11 | D11 |
| One crate per language | D12 | D12 |

## The load-bearing insight (reference `compiler-pipeline-design.md`)

The reference corpus already implements graphical lowering: `LD/FBD/SFC -> IL text -> il-compiler ->
HalProgram`. IL is the lineariser. The open question D15 left ("does the contract grow to
accept the IL subset, or ship ST-only") is settled by D20: the IL subset (S/R, JMPC,
accompanying mnemonics) rides **contract v3** — the graphical-language carrier version.
IL stays an internal IR, never user-facing (IEC 61131-3 Ed.4 removed IL from the standard).

## Dependencies

`bc` (reads the contract; emits bytes).