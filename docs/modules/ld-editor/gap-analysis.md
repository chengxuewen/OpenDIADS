# LD Editor Gap Analysis and Remediation Plan

> Provenance: reference-port from the donor corpus (see `PROVENANCE.md`); donor design, not an OpenDIADS ruling surface.


> OpenDIADS LD Editor — Gap analysis and evolution roadmap against mainstream industrial PLC IDEs
>
> **Generated**: 2026-08-07
> **Benchmark targets**: Mitsubishi GX Works3 / CODESYS / OpenPLC Editor / Siemens TIA Portal / cdilga/ladder-logic-editor
> **Scope**: Features / UI / operation logic / Project management (engineering tree)

---

## 1. Overview

This document systematically compares the OpenDIADS LD editor against four mainstream industrial PLC IDEs (Mitsubishi GX Works3, CODESYS, OpenPLC Editor, Siemens TIA Portal) in LD/LAD ladder-diagram editing capability, identifies the gaps, gives a remediation plan, and assigns implementation priority.

The OpenDIADS LD editor is currently a **single-file, topological, pure-editing** IEC 61131-3 ladder-diagram editor (React Flow + introducing the Rust compiler to HalProgram). It is positioned as the "editing core" subset of a commercial editor — the three major blocks of **project structure, online debugging, and document export** are almost entirely blank**.

**Benchmark conclusion first**: At the "editing canvas" layer, OpenDIADS is already close to or even surpasses commercial editors (topological insertion points, ▲▼ branch markers, real-time validation, minimap, Git-friendly format); but at the "engineering" three layers — online monitoring, engineering tree / variable table, PLCopen interoperation — the gap reaches 90%+, and is the current core weakness.

---

## 2. Current capability positioning (baseline)

### 2.1 Already implemented (editing core)

- **Elements**: NO/NC/P/N contacts, Normal/Negated/Set/Reset coils, comparison boxes (EQ/GT/LT/GE/LE/NE), FB nodes (TON/TOF/TP/CTU/CTD + arithmetic, 17 types), power rail
- **Topological editing (D112)**: CODESYS-style diamond insertion points, diamond-placed elements only; positions derived from `rung.elementIds` structure (layoutRung/layoutGraph pure functions)
- **Branches**: open/close parallel branches, ▲▼ markers (T14b/c), OR logic
- **Operations**: addContact/addCoil/addFb/addRung/deleteElement/reorderElement/connectWire/disconnectWire/changeContactType/changeCoilType/setRungTitle/setRungComment/setElementComment/deleteRung/moveRung/addPowerRail/renameVariable/openBranch/addBranchContact/closeBranch/deleteBranch/pasteElements/replaceElement/validate/compile (`ld-operation-handler.ts`)
- **Editing UX**: inline rename (double-click), Tab/Shift+Tab/Enter field navigation, right-click context menu (Negate/Edge/Copy/Comment/CrossRef…), copy/paste/cut, drag-and-drop replace (A4), grid toggle (Ctrl+G), undo/redo (Ctrl+Z/Y)
- **Navigation**: find (Ctrl+F), cross-reference (Ctrl+Shift+X), minimap, zoom/fit
- **Validation**: 500ms debounced real-time validation, rung/node-level error/warning + badges
- **Monitoring**: monitoring-mode skeleton (value badges, active-line highlight CSS), not wired to Runtime
- **Compile**: LdGraph → LD text → napi-rs bridge → Rust compiler → HalProgram

### 2.2 Key technology stack

- Frontend: React Flow (@xyflow/react) + Theia widget
- State: LdGModelState (full-graph snapshot undo/redo)
- Backend: Rust compiler via napi-rs bridge; browser side loads bridge via JSON-RPC
- Persistence: `.ld` JSON file (Git-friendly)

---

## 3. Benchmark scope and method

| Benchmark target | Type | Reference source |
|---------|------|---------|
| Mitsubishi GX Works3 | Commercial (MELSEC) | GX Works3 operation manual SH-081215ENG, iQ-R feature page, Tips Vol.1-3 |
| CODESYS | Commercial (soft PLC) | CODESYS official, `docs/reference/codesys.md`, ref-codesys skill |
| OpenPLC Editor | Open source (v3 Beremiz / v4 Electron) | `docs/reference/openplc.md`, GitGlab Autonomy-Logic/openplc-editor |
| Siemens TIA Portal | Commercial (S7-1200/1500) | `docs/reference/siemens.md`, `ld-editor-ui-spec.md` |
| cdilga/ladder-logic-editor | Open source (ST↔LD) | `the donor's ladder-logic-editor reference (not ported; see ld-editor-ui-spec.md)` |

