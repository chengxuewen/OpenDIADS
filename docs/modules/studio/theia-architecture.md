# OpenDIADS Studio Theia Architecture

> Updated: 2026-07-22
> **Reference scoping (2026-12-09, D119 frozen route)**: this describes the reference
> design's Studio (Eclipse Theia 1.73), not this repo — our Studio track is frozen
> (D119, CLI-first). D-ids below (D71/D110/D117/D119) are reference decision ids.
> Revised: 2026-09-23, aligned to current state per D110 (GLSP→React Flow) / D117 (HMI designer removal)

## Architecture Overview

OpenDIADS Studio is built on Eclipse Theia 1.73, adopting an Electron + Browser dual-rendering mode. The frontend uses Theia Workbench (Monaco Editor + React Flow graphical editor, D110 superseded the earlier GLSP), and the backend bridges to the Rust Runtime through napi-rs.

```
┌────────────────────────────────────────────────────────────────┐
│  Theia Frontend (Electron Renderer / Browser)                  │
│  ┌─────────┐ ┌──────────┐ ┌────────────┐ ┌───────────┐         │
│  │ Monaco  │ │ GLSP     │ │ Custom     │ │ Theia     │         │
│  │ Editor  │ │ Editor   │ │ React      │ │ Widgets   │         │
│  │ (ST/IL/ │ │ (LD/FBD) │ │ Widgets    │ │ (Tree,    │         │
│  │ G-code/ │ │          │ │ (HMI/Scope)│ │  Panel)   │         │
│  │ SFC)    │ │          │ │            │ │           │         │
│  └─────────┘ └──────────┘ └────────────┘ └───────────┘         │
├────────────────────────────────────────────────────────────────┤
│  Theia Backend (Node.js)                                       │
│  ┌──────────────────────────────────────────────────────────┐  │
│  │  OpenDIADS Bridge Service (napi-rs)                      │  │
│  │  · compile_st / compile_ld / compile_il / compile_fbd    │  │
│  │  · compile_sfc / compile_gcode                           │  │
│  │  · controller_start / stop / health                      │  │
│  │  · deploy_program / deploy_hmi_layout                    │  │
│  │  · read_signal / signal_snapshot                         │  │
│  │  · debug_* (9 commands) / sim_* (3 commands)             │  │
│  │  · open_project / load_hmi_layout / save_hmi_layout      │  │
│  └──────────────────────────────────────────────────────────┘  │
├────────────────────────────────────────────────────────────────┤
│  Rust Runtime (separate process / worker_thread)               │
│  · Controller (5-step RT cycle) · Agent (proc. orchestration)  │
│  · IPC Server (UDS 24 methods, 0x01-0x18) · Compilers 6+CNC    │
│  · Modbus/HART adapters · DAP Debug Adapter                    │
└────────────────────────────────────────────────────────────────┘
```

## Directory Structure

```
apps/studio-theia/            # Theia application root
├── package.json              # dependencies @theia/* 1.73.0 + extensions
├── src/                      # frontend entry
├── lib/                      # compiled output (backend/electron-main.js)
├── e2e/                      # Playwright end-to-end tests
└── electron-builder.yml      # Electron packaging config

theia-extensions/             # 9 Theia extensions (hmi-designer removed with D117; ld/fbd-glsp changed to *-editor with D110)
├── opendiads-core/           # core extension: menu, theme, command palette
├── opendiads-backend/        # backend services: JSON-RPC proxy + RBAC + audit
├── opendiads-st-editor/      # ST Monaco Editor (Monarch token + completion)
├── opendiads-il-editor/      # IL Monaco Editor
├── opendiads-gcode-editor/   # G-code Monaco Editor
├── opendiads-sfc-editor/     # SFC Monaco Editor (text mode)
├── opendiads-ld-editor/      # LD React Flow editor (D110, original opendiads-ld-glsp removed)
├── opendiads-fbd-editor/     # FBD React Flow editor (D110, original opendiads-fbd-glsp removed)
├── opendiads-debug/          # debug panel (DAP adapter for Theia Debug API)
└── workshop-playground/      # development workshop

crates/opendiads-theia-bridge/  # napi-rs binding layer (reference-design path; no such crate in this repo)
├── src/lib.rs                # ~25 napi-rs functions
├── index.d.ts                # TypeScript type declarations
├── index.js                  # JS binding entry (multi-platform auto-select)
├── index.darwin-x64.node     # macOS x64 native binary
└── __tests__/                # napi-rs tests
```

