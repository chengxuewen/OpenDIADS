# CNC — P3 (deferred)

> Ruling sync (D227-D251): D243 scopes these five pages as non-normative donor reference;
> D231 keeps v1 as prototype reference and v2 sole mainline; D244 places G-code/CNC standards
> profiles at L1/L5 with explicit subset/interop tests and no conformance claim; D246/D247/D251
> apply NFR/verification/slice rules; concrete CNC P3 specs remain deferred/owed.

> Status: reference ported, deferred to P3 (F-3). The CNC motion-control subsystem.

## Ported reference docs (5)

All five are reference-design material: they describe the reference project's CNC
subsystem (D-ids inside are reference decision ids, not local ledger entries). This
repo's G-code is one of the L1 compilers emitting L2 contract bytecode (D24/M1) — the
CNC subsystem itself is deferred (F-3, P3).

| File | Lines | What it covers |
|---|---|---|
| [`axis-group-design.md`](axis-group-design.md) | 717 | Axis group, plane constraint, coordinated execution |
| [`cnc-reference-models.md`](cnc-reference-models.md) | 718 | Cross-comparison of 8 CNC/motion systems |
| [`gcode-compiler-design.md`](gcode-compiler-design.md) | 805 | G-code -> HalProgram, modal groups, RS274/NGC |
| [`interpolation-engine-design.md`](interpolation-engine-design.md) | 525 | G2/G3 arc + spiral, chord tolerance |
| [`motion-planner-design.md`](motion-planner-design.md) | 663 | Per-cycle delta, trapezoid velocity, look-ahead |

All five are full translations (brand normalised to OpenDIADS).

## Why deferred

Our Phase-1 contract is a 7-opcode register VM for ST. CNC motion planning is a separate
domain on top of the same bytecode layer, but it needs a G-code compiler, arc interpolation,
a look-ahead motion planner, and an axis-group model — none in Phase-1 scope.

## What we take

One framing only: **G-code compiles to the same HalProgram as the IEC languages** — one IR,
multiple sources. That corroborates our L2-as-single-hub design.

## Dependencies

`bc` (the contract). No other module depends on CNC in Phase 1.