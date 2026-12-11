# docs/plans — plan index

> Status source of truth: this table. A plan is a record with a status, never a draft directory.
> Files live at `docs/plans/<slug>/PLAN.md`; delivered rounds move to `docs/plans/_archive/<slug>/`.

| Slug | Status | Purpose |
|---|---|---|
| `agent-governance-port` | ⏳ planned | Port agent governance (files/config/scripts/MCP/agents/rules/skills) from `.refinfo/` donors into the empty OpenDIADS repo. See [PLAN.md](agent-governance-port/PLAN.md). |
| `rte-phase1` | ⛔ blocked | RTE track: the P0 vertical slice (six batches + implementation manual + failure protocol; four goldens) and the RTE-side P1 nodes. Blocked on the manually-wired submodule (S-1). See [PLAN.md](rte-phase1/PLAN.md). |
| `product-roadmap` | ✅ ruled | Product altitude: positioning, scenarios, five-layer capability map, P0-P3 phasing, risk. See [PLAN.md](product-roadmap/PLAN.md). |
| `sim-plant-steel` | ⏳ planned | Plant simulation and the steel target: three built-in plant models driven between passes on a virtual clock from `sim.yaml` (D64-D66, D69, D71), then the same image built for a Cortex-M3 and run under Renode with a cross-target gate (D67, D68). Implements the D64-D71 rulings. See [PLAN.md](sim-plant-steel/PLAN.md). |
