# Eclipse Theia — Industrial IDE Platform Analysis

> Data sources: Eclipse Theia official website, GitHub repository (theia-ide/theia, 20K+ stars), official documentation, OpenDIADS Theia migration experience, community cases (Espressif IDF, YottaDB, Neuron Automation)

## 1. Product Profile

| Dimension | Content |
|------|------|
| **Full name** | Eclipse Theia — Cloud & Desktop IDE Framework |
| **Type** | IDE platform/framework (not an IDE, a tool for building IDEs) |
| **Developer** | Eclipse Foundation + TypeFox + Ericsson + ARM + STMicroelectronics + TI + Samsung |
| **Language** | TypeScript |
| **License** | EPL-2.0 / GPL-2.0 with Classpath Exception |
| **First release** | 2017 (Eclipse Theia 1.0: 2020) |
| **Current version** | 1.73.x (2025-2026) |
| **GitHub Stars** | 20,000+ |
| **Website** | https://theia-ide.org |

### Positioning

Eclipse Theia is a **framework for building IDEs**, not an IDE product. Its design goal is to let enterprises and open-source projects build customized development tools (IDE/Tool) on top of Theia, supporting both desktop (Electron) and Web browser operation from a single shared codebase.

### Relationship with VS Code

Theia and VS Code have a **collaborative relationship**, not a competitive one:
- **Shared Monaco Editor**: Theia directly uses VS Code's text editor core
- **Compatible with VS Code extension API**: Can run VS Code extensions (via the Open VSX Registry)
- **Not compatible with VS Code configuration**: Theia uses its own DI container and configuration system
- **Different architecture**: Theia was designed Web-native from scratch, VS Code was originally designed for Electron and added Web support later

## 2. Technical Characteristics

### 2.1 Core Technology Stack

| Component | Technology | Notes |
|------|------|------|
| **Frontend framework** | TypeScript + CSS + PhosphorJS Widgets | Widget-based UI, supports Dock Panel / Tab / Sidebar |
| **Backend runtime** | Node.js | Express HTTP + WebSocket + JSON-RPC |
| **Dependency injection** | InversifyJS | Enterprise-grade DI container, supports decorators + ContainerModule |
| **Editor** | Monaco Editor | Same core as VS Code |
| **Graphic editor** | Eclipse GLSP + Sprotty | Graphical/diagram editor framework (ladder diagram, function block diagram) |
| **Language service** | LSP (Language Server Protocol) | Shares language services with VS Code extensions |
| **Debugging** | DAP (Debug Adapter Protocol) | Shares the debug protocol with VS Code |
| **Desktop shell** | Electron | macOS / Windows / Linux |
| **Web shell** | Pure browser (DOM + WebSocket) | No installation needed, direct browser access |
| **Plugin system** | VS Code Extension API compatible | Install extensions via the Open VSX marketplace |
| **Extension system** | Theia Extension (own) | Deep integration into the DI container, core components replaceable |

### 2.2 Architecture Layers

```
┌─────────────────────────────────────────────────────┐
│                 Theia Frontend                       │
│  ┌──────────┐ ┌───────────┐ ┌──────────┐ ┌───────┐  │
│  │ Monaco   │ │ Sprotty    │ │ Custom   │ │ Theia │  │
│  │ Editor   │ │ (GLSP)     │ │ Widgets  │ │ Shell │  │
│  └──────────┘ └───────────┘ └──────────┘ └───────┘  │
│  ┌──────────────────────────────────────────────┐    │
│  │        InversifyJS DI Container              │    │
│  └──────────────────────────────────────────────┘    │
├─────────────────────────────────────────────────────┤
│              JSON-RPC / REST / WebSocket              │
├─────────────────────────────────────────────────────┤
│                 Theia Backend                        │
│  ┌──────────┐ ┌───────────┐ ┌───────────────────┐   │
│  │ File     │ │ Language  │ │ Debug / Task      │   │
│  │ System   │ │ Servers   │ │ Management        │   │
│  └──────────┘ └───────────┘ └───────────────────┘   │
│  ┌──────────────────────────────────────────────┐    │
│  │     Extension Host (VS Code Extensions)      │    │
│  └──────────────────────────────────────────────┘    │
│  ┌──────────────────────────────────────────────┐    │
│  │     napi-rs Bridge (Rust Native Modules)     │    │
│  └──────────────────────────────────────────────┘    │
├─────────────────────────────────────────────────────┤
│              Electron / Browser Shell                │
└─────────────────────────────────────────────────────┘
```

