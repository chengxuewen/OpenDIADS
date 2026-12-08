# VS Code — Plugin-based IDE and Web/Desktop Dual-Mode Reference

> Generated: 2026-07-19
> Research purpose: provide architectural reference for OpenDIADS Studio plugin architecture and PC/Web dual-platform deployment strategy
> Reference value dimensions: plugin system design, command system, Web/Desktop adaptation layer, extension marketplace, process isolation model
> Data sources: GitHub repository microsoft/vscode (165K+ stars), official API documentation, coder/code-server (76K+ stars), Eclipse Theia
> Active reference — the project remains active, with monthly releases

---

## 1. Product Profile

### 1.1 Basic Information

- **Full product name**: Visual Studio Code (abbreviated VS Code)
- **Vendor**: Microsoft
- **First release**: April 29, 2015 (Preview), April 14, 2016 (1.0)
- **Open-source license**: MIT License
- **Current version**: 1.100+ (monthly releases, July 2026)
- **GitHub**: https://github.com/microsoft/vscode
- **Official website**: https://code.visualstudio.com
- **Web version**: https://vscode.dev
- **GitHub Stars**: 165,000+ (as of July 2026)
- **Contributors**: 20,000+
- **Core technology stack**: Electron + TypeScript + HTML/CSS (Desktop), Web Worker + WebAssembly (Web)

### 1.2 Product Positioning and Core Value Proposition

VS Code is the world's most popular code editor / lightweight IDE, positioned as "a general-purpose editor platform for developers". Its core competitiveness lies in:

- **Plugin architecture**: the core is minimal; all language support, debugging, themes, and panels are provided by extensions. Built-in features are also registered as plugins through the `IWorkbenchContribution` interface
- **Web-native design**: built on Electron (TypeScript + HTML + CSS), with native support for Web migration
- **Open ecosystem**: VS Code Marketplace with 60,000+ extensions, covering almost every programming language and workflow
- **LSP/DAP standardization**: defined and promoted the Language Server Protocol and Debug Adapter Protocol, two industry standards adopted by 100+ editors
- **Industrial IDEs replacing Eclipse**: industrial IDEs such as Beckhoff TwinCAT, CODESYS, and Siemens TIA Portal are migrating from Eclipse RCP to VS Code + Theia

### 1.3 Key Metrics

| Metric | Value |
|------|:--:|
| Total Marketplace extensions | 60,000+ |
| Extension categories | 18 (languages, themes, debugging, snippets, etc.) |
| Monthly active installs | millions |
| Number of publishers | 20,000+ |
| Number of extension APIs | 4,000+ (vscode.d.ts) |
| Activation event types | 25 |
| Contribution point types | 20+ |
| Monthly downloads (code-server Docker) | 100M+ |

---

## 2. Technical Architecture

### 2.1 Overall Architecture Model

```
┌─────────────────────────────────────────────────────────────────┐
│              VS Code Multi-Process Architecture                 │
│                                                                 │
│  ┌───────────────────────────────────────────────────────────┐  │
│  │                  Renderer Process (Chromium)              │  │
│  │  ┌───────────┐ ┌──────────────┐ ┌──────────────────────┐  │  │
│  │  │ Workbench │ │    Editor    │ │    Extensions UI     │  │  │
│  │  │(Panels/   │ │ (Monaco core)│ │(Webview/TreeView)    │  │  │
│  │  │  Menus)   │ │              │ │                      │  │  │
│  │  └───────────┘ └──────────────┘ └──────────────────────┘  │  │
│  └──────────────────────────┬────────────────────────────────┘  │
│                             │ IPC (RPCProtocol binary protocol) │
│  ┌──────────────────────────┴────────────────────────────────┐  │
│  │                  Main Process (Electron)                  │  │
│  │  ┌──────────────────────┐ ┌──────────┐ ┌──────────────┐   │  │
│  │  │ ExtensionHostStarter │ │   File   │ │ Task/Debug   │   │  │
│  │  │(child lifecycle)     │ │  System  │ │ /Terminal    │   │  │
│  │  └──────────────────────┘ └──────────┘ └──────────────┘   │  │
│  └───────────────────────────────────────────────────────────┘  │
│                             │ spawn                             │
│  ┌──────────────────────────┴────────────────────────────────┐  │
│  │      Extension Host Process (Node.js / Web Worker)        │  │
│  │  ┌─────────────────────────────────────────────────────┐  │  │
│  │  │  ExtensionHostMain  ← RPCProtocol →  Workbench      │  │  │
│  │  │  · all extensions run in this process               │  │  │
│  │  │  · a crash does not affect the editor core          │  │  │
│  │  │  · JS Proxy transparent cross-process calls         │  │  │
│  │  └─────────────────────────────────────────────────────┘  │  │
│  └───────────────────────────────────────────────────────────┘  │
│                                                                 │
│  ┌───────────────────────────────────────────────────────────┐  │
│  │        Language / Debug Servers (separate processes)      │  │
│  │  ┌──────┐ ┌──────┐ ┌──────┐ ┌──────┐ ┌──────────────┐     │  │
│  │  │ LSP  │ │ LSP  │ │ DAP  │ │ DAP  │ │any language  │     │  │
│  │  │ Rust │ │  TS  │ │ Node │ │  Go  │ │              │     │  │
│  │  └──────┘ └──────┘ └──────┘ └──────┘ └──────────────┘     │  │
│  └───────────────────────────────────────────────────────────┘  │
└─────────────────────────────────────────────────────────────────┘
```