Method: feature list per vendor (elements / editing UX / branches / navigation / online / export) → item-by-item comparison with OpenDIADS → identify cross-vendor consensus gaps → formulate remediation plan.

---

## 4. Four-vendor consensus gap summary table

Among capabilities common to all mainstream PLC IDEs, those OpenDIADS lacks, ordered by impact:

| # | Gap | Mitsubishi | CODESYS | OpenPLC | Siemens | Current status | Priority |
|---|------|:---:|:---:|:---:|:---:|---------|:---:|
| 1 | **Online real-time monitoring** (real-contact highlight / value badge / active line) | ✅ | ✅ | ✅ | ✅ | 🟡 Skeleton only, not wired to Runtime IPC | **P0** |
| 2 | **Variable-force / Watch window / breakpoints** | ✅ | ✅ | 🟡 | ✅ | ❌ | **P0** |
| 3 | **Multi-POU engineering tree + global/local variable tables + IEC types** | ✅ | ✅ | ✅ | ✅ | ❌ Single .ld file | **P0** |
| 4 | **PLCopen XML import/export** (interoperability) | ❌ | ✅ | ✅ | ❌ | ❌ | **P0** |
| 5 | **Instruction set**: jump/CALL/label, MOVE, nested branches, TONR/CTUD, generic box | ✅ | ✅ | 🟡 | ✅ | ❌ | **P1** |
| 6 | **Find/replace + cross-reference jump + bookmarks + jump network** | ✅ | ✅ | 🟡 | ✅ | 🟡 Has Find/CrossRef, no Replace/bookmarks | **P1** |
| 7 | **Editing UX**: F-key quick-place, multi-select batch, shortcut customization, embedded ST | ✅ | ✅ | 🟡 | ✅ | 🟡 Partial | **P1** |
| 8 | **Document/export**: print/PDF/CSV | ✅ | ✅ | ❌ | ✅ | ❌ | **P2** |

---

## 5. Per-dimension detailed gap analysis

### 5.1 Online monitoring / debugging (largest gap, the commercial editor's "killer feature")

| Feature | Mitsubishi | CODESYS | OpenPLC | Siemens | Current | Note |
|------|:---:|:---:|:---:|:---:|:---:|------|
| Real-time value highlight (real contact turns blue/green) | ✅ | ✅ | ✅ | ✅ | 🟡 | Monitoring skeleton exists, not wired to real Runtime values |
| Variable force value | ✅ | ✅ | 🟡 | ✅ | ❌ | Write signals via Runtime IPC |
| Watch window | ✅ | ✅ | ❌ | ✅ | ❌ | Register variables to a dedicated observation window |
| Breakpoints / single step | ✅ | ✅ | ❌ | ✅ | ❌ | Studio has DAP adapter, LD not wired |
| Online change (download while running) | ✅ | ✅ | 🟡 | ✅ | ❌ | Runtime has hot-swap, editor not wired |
| Sampling trace / waveform | ✅ | ✅ | ❌ | ✅ | ❌ | Has Scope View widget, not wired to LD |
| Simulation linkage | ✅ Simulator3 | ✅ | ❌ | ✅ PLCSIM | 🟡 | SimulationHarness exists, not integrated with editor |

**Integration path**: reuse the existing Runtime IPC / SignalBridge (`crates/OpenDIADS-runtime-client`), monitoring skeleton (`monitoring` state + `monitorValues` + `ld-edge--active`/`ld-value-badge` CSS). This is the watershed of "looks like an industrial editor".

### 5.2 Project structure / engineering tree (Project Management)

| Feature | Mitsubishi | CODESYS | OpenPLC | Siemens | Current |
|------|:---:|:---:|:---:|:---:|:---:|
| Multi-POU engineering tree (Programs/FBs/Functions) | ✅ | ✅ | ✅ | ✅ OB/FB/FC | ❌ Single .ld file |
| Global/local variable declaration table | ✅ | ✅ | ✅ | ✅ Label table | ❌ Variables inlined on elements |
| IEC data-type declaration | ✅ | ✅ | ✅ | ✅ | ❌ No types |
| I/O device mapping (%I/%Q/%M/%D) | ✅ | ✅ | ✅ | ✅ Hardware config | ❌ Label names only |
| Hardware configuration diagram | ✅ | ✅ | ❌ | ✅ | ❌ (simulation-focused, different scope) |
| Engineering tree ↔ editor bidirectional positioning | ✅ | ✅ | ✅ | ✅ | ❌ |

