# The v1 ST subset — grammar and canonical lowering

> Status: normative for `opendiads-st` (D54 P1-4/P1-5).
> Authority chain: the bytecode contract (`docs/contracts/opendiads-bc.md`) defines what the
> VM executes; this page defines which ST source maps to which instruction sequence. Where
> they disagree, the contract wins.
>
> Ruling sync (D227-D257): D229 makes versioned contracts the sole normative text; this is the normative v1 ST subset. D242 treats compiler/CLI inputs as untrusted (bounds/resource limits, checked conversions, fuzz/negative tests owed). D231 keeps v1 as an unsupported prototype reference with v2 the sole mainline; D244 places IEC 61131-3/PLCopen profiles at L1 (standards-neutral runtime core), with explicit subset/interop tests owed.


## 0. Scope, and two honest disclosures

The contract's scope line (R-1) says "assignment / four arithmetic / comparison / if /
while". Two facts shaped this page and belong at the top, not in a footnote:

**Disclosure 1 — v1 has equality comparison only.** `CMP` sets only the zero flag, so it
expresses `=` and `<>`, not `>`/`<`/`>=`/`<=`. The contract's worked example used to write
`while i > 0`; it now writes `while i <> 0` because the assembly never implemented
ordering. Ordered comparison arrives with v2's typed-op segment (D18/D19).

**Disclosure 2 — the golden corpus is hand-authored, not rule-generated.** The three
`.asm` files were written by hand (g001 from the contract's §8, g002/g003 during the P0
build). They do **not** share one lowering shape: g001 and g003 hoist constants at the
program top, while g002 hoists at first use. No single rule reproduces all three, and no
attempt is made to pretend otherwise.