### 2.2 Core Process Model

| Process | Responsibility | Technology stack | Key file path |
|------|------|--------|-------------|
| **Main Process** | window management, file system, process lifecycle | Electron (Node.js) | `src/vs/code/electron-main/` |
| **Renderer Process** | UI rendering, editor, panels, state management | HTML/CSS/TypeScript (Chromium) | `src/vs/workbench/` |
| **Extension Host** | separate Node.js process running all extension code | Node.js (Desktop) / Web Worker (Web) | `src/vs/workbench/api/common/extensionHostMain.ts` |
| **Language Servers** | separate language analysis processes communicating via LSP JSON-RPC | any language | separate process |
| **Debug Adapters** | debug runtimes communicating via DAP | any language | separate process |

**ExtensionHostKind enum** (defined in `extensionHostKind.ts`):
- `LocalProcess = 1` — Node.js child process (Desktop Electron)
- `LocalWebWorker = 2` — Web Worker (browser/vscode.dev)
- `Remote = 3` — remote SSH/Container/Tunnel extension host

### 2.3 RPC Protocol (Main ↔ Extension Host)

VS Code uses a custom **binary RPC protocol** (not JSON-RPC, not gRPC) for inter-process communication:

**Key implementation**: `src/vs/workbench/services/extensions/common/rpcProtocol.ts`

```typescript
export class RPCProtocol extends Disposable implements IRPCProtocol {
    // 12 message types: RequestJSONArgs, Acknowledged, Cancel,
    // ReplyOKEmpty, ReplyOKJSON, ReplyOKVSBuffer, ReplyErrError, etc.
    // supports zero-copy binary transfer via VSBuffer
    // JS Proxy transparent RPC: getProxy<T>(identifier)
}
```

**Design patterns**:
- **JS Proxy** objects implement transparent cross-process method calls
- **ProxyIdentifier** typed RPC interfaces
- bidirectional service registration: `rpcProtocol.set(identifier, implementation)`
- **MessageBuffer** binary protocol, 12 `MessageType` variants
- supports cancellation tokens, VSBuffer binary transfer, URI transformers

**Naming convention**: `ExtHost*Shape` and `MainThread*Shape` interfaces define the contract:
- `ExtHostWebviewsShape` — implementation exposed by the ext host, called by the main thread
- `MainThreadWebviewsShape` — implementation exposed by the main thread, called by the ext host

### 2.4 Platform Abstraction Layer (src/vs/ directory structure)