### 2.3 DI Container and Extension System

Theia's extension system is built on the **InversifyJS** dependency injection container:

```typescript
// Extension registration example — Frontend Module
export default new ContainerModule((bind) => {
    // Bind frontend application contribution point
    bind(FrontendApplicationContribution).to(MyContribution);
    // Bind Widget factory
    bind(WidgetFactory).toDynamicValue(ctx => ({
        id: 'my-widget',
        createWidget: () => ctx.container.get(MyWidget)
    }));
    // Bind command contribution
    bind(CommandContribution).to(MyCommands);
});
```

**Key design principles**:
- Each extension is a `ContainerModule`
- Declarative configuration via `@injectable()` and `@inject()`
- `FrontendApplicationContribution` is the main lifecycle hook
- Supports the `peerDependencies` mechanism to share the core library (@theia/core)

### 2.4 Dual-End Architecture (Desktop + Browser)

Theia supports two run modes:

| Mode | Shell | File system | Native capability | Applicable scenario |
|------|----|---------|---------|---------|
| **Desktop** | Electron | Local fs | Full (native dialogs/menus/process management) | Developer desktop IDE |
| **Browser** | Browser DOM | REST/WebSocket remote | Limited (needs polyfill) | Cloud IDE / embedded Web panel |

**Key implementation**:
- Switch via `theia.target` configuration (`"browser"` / `"electron"`)
- Frontend code adapts to different platforms through the `@theia/core` abstraction layer
- Backend always runs on Node.js (local process for desktop, remote service for browser)

### 2.5 GLSP — Graphical Language Server Protocol

GLSP (Graphical Language Server Protocol) is the framework in the Theia ecosystem for **graphical/diagram editors**:

```
Client (Browser/Electron)          Server (Node.js/Java)
┌───────────────────────┐         ┌────────────────────┐
│  Sprotty (SVG rendering) │◄─JSON─►│  GLSP Server        │
│  GLSP Client           │  RPC   │  ├ ModelState       │
│  Theia Integration     │         │  ├ GModelFactory    │
│  Diagram Widget        │         │  ├ OperationHandlers│
└───────────────────────┘         │  └ SourceModelStorage│
                                  └────────────────────┘
```

**Core concepts** (GLSP 2.x):
- **GModel (Graphical Model)**: abstract representation of diagram elements (GGraph, GNode, GEdge, GLabel)
- **SourceModelStorage**: persistence of the source model (e.g. .ld JSON)
- **GModelFactory**: conversion from source model → GModel
- **OperationHandler**: handles user operations (create/delete/move nodes)
- **DiagramModule**: DI container binding configuration
- **ToolPaletteItemProvider**: custom tool palette items

**Key lessons (from OpenDIADS)**:
- `@eclipse-glsp/sprotty` is GLSP's fork of Sprotty, using different DI Symbols
- Imports must come from `@eclipse-glsp/sprotty` rather than `sprotty` (otherwise view registration is invisible)
- Framework actions such as `StatusAction`, `SetDirtyStateAction` need a registered no-op handler
- GLSP server stdout is consumed by the port discovery mechanism, debugging requires `console.error()` (stderr)

### 2.6 Extension Compatibility with VS Code

| Compatibility dimension | Status | Notes |
|-----------|:----:|------|
| Monaco Editor API | ✅ Full | Same core |
| LSP language service | ✅ Full | Standard protocol |
| DAP debugging | ✅ Full | Standard protocol |
| VS Code Extension API | 🟡 Partial | Core API compatible, some advanced APIs missing |
| Open VSX extension marketplace | ✅ Supported | Can install extensions in the registry |
| VS Code configuration files | ❌ Not compatible | Uses an independent configuration system |
| Keybindings | ✅ Compatible | Supports keybindings.json |

