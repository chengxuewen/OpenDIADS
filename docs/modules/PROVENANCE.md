# Module Port Provenance Ledger

> Every file under `docs/modules/*/` that mirrors the donor `docs/modules/` tree is
> listed here with its source path, translation mode, and line counts. `NOTICE` points
> here. Gate leg `scripts/gate-provenance.sh` checks the ledger and the tree agree in
> both directions.
>
> **Id collision note**: the ported prose cites the donor's own decision ids in the
> D1-D22 range, which collides with this repo's local ledger. A bare `D{n}` in ported
> prose is donor provenance; local rulings live only in `.agents/memorys/decisions.md`
> (see `docs/reference/README.md` disclosure). D243 requires prefixed `REF-D<n>` donor ids
> with a full collision mapping/erratum (including historical bare D119/D114 donor references)
> and a tracked clean-clone manifest independent of `.refinfo`; that migration is owed.

Ruling sync (D227-D251, 2026-12-17): under D243 every ported donor/reference page is
non-normative scoped reference material. Mandatory provenance banners, prefixed donor IDs
(`REF-D<n>`) with a complete collision mapping/erratum, a tracked clean-clone provenance
manifest independent of `.refinfo`, and historical-plan archive status remain owed with
explicit doc/gate approval. D228 license/attribution updates, D248 documentation/context
budget/archive policy, and D250 audience separation also remain owed. This ledger's
`gate-provenance.sh` and line-drift note stay complementary; no donor translation is changed
by this record.

## Why this exists

`NOTICE` states that `docs/modules/` is translated from the Audesys/Weftik lineage.
That proves *some* port exists; it does not prove *which* donor file each page came
from. This ledger makes each mapping checkable, the same per-file discipline
`.refinfo/ModuKit` uses for its `docs/reference/visiaengine.md` ledger.

## Mode

All 41 files are `translate`: full prose translation, brand words normalised to
OpenDIADS, code fences and ASCII diagrams preserved, structure identical (heading and
table-row counts match the source). None are `verbatim` (they are English; the donor
was Chinese) and none are `adapt` (no section added or removed).

## Ledger (41 files)