```
src/vs/
├── base/                 # zero-dependency utility library
├── platform/             # platform abstraction service layer
│   ├── commands/         # CommandsRegistry + ICommandService
│   └── extensions/       # IExtensionDescription + IExtensionService
├── editor/               # ☆ Monaco Editor core (browser)
│   ├── common/           # editor model, text model, tokenization
│   ├── browser/          # rendering, CodeEditorWidget
│   └── contrib/          # editor extensions (find, folding, etc.)
├── workbench/
│   ├── common/           # platform-independent workbench logic
│   ├── browser/          # browser implementation (shared by Electron + Web)
│   │   └── web.api.ts    # ☆ IWorkbenchConstructionOptions (Web embedding config)
│   ├── electron-browser/ # Electron-specific (Node.js API available)
│   ├── electron-main/    # ☆ Main Process only
│   └── api/
│       ├── common/       # ExtHost common
│       ├── browser/      # ExtHost browser/WebWorker
│       └── node/         # ExtHost Node.js process
```

### 2.5 Web/Desktop Dual-Mode Architecture

```
┌─────────────────────────────────────────────────────────┐
│              VS Code Platform Abstraction               │
│                                                         │
│  ┌─────────────────────┐       ┌─────────────────────┐  │
│  │ Desktop (Electron)  │       │ Web (Browser)       │  │
│  │                     │       │                     │  │
│  │ · Node.js FS        │       │ · OPFS/IndexedDB    │  │
│  │ · Native Dialog     │       │ · <input> dialog    │  │
│  │ · Child Process     │       │ · Web Worker        │  │
│  │ · Terminal pty      │       │ · xterm.js (wasm)   │  │
│  │ · Full Debug        │       │ · Debug via WS      │  │
│  │ · Extension Node    │       │ · Extension WebWkr  │  │
│  └──────────┬──────────┘       └──────────┬──────────┘  │
│             │                             │             │
│             └──────────┬──────────────────┘             │
│                        ▼                                │
│            ┌─────────────────────┐                      │
│            │  Shared Code Base   │                      │
│            │ (TypeScript + CSS)  │                      │
│            └─────────────────────┘                      │
└─────────────────────────────────────────────────────────┘
```

| Capability | Desktop | Web (vscode.dev) |
|------|:---:|:---:|
| Code editing | ✅ | ✅ |
| Syntax highlighting | ✅ | ✅ |
| LSP language intelligence | ✅ | ✅ (Web Worker) |
| Terminal | ✅ | ❌ unavailable (browser sandbox has no shell) |
| Debugging (Debugger) | ✅ | ❌ unavailable (no runtime) |
| File system | ✅ (Node fs) | ⚠️ OPFS/File API (Chrome/Edge only) |
| Extensions | ✅ (Node.js) | ⚠️ Web Extensions (no native modules) |
| Git | ✅ | ✅ (wasm-git) |
| Build/run | ✅ | ❌ |
| Keyboard shortcuts | ✅ full | ⚠️ browser intercepts some shortcuts |

**vscode.dev upgrade path**: the "Continue Working On..." command switches in one click to:
- local VS Code Desktop (clone the repository locally)
- GitHub Codespaces (create a cloud development environment)
- Remote Tunnels (connect to your own compute instance)

### 2.6 Third-Party Web Research Approaches

#### code-server (coder/code-server) — 76K+ stars

**Architecture**: fetches the VS Code source via git submodule and modifies it with patch files. The backend is a Node.js HTTP server providing authentication, TLS, and port proxying.

| Dimension | Description |
|------|------|
| Terminal | ✅ full (runs a real shell on the server) |
| File system | ✅ full |
| Extension marketplace | ⚠️ Open-VSX (Microsoft Marketplace cannot be used, prohibited by ToS) |
| Missing extensions | Live Share, Remote Extensions (SSH/Container/WSL) |
| Security | password authentication + hashed password + TLS + healthz endpoint |
| Configuration | `~/.config/code-server/config.yaml` |

**Key lesson**: proved that "server-side execution + browser frontend" is fully viable in the IDE scenario, but the extension ecosystem is constrained by the Marketplace terms of use.

#### Eclipse Theia — 20K+ stars

**Positioning**: Cloud & Desktop IDE Framework (not just an IDE, but a framework for building IDEs)

**Key characteristics**:
- **Web-native from scratch**: not a VS Code fork/patch, independent architecture
- **Shares Monaco Editor**: uses the same text editor core as VS Code
- **VS Code extension API compatible**: ships an API compatibility report
- **Dual mode**: the same codebase runs in the browser (Cloud) and in Electron (Desktop)
- **VS Code configuration incompatible**: VS Code configuration files cannot be reused
- **Use cases**: Espressif IDF Web IDE (ESP32), YottaDB Dashboard

