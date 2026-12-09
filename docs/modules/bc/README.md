# L2 — Bytecode Contract

> Status: spec written; implementation not started. The hub of the five-layer split.

## The two artifact kinds

| Kind | Home | Nature |
|---|---|---|
| **Normative spec** (the bytes) | [`docs/contracts/opendiads-bc.md`](../../contracts/opendiads-bc.md) | Frozen. Single source of authority. Gate greps here. |
| **Design docs** (the why) | this directory | Informative. Explains and justifies; never restates normative values as a second copy. |

If the two ever disagree, the contract wins (T-1: never two hand-written copies).

## Design documents

| File | What it covers |
|---|---|
| [`design-rationale.md`](design-rationale.md) | Why a bytecode contract exists at all; the two-repository split; the hub position |
| [`encoding.md`](encoding.md) | The instruction encoding, end to end, with the worked if/while walkthrough |
| [`golden-format.md`](golden-format.md) | The four-file golden case and why it makes the assembler testable |

## What the contract fixes (summary)

12-byte image header (magic `OD`, version `0x01`, `code_len` u32, `code_sum` u32); little-endian;
4-byte fixed instructions; 7 of an 8-opcode budget; 16 × `i32` registers; host-owned signal array
with 8-bit index. Full tables live in the contract.

## Responsibilities

- Own the file header, section layout, and version rules (in the contract).
- Provide the minimal reader/writer (validation only, no execution).
- Maintain a reproducible round-trip example.

## Not responsibilities

- No execution semantics (L3).
- No optimization or profile data (L1 internals).
- No compatibility beyond version 1: version 1 or reject.

## Dependencies

None. This module must not depend on any other crate in the repo.