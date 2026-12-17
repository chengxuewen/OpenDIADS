# docs/plans — plan index

> Status source of truth: this table for plan presence/role; present-state facts are being
> migrated to the D227 machine-readable source with generated/validated views (owed). A plan is
> a record with a status, never a draft directory. Files live at `docs/plans/<slug>/PLAN.md`;
> delivered/historical plans move to `docs/plans/_archive/<slug>/` once the D243 archive
> migration is authorized (still owed). Reconcile plan status cards with D227/D230/D251 views
> when those land; no planned feature is presented as shipped (D250).

| Slug | Status | Purpose |
|---|---|---|
| `agent-governance-port` | ✅ delivered (P1+P2; P3 trigger-based) | Port agent governance (files/config/scripts/MCP/agents/rules/skills) from `.refinfo/` donors into OpenDIADS. See [PLAN.md](agent-governance-port/PLAN.md). D227-D257 governance/tooling items remain owed. |
| `rte-phase1` | landed through P1-9a; two manual P1 legs remain; v2 ruled not built | RTE track: P0 vertical slice (six batches + manual + failure protocol; four goldens) and RTE-side P1 nodes. Submodule wired/pinned (S-1 resolved 2026-12-10). v2 runtime implementation is ruled (D157-D257) and awaits explicit approval: Phase 0 enablers + v1 blocker fixes, then P1-1 D171 settled-ABI alignment, profile-neutral P1-2 walking skeleton, P1-3 N0/M0 contract gate, then D251 slice DAG (plan rev5 at `v2-runtime/PLAN.md`; Batch 0: E0-2/E0-3/E0-6 + Batch 1 E0-10/E0-7/P1-3 landed, later slices not authorized). See [PLAN.md](rte-phase1/PLAN.md). |
| `product-roadmap` | ✅ ruled; present-state reconciliation owed | Product altitude: positioning, scenarios, five-layer capability map, P0-P3 phasing, risk. See [PLAN.md](product-roadmap/PLAN.md). Status/roadmap views are to be generated/validated from D227 source; D231 makes v2 sole mainline and v1 prototype reference; D248-D250 docs/product surface owed. |
| `sim-plant-steel` | Track A landed; Track B manual Renode run only (not gated) | Plant simulation and steel target implementing D64-D71, with virtual-clock plant models and Cortex-M3/Renode x86 comparison. D232 requires simulator/steel to use the same C89 core (Rust Interp test-only); D233 steel/Renode first-class gate leg/CI job remains owed (scripts/corpus/steel check-leg absent); refactor/gates owed. See [PLAN.md](sim-plant-steel/PLAN.md). |
| `v2-runtime` | drafted, expert-panel reviewed (rev 5, 2026-12-17; D252-D257 adjudications; N0/M0 contract-text freeze); Batch 0 E0-2/E0-3/E0-6 + Batch 1 E0-10/E0-7/P1-3 landed (later slices not authorized) | Dependency-DAG implementation plan with profile-neutral P1-1/P1-2 walking-skeleton slices, P1-3 N0/M0 scheduling contract gate, C1-13..C1-19 N1-N6 profile/multi-VM slices, owner/backup, DoD/acceptance/evidence/rollback, D230 slice rows, tier + scheduling profile matrices, Appendix A 5-role expert-panel + D254-D257 adjudication record, deferred register (4c/N3/N5). Plan: [PLAN.md](v2-runtime/PLAN.md). N0/M0 contract text frozen in v2 contract/deployment-config-v1; E0-2 traceability ledger/view, E0-3 strict gate, E0-6 contract-sync gate/Phase 1 v2 sections, E0-10 runtime-limits contract/fixtures and E0-7 threat model/verification baseline + hermetic/nightly skeleton and P1-3 N0/M0 consistency gate/C0 fixtures landed; remaining task cards, fixtures/scripts and later execution remain owed with explicit per-slice approval. |

## Plan-status rules (D227-D257)

- A plan status is a projection of the single present-state source once D227 is implemented;
  until then this table and each status card are manually synchronized and must not claim
  unimplemented features as done (C5/D230 once the ledger exists).
- Historical/delivered plans keep archive status via D243 `git mv` migration (owed); do not
  invent new plan documents as part of a docs-only sync.
- D251 requires explicit DAG plan/backlog/owners/DoD/acceptance/rollback/ledger rows before v2
  implementation starts; the DAG plan exists at `docs/plans/v2-runtime/PLAN.md` (rev 5,
  drafted/reviewed; N0/M0 contract text frozen; E0-10/E0-7/P1-3 landed); remaining slice task cards,
  owners for remaining slices, D230 ledger rows and explicit slice approval/authorization are
  still owed.
