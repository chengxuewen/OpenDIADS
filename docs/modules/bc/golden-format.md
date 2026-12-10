# L2 — Golden Frame Format

> Status: design doc. The normative four-file rules are contract §7; this file explains why
> they are shaped that way and how the gate uses them.

## 1. The four files

A golden case is four files sharing a stem (contract §7):

| File | Contents | Role |
|---|---|---|
| `<stem>.asm` | assembler source, human-readable | **the true source** |
| `<stem>.hex` | the bytes, one instruction per line, checked in | the shipped image, and the assembler's expected output |
| `<stem>.in` | initial signal array, one `i32` per line | test input |
| `<stem>.expected` | final signal array, one `i32` per line | test oracle |

The `.hex` file is ASCII hex, one instruction per line, 4 bytes per line, no `0x` prefix:

```
4f 44 01 00 LL LL LL LL <code_sum 4 bytes>   <- header line (LL = code_len, LE; magic/version/reserved per contract §3, v1)
xx xx xx xx                                  <- instruction 0
...
```

The worked example's concrete bytes live in contract section 8, not here (T-1).

## 2. Why check in both `.asm` and `.hex`

This is the point of the format, and it is subtle. Two independent contracts are pinned:

- `.asm -> .hex`: the assembler is correct today.
- `.hex -> .expected`: the VM executes correctly today.

The gate **regenerates `.hex` from `.asm` and diffs**. So:

- An assembler that drifted (a new opcode, a changed byte order) fails the regen diff.
- A checked-in `.hex` that went stale (edited by hand, never regenerated) fails the same diff.

Both failures are the same red. That is why checking in a derived artifact is not
redundant here — it is the only way to test the assembler against something the assembler
did not just emit.

## 3. Why separate `.in` from `.expected`

The signal array is host-owned (contract §4): the image carries no signal table. So a test
case needs to state the signals it starts with (`.in`) and the signals it should end with
(`.expected`). The VM reads `.in`, writes through `SIG`, and the harness compares the final
array against `.expected`.

Signal **read** and signal **write** are two different bugs. The Phase-1 two goldens cover
them separately (R-10):

| Golden | Covers |
|---|---|
| `g001_*` | control flow: `LOAD`, `CMP`, `JZ`, `ARI(SUB)`, `JMP`, `SIG(write)`, `HALT` (the if/while case) |
| `g002_*` | signal read: `SIG dir=0`, the direction `g001_*` deliberately omits |
| `g003_*` | multi-pass (D32): run the same case twice in one harness; assert registers survived the first pass and pc re-entered at 0 (Z/halted reset, err clean) |

## 4. How the gate consumes them (three legs, R-2)

The three legs, in shape only — the full acceptance commands live in
[`rte-phase1/PLAN.md`](../../plans/rte-phase1/PLAN.md) and are the single executable copy:

```bash
# leg 1 -- strict C89 compile of every RTE source (see PLAN for the file list)
# leg 2 -- regenerate .hex from .asm for every golden, diff byte-exact; ctest runs them
# leg 3 -- opcode budget count (spec-side rows + RTE header #defines; see PLAN)
```

Leg 2 is the golden mechanism above. Leg 1 ensures the code that runs the goldens is C89.
Leg 3 keeps the contract inside its ruling; it counts the spec-side rows, and the RTE repo
counts `#define ODI_BC_OP_` in the header — the two views of one budget.

## 5. Failure modes the format catches

| Failure | Caught by |
|---|---|
| assembler emits wrong bytes | `.asm -> .hex` regen diff |
| stale checked-in image | same regen diff |
| VM dispatches an opcode wrong | `.hex -> .expected` mismatch |
| VM bounds-check off by one | a golden whose jump lands at `code_len/4 - 1` |
| `SIG` direction inverted | `g002_*` (read case) |
| byte order swapped on one side | any golden, since the header and operands are LE |
| corrupt image accepted | a negative golden flipping one code byte: the D33 checksum MUST reject at load (red if it runs) |