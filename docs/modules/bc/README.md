# L2 — Bytecode Contract

> Status: spec written; implementation not started. This module is the hub of the
> five-layer split.
>
> **Single source of authority**: [`docs/contracts/opendiads-bc.md`](../../contracts/opendiads-bc.md).
> This README summarises; if the two ever disagree, the contract wins and this file is
> corrected (T-1: never two hand-written copies of the authority).

## What it is

The single exchange format between L1 (toolchain) and L3 (runtime). It is the one layer
the donor does not have: donor compilers emit runtime-private structures, while OpenDIADS
pins a frozen bytecode before either side is built.

## What the contract already fixes

| Area | Fixed value | Contract section |
|---|---|---|
| Image header | 12 bytes: magic `0x4F 0x44` ("OD"), version `0x01`, reserved `0x00`, `code_len` u32, `code_sum` u32 | §3 |
| Byte order | All multi-byte integers little-endian; host byte order never consulted | §2 |
| Instruction width | Exactly 4 bytes, always | §6 |
| Opcode budget | 7 of an allowed 8 | §5 |
| Registers | 16 × `i32` (`r0`..`r15`) | §4 |
| Signals | Host-owned in-process array; image carries no signal table; 8-bit index | §4 |
| Checksum | FNV-1a 32-bit over the code segment (offset basis `2166136261`, prime `16777619`) | §3 |
| Halt | `HALT` opcode, or `pc` leaving `[0, code_len/4)` | §4 |

## Opcode summary (authority: contract §5)

Seven opcodes: `LOAD`, `SIG`, `ARI`, `CMP`, `JMP`, `JZ`, `HALT`. Four arithmetic ops
(ADD/SUB/MUL/DIV) share `ARI` via a sub-selector byte — that is how the contract stays
inside the 8-opcode budget without dropping the four-arithmetic envelope. `0x00` and
`0x08`..`0xFF` are invalid and MUST be rejected, not skipped.

Do not re-derive the operand table here; read contract §5. The gate counts opcodes with
`grep -cE '^\| 0x0[0-9A-F] \|' docs/contracts/opendiads-bc.md` and requires `<= 8`.

## Loader obligations (contract §6, normative)

1. `code_len % 4 == 0`.
2. Every register operand `< 16`.
3. Every `SIG` direction byte is `0` or `1`; every signal index `< signal count`.
4. Every `JMP`/`JZ` target `< code_len / 4`.
5. Unknown opcode -> reject.

Rule violations are load errors, not silent no-ops.

## Golden frame format (contract §7)

Four files per case, sharing a stem: `.asm` (true source), `.hex` (checked in, regenerated
and diffed by the gate), `.in` (initial signal array), `.expected` (final signal array).
Checking in both `.asm` and `.hex` is what makes the assembler testable: a drifted
assembler or a stale image both go red.

Phase 1 requires two goldens (R-10): `g001_*` control flow (if/while) and `g002_*` signal
read + write.

## Responsibilities

- Own the file header, section layout, and version rules.
- Provide the minimal reader/writer (validation only, no execution).
- Maintain a reproducible round-trip example.

## Not responsibilities

- No execution semantics (L3).
- No optimization or profile data (L1 internals).
- No compatibility beyond the declared minor version: version 1 or reject.

## Dependencies

None. This module must not depend on any other crate in the repo.

## Acceptance

```
cargo test -p bc
round-trip: example -> read -> write -> bytes identical
```

## Open questions

1. Section table as fixed offsets or as a variable-length list. (Phase 1 has a single code
   section, so this does not block; it decides the shape of version 2.)
2. Constant-pool de-duplication: deferred to v2 (lean).

## Deferred by ruling (do not build yet)

No signal table, channel table, or function table in the image (host-owned, Phase 2). No
floating-point registers, arrays, timers, or edge detection. No cross-endian execution
proof in Phase 1 (R-5).