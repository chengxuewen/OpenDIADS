# L2 — Bytecode Contract

> Ruling sync (D227-D251): D229 confirms this file's contract links as the sole normative chain
> (v1 frozen v1-only, early v1 unsupported prototype reference under D231; v2 sole mainline);
> D230/D251 link implementation slices and traceability rows to contract sections; D228 license
> attribution and D242 untrusted-input boundaries apply to bytecode/compiler inputs; D244 keeps
> the runtime core standards-neutral while L1 compilers carry language subsets. v2 body
> consolidation and implementation remain owed.

> Status: v1 spec written and frozen (D201); v2 normative direction in the v2 contract; v2
> implementation not started. The hub of the five-layer split.

## The two artifact kinds

| Kind | Home | Nature |
|---|---|---|
| **Normative v1 spec** (the bytes) | [`docs/contracts/opendiads-bc.md`](../../contracts/opendiads-bc.md) | Frozen as v1-only (D201). Single source of authority for version 1; gate greps here. |
| **Normative v2 contract** | [`docs/contracts/opendiads-bc-v2.md`](../../contracts/opendiads-bc-v2.md) | Sole v2 normative home (D201): ruling index D157-D226 + direction bodies D202-D226; earlier direction-body consolidation owed. |
| **Design docs** (the why) | this directory | Informative (v1 encoding/golden walkthroughs below); never a second copy of normative values. |

If a design doc and the contract disagree, the contract wins (T-1: never two hand-written
copies). v2 rules are never appended to the frozen v1 contract.

## Design documents

| File | What it covers |
|---|---|
| [`design-rationale.md`](design-rationale.md) | Why a bytecode contract exists at all; the two-repository split; the hub position |
| [`encoding.md`](encoding.md) | The instruction encoding, end to end, with the worked if/while walkthrough |
| [`golden-format.md`](golden-format.md) | The four-file golden case and why it makes the assembler testable |

## What the contract fixes

The contract owns every normative value: image header, opcode table, register file,
signal reference (contract sections 3-6). No second copy is restated here (T-1).

## Responsibilities

- Own the file header, section layout, and version rules (in the contract).
- Provide the minimal reader/writer (validation only, no execution).
- Maintain a reproducible round-trip example.

## Not responsibilities

- No execution semantics (L3).
- No optimization or profile data (L1 internals).
- Compatibility is versioned: v1 is frozen and served as v1-only; v2 is specified by the separate v2 contract; unsupported versions are rejected with explicit errors (D201).

## Dependencies

None. This module must not depend on any other crate in the repo.