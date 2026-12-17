# docs/modules — Module Design Docs

> Ruling sync (D227-D257): these module pages are informative design/reference material; D243
> scopes all 41 donor translations as non-normative reference with mandatory provenance banners,
> REF-D<n> collision mapping/errata and a tracked clean-clone manifest still owed. D229 makes
> contracts the sole normative spec; D248 sets documentation/context budgets and generated
> indexes; D250 separates user docs from contributor/donor/archive audiences; D228 sets the
> Apache-2.0/MIT attribution baseline. Layer READMEs carry D227-D257 sync notes; no code or
> contract bytes changed here.

> Ported donor files mirror the reference `docs/modules/` tree one-to-one: every reference file
> has a full English translation here (brand normalised to OpenDIADS), plus our own `README.md`
> carrying the rulings for that layer and local design/proposal docs sitting alongside them (the
> execution-scheduling design is adopted D254-D257 design basis).
> See each directory's `README.md` for the rulings.

## Coverage: 41 / 41 reference files ported

| Reference domain | Files | Our directory | Layer |
|---|---|---|---|
| `agent/` | 1 | [`agent/`](agent/) | L5 |
| `cnc/` | 5 | [`cnc/`](cnc/) | P3 (deferred) |
| `compiler/` | 2 | [`compiler/`](compiler/) | L1 |
| `hal/` | 19 | [`hal/`](hal/) | L3 |
| `hub/` | 1 | [`hub/`](hub/) | L5 (P3) |
| `ld-editor/` | 1 | [`ld-editor/`](ld-editor/) | frozen (reference D119) |
| `runtime/` | 8 | [`runtime/`](runtime/) | L3/L4 |
| `studio/` | 4 | [`studio/`](studio/) | frozen (D119) |

Plus our own layers that the reference tree has no counterpart for:

| Directory / file | Layer | What |
|---|---|---|
| [`bc/`](bc/) | L2 | Bytecode contract design docs (the hub; no such layer in the reference tree) |
| [`deploy/`](deploy/) | L4 | Deployment rulings |
| [`crates.md`](crates.md) | all | The Rust workspace crate map (L1→L5 inventory, pre-code authoritative) |

## Translation discipline

Every ported file is a full translation, not a summary:
- line drift within 5% of the reference source;
- zero CJK characters; zero reference-project brand leakage;
- heading count and table-row count identical to the source;
- code fences, ASCII diagrams, numbers, decision IDs, paths preserved.

Verified with `wc -l`, heading/table counts, and CJK/brand scans over all 41 files.

## Reference status (D24, 2026-12-09)

Reference-ported docs are architecture **reference material**, not OpenDIADS design. The
OpenDIADS runtime is the freestanding C89 core + platform shims + host personas (D24);
reference stacks (hal/ middleware, compiler/ HalProgram IR, runtime/ edge-plane designs) map
onto that matrix per each directory's README placement table. Local rulings live in
`.agents/memorys/decisions.md`; reference D-ids inside ported prose are
provenance pointers, never local rulings.

## Authority

Architecture: [`../architecture.md`](../architecture.md) (synchronized through D252).
Bytecode authority: v1 frozen [`../contracts/opendiads-bc.md`](../contracts/opendiads-bc.md);
v2 normative home [`../contracts/opendiads-bc-v2.md`](../contracts/opendiads-bc-v2.md) (D201).
Local rulings live in `.agents/memorys/decisions.md`; v2 implementation is owed after Phase 0
enablers, with P1-1 D171 settled-ABI alignment as the first ABI slice. Runtime-focused design
docs (`runtime/observability-design.md`, `audit-logging-design.md`, `upgrade-strategy.md`,
`ipc-security-design.md`, `hardware-requirements.md`, `panel-architecture-design.md`, plus our
own `machine-model.md`, `design-rationale.md`, `source-layout.md`, and the adopted scheduling
design basis `execution-scheduling-design.md`) carry OpenDIADS ruling-sync notes/overlays/design
rationale so donor material is never mistaken for a local ruling surface; D254-D257 scheduling/
profile/native-block/schema contract text lives in `docs/contracts/opendiads-bc-v2.md` and
`docs/contracts/deployment-config-v1.md`. Reference docs under `docs/reference/` are
non-normative research/reference scope and excluded from this synchronization.