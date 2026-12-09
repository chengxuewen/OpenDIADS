# CNC — Source Analysis

> Status: source analysis of `.refinfo/weftik/docs/modules/cnc/` (5 files, 3,428
> lines). Read directly; records the donor CNC subsystem, what OpenDIADS takes, and
> where we differ. Not a translation, not a product claim.

## 1. What the donor CNC subsystem is

The CNC domain covers the motion-control side: G-code compilation, interpolation, motion
planning, and axis-group design. Five design docs, the through-line: **G-code source ->
HAL IR -> motion Signals**, with the runtime executing cycle-by-cycle.

## 2. The five docs

| Doc | Lines | Core |
|---|---|---|
| `axis-group-design.md` | 717 | Axis group: logical grouping of physical axes; plane constraint; coordinated execution |
| `cnc-reference-models.md` | 718 | Cross-comparison of 8 CNC/motion systems (LinuxCNC, GRBL, Klipper, Marlin, ...) |
| `gcode-compiler-design.md` | 805 | G-code -> HalProgram; modal groups; RS274/NGC subset |
| `interpolation-engine-design.md` | 525 | G2/G3 arc + spiral interpolation; chord tolerance; plane mapping |
| `motion-planner-design.md` | 663 | G1 target -> per-cycle position delta; trapezoid velocity; look-ahead |

## 3. The machine model the CNC docs converge on

Reading across the five, the CNC side converges on:

1. **G-code compiles to HalProgram** — the same IR the IEC languages emit. Runtime does
   not perceive the source language.
2. **Motion commands decompose into per-cycle IR sequences** — G0 completes in one cycle,
   G1 becomes a step loop across hundreds of scan cycles.
3. **Arc interpolation happens in the compiler** — G2/G3 arcs become G1 line segments;
   the runtime sees only straight lines.
4. **Axis group = logical grouping + plane constraint** — `group.0` holds `axis.0/1/2`,
   with G17/G18/G19 selecting the active plane.

## 4. Is CNC in our scope?

**No, for the Rust side.** Our Phase-1 contract is a 7-opcode register VM for ST
(assignment, arithmetic, compare, if, while). CNC motion planning is a separate domain that
sits on top of the same bytecode layer, but it needs:

- G-code tokenizer/parser (805-line doc);
- arc interpolation (525-line doc);
- motion planner with look-ahead (663-line doc);
- axis-group model (717-line doc).

This is a P2/P3 concern at the earliest, and F-3 explicitly defers it. The right move is to
**take the framing** (G-code compiles to the same IR) and **not** the implementation, which
needs a CNC track we are not building now.

## 5. What OpenDIADS takes

| Concept | Take it? | Note |
|---|---|---|
| G-code compiles to HalProgram (one IR, multiple sources) | yes | corroborates our L2 as the single hub |
| Motion = per-cycle IR sequence (G0 one-cycle, G1 step-loop) | no (P3) | needs a motion planner we have not scoped |
| Arc interpolation in compiler, not runtime | no (P3) | same |
| Axis-group logical grouping | no (P3) | same |

## 6. Source

`.refinfo/weftik/docs/modules/cnc/` 5 files, 3,428 lines, 2026-07-19. Read-only donor
under `.refinfo/`.