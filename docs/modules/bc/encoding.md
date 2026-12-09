# L2 — Instruction Encoding, End to End

> Status: design walkthrough. The normative encoding table is contract §6; this document
> explains it and walks one complete example. Where a value is normative, the contract owns
> it — this file does not create a second copy.

## 1. Fixed 4-byte width

Every instruction is exactly 4 bytes. Why fixed, not variable:

- The VM bounds-checks **once** against `code_len`, not per-instruction.
- `pc` is an instruction index, so `pc < code_len / 4` — one comparison, no decode.
- The assembler emits bytes with no length bookkeeping.

The cost: immediates are small (`i16`), and a full 32-bit operand needs two instructions.
For the Phase-1 envelope (assignment, four arithmetic, compare, if, while) `i16` is enough.

## 2. Operand packing

Each opcode fills its 4 bytes differently (contract §6 has the table). The recurring
patterns:

- Register operands are 4-bit fields placed in a byte (so `< 16` is checkable per byte).
- Immediates are `i16`, little-endian, low byte first.
- Jump targets are `u16` instruction indices, little-endian.

The loader enforces five rules (contract §6) — register `< 16`, `SIG` direction in `{0,1}`,
signal index within range, jump target within `[0, code_len/4)`, `code_len % 4 == 0`.

## 3. Why four arithmetic ops share one opcode

`ARI` takes a sub-selector byte: `0=ADD 1=SUB 2=MUL 3=DIV`. Four operations behind one
opcode keeps the contract inside the 8-opcode budget without dropping the ruled
four-arithmetic envelope.

Dispatch is a nested `switch` (outer on opcode, inner on sub-selector). This stays
GJB-compliant: **no function-pointer arrays**. A function-pointer table would be the
obvious C idiom, and it is exactly what the standard forbids here.

`CMP` is likewise implicit-immediate: it compares a register to an `i16` and sets the flag
`Z <- (r[ra] == imm)`. That covers `while i > 0` and `if x == 0`. Register-to-register
compare is deferred; it is not needed for the ruled envelope.

## 4. Worked example — if/while

Structured Text:

```
i := 5;
while i > 0 do
  i := i - 1;
end_while;
S[0] := i;
```

Assembly (target = instruction index):

```
0  LOAD r0, 5            ; counter
1  LOAD r1, 1            ; decrement step
2  CMP  r0, 0            ; Z <- (r0 == 0)
3  JZ   6                ; leave the loop when counter hits zero
4  ARI  r0, r1, SUB      ; r0 <- r0 - 1
5  JMP  2                ; back to the test
6  SIG  1, 0, r0         ; S[0] <- r0   (write)
7  HALT
```

Bytes (4 per line, from contract §8):

```
01 00 05 00
01 01 01 00
04 00 00 00
06 06 00 00
03 00 01 01
05 02 00 00
02 01 00 00
07 00 00 00
```

`code_len` = 32 (`0x20`). Header line: `4f 44 01 00 20 00 00 00 <code_sum 4 bytes>`.

## 5. Trace

| Instruction | `r0` | `Z` | Effect |
|---|---|---|---|
| 0 `LOAD r0,5` | 5 | — | `r0 <- 5` |
| 1 `LOAD r1,1` | 5 | — | `r1 <- 1` |
| 2 `CMP r0,0` | 5 | false | test fails, fall through |
| 3 `JZ 6` | 5 | false | Z clear, fall through |
| 4 `ARI r0,r1,SUB` | 4 | — | `r0 <- 4` |
| 5 `JMP 2` | 4 | — | back to test |
| ... loop ... | → 1 | false | |
| 2 `CMP r0,0` | 0 | true | Z set |
| 3 `JZ 6` | 0 | true | jump to 6 |
| 6 `SIG 1,0,r0` | 0 | — | `S[0] <- 0` |
| 7 `HALT` | — | — | halted |

`.expected` is `0`.

## 6. Opcodes this case covers

`LOAD`, `CMP`, `JZ`, `ARI(SUB)`, `JMP`, `SIG(write)`, `HALT` — six of seven plus the write
direction of `SIG`. Signal **read** (`SIG dir=0`) is the second golden (`g002_*`), required
by R-10, deliberately not folded in here.