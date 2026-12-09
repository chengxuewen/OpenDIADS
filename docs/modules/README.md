# docs/modules — Module Design Docs

> Mirrors the donor `docs/modules/` tree one-to-one. Every file under each donor domain has a
> full English translation here (brand normalised to OpenDIADS), plus our own `README.md`
> carrying the rulings for that layer. See each directory's `README.md` for the rulings.

## Coverage: 41 / 41 donor files ported

| Donor domain | Files | Our directory | Layer |
|---|---|---|---|
| `agent/` | 1 | [`agent/`](agent/) | L5 |
| `cnc/` | 5 | [`cnc/`](cnc/) | P3 (deferred) |
| `compiler/` | 2 | [`compiler/`](compiler/) | L1 |
| `hal/` | 19 | [`hal/`](hal/) | L3 |
| `hub/` | 1 | [`hub/`](hub/) | L5 (P3) |
| `ld-editor/` | 1 | [`ld-editor/`](ld-editor/) | frozen (D119) |
| `runtime/` | 8 | [`runtime/`](runtime/) | L3/L4 |
| `studio/` | 4 | [`studio/`](studio/) | frozen (D119) |

Plus our own layers that the donor has no counterpart for:

| Directory | Layer | What |
|---|---|---|
| [`bc/`](bc/) | L2 | Bytecode contract design docs (the hub; donor has no such layer) |
| [`deploy/`](deploy/) | L4 | Deployment rulings |

## Translation discipline

Every ported file is a full translation, not a summary:
- line drift within 5% of the donor source;
- zero CJK characters; zero donor brand leakage;
- heading count and table-row count identical to the source;
- code fences, ASCII diagrams, numbers, decision IDs, paths preserved.

Verified with `wc -l`, heading/table counts, and CJK/brand scans over all 41 files.

## Authority

Architecture: [`../architecture.md`](../architecture.md).
Bytecode authority: [`../contracts/opendiads-bc.md`](../contracts/opendiads-bc.md).