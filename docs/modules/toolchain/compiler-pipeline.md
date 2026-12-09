# Compiler Pipeline — Source Analysis

> Status: source analysis of `.refinfo/weftik/docs/modules/compiler/compiler-pipeline-design.md`
> (132 lines). Read directly; this records what the donor does, what OpenDIADS takes, and
> where we differ. Not a translation, not a product claim.

## 1. What the donor has

Six source languages, two lowering paths:

```
ST     -> hal-binding-gen -> HalProgram   (direct)
G-code -> gcode-compiler  -> HalProgram   (direct)
LD     -> ld-compiler  -> IL text -> il-compiler -> HalProgram
FBD    -> fbd-compiler -> IL text -> il-compiler -> HalProgram
SFC    -> sfc-compiler -> IL text -> il-compiler -> HalProgram
```

**The load-bearing insight**: the graphical languages (LD / FBD / SFC) are linearised
through **IL** (Instruction List) before reaching the bytecode. IL is the intermediate that
turns a graph (contacts, coils, function-block wiring, steps/transitions) into a linear
instruction sequence.

## 2. Why the split exists (the donor's own reasoning)

| Language | Input form | Path | Reason |
|---|---|---|---|
| ST | text -> AST (`if`/`while`/`for`/`case`/function) | direct | AST maps straight onto Jump/Call/Ret |
| G-code | text -> AST (G/M commands) | direct | not an IEC language, no IL equivalent |
| LD | graph (contacts / coils / parallel / series) | via IL | a graph must be linearised |
| FBD | graph (function blocks / signal lines) | via IL | block wiring must be linearised |
| SFC | graph (steps / transitions / actions) | via IL | a state machine must be linearised |

IL is the IEC 61131-3 "assembly language", used here as the lineariser for graph languages.

## 3. The LD -> IL mapping (concrete, from the donor doc)

| LD element | IL output |
|---|---|
| NO contact (first) | `LD var` |
| NC contact (first) | `LDN var` |
| NO contact (subsequent) | `AND var` |
| NC contact (subsequent) | `ANDN var` |
| OUT coil | `ST var` |
| SET coil | `S var` |
| RESET coil | `R var` |

This is the whole trick: a ladder rung becomes a sequence of `LD/AND/ST`, and that sequence
is already straight-line code with one accumulator. It needs no new opcode beyond what a
register machine has.

## 4. What the donor admits is missing

| Area | State |
|---|---|
| LD parallel branches (OR / ORN), multi-output, edge contacts | planned Phase 1 fix |
| IL instruction set | 23 of 35+ mnemonics |
| SFC | sequential steps only; no parallel / alternative branches |
| FBD | function blocks + signal lines; no full FB library |

## 5. IEC 61131-3:2025 note (important)

The donor records that IEC 61131-3 **Edition 4 (2025) removed IL from the standard**. Only
ST / LD / FBD / SFC remain standard languages. The donor still uses IL **as an internal
IR**, never exposed to users.

For OpenDIADS this matters: if we adopt IL as a lowering layer, it is our internal
representation, not a language we must call standard. That avoids a compliance claim we
cannot make.

## 6. What OpenDIADS takes

| Concept | Take it? | Why |
|---|---|---|
| Graphical languages lower through IL to the bytecode | **yes** — this is the answer to L1-1 | the donor has already paid for this design |
| IL as internal IR only, never user-facing | yes | sidesteps the Ed.4 removal |
| ST and G-code compile direct | yes | they are already linear |
| One crate per language | yes | matches D12 |

## 7. What we must decide (this doc does not decide it)

The donor proves the *shape* "graphical -> IL -> bytecode". It does **not** prove our
7-opcode contract can accept IL. IL mnemonics like `S`/`R` (set/reset coil) and `JMPC`
need set/reset and conditional-jump semantics. Our contract has `JZ` but no `S`/`R`.

So the next item is a real adjudication: **does the Phase-1 contract grow to accept the IL
subset, or does Phase-1 ship ST-only and IL waits for a contract bump?** That is recorded as
a finding, not silently resolved here.

## 8. Source

`.refinfo/weftik/docs/modules/compiler/compiler-pipeline-design.md` — D108 (compiler
pipeline architecture), 2026-07-31. Read-only donor under `.refinfo/`.