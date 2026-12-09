# CNC — Deferred (P3)

> Status: deferred. The CNC motion-control subsystem is a P3 concern (F-3). This directory
> holds the donor analysis only; no CNC implementation is scoped.

## Design documents

| File | What it covers |
|---|---|
| [`cnc-analysis.md`](cnc-analysis.md) | Donor CNC 5 domains (G-code compiler, interpolation, motion planner, axis group) |

## Why deferred

Our Phase-1 contract is a 7-opcode register VM for ST. CNC motion planning is a separate
domain on top of the same bytecode layer, but it needs a G-code compiler, arc
interpolation, a look-ahead motion planner, and an axis-group model — none of which is in
the Phase-1 scope.

## What we take

One framing only: **G-code compiles to the same HalProgram as the IEC languages** — one IR,
multiple sources. That corroborates our L2-as-single-hub design.

## Dependencies

`bc` (the contract). No other module depends on CNC in Phase 1.