## 3. Feature Overview

### 3.1 Out-of-the-box IDE Features

Theia provides the following general IDE features (customizable/replaceable):

- **Workspace management**: file tree, multi-root workspace, file search
- **Editor**: Monaco (text), GLSP (graphical), custom Widget
- **Terminal**: xterm.js integrated terminal
- **Debugging**: DAP debug panel (variables/breakpoints/call stack)
- **SCM**: Git integration (diff/staging/commit)
- **Problems panel**: Diagnostics (errors/warnings/info)
- **Output panel**: log output
- **Tasks**: Task system (build/test/run)
- **Command palette**: Command Palette (Ctrl+Shift+P)
- **Keybindings**: configurable keybinding system
- **Theme**: Dark/Light themes + custom
- **Layout**: Dock Panel (draggable/splittable/closable panels)
- **Notifications**: Toast notification system
- **Preferences**: Preference system (user/workspace level)

### 3.2 Extension Capabilities

Theia's extension system goes deeper than VS Code's:

| Capability | Notes |
|------|------|
| **Replace core components** | Can replace built-in Theia components such as Shell, menu bar, status bar |
| **Custom Widget** | Create fully custom panels (not WebView) |
| **DI container extension** | Inject custom services via `ContainerModule` |
| **Contribution points** | `FrontendApplicationContribution`, `CommandContribution`, `MenuContribution` |
| **Protocol extension** | Can extend the JSON-RPC protocol to add custom services |

## 4. Current State and Ecosystem

### 4.1 Adopters

| Project/Company | Use | Theia version |
|----------|------|-----------|
| **Espressif IDF** | ESP32 development IDE (official) | 1.x |
| **Eclipse Dirigible** | Low-code development platform | 1.x |
| **YottaDB Dashboard** | Database management panel | 1.x |
| **Neuron Automation** | IEC 61131-3 industrial programming | 1.x |
| **Eclipse GLSP** | Graphical language server platform | 1.73+ |
| **OpenDIADS Studio** | Industrial control IDE | 1.73.0 |
| **STMicroelectronics** | Embedded development tool | 1.x |
| **TI (Texas Instruments)** | Embedded development tool | 1.x |
| **Arm** | Embedded development IDE | 1.x |
| **Samsung** | IoT development tool | 1.x |

### 4.2 Ecosystem Maturity

- **Core stable**: 1.73.x series stable, API essentially frozen
- **Active community**: managed by the Eclipse Foundation, contributions from multiple enterprises
- **Extension ecosystem**: Open VSX compatible, access to 3,000+ VS Code extensions
- **Complete documentation**: rich API docs, migration guides, sample projects
- **GLSP maturity**: 2.x stable, supports dual-language server side Java + Node.js

## 5. Market Positioning

### 5.1 Competitive Landscape

| Platform | Positioning | License | Web-native | Industrial applicability |
|------|------|--------|:--------:|:--------:|
| **VS Code** | General IDE product | MIT | 🟡 Limited | Medium (needs many extensions) |
| **Eclipse Theia** | IDE framework | EPL-2.0 | ✅ Native | **High** (deeply customizable) |
| **Eclipse RCP** | Rich client framework | EPL-1.0 | ❌ Desktop | High (used by CODESYS/Beckhoff) |
| **IntelliJ Platform** | IDE platform | Apache 2.0 | ❌ Desktop | Low (Java tech stack) |
| **CodeBlitz** | VS Code Web fork | MIT | ✅ Web | Low (limited features) |

### 5.2 Advantages for Industrial Control IDE

Theia has unique advantages in the industrial control IDE domain:

