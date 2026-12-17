# Studio — ruled (D48), P2+ implementation

> Ruling sync (D227-D251): D243 scopes the four ported pages as non-normative donor
> reference; D48/D119 rule the IDE route/P2+ status; D244 keeps language/standards profiles at
> L1 and host adapters at L5; D248/D250 docs and audience split apply; implementation owed.

> Status: reference ported; the IDE route is RULED (D48: Theia shell + staged disclosure
> + dual rendering -- P1 stays zero-IDE per the D119 CLI-first spirit; the freeze lifts
> for P2+ implementation batches).


## Ported reference docs (4)

| File | Lines | What it covers |
|---|---|---|
| [`iec-project-organization.md`](iec-project-organization.md) | 87 | Cargo model for IEC: folder = project, thin `project.yaml` |
| [`project-organization-design.md`](project-organization-design.md) | 54 | Device / Cell / Factory deployment topology |
| [`theia-architecture.md`](theia-architecture.md) | 170 | Theia 1.73, Electron + Browser, napi-rs bridge; the DAP adapter over UDS is the reference shape for the IDE-tier debug control plane (D34) |

| [`plugin-architecture-design.md`](plugin-architecture-design.md) | 369 | PluginRegistry four-layer architecture (deprecated) |

Project model (V35, 2026-12-10): one project = one business unit (the D114 Cargo-model
folder: project.yaml + Programs/FBs/Functions/GVL; four-layer decoupling -- logic code /
IO mapping (config/) / tasks / hardware target). Device differences NEVER fork the
project: one .hex compiles once, N deployment artifacts adapt it (deployment.yaml per
device + platform.yaml tier -- the V5/D40 yaml family; `config/` holds the IO mapping
layer D114 reserved). Simulator config = platform.yaml; HAL = the binding layer +
per-device deploy artifact; scripts/extensions land in-project (D43 external
functions). Multi-device = multi deploy artifacts, not multi projects -- the One-
program discipline at the project level.

Graphical editors (V31, 2026-12-10): the LD/FBD/SFC editors ride React Flow (the
donor-validated route -- its editing core reached commercial grade per the gap analysis)
with the PLC-semantic layer (rungs/branches/contacts/coils, FB wiring) built on top in
whatever shop style the team uses (the current team is AI-first -- the domain verbs are
patterned CRUD, an AI strength; the canvas hard core stays in the framework where a
decade of polish lives). One framework, three languages: FBD/SFC map natively to the
node-graph model, LD adds its topological insertion layer. GLSP is evaluated at the P3
Theia-integration point (vs React Flow, by integration depth). No whole-editor fork
(cdilga-class editors benchmark below commercial grade); no hand-built canvas.

Configuration ergonomics (D40): yaml family is the single source of truth; the Studio form editor is its projection (schema-generated forms reading and writing the same yaml; the Theia bridge's file verbs are the groundwork); a templates/ library gives out-of-box starts (copy, never a blank slate). The UI is never a second source.

All four are full translations (brand normalised to OpenDIADS).

## The one live takeaway

`iec-project-organization.md` records the reference D114 ("Cargo model for IEC"): **folder =
project**, thin `project.yaml`, one POU per text file, plain text, Git-compliant. This is the
same decision as our F-4, arrived at independently. It is corroboration for our project entry
model, not a new design.

## Why frozen

Theia / Electron IDE, plugin architecture, Device/Cell/Factory topology, and the HMI designer
are either deprecated in the reference corpus or deferred by D119 / D117.

## Dependencies

None. Studio is not on the Phase-1 dependency path.