**This is the "engineering" weakness we most need to fill** — a single-file model cannot support a real PLC project.

### 5.3 Navigation / find

| Feature | Mitsubishi | CODESYS | OpenPLC | Siemens | Current |
|------|:---:|:---:|:---:|:---:|:---:|
| Find/replace (variables/instructions) | ✅ | ✅ | 🟡 | ✅ | 🟡 Has Find, no Replace |
| Cross-reference + jump to definition | ✅ | ✅ | 🟡 | ✅ | 🟡 Has CrossRef, no jump |
| Bookmarks | ✅ | ✅ | ❌ | ✅ | ❌ |
| Jump to network number | ✅ | ✅ | ❌ | ✅ | ❌ |
| Comment display toggle (multi-language) | ✅ 16 languages | ✅ | ❌ | ✅ | ❌ |

### 5.4 Editing UX

| Feature | Mitsubishi | CODESYS | OpenPLC | Siemens | Current |
|------|:---:|:---:|:---:|:---:|:---:|
| Multi-select + batch delete/move | ✅ | ✅ | 🟡 | ✅ | ❌ (A5 planned) |
| Shortcut customization | ✅ | ✅ | ❌ | ✅ | ❌ |
| Continuous copy-paste (device number increment) | ✅ | ✅ | ❌ | ✅ | ❌ |
| Embedded ST expression box (Ctrl+B) | ✅ | ✅ | ❌ | ✅ | ❌ |
| F-key quick-place (F3=F contact, F8=box) | ❌ | ✅ | ❌ | ✅ | ❌ |
| Quick contact-type switching (/ key) | ✅ | ✅ | ❌ | ✅ | ❌ |
| Drag variable → auto-generate NO contact | ✅ | ✅ | ❌ | ✅ | ❌ |
| F1 instruction help | ✅ | ✅ | ❌ | ✅ | ❌ |

### 5.5 Instruction set

| Feature | Mitsubishi | CODESYS | OpenPLC | Siemens | Current |
|------|:---:|:---:|:---:|:---:|:---:|
| Jump / CALL / label | ✅ | ✅ | ❌ | ✅ | ❌ (A6 jump label planned) |
| MOVE data transfer | ✅ | ✅ | ✅ | ✅ | ❌ |
| Timer TON/TOF/TP | ✅ | ✅ | ✅ | ✅ | ✅ (TON/TOF/TP) |
| Accumulating timer TONR | ✅ | ✅ | ❌ | ✅ | ❌ |
| Counter CTU/CTD | ✅ | ✅ | ✅ | ✅ | ✅ |
| Bidirectional counter CTUD | ✅ | ✅ | 🟡 | ✅ | ❌ |
| Compare / arithmetic | ✅ | ✅ | ✅ | ✅ | ✅ |
| Math ABS/SQRT/INV | ✅ | ✅ | ✅ | ✅ | ❌ |
| EN/ENO | ✅ | ✅ | ✅ | ✅ | ✅ |
| Generic parameterized box (F8 post-input type names) | ✅ | ✅ | ❌ | ✅ | ❌ |
| MCR master control zone | ✅ | ✅ | ❌ | ✅ | ❌ |
| Nested branches | ✅ ≤3 levels | ✅ | ❌ | ✅ ≤3 levels | ❌ |

### 5.6 Document / export / interoperability

| Feature | Mitsubishi | CODESYS | OpenPLC | Siemens | Current |
|------|:---:|:---:|:---:|:---:|:---:|
| PLCopen XML import/export | ❌ | ✅ | ✅ | ❌ | ❌ |
| Print / PDF | ✅ | ✅ | ❌ | ✅ | ❌ |
| Device-comment CSV export | ✅ | ✅ | ❌ | ✅ | ❌ |
| Library import (.lib) | ✅ | ✅ | ✅ | ✅ | ❌ |
| Version management | ✅ Proprietary | 🟡 | 🟡 | ✅ Proprietary | ✅ Git (.ld=JSON) |

---

## 6. Where we already surpass commercial editors (keep)