#### Gitpod / Ona

**Approach**: Docker container workspace + browser frontend. The container provides a full Linux environment; the terminal connects to the browser over WebSocket + xterm.js. Core idea: do not solve file system and terminal problems inside the browser; provide a real Linux container in the cloud.

---

## 3. Feature Overview — In-Depth Analysis of the Plugin System

### 3.1 Extension API (`vscode.d.ts`)

VS Code provides 4,000+ API interfaces, the industry's most mature IDE extension API:

```typescript
// extension activation entry — the main field in package.json points to this file
export function activate(context: vscode.ExtensionContext) {
    // register a command
    context.subscriptions.push(
        vscode.commands.registerCommand('myExt.hello', () => {
            vscode.window.showInformationMessage('Hello');
        })
    );
    // optional: expose an API to other extensions
    return { doSomething() { /* ... */ } };
}

export function deactivate() {
    // clean up resources
}
```

**Core API categories**: `vscode.window` (UI), `vscode.workspace` (file system), `vscode.languages` (LSP), `vscode.debug` (DAP), `vscode.commands` (commands), `vscode.tasks` (tasks)

### 3.2 Contribution Points — Complete List

Extensions declare features through the `contributes` field of `package.json`. Below is the complete list of contribution points supported by VS Code:

| Contribution point | Purpose | OpenDIADS counterpart | Priority |
|--------|------|-------------|:---:|
| `commands` | register commands (keybinding targets) | Tauri commands → Command Registry | P1 |
| `languages` | language definitions (syntax highlighting, bracket matching, auto-indent) | 6-language compiler registration | P1 |
| `views` | custom panels (TreeView, WebviewView) | 8-panel system → PluginRegistry | P1 |
| `viewsContainers` | panel containers (activitybar/panel/editor) | panel layout regions | P1 |
| `menus` | menu item extensions (global menu, context menu, view/item/context) | context menu system | P2 |
| `debuggers` | debug adapters (DAP adapter registration) | existing 12 DAP commands | ✅ |
| `themes` | color themes | industrial amber theme | P2 |
| `iconThemes` | icon themes | industrial icon set | P3 |
| `snippets` | code snippets (per language) | ST/IL/G-code snippets | P2 |
| `keybindings` | keybinding definitions (when conditional expressions) | editor keyboard shortcut system | P2 |
| `taskDefinitions` | task definitions (build, deploy, test) | build and deployment tasks | P3 |
| `configuration` | configuration items (settings UI) | editor/project configuration | P2 |
| `customEditors` | custom editors (file type → editor mapping) | HMI layout editor, LD editor | P1 |
| `grammars` | TextMate syntax highlighting definitions | 6-language syntax highlighting | P2 |
| `notebooks` | Notebook support | debug log notebook | P3 |
| `walkthroughs` | onboarding guidance | Quick Start wizard | P3 |
| `authentication` | authentication providers | enterprise LDAP/OAuth | P3 |
| `codeActions` | code actions (quick fixes) | ST/FBD code refactoring | P3 |
| `colors` | color definitions (used by themes) | design system color palette | P2 |
| `localizations` | localization language packs | Chinese/English | P3 |
| `chatParticipants` | AI Chat participants | AI-assisted programming | P3 |

### 3.3 Activation Events — 25 Deferred Activation Events

Extensions activate on demand to reduce startup time. VS Code 1.74+ infers activation events automatically from `contributes`.

| Activation event | Trigger condition | OpenDIADS application |
|---------|---------|-------------|
| `onLanguage:st` | open an ST file | lazily load the ST compiler/editor |
| `onLanguage:gcode` | open a G-code file | lazily load the CNC panel |
| `onCommand:OpenDIADS.deploy` | run the deploy command | lazily load the deployment flow |
| `onView:signalWatch` | expand the signal watch panel | lazily load signal bindings |
| `onView:hmiCanvas` | expand the HMI design panel | lazily load the HMI Builder |
| `onDebug` | start a debug session | lazily load the DAP panel |
| `onStartupFinished` | VS Code startup complete | deferred registration of non-critical panels |
| `workspaceContains:**/*.st` | workspace contains ST files | auto-activate ST language support |
| `onFileSystem:hal` | access the HAL file system | virtual file system provider |
| `onCustomEditor:hmiLayout` | open the HMI layout editor | HMI custom editor |
| `*` | activate immediately at startup | ⚠️ core panels only, overuse not recommended |

