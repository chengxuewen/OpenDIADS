# Studio — Source Analysis

> Status: source analysis of `.refinfo/weftik/docs/modules/studio/` (4 files, 679
> lines). Read directly; records the donor Studio, what OpenDIADS takes, and where we
> differ. Not a translation, not a product claim.

## 1. What the donor Studio is

The IDE / engineering-environment side: Theia-based editor, project organisation, and
plugin architecture. Four docs, but the shape is already clear: **Studio is frozen** (D119
CLI-first order), so this is reference only.

## 2. The four docs

| Doc | Lines | Core | Status |
|---|---|---|---|
| `iec-project-organization.md` | 87 | **Cargo model for IEC**: folder = project, thin `project.yaml`, one POU one text file | active (D114) |
| `project-organization-design.md` | 54 | Device -> Cell -> Factory deployment topology, `fleet.toml` | active (deployment) |
| `theia-architecture.md` | 170 | Theia 1.73, Electron + Browser, napi-rs bridge to Rust | active reference |
| `plugin-architecture-design.md` | 369 | PluginRegistry + CommandRegistry + PanelSystem + PlatformAdapter | **deprecated** (D58 -> Theia) |

## 3. The important find: `project.yaml` Cargo model (D114)

This is the one part of Studio that is **not** frozen and **directly matches our F-4**.

The donor's D114 ruling:

- **Folder = project**, `project.yaml` is the thin manifest (identity + path mapping, no code).
- **One POU = one text file** under `Programs/`, `FBs/`, `Functions/`, `GVL/`.
- Rejected alternatives: pure directory convention (can't express target runtime/tasks/IO/
  library versions), monolith project file `.project`/`.acd` (CODESYS/TIA's 20-year Git
  disaster the whole industry is fleeing).
- All content is plain text, Git-compliant, visible to AI agents.

Our F-4 ruling: "`project.yaml` single file + `includes` hook; no new format invented."
The donor's D114 is the same decision, arrived at independently (2026-08-07 vs our
2026-12-08). **That is strong corroboration, not a coincidence.**

## 3b. LD editor — the one Studio-side reference that matches our stack

`ld-editor/gap-analysis.md` (238 lines) is the LD editor's gap analysis vs four commercial
PLC IDEs. Its relevance is the **LD → HalProgram** pipeline: `LdGraph → LD text → napi-rs
bridge → Rust compiler → HalProgram`. That is the same lowering our toolchain performs, and
the editor-side signal round-trip (`ld-edge--active`, `ld-value-badge`) is the panel
counterpart. It is frozen with Studio (D119) — recorded as evidence, not taken.

## 4. The frozen parts

| Part | Why frozen |
|---|---|
| Theia / Electron IDE | D119 CLI-first; the IDE is a vision, not a Phase-1 deliverable |
| Plugin architecture (PluginRegistry etc.) | deprecated by the Theia migration (D58 -> Theia) |
| Device/Cell/Factory topology | a fleet-management concern, P3 with the distributed track |
| HMI designer | removed from the donor (D117, external Panel project) |

## 5. What OpenDIADS takes

| Concept | Take it? | Note |
|---|---|---|
| **Folder = project + thin `project.yaml` + one POU per file** | **yes** | this is our F-4, independently corroborated |
| Plain text, Git-compliant, AI-agent-visible | yes | same discipline as our rules |
| Theia / Electron IDE | **no** | D119 frozen |
| PluginRegistry four-layer architecture | **no** | deprecated even in the donor |
| Device/Cell/Factory fleet topology | no (P3) | distributed track |

## 6. Source

`.refinfo/weftik/docs/modules/studio/` 4 files, 679 lines, 2026-07-19..08-07. Read-only
donor under `.refinfo/`.