- **Topological insertion-point model (D112)** — CODESYS-style, less visual clutter than Mitsubishi free grid, OpenPLC pure grid
- **▲▼ branch-marker one-key branching** — more intuitive than Mitsubishi arrow-key line drawing, Siemens Open/Close Branch instruction
- **Real-time validation** (500ms debounce) — compile-time errors highlighted, OpenPLC only reports at compile time
- **Minimap** — most of the four vendors lack it
- **Git-friendly format** (.ld as JSON) — better than Mitsubishi/Siemens proprietary binary
- **IEC 61131-3 standard `%I/%Q` addressing** — better than Mitsubishi X/Y raw addressing
- **Web-native + Playwright testable** — Mitsubishi/Siemens are Win32 proprietary UI, cannot be automated
- **Graph-as-data** (topological structure storage) — foundation for future ST↔LD bidirectional conversion

---

## 7. Remediation plan

### 7.1 Features

| Priority | Item | Reuse foundation | Effort |
|:---:|-----|---------|:---:|
| **P0** | Runtime real-time monitoring integration (real-contact highlight + value badge + active line) | Monitoring skeleton, Runtime IPC/SignalBridge, `ld-edge--active` CSS | Medium |
| **P0** | PLCopen XML import/export (interoperability with CODESYS/OpenPLC) | `.ld` as JSON, map XML 2.0 | Medium |
| **P0** | Variable/label table + IEC types (global/local) | variable-utils existing | Medium |
| **P1** | Instruction expansion (jump/label, MOVE, nested branches, TONR/CTUD, generic box) | IL compiler supports jumps, LD→IL can map | Medium |
| **P1** | Find/replace + bookmarks + jump network | Find/CrossRef existing | Small |
| **P2** | Print / PDF / CSV export | React Flow frame-splitting render | Small |

### 7.2

- **Instruction palette** (drag-and-drop placement) — replaces the plain toolbar, aligned to CODESYS/TIA instruction tree
- **Multi-element select + batch delete/move** (A5 planned)
- **Property panel enhancement** — selected element shows type/variable/comment, editable
- Minimap, zoom, grid already exist

### 7.3 Operation logic

- **F-key quick-place** (F3=NO, F4=NC, F7=coil, F8=box) — TIA style
- **Drag variable → auto-generate NO contact** (TIA feature)
- **Shortcut customization** (import/export config)
- **Embedded ST expression** (Ctrl+B) — complex logic written directly in ST
- **Continuous paste** (device-number increment) — Mitsubishi feature

### 7.4 Project management (engineering tree)

- **Multi-POU engineering tree**: Programs / FBs / Functions / GVL (global variable list), aligned to IEC 61131-3 organizational structure
- **Variable/label table**: global + local, type declaration, IEC data types
- **I/O mapping**: `%I/%Q/%M/%D` device allocation table
- **Engineering tree ↔ editor bidirectional positioning**: click tree node to jump network, click element to reverse-locate its POU
- **Version management**: Git (.ld as JSON, naturally diff-friendly) — already better than commercial proprietary formats

---

## 8. Implementation roadmap (ordered by maximum impact)

| Stage | Content | Value |
|:---:|------|------|
| **1** | Wire Runtime real-time monitoring | Watershed — "looks like an industrial editor" |
| **2** | Multi-POU engineering tree + variable table | Prerequisite for projectization |
| **3** | PLCopen XML import/export | IEC interoperation, P0 compliance |
| **4** | Instruction expansion (jump/label/MOVE/nested branch) | Expressiveness |
| **5** | Find/replace + bookmarks | Navigation efficiency |
| **6** | Editing UX polish (F-key, multi-select batch, shortcut customization) | Productivity |

---

## 9. Planned-item cross-reference (existing TODOs in code)

The following are already marked as planned in the task list / memory, corresponding to the gap items in this document:

- **A5**: multi-element select + batch delete (deleteElements) → §7.2 / §5.4
- **A6**: network-level operations + arrow-marker new network + jump label + Outcom → §5.5 / §7.3
- **P1**: find/cross-reference → §5.3 (partially done)
- **P2**: real-time validation/jump/monitoring mode → §5.1 (monitoring skeleton exists)

---

## 10. References

- `docs/reference/siemens.md` — Siemens TIA Portal product analysis
- `docs/reference/openplc.md` — OpenPLC product analysis (v3 Beremiz / v4 Electron)
- `docs/reference/codesys.md` — CODESYS product analysis
- `docs/reference/ld-editor-ui-spec.md` — LD editor UI spec (CODESYS/TwinCAT/TIA/OpenPLC)
- `the donor's ladder-logic-editor reference (not ported; see ld-editor-ui-spec.md)` — cdilga/ladder-logic-editor reference (ST↔LD bidirectional conversion + simulation)
- `theia-extensions/OpenDIADS-ld-editor/` — current LD editor source