**Extension lifecycle**:
```
Extension Host starts
  ↓ reads package.json → registers contribution points (commands, views, menus, etc.)
waits for activationEvents to fire
  ↓ fires → calls activate(context) once and only once
running → manages resources via context.subscriptions
  ↓
deactivate() or process exit → cleanup
```

### 3.4 Extension Description Interface (`IExtensionDescription`)

The complete TypeScript interface VS Code uses internally to describe an extension (`src/vs/platform/extensions/common/extensions.ts`):

```typescript
interface IExtensionDescription {
    identifier: ExtensionIdentifier;  // "publisher.name"
    name: string;
    version: string;
    publisher: string;
    engines: { vscode: string };
    main?: string;        // Node.js entry file
    browser?: string;     // Web Worker entry file (key field for dual mode)
    activationEvents?: string[];
    contributes?: IExtensionContributions;
    extensionKind?: ExtensionKind | ExtensionKind[];  // 'ui' | 'workspace' | 'web'
    enabledApiProposals?: string[];
}
```

**`browser` field**: the core mechanism of dual mode. An extension can provide two entry points — `main` for desktop (full Node.js capabilities) and `browser` for Web (restricted Web Worker). Extensions that do not provide `browser` are unavailable in Web mode.

### 3.5 VSIX Packaging Format

```
myextension.vsix (ZIP package)
├── package.json        # extension manifest (required)
│   · name (all lowercase, no spaces, unique in the marketplace)
│   · version (SemVer)
│   · publisher (publisher identifier)
│   · engines.vscode (compatible version)
│   · main / browser (entry files)
│   · activationEvents (deferred activation)
│   · contributes (UI contribution points)
├── README.md           # marketplace listing
├── CHANGELOG.md        # changelog
├── LICENSE             # license
├── extension.js        # compiled extension code
├── node_modules/       # production dependencies (bundled automatically)
└── images/             # icons and other assets
```

**Publish command**: `vsce publish` (automatic version increment)
**Offline install**: `code --install-extension my-extension.vsix`
**Enterprise distribution**: deploy directly through the `.vscode/extensions/` directory

### 3.6 Command System (Command Pattern)

VS Code's core design pattern: "Everything is a Command".

```typescript
// src/vs/platform/commands/common/commands.ts
export const CommandsRegistry: ICommandRegistry = new class {
    private readonly _commands = new Map<string, LinkedList<ICommand>>();
    // priority-linked-list: allows multiple handlers per command
    // the most recently registered handler gets the highest priority
};

export interface ICommandService {
    executeCommand<R>(commandId: string, ...args: unknown[]): Promise<R>;
}
```

```
User action → command ID → command handler → result
              ↑
    (triggerable from menus, keybindings, panel actions, extension API, automated tests)
```

**Multi-path triggering**: the same command can be triggered from 6+ UI entry points or programmatic interfaces, while the handler only needs to be registered once.

**OpenDIADS application**: the 33 Tauri commands can be refactored into a unified Command Registry. In Web mode, the same command IDs are invoked over the HTTP API.

---

## 4. Ecosystem and Current State

### 4.1 Marketplace Data and Review

| Metric | Value |
|------|:--:|
| Total extensions | 60,000+ |
| Categories | 18 (languages, snippets, linters, themes, debugging, formatters, keymaps, SCM, extension packs, language packs, data science, machine learning, visualization, notebooks, education, testing, AI, other) |
| Monthly active installs | millions |
| Publishing platform | Azure DevOps (migrating to Microsoft Entra ID in 2026.12) |
| Review mechanism | automated (no manual review), malware scanning, community reporting |
| Trust marker | Verified Publisher (requires domain DNS TXT verification + 6 months of publish history) |

### 4.2 Industrial/Embedded Related Extensions

