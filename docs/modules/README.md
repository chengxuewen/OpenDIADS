# docs/modules — Module Design Docs

> Status: five-layer split plus donor analysis of all eight donor domains.

| Layer | Module | Directory | Status |
|---|---|---|---|
| L2 | Bytecode contract | `bc/` | 4 design docs (rationale, encoding, golden) |
| L1 | Toolchain | `toolchain/` | 2 donor analyses (pipeline, HAL IR) + rulings |
| L3 | Runtime | `runtime/` | 3 design docs + 1 donor analysis (8 domains) |
| L3 | HAL | `hal/` | 1 donor analysis (19 domains) |
| L4 | Deploy | `deploy/` | ruled (D6/D7/D8) |
| L5 | Host extensions | `host/` | 1 donor analysis (agent + hub) + rulings |

Off the Phase-1 path, donor analysis only:

| Domain | Directory | Why |
|---|---|---|
| CNC | `cnc/` | P3 (F-3); 5 donor docs analysed |
| Studio | `studio/` | frozen (D119); 4 donor docs analysed, `project.yaml` corroborates F-4 |

Architecture: [`../architecture.md`](../architecture.md).
Bytecode authority: [`../contracts/opendiads-bc.md`](../contracts/opendiads-bc.md).

## Donor coverage — complete

All 42 donor module docs (13,511 lines) have been read and analysed:

| Donor domain | Files / lines | Our analysis |
|---|---|---|
| `compiler/` | 2 / 612 | `toolchain/compiler-pipeline.md`, `toolchain/hal-ir-analysis.md` |
| `runtime/` | 8 / 3,206 | `runtime/runtime-analysis.md` |
| `hal/` | 19 / 5,208 | `hal/hal-analysis.md` |
| `agent/` | 1 / 70 | `host/agent-hub-analysis.md` |
| `hub/` | 1 / 54 | `host/agent-hub-analysis.md` |
| `cnc/` | 5 / 3,428 | `cnc/cnc-analysis.md` |
| `studio/` | 4 / 679 | `studio/studio-analysis.md` |
| `ld-editor/` | 1 / 237 | `studio/studio-analysis.md` (LD editor is Studio-side) |

Naming: L1/L2/L3/L4/L5, per the five-layer split.