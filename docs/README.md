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
| Toolchain/runtime developers | [`architecture.md`](architecture.md), [`modules/README.md`](modules/README.md), [`contracts/opendiads-bc-v2.md`](contracts/opendiads-bc-v2.md), [`contracts/deployment-config-v1.md`](contracts/deployment-config-v1.md) | v2 is the sole mainline (D231); D254-D257 U/P profiles/multi-VM 4a/4b/native-block/schema owner; Phase 0 enablers + v1 blocker fixes precede P1-1 D171 ABI alignment, P1-2 profile-neutral W1, P1-3 N0/M0 contract gate landed with N0/M0 consistency gate/C0 fixtures (plan rev5; Batch 0 E0-2/E0-3/E0-6 + Batch 1 E0-10/E0-7/P1-3 landed, remaining slices not authorized; threat model and verification baseline/tool matrix available) |
| Contract readers | [`contracts/opendiads-bc.md`](contracts/opendiads-bc.md) (v1, frozen v1-only, prototype reference), [`contracts/opendiads-bc-v2.md`](contracts/opendiads-bc-v2.md) (sole v2 normative home incl. D254-D257 N0/M0 section), [`contracts/deployment-config-v1.md`](contracts/deployment-config-v1.md) (D257 scheduling/profile schema section), [`contracts/runtime-limits-v1.md`](contracts/runtime-limits-v1.md), [`contracts/project-yaml-v1.md`](contracts/project-yaml-v1.md), [`contracts/st-subset-v1.md`](contracts/st-subset-v1.md) | Contracts win over design prose; header/bindings are checked projections (D229); v2 consolidation of D157-D201 bodies is owed |
| Plan/delivery readers | [`plans/README.md`](plans/README.md), [`plans/v2-runtime/PLAN.md`](plans/v2-runtime/PLAN.md) | v2-runtime plan rev5: 5-role expert-panel review + D252-D257 adjudications (production-key/release rules; D254-D257 U/P/multi-VM/native-block/schema); N0/M0 contract text frozen; E0-2 traceability ledger/view (`docs/traceability/ledger.json`, `docs/traceability.md`), E0-3 strict gate/CI, E0-6 contract-sync gate + Phase 1 v2 sections, E0-10 runtime-limits contract/shared fixtures and E0-7 threat model/verification baseline and P1-3 N0/M0 scheduling contract gate/C0 fixtures landed; later task cards remain owed |
| Donor/reference readers | [`reference/README.md`](reference/README.md), [`modules/PROVENANCE.md`](modules/PROVENANCE.md) | Non-normative research inputs, not product claims or local rulings; provenance banners, REF-D collision mapping/errata and tracked manifest are owed (D243) |
| Contributors and maintainers | [`../.agents/memorys/status.md`](../.agents/memorys/status.md) (internal present-state digest), [`../.agents/memorys/decisions.md`](../.agents/memorys/decisions.md), [`../AGENTS.md`](../AGENTS.md), [`../CONSTRAINTS.md`](../CONSTRAINTS.md) | Internal agent/governance surfaces, not a general-user status page; public status is generated/validated per D227/D250 |

## Architecture, design and rules

- [`architecture.md`](architecture.md) — informed architecture, ruled diagrams and the D1-D257
  per-ruling notes; synchronized through D257.
- [`modules/README.md`](modules/README.md) — module design docs, donor translations and layer
  ruling pages.
- [`modules/runtime/execution-scheduling-design.md`](modules/runtime/execution-scheduling-design.md)
  — adopted scheduling design basis (D254-D257): shared VM/core scheduler, U/P execution
  profiles, six scenarios, 4a/4b composition (4c deferred), N0-N7/M0-M6.
- [`reference/plc-runtime-scheduling.md`](reference/plc-runtime-scheduling.md) — verified
  scheduling research notes (CODESYS, TwinCAT, OpenPLC source, QP/C; 2026-12-17).
- [`security/threat-model.md`](security/threat-model.md) — versioned threat model (D238/E0-7):
  assets, trust boundaries/data flows, attacker assumptions, STRIDE + ICS/OT catalogue,
  controls/gaps/residual risk and review triggers (engineering artifact, not certification).
- [`plans/v2-runtime/VERIFICATION.md`](plans/v2-runtime/VERIFICATION.md) — D247/E0-7
  verification baseline/tool matrix, tier commands, hermetic runner, coverage baseline/ratchet,
  fuzz/property conventions, TSan/helgrind decision and nightly/T4 skeleton.
- [`contracts/`](contracts/) — normative contract files (D229).
- [`plans/README.md`](plans/README.md) — plan index and current plan-state notes.
- [`reference/README.md`](reference/README.md) — peer-product reference corpus (non-normative).

## Owed documentation and tooling (tracked by D227-D257)

Security key/session contract (D239), security/safety/privacy rules (D240-D241), D242
implementation helpers/parsers/tests (runtime-limits contract and shared fixture corpus
landed in E0-10), standards/interoperability profiles (D244), verification tool provisioning/
jobs/fuzz targets beyond the E0-7 baseline (D247),, supervisor acceptance/OTA evidence
(D245), NFR profiles/evidence (D246), verification tooling (D247), docs/context budget migration
and archive chunks (D248), community/release/supply-chain files and attribution updates
(D228/D249), user Diataxis docs/examples/public status (D250), v2 implementation slice cards/ledger
rows/remaining owners and execution authorization (D230/D251/D254-D257; P1-3 gate/C0 fixtures landed;
plan rev5 exists at `plans/v2-runtime/PLAN.md`, N0/M0 contract text frozen), and provenance
banners/archive migration (D243) remain owed with explicit approval.
Status/precision claims must match D230 ledger rows once implemented (C5).