This is why the "same bytes" acceptance is scoped to **g001 alone** (§4): it is the only
fixture with textual authority (it is the contract's own example), so matching it is
implementing the contract, not fitting a sample. g002 and g003 are semantic tests
(`crates/opendiads-rte/tests/goldens.rs` already asserts their behaviour: signal I/O, the
D32 pass boundary, register persistence).

## 1. Grammar (the accepted subset)

```text
program      = { statement } EOF
statement    = assignment | if_stmt | while_stmt | empty_stmt
empty_stmt   = ";"
assignment   = designator ":=" expression ";"
designator   = ident | "S" "[" INT "]"
if_stmt      = "if" expression "then" { statement }
               [ "else" { statement } ] "end_if" ";"
while_stmt   = "while" expression "do" { statement } "end_while" ";"

expression   = rel_expr
rel_expr     = arith_expr [ ( "=" | "<>" ) arith_expr ]
arith_expr   = term { ( "+" | "-" ) term }
term         = factor { ( "*" | "/" ) factor }
factor       = INT | designator | "(" expression ")"

ident        = ALPHA { ALPHA | DIGIT | "_" }
INT          = [ "-" ] DIGIT { DIGIT }
```

Deliberately absent: `for`, `case`, `repeat`, functions, arrays beyond `S[i]`, boolean
operators, real literals, strings, timers. Each needs an opcode v1 does not have; adding
one here would describe a language the VM cannot run.

Comments: `(* ... *)` and `// ...`, stripped by the lexer, not tokens.

## 2. Types

One type: `i32`, two's-complement wrap (D26). An `INT` used as a `CMP`/`LOAD` immediate
must fit `i16` (`-32768..32767`); wider is a compile error, never a silent truncation.
Signal indices fit 8 bits (`0..255`, contract 4).

## 3. Canonical lowering

### 3.1 Register assignment

- **User variables take the lowest registers from `r0` upward**, in order of first
  appearance in the source.
- **Hoisted constants take the next free registers above the variables**, in order of
  first use.
- There is no reserved accumulator register. An expression evaluates **into the
  destination's own register** where the shape allows (see 3.4); a sub-expression that
  needs a second register borrows the next free one temporarily.

With one variable and one constant, this yields `i -> r0` and `1 -> r1`, which is g001.

### 3.2 Constant hoisting

A literal that an `ARI` needs as a register operand is hoisted **once, at the program
top**, in order of first use, before any statement executes. `LOAD`/`CMP` take immediates
directly, so a literal used only there is never hoisted.

`HALT` is appended after the last statement.

> Note: g002 in the corpus hoists at first use instead. That file predates this page and is
> a hand-authored semantic fixture; it is not a counter-example to the rule, because g002
> is not scored against bytes (see §0 disclosure 2).

### 3.3 Statement shapes

| Source | Canonical lowering |
|---|---|
| `x := lit` (x a variable) | `LOAD rx, lit` |
| `S[i] := lit` | `LOAD r0, lit` ; `SIG 1, i, r0` |
| `S[i] := x` | `SIG 1, i, rx` |
| `x := S[i]` | `SIG 0, i, rx` |
| `x := x <op> lit` | `ARI rx, rk, <op>` where `rk` is the hoisted constant |
| `x := y <op> lit` | move `y` into `rx` first, then `ARI rx, rk, <op>` |

`SIG` needs a register, so a signal assignment whose value is a literal uses `r0` as the
scratch. That is the one place a register is used for a value with no lasting home.

### 3.4 Comparison and branch shapes

`CMP` takes an immediate. The canonical forms:

| Condition | Lowering |
|---|---|
| `x = lit` | `CMP rx, lit` -- Z set when equal |
| `x <> lit` | `CMP rx, lit` -- Z clear when different |

`JZ` is the only conditional jump, so the two conditions are distinguished by **where the
branch target points**, never by inventing a `JNZ`:

| Statement | Canonical lowering |
|---|---|
| `while x <> lit do A end_while;` | `L_test:` `CMP rx, lit` `JZ L_after` `A` `JMP L_test` `L_after:` |
| `while x = lit do A end_while;` | `L_test:` `CMP rx, lit` `JZ L_body` `JMP L_after` `L_body:` `A` `JMP L_test` `L_after:` |
| `if x <> lit then A end_if;` | `CMP rx, lit` `JZ L_after` `A` `L_after:` |
| `if x = lit then A end_if;` | `CMP rx, lit` `JZ L_after2` `A` `JMP L_after2` `L_after2:` |
| `if C then A else B end_if;` | `<C>` `JZ L_else` `A` `JMP L_after` `L_else:` `B` `L_after:` |

The `if x = lit` form costs an extra `JMP` because entering the body needs `JZ` to fall
through rather than jump. That extra jump is **canonical, not an optimisation gap**: two
compilers must agree on the shape or the byte comparison is meaningless.

### 3.5 g001, derived rule by rule

Source: `i := 5; while i <> 0 do i := i - 1; end_while; S[0] := i;`

The hoisting rule (§3.2 plus the timing note below) emits:

```text
0  LOAD r0, 5        i := 5 (first statement's own initialisation)
1  LOAD r1, 1        hoisted constant 1, right after it (see the timing note)
2  L_test: CMP r0, 0 while i <> 0
3  JZ 6              L_after
4  ARI r0, r1, SUB   i := i - 1
5  JMP 2             back to L_test
6  SIG 1, 0, r0      S[0] := i
7  HALT              appended
```

**Hoist timing (precise, and the one rule g001 forces).** A constant is hoisted
immediately after the first statement's lowering and before any other statement — not
before the first statement. g001 puts `LOAD r0, 5` first and `LOAD r1, 1` second, so a
rule that emitted the hoist block ahead of everything would produce two swapped
instructions and fail the byte comparison. This timing is stated here as the rule, not as
a special case, because it is deterministic and reproduces the authoritative fixture.

Register aside: `i` sits in `r0` because it is the first variable (§3.1), and the constant
takes the next free register. `S[0] := i` reuses `r0`, so the write needs no move.

## 4. The P1-5 acceptance

`opendiads-st` must compile the §3.5 source to exactly the checked-in
`tests/golden/g001_if_while.hex` code segment — 8 instructions, 32 bytes.

g002 and g003 are **not** byte targets. Their acceptance is behavioural and already exists
in `crates/opendiads-rte/tests/goldens.rs` (signal read/write, the D32 boundary, register
persistence). A compiler that reproduces g001's bytes and g002/g003's **observable
behaviour** has satisfied P1-5.

## 5. Diagnostics (P1-4 acceptance)

Every rejection carries `line:column` and a reason.

| Condition | Message shape |
|---|---|
| unknown character | `line:col: unexpected character 'X'` |
| missing `;` | `line:col: expected ';' after statement` |
| unmatched `end_if`/`end_while` | `line:col: 'end_if' without a matching 'if'` |
| ordering comparison | `line:col: v1 compares only for equality; '>' needs v2` |
| literal wider than `i16` | `line:col: literal 40000 does not fit i16` |
| signal index > 255 | `line:col: signal index 300 is outside 0..255` |
| register exhaustion | `line:col: too many variables (16 registers available)` |
| assignment target invalid | `line:col: cannot assign to a literal` |
| register-to-register comparison | `line:col: v1 compares only against a literal` |

A valid file yields an AST and zero diagnostics; a malformed one yields at least one
diagnostic and no AST. Both are tests.