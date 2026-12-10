# IEC 61131-3 Project Organization Model (Cargo Model for IEC)

> Provenance: reference-port from the donor corpus (see `PROVENANCE.md`); donor design, not an OpenDIADS ruling surface.


**Date**: 2026-08-07 | **Decision**: [D114](../../../.refinfo/weftik/.agents/memorys/decisions.md) (reference decision id; this repo has no D114) | **Plan**: reference-design plan path (`.sisyphus/plans/text-first-iec-editor/plan.md`, not in this repo; A1-A4 project foundation)

> This document describes **source-level project organization** (how a project is laid out on disk, how the manifest expresses project identity).
> It is a different concern from `project-organization-design.md` (the Device/Cell/Factory **deployment topology** model). The two complement each other: a project in this document is the build unit of one node in the deployment topology.

## Overview

An OpenDIADS project adopts the **Cargo Model for IEC 61131-3**: **a folder is a project** + **a thin manifest file** (`project.yaml`) + **one text file per POU**. Four layers of concern are decoupled (logic / IO / tasks / hardware). Everything is plain text, Git-compliant, and visible to AI agents.

**Rejected alternatives** (D114):
- Pure directory convention (cannot express target Runtime / tasks / IO / library version locks)
- Monolithic project files `.project` / `.acd` (the Git disaster that CODESYS/TIA/Studio5000 proved over 20 years; the whole industry is fleeing it)

## Directory Structure

The workspace root directory **is** the project root directory (Theia "Open Folder" mode). Standard file set of an empty project:

```
<project-root>/
├── project.yaml          # manifest: project identity + path mapping (single source of truth, no code)
├── Programs/             # PROGRAM POU
│   └── Main.st
├── FBs/                  # function block POU
│   └── README.md
├── Functions/            # function POU
│   └── README.md
└── GVL/                  # global variable table
    └── Globals.gvl
```

Layered evolution (D113 A1):
- `Programs/` / `FBs/` / `Functions/` / `GVL/` — implemented today
- `types/` / `config/` / `tasks/` — added on demand later (a finer four-layer decoupling)

## Manifest File `project.yaml`

Thin manifest that expresses only project identity and path mapping, **with no code**. Code lives in standalone text files that carry no build configuration.

```yaml
name: my-project
version: "1.0"
opendiads_version: "0.1.0"
target:
  runtime: opendiads-rt
paths:
  programs: Programs/
  function_blocks: FBs/
  functions: Functions/
  global_variables: GVL/
```

- `name` — a valid IEC identifier (`/^[A-Za-z_][A-Za-z0-9_]*$/`), validated on the consumer side
- `version` — semantic version
- `target.runtime` — target Runtime identifier (single-target deployment, D113 ruling ⑥; multi-target deferred)
- `paths.*` — directory mapping for the language organization

**Lock file** (`iecproj.lock`, planned): locks dependency versions, guaranteeing reproducible builds.

## Four-Layer Decoupling

| Layer | Carrier | Concern |
|----|------|--------|
| Logic code | `Programs/` `FBs/` `Functions/` `GVL/` text | control logic (ST primarily, D113 ruling ⑧) |
| IO mapping | planned (`config/`) | signals ↔ physical IO |
| Task scheduling | planned (`tasks/`) | cycle / priority / trigger |
| Hardware configuration | planned (`config/`) | target Runtime / device |

Decoupling value: hardware-independent editing, a digital twin / simulation reusing the same logic project, multi-target deployment.

## Graphical Languages (LD/FBD/SFC)

Stored as **PLCopen XML** or clean JSON/YAML, **never vendor binaries**. Compiler pipeline D108 already supports graphical languages → IL → HalProgram; the later addition does not block the text closed loop (D113).

## Implementation (2026-08-07)

- `project-model.ts` — pure model, zero @theia dependencies (unit-testable): `projectYaml()` / `projectTemplateFiles()` / `parseProjectYaml()` / `validateProjectName()`
- `project-wizard-contribution.ts` — the "New IEC Project…" wizard (File ▸ IEC 61131-3); creates the standard file set and **never overwrites existing files**
- A1-1 directory convention (Git commit 2ec6339), A1-2 POU tree, A1-4 new-POU wizard (commit 15c6e8d) are ready

## Cross-References

- Decisions: D113 (text-first IEC editor), D114 (Cargo model for IEC)
- Plan: `.sisyphus/plans/text-first-iec-editor/plan.md` §A1-A4
- Deployment topology: `docs/modules/studio/project-organization-design.md` (Device/Cell/Factory)
- Type system: `docs/modules/hal/iec-type-system-design.md` (D12)