**PLC / IEC 61131-3:**
- **CODESYS Extension** — IEC 61131-3 development (ST, LD, FBD, SFC), OPC UA support
- **Beckhoff TwinCAT** — TwinCAT PLC project editing, AD communication
- **PLC Ladder Logic** — LD ladder diagram syntax highlighting
- **Structured Text (ST)** — IEC 61131-3 ST syntax support

**SCADA / HMI / Industrial IoT:**
- **Ignition** — Inductive Automation SCADA platform Python scripting
- **MQTT Explorer** — MQTT protocol debugging
- **OPC UA Client** — browse/monitor OPC UA server nodes

**CNC / motion control / embedded:**
- **G-Code / CNC** — G-code syntax highlighting, preview
- **GRBL Extension** — GRBL firmware G-code sender and monitor
- **PlatformIO** — cross-platform embedded MCU development (Arduino, ESP32, STM32)
- **Cortex-Debug** — ARM Cortex-M debugging (J-Link, OpenOCD)

**Key trend**: industrial IDEs are moving from proprietary editors (Eclipse RCP) to the VS Code + LSP/DAP plugin model.

### 4.3 Impact of LSP/DAP Standardization

| Protocol | Version | Communication | Adoption |
|------|:---:|------|------|
| **LSP** (Language Server Protocol) | 3.18 | JSON-RPC 2.0 over stdio/pipe/socket | 100+ editors/IDEs |
| **DAP** (Debug Adapter Protocol) | 1.71.0 | JSON over stdio | 50+ debug adapter implementations |

**Core LSP messages**: `textDocument/completion`, `definition`, `references`, `hover`, `signatureHelp`, `formatting`, `documentSymbol`, `codeAction`, `workspace/symbol`

**Core DAP messages**: `initialize`, `launch`, `attach`, `setBreakpoints`, `continue`, `next`, `stepIn`, `stepOut`, `threads`, `stackTrace`, `scopes`, `variables`, `evaluate`

OpenDIADS has already implemented DAP (12 commands) and can fully interoperate with the VS Code ecosystem. An LSP Server can be implemented through compiler extensions such as `OpenDIADS-hal-binding-gen`.

---

## 5. Market Positioning — Comparison with Other IDE Platforms

### 5.1 IDE Platform Matrix

| Dimension | VS Code | IntelliJ Platform | Eclipse RCP | Theia | Atom (discontinued) |
|------|---------|-------------------|-------------|-------|-------------|
| Editor core | Monaco Editor | in-house PSI tree | SWT/StyledText | Monaco Editor | in-house |
| Plugin language | TypeScript/JS | Java/Kotlin | Java | TypeScript/JS | CoffeeScript/JS |
| Web support | vscode.dev | Gateway | ❌ (limited RAP) | ✅ native | ❌ |
| Startup speed | fast (~2s) | medium (~5-10s) | slow (~10-20s) | medium (~3-5s) | medium |
| Extension count | Marketplace 60K+ | Plugins 30K+ | ~2K | Open VSX 3K+ | discontinued |
| Process isolation | Extension Host | Plugin ClassLoader | OSGi Bundles | Extension Host | native |
| License | MIT | Apache 2.0/Commercial | EPL | EPL/MIT | MIT |
| AI extensions | native support (Chat/LM/MCP) | AI Assistant plugin | none | community | none |
| Industrial adoption | Beckhoff, CODESYS, Siemens | IntelliJ Android | CODESYS v2, TwinCAT v2 | Beckhoff vNext | none |

### 5.2 Tauri vs Electron — Plugin-based IDE Scenario Comparison

| Dimension | Tauri (OpenDIADS current) | Electron (VS Code) |
|------|----------------------|-------------------|
| Package size | ~5-10 MB | ~120 MB+ |
| Memory footprint | ~50 MB | ~150 MB+ |
| Backend language | ✅ Rust (compiled native) | Node.js (JS runtime) |
| WebView | OS native (WebKit/WebView2/WebKitGTK) | bundled Chromium |
| Rendering consistency | ⚠️ cross-platform ≤3% pixel difference | ✅ fully consistent Chromium |
| **Plugin hot reload** | ❌ compile-time integration (Rust crate) | ✅ runtime `require()` |
| **Dynamic extension install** | ❌ requires a custom IPC protocol | ✅ native Extension Host support |
| Security model | ✅ Rust memory safety + least privilege | Node.js sandbox + contextIsolation |
| Ecosystem maturity | young (v2 stable) | mature (10 years+, millions of apps) |
| Industrial environment | ✅ small footprint suits embedded industrial control | ⚠️ large footprint |

