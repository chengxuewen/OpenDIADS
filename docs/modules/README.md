# docs/modules — Module Design Docs

> Status: skeleton, deepened, donor-analysed. Five layers plus the HAL sub-surface.
> L2/L3 carry real detail (contract-absorbed + source analysis). L1/L4/L5 state rulings +
> gaps + donor analysis.

| Layer | Module | Directory | Status |
|---|---|---|---|
| L2 | Bytecode contract | `bc/` | 4 design docs (rationale, encoding, golden) |
| L1 | Toolchain | `toolchain/` | 2 donor analyses (pipeline, HAL IR) + rulings |
| L3 | Runtime | `runtime/` | 3 design docs + 1 donor analysis (8 domains) |
| L3 | HAL | `hal/` | 1 donor analysis (19 domains) |
| L4 | Deploy | `deploy/` | two tiers named; L4b shape ruled (D6) |
| L5 | Host extensions | `host/` | boundary rule set; capability table ruled (D5) |

Architecture: [`../architecture.md`](../architecture.md).
Bytecode authority: [`../contracts/opendiads-bc.md`](../contracts/opendiads-bc.md).

## Donor analysis coverage

The four donor domains have been read in full and analysed:

| Donor domain | Files / lines | Our analysis |
|---|---|---|
| `compiler/` | 2 / 612 | `toolchain/compiler-pipeline.md`, `toolchain/hal-ir-analysis.md` |
| `runtime/` | 8 / 3,206 | `runtime/runtime-analysis.md` |
| `hal/` | 19 / 5,208 | `hal/hal-analysis.md` |
| `agent/` | 1 / 70 | pending |

Not analysed: `cnc/` (5 / 3,428, deferred with F-3), `studio/` (4 / 679, frozen D119),
`hub/` (1 / 54, deferred), `ld-editor/` (1 / 237, frozen with graphical languages).

Naming: L1/L2/L3/L4/L5, per the five-layer split.