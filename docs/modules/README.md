# docs/modules — Module Design Docs

> Status: skeleton, deepened. Five layers, one README per layer.
> L2/L3 carry real detail (contract-absorbed). L1/L4/L5 state rulings + gaps.

| Layer | Module | Directory | Status |
|---|---|---|---|
| L2 | Bytecode contract | `bc/` | 3 design docs (rationale, encoding, golden) |
| L1 | Toolchain | `toolchain/` | rulings; per-compiler design open |
| L3 | Runtime | `runtime/` | 3 design docs (rationale, machine-model, source-layout) |
| L4 | Deploy | `deploy/` | two tiers named; L4b shape open |
| L5 | Host extensions | `host/` | boundary rule set; capability table blocks |

Architecture: [`../architecture.md`](../architecture.md).
Bytecode authority: [`../contracts/opendiads-bc.md`](../contracts/opendiads-bc.md).

Naming: L1/L2/L3/L4/L5, per the five-layer split.