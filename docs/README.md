# OpenDIADS documentation

> Canonical docs index (D227/D250). All artifacts are English (C1). Versioned contracts in
> [`contracts/`](contracts/) are the sole normative specification (D229); architecture
> ([`architecture.md`](architecture.md)) and design docs explain the rulings but are informative
> unless a ruling says otherwise. Donor/reference pages are non-normative reference scope (D243).
> D250's audience-separated user docs (Diataxis tutorials/how-to/reference/explanation), public
> status surface and dated examples, and D227's machine-readable present-state source with
> generated/validated views, remain ruled and owed; this index links only existing pages today.

## Audience map

| Audience | Start here | Notes |
|---|---|---|
| New users / general readers | [`../README.md`](../README.md), [`architecture.md`](architecture.md) | Tutorials, how-to guides, reference and explanation docs are ruled by D250 and owed; no page is shown as shipped before it exists |
| Users of the current toolchain | [`../examples/`](../examples/), [`contracts/project-yaml-v1.md`](contracts/project-yaml-v1.md), [`contracts/st-subset-v1.md`](contracts/st-subset-v1.md) | CLI/DAP/diagnostic examples expansion and fresh-clone quickstart are owed (D250) |
| Toolchain/runtime developers | [`architecture.md`](architecture.md), [`modules/README.md`](modules/README.md), [`contracts/opendiads-bc-v2.md`](contracts/opendiads-bc-v2.md) | v2 is the sole mainline (D231); D171 minimal ABI alignment is first, then the D251 walking-skeleton slice DAG |
| Contract readers | [`contracts/opendiads-bc.md`](contracts/opendiads-bc.md) (v1, frozen v1-only, prototype reference), [`contracts/opendiads-bc-v2.md`](contracts/opendiads-bc-v2.md) (sole v2 normative home), [`contracts/project-yaml-v1.md`](contracts/project-yaml-v1.md), [`contracts/st-subset-v1.md`](contracts/st-subset-v1.md) | Contracts win over design prose; header/bindings are checked projections (D229); v2 consolidation of D157-D201 bodies is owed |
| Plan/delivery readers | [`plans/README.md`](plans/README.md), [`plans/v2-runtime/PLAN.md`](plans/v2-runtime/PLAN.md) | v2-runtime plan drafted, 5-role expert-panel reviewed with Appendix A record and D252 production-key/release dual-control gate; execution/slice authorization/task cards, generated status views (D227/D248), historical-plan archive (D243) and D230 ledger rows remain owed |
| Donor/reference readers | [`reference/README.md`](reference/README.md), [`modules/PROVENANCE.md`](modules/PROVENANCE.md) | Non-normative research inputs, not product claims or local rulings; provenance banners, REF-D collision mapping/errata and tracked manifest are owed (D243) |
| Contributors and maintainers | [`../.agents/memorys/status.md`](../.agents/memorys/status.md) (internal present-state digest), [`../.agents/memorys/decisions.md`](../.agents/memorys/decisions.md), [`../AGENTS.md`](../AGENTS.md), [`../CONSTRAINTS.md`](../CONSTRAINTS.md) | Internal agent/governance surfaces, not a general-user status page; public status is generated/validated per D227/D250 |

## Architecture, design and rules

- [`architecture.md`](architecture.md) — informed architecture, ruled diagrams and the D1-D251
  per-ruling notes; synchronized through D251.
- [`modules/README.md`](modules/README.md) — module design docs, donor translations and layer
  ruling pages.
- [`modules/runtime/execution-scheduling-design.md`](modules/runtime/execution-scheduling-design.md)
  — scheduling design proposal (pending ruling): shared VM/core scheduler, U/P execution
  profiles, six scenarios, deployment composition and milestones.
- [`reference/plc-runtime-scheduling.md`](reference/plc-runtime-scheduling.md) — verified
  scheduling research notes (CODESYS, TwinCAT, OpenPLC source, QP/C; 2026-12-17).
- [`contracts/`](contracts/) — normative contract files (D229).
- [`plans/README.md`](plans/README.md) — plan index and current plan-state notes.
- [`reference/README.md`](reference/README.md) — peer-product reference corpus (non-normative).

## Owed documentation and tooling (tracked by D227-D251)

Threat model (D238), security key/session contract (D239), security/safety/privacy/input rules
(D240-D242), standards/interoperability profiles (D244), supervisor acceptance/OTA evidence
(D245), NFR profiles/evidence (D246), verification tooling (D247), docs/context budget migration
and archive chunks (D248), community/release/supply-chain files and attribution updates
(D228/D249), user Diataxis docs/examples/public status (D250), v2 implementation DAG/slice rows
(D230/D251), and provenance banners/archive migration (D243) remain owed with explicit approval.
Status/precision claims must match D230 ledger rows once implemented (C5).
