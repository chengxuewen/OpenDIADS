# L3 — HAL (Hardware Abstraction Layer)

> Status: design docs. The hardware abstraction layer between the compiled program and
> the machine. Split from the runtime by the register-machine / dispatch boundary.

## The two artifact kinds

| Kind | Home | Nature |
|---|---|---|
| Byte format | [`docs/contracts/opendiads-bc.md`](../../contracts/opendiads-bc.md) | Frozen spec (L2). |
| Execution | [`../runtime/`](../runtime/README.md) | Design docs (L3). |
| HAL analysis | this directory | Design docs (L3). How HAL fits the split. |

## Design documents

| File | What it covers |
|---|---|
| [`hal-analysis.md`](hal-analysis.md) | Donor HAL 19 domains vs our contract; what we take, what we defer |

## HAL in our split

HAL is the L3 hardware-abstraction surface. In the donor it is 19 design docs; in our
five-layer split it is part of L3 (runtime), not a separate layer. This directory holds the
donor analysis that informs our L3 design.

## What we take (summary)

- **Signal / StreamChannel / RPC** primitive split, not merged.
- **RT thread no-I/O invariant** — the operating-system twin of our T-2.
- **Scan barrier + atomic publish** — Phase 2 when we have >1 context.
- **Pre-allocated memory pool** — Phase 2.

## What we defer

- 14-type `HalValue` system (Phase 1 is `i32` only).
- Full `amw` middleware, `HalQoS` triple, config barrier.

## Dependencies

`bc` (the contract), and the runtime module.