## Key Extensions in Detail

### opendiads-core
Theia extension entry point, responsible for:
- Registering menu and toolbar contribution points
- Injecting the OpenDIADS theme (industrial gray palette + ISA-101 semantic status colors)
- Mode system (Edit/Debug/Commissioning Mode)
- inversify DI registration

### opendiads-backend
Backend service layer (`BackendApplicationContribution`), running in the Node.js main process:
- Loading the napi-rs native module (`require('@opendiads/theia-bridge')`)
- JSON-RPC proxy (Frontend ↔ Rust Runtime)
- Schema validation (parameter format validation)
- RBAC middleware (6-role permission check)
- Rate limiting (preventing API abuse)
- Audit log (records all napi-rs calls)

### GLSP Editors (LD / FBD) —— ⛔ This subsection is a pre-D110 historical design (now *-editor is a React Flow implementation, retained as M2 reference draft)
Each GLSP editor contains:
- **GModel** (`src/gmodel/`): graphical model type definitions (ContactNode, CoilNode, PowerRail, WireConnection, ANDNode, ORNode, FunctionBlockNode, etc.)
- **Server** (`src/server/`): GLSP operation handling (CreateContact, DeleteElement, ReconnectWire, MoveRung, etc.)
- **Tool palette** (`src/tool-palette/`): toolbar presets (NO/NC contacts, coils, negation, FB placeholder, etc.)
- **Property view** (`src/property-view/`): property panel (variable names, comments, negation flags, Pin types)

The LD editor compiles via IL text conversion: LD GModel → IL text → HalProgram.

### Monaco Editors (ST / IL / G-code / SFC)
Each text editor contains:
- **Monarch tokenizer**: IEC 61131-3 / RS274 syntax highlighting
- **Completion provider**: keyword completion, variable completion, function block completion
- **Diagnostics**: napi-rs bridges Rust compiler errors → Monaco markers

## napi-rs Bridge Architecture

```
Theia Backend (Node.js)
  │
  │  require('@opendiads/theia-bridge')
  ▼
index.js (multi-platform .node binary selection)
  │
  │  napi-rs FFI (zero serialization overhead)
  ▼
opendiads-theia-bridge.darwin-x64.node
  │
  │  Rust libraries (static linking)
  ▼
├── opendiads-hal-binding-gen   # ST compiler
├── opendiads-il-compiler       # IL compiler
├── opendiads-ld-compiler       # LD compiler
├── opendiads-fbd-compiler      # FBD compiler
├── opendiads-sfc-compiler      # SFC compiler
├── opendiads-controller-client # UDS IPC client
└── serde_json                 # JSON serialization
```

Function mapping: 34 Tauri commands → ~25 napi-rs functions (merge similar commands)
- `compile_st` / `compile_ld` / `compile_il` / `compile_fbd` / `compile_sfc` / `compile_gcode`
- `deploy_program` / `deploy_hmi_layout` / `load_hal_config`
- `read_signal` / `signal_snapshot` / `health_query`
- `controller_start` / `controller_stop` / `controller_health`
- `debug_*` (9 debug commands)
- `sim_*` (3 simulation commands)
- `open_project` / `read_project_file` / `load_hmi_layout` / `save_hmi_layout`

## Communication Flow

```
User operation (Frontend)
  │
  │  JSON-RPC over WebSocket (built into Theia)
  ▼
OpenDIADSBackendService (Node.js)
  │
  │  RBAC check → Schema validation → Rate limiting
  ▼
napi-rs function call (sync/async)
  │
  ├─ Compile: call Rust compiler library directly (in-process, <10ms)
  │  compile_st(source) → HalProgram JSON
  │
  ├─ Control: establish UDS connection via opendiads-controller-client
  │  read_signal() → UDS → Controller → HalValue JSON
  │
  └─ Debug: connect DAP adapter via UDS
     debug_step() → UDS → DAP Adapter → state JSON
```

## Technology Stack

| Layer | Technology | Version |
|----|------|------|
| Theia Framework | `@theia/core` | 1.73.0 |
| Editor | Monaco Editor | built into @theia/monaco |
| Graphical editor | Eclipse GLSP | built into theia-extensions |
| Electron | electron | 39.8.7 |
| Rust bridge | napi-rs | 3.x (napi4) |
| Rust compilers | opendiads-*-compiler | workspace crates |
| UI rendering | ECharts + react-rnd | 5.6.0 / 10.5.3 |
| Testing | Playwright | 1.61.1 |