| Ported file | Donor source | Mode | Donor lines | Ported lines |
|---|---|---|---:|---:|
| `agent/agent-architecture-design.md` | `.refinfo/weftik/docs/modules/agent/agent-architecture-design.md` | translate | 70 | 76 (+6: our provenance header) |
| `cnc/axis-group-design.md` | `.refinfo/weftik/docs/modules/cnc/axis-group-design.md` | translate | 717 | 717 |
| `cnc/cnc-reference-models.md` | `.refinfo/weftik/docs/modules/cnc/cnc-reference-models.md` | translate | 718 | 718 |
| `cnc/gcode-compiler-design.md` | `.refinfo/weftik/docs/modules/cnc/gcode-compiler-design.md` | translate | 805 | 805 |
| `cnc/interpolation-engine-design.md` | `.refinfo/weftik/docs/modules/cnc/interpolation-engine-design.md` | translate | 525 | 525 |
| `cnc/motion-planner-design.md` | `.refinfo/weftik/docs/modules/cnc/motion-planner-design.md` | translate | 663 | 663 |
| `compiler/compiler-pipeline-design.md` | `.refinfo/weftik/docs/modules/compiler/compiler-pipeline-design.md` | translate | 132 | 132 |
| `compiler/hal-ir-design.md` | `.refinfo/weftik/docs/modules/compiler/hal-ir-design.md` | translate | 480 | 491 (+11: our scoping banner + notes) |
| `hal/amw-middleware-design.md` | `.refinfo/weftik/docs/modules/hal/amw-middleware-design.md` | translate | 205 | 205 |
| `hal/config-barrier-design.md` | `.refinfo/weftik/docs/modules/hal/config-barrier-design.md` | translate | 333 | 334 |
| `hal/design-decisions.md` | `.refinfo/weftik/docs/modules/hal/design-decisions.md` | translate | 138 | 138 |
| `hal/error-model-design.md` | `.refinfo/weftik/docs/modules/hal/error-model-design.md` | translate | 565 | 567 |
| `hal/functional-safety-design.md` | `.refinfo/weftik/docs/modules/hal/functional-safety-design.md` | translate | 160 | 160 |
| `hal/hal-comparison-analysis.md` | `.refinfo/weftik/docs/modules/hal/hal-comparison-analysis.md` | translate | 270 | 270 |
| `hal/hal-protocol-design.md` | `.refinfo/weftik/docs/modules/hal/hal-protocol-design.md` | translate | 772 | 777 (+5: our notes) |
| `hal/iec-type-system-design.md` | `.refinfo/weftik/docs/modules/hal/iec-type-system-design.md` | translate | 186 | 186 |
| `hal/implementation-roadmap.md` | `.refinfo/weftik/docs/modules/hal/implementation-roadmap.md` | translate | 18 | 18 |
| `hal/industrial-qos-design.md` | `.refinfo/weftik/docs/modules/hal/industrial-qos-design.md` | translate | 316 | 317 |
| `hal/io-mapping-design.md` | `.refinfo/weftik/docs/modules/hal/io-mapping-design.md` | translate | 390 | 390 |
| `hal/latency-validation.md` | `.refinfo/weftik/docs/modules/hal/latency-validation.md` | translate | 31 | 31 |
| `hal/multi-language-strategy.md` | `.refinfo/weftik/docs/modules/hal/multi-language-strategy.md` | translate | 200 | 200 |
| `hal/porting-strategy-design.md` | `.refinfo/weftik/docs/modules/hal/porting-strategy-design.md` | translate | 136 | 142 |
| `hal/protocol-spec-yaml.md` | `.refinfo/weftik/docs/modules/hal/protocol-spec-yaml.md` | translate | 176 | 176 |
| `hal/ros2-actions-design.md` | `.refinfo/weftik/docs/modules/hal/ros2-actions-design.md` | translate | 317 | 317 |
| `hal/rt-memory-and-scheduling.md` | `.refinfo/weftik/docs/modules/hal/rt-memory-and-scheduling.md` | translate | 345 | 345 |
| `hal/scan-barrier-design.md` | `.refinfo/weftik/docs/modules/hal/scan-barrier-design.md` | translate | 191 | 191 |
| `hal/thread-scheduling-design.md` | `.refinfo/weftik/docs/modules/hal/thread-scheduling-design.md` | translate | 467 | 469 |
| `hub/hub-architecture-design.md` | `.refinfo/weftik/docs/modules/hub/hub-architecture-design.md` | translate | 54 | 60 (+6: our provenance header) |
| `ld-editor/gap-analysis.md` | `.refinfo/weftik/docs/modules/ld-editor/gap-analysis.md` | translate | 238 | 238 |
| `runtime/alarm-management-design.md` | `.refinfo/weftik/docs/modules/runtime/alarm-management-design.md` | translate | 47 | 47 |
| `runtime/audit-logging-design.md` | `.refinfo/weftik/docs/modules/runtime/audit-logging-design.md` | translate | 521 | 521 |
| `runtime/hardware-requirements.md` | `.refinfo/weftik/docs/modules/runtime/hardware-requirements.md` | translate | 402 | 402 |
| `runtime/ipc-security-design.md` | `.refinfo/weftik/docs/modules/runtime/ipc-security-design.md` | translate | 495 | 495 |
| `runtime/observability-design.md` | `.refinfo/weftik/docs/modules/runtime/observability-design.md` | translate | 567 | 586 (+19: our D35/V14 notes) |
| `runtime/panel-architecture-design.md` | `.refinfo/weftik/docs/modules/runtime/panel-architecture-design.md` | translate | 856 | 856 |
| `runtime/recipe-management-design.md` | `.refinfo/weftik/docs/modules/runtime/recipe-management-design.md` | translate | 40 | 40 |
| `runtime/upgrade-strategy.md` | `.refinfo/weftik/docs/modules/runtime/upgrade-strategy.md` | translate | 282 | 282 |
| `studio/iec-project-organization.md` | `.refinfo/weftik/docs/modules/studio/iec-project-organization.md` | translate | 87 | 87 |
| `studio/plugin-architecture-design.md` | `.refinfo/weftik/docs/modules/studio/plugin-architecture-design.md` | translate | 369 | 369 |
| `studio/project-organization-design.md` | `.refinfo/weftik/docs/modules/studio/project-organization-design.md` | translate | 54 | 54 |
| `studio/theia-architecture.md` | `.refinfo/weftik/docs/modules/studio/theia-architecture.md` | translate | 170 | 173 (+3: our D34/D40 notes) |

## Files that are ours, not ported

These carry our own rulings and have no donor counterpart:

> Local-column drift: our annotations (rulings/provenance headers) grow ported files; the drift column records it (refreshed 2026-12-10, expert-panel finding).

| File | Nature |
|---|---|
| `bc/README.md`, `bc/design-rationale.md`, `bc/encoding.md`, `bc/golden-format.md` | L2 bytecode contract design (donor has no such layer) |
| `deploy/README.md` | L4 deployment rulings |
| `runtime/design-rationale.md`, `runtime/machine-model.md`, `runtime/source-layout.md` | L3 runtime design |
| `runtime/execution-scheduling-design.md` | L3 execution scheduling design basis (adopted D254-D257; 4c deferred) |
| every `*/README.md` | the layer rulings page for that donor domain |