1. **Deeply customizable**: can replace/extend core components to implement industrial-specific editors (ladder diagram, function block diagram)
2. **Web-native**: meets cloud deployment + browser access needs (remote monitoring, cloud programming)
3. **GLSP integration**: native support for graphical editors, suitable for ladder diagram/function block diagram/sequential function chart
4. **VS Code ecosystem compatibility**: can reuse 3000+ extensions (Git, containers, LSP)
5. **Enterprise-grade DI container**: InversifyJS supports complex modular architectures

## 6. Product Highlights

### 6.1 Web-native Architecture

Theia was designed Web-native from day one:
- Frontend/backend separation (JSON-RPC communication)
- Browser end requires no software installation
- Desktop end provides a native experience via the Electron shell
- The same codebase supports both Web and Desktop

### 6.2 Deep Extensibility

Extension capabilities deeper than VS Code's:
- Replace Shell/menu bar/status bar
- Custom Widget (not iframe/WebView)
- Custom DI service registration
- Custom protocols and communication methods

### 6.3 GLSP Diagram Editor

Eclipse GLSP is a unique advantage of the Theia ecosystem:
- Client-server architecture similar to LSP
- Supports complex diagram editing (ladder diagram, function block, state machine)
- Server side can be Java or Node.js
- Supports Undo/Redo, drag-and-drop, connection, validation

### 6.4 Enterprise-grade Dependency Injection

InversifyJS DI container:
- Declarative service registration (@injectable / @inject)
- ContainerModule modularization
- Singleton/Transient scope control
- Symbol-based identifiers (avoid naming conflicts)

## 7. Reference Value for OpenDIADS

### 7.1 Architecture Decision Reference

| OpenDIADS decision | Theia reference value | Rating |
|-------------|--------------|:----:|
| **D71: Tauri→Theia migration** | Validates the Web-native architecture choice | ✅ Validated |
| **D97: Module Symbols uniqueness** | Symbol-based DI must guarantee a singleton | ✅ Validated |
| **GLSP import path** | Must import from `@eclipse-glsp/sprotty` | ✅ Validated |
| **Dual-end architecture** | PC+Web coexistence proven feasible | ✅ Validated |

### 7.2 Technical Pattern Borrowing

1. **DI container pattern**: Theia's `ContainerModule` + `@injectable()` pattern is the foundation of the OpenDIADS Studio extension system
2. **GLSP diagram editing**: GLSP 2.x's `DiagramModule` → `SourceModelStorage` → `GModelFactory` → `OperationHandler` pipeline is the core architecture of the LD/FBD editors
3. **Dual-end deployment**: `theia.target = "browser"` + Electron shell pattern realizes PC+Web coexistence in the style of SiYuan Notes
4. **Extension compatibility**: Open VSX compatibility provides the OpenDIADS Studio with an ecosystem foundation of 3000+ extensions

### 7.3 Pitfalls and Lessons

1. **Module duplication (D97)**: extending `@theia/core` in node_modules causes duplicate DI Symbols, silently failing
2. **GLSP CJS export**: `@eclipse-glsp/sprotty` re-exports via CJS `__exportStar`, after esbuild bundling some features may be undefined
3. **GLSP server logging**: stdout is consumed by port discovery, debugging requires stderr
4. **GLSP action handler**: `StatusAction`, `SetDirtyStateAction` need an explicitly registered handler
5. **Browser Token validation**: requires patching `WsRequestValidator` and Socket.IO `allowRequest` to support browser mode

### 7.4 Product Strategy Implications

1. **Focus on domain features**: the Beckhoff lesson — do not build your own IDE, use a mature Shell, concentrate resources on the IEC 61131-3 editor and Runtime debugging
2. **Open ecosystem**: compatible with the VS Code extension ecosystem, lowering user migration cost
3. **Dual-end strategy**: Desktop for development/debugging, Web for Hub integration/remote monitoring
4. **GLSP migration**: migrate from custom React+SVG to the real GLSP architecture, gaining Undo/Redo, command framework, and other capabilities

> **Document version**: v1.0
> **Generated date**: 2026-07-30
> **Reference sources**: Eclipse Theia official website, GitHub repository, OpenDIADS Theia migration document (D71), OpenDIADS GLSP debugging experience