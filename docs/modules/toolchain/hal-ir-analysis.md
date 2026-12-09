# HAL IR — Source Analysis

> Status: source analysis of `.refinfo/weftik/docs/modules/compiler/hal-ir-design.md`
> (480 lines). Read directly; records what the donor's IR is, how it compares to our
> bytecode contract, and what we take. Not a translation, not a product claim.

## 1. What HAL IR is (the donor's framing)

> "HAL IR is the compiler's **product delivery format**, not the compiler's internal
> representation."

It is one standard binary program description that:
- any IEC 61131-3 front end can emit (so the front ends are replaceable), and
- the runtime needs to understand exactly one format (so the back end is replaceable).

It deliberately does not target generality: it expresses only what the runtime can execute
— signal I/O, arithmetic/logic, conditional/loop control. No GC, no exceptions, no dynamic
types, no closures.

## 2. The three parts of a program

| Part | Content |
|---|---|
| Signal bindings | program variable -> HAL Signal (`hal_signal_name`, `direction`, `hal_type`) |
| StreamChannel bindings | program variable -> named channel (logs, alarms, supervisor data) |
| Instruction stream | linear register-machine code: 16 regs, named variables, IP, **no stack** in Phase 1 |

"Binding is the contract": the runtime registers signal reads/writes from the binding table
on load. The variable name is the IR-internal register alias.

## 3. Machine model — and how it matches ours

| Aspect | donor HAL IR | OpenDIADS `opendiads-bc.md` | Same? |
|---|---|---|---|
| Registers | 16 general (`r0`-`r15`) | 16, `i32` (`r0`-`r15`) | **yes** |
| Compare / branch | compares set `flags_zero`; `JumpIf`/`JumpIfNot` read it | `CMP` sets `Z`; `JZ` reads `Z` | **yes** |
| Stack | none in Phase 1 | none | **yes** |
| Program counter | `ip` | `pc` (instruction index) | yes (naming only) |
| Opcode count | 34 | 7 | different scale |
| Encoding | FlatBuffers, variable-length operands | fixed 4 bytes | **different** |
| Constant table | `constants[]`, instructions reference by index | `LOAD` carries an `i16` immediate | **different** |
| Types | declared per signal (`hal_type`), not runtime-checked | everything `i32` in Phase 1 | different scale |
| Extra ops | timers, counters, bistables, edges, arrays, channels | none | donor is further ahead |

**The important conclusion**: the *machine model* is not two designs — it is the same
design at two stages. Both chose a 16-register machine where a compare sets a flag and a
branch reads it. The donor is the grown-up version; ours is the seed.

## 4. The donor's Phase-1 scope (directly relevant to us)

Supported: simple ST — declarations, assignment, arithmetic, compare, `if`/`else`, `while`;
scalar types; signal read/write; linear execution within one scan.

Explicitly deferred to Phase 2+:

| Feature | Why deferred |
|---|---|
| Function calls (FUN/FB) | needs stack frame, args, return address — big VM complexity |
| Timers/counters (TON/TOF/CTU/CTD) | needs persistent state + time-source injection |
| Structs/arrays | needs field offsets + bounds-checked indexing |
| Multi-task scheduling | needs concurrent programs + preemption + scan barrier |
| Strings (operators) | String exists for I/O binding only |
| StreamChannel instructions | channel infra (UDS/Zenoh) lands Phase 2 |
| Exceptions | needs error-boundary semantics |

This deferral list is almost exactly our R-10 boundary. It is independent corroboration
that "assignment + four arithmetic + compare + if/while, no functions, no timers" is the
right Phase-1 line.

## 5. The donor's design-decision record (worth reading)

| Decision | The donor's reason |
|---|---|
| Register VM, not stack VM | fewer instructions (`Add r0,r1,r2` vs push/push/add/pop); lower interpret cost; closer to LLVM IR |
| 16 registers | simple ST programs need no more; spill to `constants[]` temporaries under pressure |
| Types declared by binding, not runtime-checked | the compiler already proved types; runtime re-checking is waste + RT overhead |
| Separate constant table, referenced by index | avoids repeating literals in the stream; FlatBuffers `[Constant]` supports it naturally |
| Compare sets flag, jump reads flag | classic two-stage; matches a real CPU, easy for a backend to map |
| FlatBuffers binary format | zero-copy load; schema is documentation; `flatc` generates parsers for 15 languages |

## 6. Where our contract diverges, and whether it matters

Three real divergences:

1. **Encoding**: donor uses FlatBuffers (zero-copy, self-describing, 15-language codegen).
   We use a fixed 4-byte encoding with a 12-byte header. Tradeoff: our format is simpler and
   trivially hand-writable in C89 with no `flatc`; the donor's is richer and zero-copy.
   For a C89 runtime that must compile with no build system, fixed 4-byte wins — FlatBuffers
   needs a generated accessor layer. Our choice is defensible, not a mistake.
2. **Constant table vs immediate**: donor separates constants so one literal is stored once.
   We put an `i16` in `LOAD`. For a 7-opcode, if/while-only Phase 1 this is sufficient; the
   constant table becomes worthwhile when literals repeat (loops) — a Phase-2 consideration.
3. **Type system**: donor carries 11 scalar types per signal. We carry `i32` only. That is
   the same "Phase-1 minimalism" the donor itself applied (it too deferred strings, structs,
   arrays); it just started with the full scalar set instead of one width.

**None of these three divergences says our contract is wrong.** Two are "simpler seed"; one
(types) is the same minimalism moved one step further.

## 7. What OpenDIADS takes

| Concept | Take it? | Note |
|---|---|---|
| "IR is a product delivery format, not internal representation" | **yes** | adopt the framing for L1/L2 boundary |
| Register machine + flag-on-compare + branch-on-flag | already have it | corroborates our contract |
| Front-end / back-end replaceability via a frozen format | yes | same reason our contract exists |
| Deferred list (functions/timers/arrays/multi-task) as the Phase-1 line | yes | matches R-10 independently |
| FlatBuffers as the IR format | **no** | needs a generated accessor layer; our fixed 4-byte encoding is C89-friendly |
| Constant table | not yet | worthwhile when literals repeat; Phase 2 |
| 11 scalar types per signal | not yet | `i32`-only in Phase 1; widen later |

## 8. The one question this raises for us

The donor splits "simple ST" from "everything else" at exactly the same line we did — which
means our contract is the donor's Phase-1 subset in its own encoding. The open question is
therefore not "is our model right" (the donor says yes) but **"when does the contract grow a
constant table and a second type width"**. Recorded, not decided here.

## 9. Source

`.refinfo/weftik/docs/modules/compiler/hal-ir-design.md`, 2026-07-16. Depends on donor
D10 (primitives), D12 (typology), D19 (FlatBuffers), D22 (compiler strategy), D24 (runtime
FlatBuffers). Read-only donor under `.refinfo/`.