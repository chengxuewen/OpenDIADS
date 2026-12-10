# OpenDIADS Studio Plugin Architecture Design

> Provenance: reference-port from the donor corpus (see `PROVENANCE.md`); donor design, not an OpenDIADS ruling surface.


> ⚠️ **Deprecated** — The PluginRegistry + CommandRegistry + PanelSystem + PlatformAdapter four-layer architecture described in this document has been superseded by the Tool+Slot+Mode architecture, which in turn has been superseded by the Eclipse Theia migration plan.
>
> **Successor document** (in the reference design's tree; no such path in this repo): the 2026-07-21 Studio Theia migration design
>
> This document is retained as a historical record of the D58 decision.


> Generated: 2026-07-19 (deprecated 2026-07-21)
> Dependent decisions: D58 (PluginRegistry + CommandRegistry + PlatformAdapter + PanelSystem), D59 (PC/Web dual mode)
> Referenced architecture: VS Code Extension API (`docs/reference/vscode.md`)
> Design goal: build a pluggable editor platform for OpenDIADS Studio, supporting PC (Tauri) and Web dual-mode deployment

## 0. Current State Matrix (2026-07-20)

Four-layer architecture implementation completeness:

| Layer | Design status | Implementation status | Code location | Compliance |
|---|:---:|:---:|------|:---:|
| PluginRegistry | ✅ Design complete | ❌ Zero code | — | — |
| CommandRegistry | ✅ Design complete | 🟡 Skeleton (897 lines) | `packages/studio-core/src/commands/` | ❌ Not wired into App.tsx |
| PanelSystem | ✅ Design complete | ❌ Zero code | Panels hard-coded in `apps/studio/src/App.tsx:300-395` | — |
| PlatformAdapter | ✅ Design complete | 🟡 Implemented (578 lines) | `apps/studio/src/platform/` | ❌ Not wired: 57 files directly import @tauri-apps/* |

**Current panel rendering mode**: App.tsx uses `langMode` state + nested ternary operators to render panels directly (rather than through PluginRegistry/PanelSystem).

**Key gaps** (see §8 implementation status for details):
- PluginRegistry: zero code. No manifest scanning, lifecycle, activate/deactivate
- PanelSystem: zero code. 5-region layout engine not implemented
- PlatformAdapter: 578 lines of code idle. App.tsx lines 2-4 directly import `@tauri-apps/api/core`
- HMI deployment pipeline: IPC 0x17 backend ready, but Studio lacks a deploy button and Tauri command
- Role::HMI: D64 decision declared but enum value not added

---

## 1. Four-Layer Architecture

```
┌──────────────────────────────────────────────────────────────────────┐
│                       OpenDIADS Studio Shell                         │
│                                                                      │
│  ┌─────────────┐  ┌──────────────────┐  ┌──────────────────────────┐ │
│  │ Plugin      │  │ Command          │  │ Panel                    │ │
│  │ Registry    │  │ Registry         │  │ System                   │ │
│  │             │  │                  │  │                          │ │
│  │ · manifests │  │ · namespace.cmd  │  │ · layout engine          │ │
│  │ · lifecycle │  │ → Platform.invoke│  │ · PanelDescriptor[]      │ │
│  │ · activate  │  │ → Rust handler   │  │ · view container mgmt    │ │
│  └──────┬──────┘  └────────┬─────────┘  └────────────┬─────────────┘ │
│         │                  │                         │               │
│         └──────────────────┼─────────────────────────┘               │
│                            │                                         │
│  ┌─────────────────────────▼──────────────────────────────────────┐  │
│  │                    PlatformAdapter                             │  │
│  │  · mode: "pc" | "web"                                          │  │
│  │  · capabilities: PlatformCapabilities                          │  │
│  │  · invoke / readTextFile / writeTextFile / dialogs             │  │
│  │  ┌──────────────────┐  ┌──────────────────┐                    │  │
│  │  │  PcAdapter       │  │  WebAdapter      │                    │  │
│  │  │  Tauri invoke()  │  │  fetch() HTTP    │                    │  │
│  │  │  Native FS       │  │  IndexedDB VFS   │                    │  │
│  │  └──────────────────┘  └──────────────────┘                    │  │
│  └─────────────────────────────────────────────────────────────────┘ │
└──────────────────────────────────────────────────────────────────────┘
```

| Layer | Responsibility | Implementation status | Dependencies |
|---|------|:---:|------|
| **PluginRegistry** | Plugin discovery (JSON manifests), metadata index, lifecycle management (activate/deactivate) | ❌ Zero code | PlatformAdapter (injected via PluginContext) |
| **CommandRegistry** | Namespace command registration, mapping to PlatformAdapter.invoke(), keybinding | 🟡 Skeleton exists, not wired into App.tsx | PlatformAdapter (invoke pipeline) |
| **PanelSystem** | Panel layout engine, PanelDescriptor collection, view container management | ❌ Zero code | React component tree, PluginRegistry (to get PanelDescriptor) |
| **PlatformAdapter** | PC/Web mode switching, capability degradation matrix, unified IO abstraction | 🟡 Implemented, not wired (57 files bypass it) | Tauri (PC) or browser API (Web) |
│  ┌─────────────┐  ┌──────────────────┐  ┌──────────────────────────┐ │
│  │ Plugin      │  │ Command          │  │ Panel                    │ │
│  │ Registry ❌  │  │ Registry 🟡      │  │ System ❌                │ │

**Key design decisions**:
- PluginRegistry and CommandRegistry are **pure frontend layer** (TypeScript), no dependency on Rust backend changes
- PlatformAdapter is the **only** `@tauri-apps/*` import point
- PanelSystem only manages panel layout/lifecycle; panel content is provided by plugins
- Reference VS Code's activate/deactivate pattern, minimize v1 API surface

---

## 2. StudioPlugin Interface

Mimics VS Code's `activate(context)` / `deactivate()` pattern.

### 2.1 PluginManifest

```typescript
interface PluginManifest {
  id: string;                    // "opendiads.hal-binding-gen" (lowercase, dot-separated)
  displayName: string;           // "ST Compiler"
  version: string;               // SemVer
  engines: { studio: string };   // minimum Studio version
  main: string;                  // Node.js/ES module entry (P1: static JSON manifest, no file import)
  browser?: string;              // Web mode alternative entry (P1: not enabled)
  activationEvents: ActivationEvent[];
  contributes?: PluginContributions;
}

type ActivationEvent =
  | `onLanguage:${string}`       // opening a specific language file
  | `onCommand:${string}`        // executing a command
  | `onView:${string}`           // panel expansion
  | `onProtocol:${string}`       // protocol adapter needed
  | `onStartupFinished`;         // after startup completes
```

**browser field**: the core mechanism of dual mode. Extensions can provide two entry points — `main` for PC (Tauri full capability), `browser` for Web (restricted browser environment).

### 2.2 StudioPlugin and PluginContext

```typescript
interface StudioPlugin {
  readonly manifest: PluginManifest;
  activate(context: PluginContext): Promise<void>;
  deactivate(): Promise<void>;
}

interface PluginContext {
  readonly pluginId: string;
  readonly platform: IPlatformAdapter;     // unified IO abstraction
  readonly commands: ICommandRegistry;      // command registry
  readonly panels: PanelRegistry;           // panel registry
  readonly extensionPath: string;
  readonly subscriptions: Disposable[];     // auto cleanup (VS Code pattern)
}
```

**Lifecycle**:

```
Manifest Scan (JSON files) → Contribution Index → UI Bootstrap
    → activationEvent triggered → import() + activate()
    → Running (subscriptions manage resources)
    → deactivate() → dispose subscriptions → unload
```

### 2.3 PluginContributions (Contribution Points)

```typescript
interface PluginContributions {
  languages?: LanguageContribution[];       // language definition ✅ implemented (6 languages hard-coded in App.tsx)
  commands?: CommandContribution[];          // command registration 🟡 CommandRegistry implemented, contribution registration mechanism missing
  panels?: PanelDescriptor[];               // panel registration ❌ zero code (App.tsx hard-coded rendering)
  toolbarActions?: ToolbarAction[];         // toolbar buttons ❌ zero code (App.tsx hard-coded HTML)
  settings?: Record<string, SettingDescriptor>; // configuration items ❌ zero code
  protocolAdapters?: ProtocolAdapterContribution[]; // protocol adapters ❌ zero code
}
```

### 2.3.1 Current Implementation Status

P1 phase registers plugins statically via JSON manifest files (Tauri does not support runtime dynamic module loading). The current implementation status of the 6 `contributes` types is shown in the comments above. Language definitions, command handling, and panel rendering are all hard-coded in `apps/studio/src/App.tsx:300-395`.

## 3. PlatformAdapter — PC/Web Dual Mode

### 3.1 Interface Definition

```typescript
interface IPlatformAdapter {
  readonly mode: 'pc' | 'web';
  readonly capabilities: PlatformCapabilities;

  // RPC — replaces invoke()
  invoke<T>(command: string, args?: Record<string, unknown>): Promise<T>;

  // File system
  readTextFile(path: string): Promise<string>;
  writeTextFile(path: string, content: string): Promise<void>;

  // Dialogs
  openFileDialog(options?: FileDialogOptions): Promise<string | null>;
  saveFileDialog(defaultName?: string): Promise<string | null>;

  // Project persistence (Web mode has no real file system)
  saveProject(id: string, data: ProjectBundle): Promise<void>;
  loadProject(id: string): Promise<ProjectBundle>;
}

interface PlatformCapabilities {
  readonly nativeFileSystem: boolean;   // PC: true, Web: false
  readonly nativeTerminal: boolean;     // PTY support
  readonly nativeProcess: boolean;     // child process management
  readonly localController: boolean;    // UDS direct controller
  readonly systemTray: boolean;         // system tray
  readonly notifications: boolean;      // desktop notifications
}
```

### 3.2 Capability Degradation Matrix

| Capability | PC (Tauri) | Web | Degradation strategy |
|------|:---:|:---:|------|
| RPC call | `invoke()` → Rust | `fetch('/api/invoke')` → HTTP | Zero modification, same signature |
| File system | Tauri FS plugin | IndexedDB VFS | Transparent adaptation |
| File dialog | Native OS | `<input type="file">` | Functionally equivalent |
| Terminal (PTY) | ✅ | ❌ Hidden | `capabilities.nativeProcess=false` → panel not mounted |
| Debug (DAP) | UDS | WebSocket | Protocol unchanged, transport differs |
| System tray | ✅ | ❌ Hidden | `capabilities.systemTray=false` |
| Desktop notification | OS Notification | ServiceWorker + toast | Degraded |
| Project persistence | File system directory | IndexedDB bundles | `saveProject/loadProject` adaptation |

### 3.3 Correspondence with VS Code Dual Mode

| VS Code strategy | OpenDIADS strategy |
|-------------|-------------|
| `IFileService` abstraction | `IPlatformAdapter.fs` methods |
| `ICommandService` | `IPlatformAdapter.invoke()` |
| `browser` extension entry field | `PluginManifest.browser` |
| `extensionKind: 'web'` | `capabilities` flags + degradation logic |
| vscode.dev limitation (no terminal/debugger) | capabilities-based panel conditional mounting |

---

## 4. CommandRegistry — Unified Command System

### 4.1 Interface Design

```typescript
interface ICommandDescriptor {
  id: string;                          // "compiler.st.compile"
  handler: (adapter: IPlatformAdapter, ...args: unknown[]) => Promise<unknown>;
  metadata: CommandMetadata;
  priority?: 'high' | 'normal' | 'low';
  precondition?: () => boolean;        // runtime gating (e.g. disable sim commands in Web mode)
}

interface CommandMetadata {
  label: string;                       // "Compile ST"
  description?: string;
  category: string;                    // "Compiler"
  keybinding?: string;                 // "Ctrl+Shift+B"
  aliases?: string[];                  // secondary command names
}
```

### 4.2 Command Classification System

37 commands, 7 namespaces (currently 33 Tauri commands + 4 newly added):

| Namespace | Command count | Examples |
|----------|:---:|------|
| `compiler.*` | 8 | compiler.st.compile, compiler.gcode.compile, compiler.run |
| `project.*` | 4 | project.open, project.create, project.file.read |
| `deploy.*` | 2 | deploy.program, deploy.hal_config |
| `signal.*` | 3 | signal.read, signal.snapshot |
| `controller.*` | 11 | controller.debug.pause/resume/step, controller.debug.breakpoint.*, controller.metrics.* |
| `sim.*` | 7 | sim.control.start/stop/step, sim.modbus.*, sim.scenes.*, sim.faults.* |
| `hmi.*` | 2 | hmi.layout.save, hmi.layout.load |

### 4.3 Keybinding

| Key | Command |
|--------|------|
| F5 | compiler.run |
| F9 | controller.debug.breakpoint.add |
| F10 | controller.debug.step |
| Ctrl+Shift+B | compiler.st.compile |
| Ctrl+O | project.open |
| Ctrl+S | hmi.layout.save |

### 4.4 Integration with PlatformAdapter

```typescript
class CommandRegistry {
  execute(id: string, ...args: unknown[]): Promise<unknown> {
    const cmd = this.commands.get(id);
    return cmd.handler(this.adapter, ...args);
  }
}

// PC mode: handler internally calls adapter.invoke() → Tauri
// Web mode: handler internally calls adapter.invoke() → fetch('/api/invoke')
```

---

## 5. PanelSystem — Panel Layout Engine

### 5.1 PanelDescriptor

```typescript
interface PanelDescriptor {
  id: string;                         // "opendiads.hal-binding-gen.editor"
  title: string;                      // "ST Editor"
  icon: string;                       // Lucide icon name
  defaultPosition: PanelPosition;
  factory: () => Promise<ComponentType<PanelProps>>;  // lazy import
  minWidth?: number;
  defaultWidth?: number;
}

type PanelPosition = 'sidebar.left' | 'sidebar.right' | 'editor' | 'panel.bottom' | 'statusbar';

interface PanelProps {
  panelId: string;
  platform: IPlatformAdapter;
  commands: ICommandRegistry;
}
```

### 5.2 Layout Engine

PanelSystem collects all registered PanelDescriptors and distributes them into 5 regions according to `defaultPosition`. Panel components are lazily loaded via `factory()` — `import()` is only executed the first time the panel becomes visible.

---

## 6. Comparison with VS Code Architecture

| Design dimension | VS Code | OpenDIADS Studio |
|---------|---------|---------------|
| Plugin entry | `activate(context)` / `deactivate()` | Same pattern |
| Activation events | 25 activationEvents | 5 (P1 core subset) |
| Contribution points | 20+ contributes | 5 (languages, commands, panels, toolbar, settings) |
| Command system | CommandsRegistry (priority-linked-list) | Same pattern |
| Panel system | Webview + TreeView + CustomEditor | PanelDescriptor + PanelSystem |
| Platform abstraction | `IFileService` + `ICommandService` | `IPlatformAdapter` (unified) |
| Dual-mode mechanism | `browser` entry field + `extensionKind` | `browser` field + `capabilities` |
| Process isolation | Extension Host (separate process + RPC) | P1: same-process lazy import; P2+: Web Worker |
| Plugin format | VSIX (ZIP) | JSON manifest + ES module |
| Plugin marketplace | Microsoft Marketplace (60K+) | P1: built-in manifests; P3+: private repository |

**Core patterns borrowed**:
1. activate/deactivate lifecycle (VS Code 10 years of validation)
2. activationEvents lazy loading (prevent startup bloat)
3. commands as single entry point (triggerable from menu, keybinding, panel)
4. browser dual entry field (Web migration with zero architecture change)
5. IFileService abstraction pattern (design origin of PlatformAdapter)

---

## 7. P1 Scope and Constraints

**P1 current implementation status**:

| Goal | Status | Notes |
|------|:----:|------|
| PluginRegistry (Manifest Scan + Lifecycle) | ❌ Not implemented | Design finalized, no code |
| CommandRegistry (7 namespaces, 37 commands) | 🟡 Skeleton ready | 897 lines of code, only `read_controller_signal` passes through the registration system |
| PanelSystem (PanelDescriptor layout engine) | ❌ Not implemented | App.tsx hard-coded rendering switch(panel) |
| PlatformAdapter (PC/Web dual mode) | 🟡 PC implemented | 578 lines of code, but 57 files bypass it and directly import invoke |
| 12 existing panels registered as built-in plugins | ❌ Not implemented | Waiting for PanelSystem |
| PC mode fully usable | ✅ Usable | Tauri full capability |
| Web mode skeleton ready | ❌ Not implemented | Waiting for PlatformAdapter wiring |

**P1 explicitly does not do**:

| Not doing | Reason |
|------|------|
| Marketplace / plugin store | P1 is internal tooling, no distribution need |
| VSIX packaging | Tauri has no VSIX equivalent |
| Hot reload | Adds complexity, no P1 need |
| WASM sandbox | Internal code is trusted |
| Web Extension (Web Worker) | P2 introduces `runtime: 'wasm'` |
| `when` clause conditional visibility | P1 panels are always visible or activated by activationEvent |
| Panel drag/dock | P1 fixed layout |

---

## References

- `docs/architecture.md` §3.8 — Studio plugin architecture overview
- `docs/architecture.md` §6 — Dual-platform Web migration path
- `docs/reference/vscode.md` — VS Code pluggable IDE reference analysis
- `.agents/memorys/decisions.md` — D58 (plugin architecture), D59 (PC/Web dual mode)