**Core difference**: Electron's Node.js runtime allows extension code to be loaded dynamically, which naturally matches the VS Code Extension Host model. Tauri plugins are compile-time integrated Rust crates and cannot be dynamically installed/uninstalled at runtime. For OpenDIADS, if a dynamic extension marketplace is needed, a custom IPC extension protocol (LSP-style separate-process communication) must be built, or Electron evaluated.

---

## 6. Product Highlights — Design Patterns Worth Borrowing

### 6.1 Command System (Everything is a Command)

Every feature is registered as a command and invoked through `commandService.executeCommand('workbench.action.files.save')`. This naturally supports extensibility — a new extension only needs to register new commands.

**OpenDIADS application**: refactor the 33 Tauri commands into a unified Command Registry interface. In Web mode, the same command IDs are invoked over the HTTP API.

### 6.2 Monaco Editor Relationship — the Editor Is the Core

VS Code's editor source (`src/vs/editor/`) is the Monaco Editor core. Monaco's standalone npm package is built from the same monorepo. CodeMirror 6 is the Monaco equivalent for OpenDIADS.

### 6.3 Extension Sandbox

The separate Extension Host process ensures: an extension crash does not affect the editor core, extensions access the file system indirectly through the Workspace API (not directly via fs), and the security boundary is clear.

**OpenDIADS application**: third-party HMI Widgets can run in a sandbox, with restricted access to HAL signals through the PlatformAdapter.

### 6.4 DI Container — Service Registration and Discovery

VS Code uses a dependency injection container to manage 100+ internal services. Each service defines its contract through an `I*Service` interface.

**OpenDIADS application**: PluginRegistry can serve as a lightweight DI container managing panels, commands, file system providers, and so on.

### 6.5 Remote Development Extension Model

The Remote SSH / Containers / WSL extensions move the Extension Host to the remote machine. Locally only the UI shell runs; extensions and language services run remotely.

**OpenDIADS application**: Studio can connect through Remote mode to the Extension Host on the Controller (Runtime), enabling remote debugging and deployment.

### 6.6 Progressive Web Migration Strategy

VS Code Web achieves this through the following strategies:
1. **Abstract file system**: `IFileService` → `fs` on Desktop, IndexedDB on Web
2. **Terminal emulation**: `node-pty` on Desktop, `xterm.js` + WebSocket on Web
3. **Extension compatibility**: the `browser` field determines Web availability
4. **Architecture differences**: some capabilities are desktop-only; Web degrades gracefully

---

## 7. Reference Value for OpenDIADS

### 7.1 Plugin Architecture Mapping

| VS Code pattern | OpenDIADS mapping | Priority | Key file/path |
|-------------|-------------|:---:|------|
| Extension Host process isolation | PluginRegistry + standalone Web Worker | P1 | `src/vs/workbench/api/common/extensionHostMain.ts` |
| Command System | Unified Command Registry | P1 | `src/vs/platform/commands/common/commands.ts` |
| Contribution Points | StudioPlugin manifest + `contributes` | P1 | `src/vs/platform/extensions/common/extensions.ts` |
| Activation Events | `onLanguage` / `onCommand` / `onView` mapping | P1 | package.json `activationEvents` |
| IExtensionDescription | StudioPluginDescriptor struct | P1 | includes `main`/`browser` dual entry fields |
| Webview panel | HMI Canvas + signal watch panel | P2 | `src/vs/workbench/api/browser/mainThreadWebviews.ts` |
| TreeView | ProjectTree refactor | P2 | `src/vs/workbench/common/views.ts` |
| Custom Editor | LD/SFC/HMI layout editors | P1 | package.json `customEditors` |
| StatusBar API | StatusBar unified interface | P2 | `vscode.window.createStatusBarItem()` |
| VSIX packaging | plugin `.zip` distribution format | P3 | |


### 7.2 Dual-Platform Adaptation Mapping

| VS Code Web strategy | OpenDIADS strategy |
|------------------|-------------|
| `IFileService` abstraction layer | `PlatformAdapter.fs` trait |
| `ICommandService` unified entry | `PlatformAdapter.invoke()` |
| `browser` extension field | `plugin.capabilities` declaration + `platformTarget` |
| OPFS/IndexedDB | Web adapter uses IndexedDB |
| IWorkbenchConstructionOptions | `StudioConfig.webMode` configuration |
| File System Provider API | HAL virtual file system Provider |
| "Continue Working On..." migration | Desktop ↔ Web mode switching |
| WebSocket remote terminal | Signal WebSocket bridge |

### 7.3 Key Lesson Matrix

| VS Code success factor | OpenDIADS should adopt | OpenDIADS should avoid |
|-----------------|---------------|-------------------|
| ✅ minimal core, all features as plugins | ✅ PluginRegistry-driven panels | ❌ do not over-design Plugin API v1 |
| ✅ LSP/DAP became industry standards | ✅ keep advancing DAP compatibility + LSP | — |
| ✅ progressive Electron → Web migration | ✅ incremental Tauri → Web adapter build-up | ❌ do not do dual mode + plugin architecture at once |
| ✅ Marketplace ecosystem flywheel | defer to P3 | ❌ do not build a Marketplace in P1 |
| ✅ MIT open source maximizes adoption | ✅ Apache 2.0 already adopted | — |
| ✅ Extension Host process isolation | ✅ sandbox third-party Widgets in Web Workers | ❌ do not let extensions access HAL directly |
| ✅ command system unifies UI entry points | ✅ Command Registry replaces 33 bare Tauri commands | ❌ do not register duplicate handlers per trigger path |
| ⚠️ Tauri does not support runtime plugin loading | ✅ use separate processes + IPC protocol extensions | ❌ do not attempt Tauri hot reload of Rust crates |

### 7.4 Implementation Recommendation Order

1. **PlatformAdapter first** (P1, ~200 lines TS): reference VS Code's `IFileService` + `ICommandService`, build the abstraction layer first, replacing 61 hard bindings to `@tauri-apps/*`
2. **Unify the Command Registry** (P1, ~200 lines TS): map all Tauri commands + panel actions to command IDs; Web mode invokes them over HTTP
3. **Minimize the Plugin Manifest** (P1, ~100 lines TS): v1 only needs `name` + `activationEvents` + `contributes.panels` + `main`/`browser`
4. **Do not rebuild Monaco**: CodeMirror 6 is good enough; focus resources on the plugin architecture
5. **Reference Theia's path**: if a full Web-native IDE is needed later, Theia's DI container + frontend-backend separation architecture is worth studying
6. **Custom IPC extension protocol** (P2): reference the VS Code RPCProtocol design to create a runtime extension loading mechanism for Tauri (separate child process + IPC)

---

## References

- [VS Code GitHub Repository](https://github.com/microsoft/vscode) — architecture and source reference
- [VS Code Extension API](https://code.visualstudio.com/api) — extension development documentation
- [VS Code Extension Manifest](https://code.visualstudio.com/api/references/extension-manifest) — package.json specification
- [Activation Events](https://code.visualstudio.com/api/references/activation-events) — 25 activation events
- [VS Code Web (vscode.dev)](https://vscode.dev) — browser edition
- [VS Code for the Web documentation](https://code.visualstudio.com/docs/editor/vscode-web) — Web limitations
- [Monaco Editor](https://github.com/microsoft/monaco-editor) — the editor core
- [code-server (coder/code-server)](https://github.com/coder/code-server) — 76K+ stars, self-hosted approach
- [Eclipse Theia](https://theia-ide.org) — Web-native IDE framework
- [Language Server Protocol](https://microsoft.github.io/language-server-protocol/) — v3.18
- [Debug Adapter Protocol](https://microsoft.github.io/debug-adapter-protocol/) — v1.71.0
- [VS Code Extension Samples](https://github.com/microsoft/vscode-extension-samples) — official samples
- [Open VSX Registry](https://open-vsx.org) — open extension marketplace
- [Tauri Architecture](https://github.com/tauri-apps/tauri/blob/dev/ARCHITECTURE.md) — Rust desktop framework
- [Gitpod / Ona](https://github.com/gitpod-io/gitpod) — cloud IDE reference