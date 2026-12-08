# Eclipse Theia Architecture In-Depth Analysis

> Data sources: Eclipse Theia official documentation (theia-ide.org/docs/), GitHub repository (eclipse-theia/theia, 20K+ stars), OpenDIADS Theia migration experience (D71, D95-D100)

## 1. Product Profile

| Dimension | Content |
|------|------|
| **Full name** | Eclipse Theia — Cloud & Desktop IDE Framework |
| **Type** | IDE platform/framework (not an IDE, but a tool for building IDEs) |
| **Developer** | Eclipse Foundation + TypeFox + Ericsson + ARM + STMicroelectronics + TI + Samsung |
| **Language** | TypeScript |
| **License** | EPL-2.0 / GPL-2.0 with Classpath Exception |
| **First release** | 2017 (Theia 1.0: 2020) |
| **Current version** | 1.73.x (2025-2026) |
| **GitHub Stars** | 20,000+ |
| **Website** | https://theia-ide.org |

### Positioning

Theia is a **framework for building IDEs**. Its core design philosophy:
- **Web-native first**: designed from scratch to run in the browser, Electron is only a thin shell
- **Dual-process architecture**: Frontend (browser/Electron renderer process) + Backend (Node.js), communicating over JSON-RPC/WebSocket
- **Extension compatibility**: compatible with the VS Code Extension API (via the Open VSX Registry), while also having its own Theia Extension system

## 2. Core Architecture

### 2.1 Dual-Process Model

```
┌─────────────────────────────────────────────────────────┐
│                    Theia Frontend                        │
│  ┌──────────┐ ┌───────────┐ ┌──────────┐ ┌──────────┐ │
│  │ Monaco   │ │ Sprotty    │ │ Custom   │ │ Theia    │ │
│  │ Editor   │ │ (GLSP)     │ │ Widgets  │ │ Shell    │ │
│  └──────────┘ └───────────┘ └──────────┘ └──────────┘ │
│  ┌──────────────────────────────────────────────────┐   │
│  │  InversifyJS DI Container (Frontend)             │   │
│  └──────────────────────────────────────────────────┘   │
│                         ↕ JSON-RPC (WebSocket)           │
│  ┌──────────────────────────────────────────────────┐   │
│  │  InversifyJS DI Container (Backend)              │   │
│  └──────────────────────────────────────────────────┘   │
│  ┌──────────┐ ┌───────────┐ ┌──────────┐ ┌──────────┐ │
│  │ File     │ │ Language  │ │ Debug    │ │ Task     │ │
│  │ Service  │ │ Servers   │ │ Adapter  │ │ Runner   │ │
│  └──────────┘ └───────────┘ └──────────┘ └──────────┘ │
│                    Theia Backend (Node.js)               │
└─────────────────────────────────────────────────────────┘
```

**Frontend**: runs in the browser (or the Electron renderer process), handling UI rendering, user interaction, and Widget management
**Backend**: runs in Node.js, handling system-level operations such as the file system, Language Server Protocol (LSP), Debug Adapter Protocol (DAP), and Git

The two communicate over JSON-RPC over WebSocket. In Electron mode both ends are local; in Web mode the Backend can be on a remote server.

### 2.2 Platform Separation

Theia extensions are separated into directories by runtime environment:

| Directory | Runtime environment | Purpose |
|------|----------|------|
| `common/` | Platform-independent | Shared types, protocol definitions |
| `browser/` | DOM API | Frontend Widget, views, UI interaction |
| `node/` | Node.js | Backend services, file system, process management |
| `electron-browser/` | DOM + Electron Renderer API | Frontend code requiring Electron-specific APIs |
| `node-electron/` | Node.js + Electron Main API | Backend code requiring Electron main-process APIs |

### 2.3 Build System

| Tool | Purpose |
|------|------|
| `theia build` | Main build command, uses esbuild internally for bundling |
| `tsc -b` | TypeScript project references compilation (extension pre-compilation) |
| `esbuild` | Theia 1.73+ default bundler (replaces webpack) |
| `preserveSymlinks` | Key configuration for file-link (file:) dependency resolution |

**Build flow**:
1. `tsc` compiles each extension's TypeScript → `lib/`
2. `theia build` uses esbuild to bundle all extensions + Theia core into `bundle.js`
3. Output: `lib/frontend/bundle.js` + `lib/backend/main.js`

### 2.4 Startup Flow

```
1. Node.js starts lib/backend/main.js
2. Load all extensions' Backend DI Modules
3. Create the BackendApplication instance → bind Express + WebSocket
4. Express serves the frontend index.html + bundle.js
5. The browser loads bundle.js
6. Load all extensions' Frontend DI Modules
7. Create the FrontendApplication instance
8. Trigger onStart() → trigger initializeLayout() → trigger onDidInitializeLayout()
9. The IDE Shell finishes rendering and the user can interact
```

## 3. Dependency Injection (DI) System

Theia's DI container is based on **InversifyJS** and is the core of the entire framework.

### 3.1 Core Concepts

| Concept | Description |
|------|------|
| `@injectable()` | Class decorator, marks the class as DI-manageable |
| `@inject(ID)` | Constructor parameter decorator, injects a dependency |
| `ContainerModule` | DI module, containing `bind/unbind/rebind` registrations |
| `TYPES` / `Symbol` | DI identifiers, used to look up and bind services |
| `bind(X).to(Y)` | Bind interface X to implementation Y |
| `rebind(X).to(Y)` | Override an existing binding |
| `toService(X)` | Use an already-bound service as the implementation of another interface |

### 3.2 ContainerModule Example

```typescript
export default new ContainerModule((bind, unbind, isBound, rebind) => {
    // Bind contribution points
    bind(CommandContribution).to(MyCommandContribution);
    bind(MenuContribution).to(MyMenuContribution);
    bind(FrontendApplicationContribution).to(MyStartupHook);
    
    // Bind Widget
    bindViewContribution(bind, MyViewContribution);
    bind(MyWidget).toSelf();
    
    // Override an existing binding
    rebind(ILogger).to(MyLogger).inSingletonScope();
});
```

### 3.3 Contribution Points

Theia's core extensibility is **Contributions** — extensions inject behavior by implementing specific interfaces via DI bindings:

| Interface | Purpose | Invocation timing |
|------|------|----------|
| `FrontendApplicationContribution` | Frontend lifecycle hooks | onStart, initializeLayout, onDidInitializeLayout, onStop |
| `BackendApplicationContribution` | Backend lifecycle hooks | onStart, onStop |
| `CommandContribution` | Register commands | At application startup |
| `MenuContribution` | Register menu items | At application startup |
| `KeybindingContribution` | Register keybindings | At application startup |
| `WidgetFactory` | Create Widget instances | On demand (when a widget is opened) |
| `LabelProviderContribution` | File/resource labels | When rendering the file tree |

### 3.4 Frontend Application Lifecycle

```typescript
@injectable()
export class MyContribution implements FrontendApplicationContribution {
    // Phase 1: onStart — at application startup, before the Shell renders
    onStart(app: FrontendApplication): void {
        // Suitable for: registering listeners, initializing services, injecting global state
    }

    // Phase 2: initializeLayout — after the Shell initializes (first startup only, does not include existing layout restoration)
    async initializeLayout(app: FrontendApplication): Promise<void> {
        // Suitable for: opening default views, setting the initial layout
        // Note: if there is a saved layout (the user has used it before), this method is not called
        await this.openView();
    }

    // Phase 3: onDidInitializeLayout — after layout initialization (called on every startup)
    onDidInitializeLayout(): void {
        // Suitable for: operations that must run on every startup
        // OpenDIADS LD/FBD tool panels use this hook
    }

    // Phase 4: onStop — before the application closes
    onStop(): void {
        // Suitable for: saving state, cleaning up resources
    }
}
```

**OpenDIADS experience (LD/FBD tool panel fix)**: `initializeLayout()` is invoked only on first startup — if the user has previously opened the IDE and has a saved layout, this method is not called. Use `onDidInitializeLayout()` to ensure it runs on every startup.

## 4. Extension System

### 4.1 Extension Registration

A Theia extension declares itself via the `theiaExtensions` field of `package.json`:

```json
{
  "name": "my-extension",
  "keywords": ["theia-extension"],
  "dependencies": {
    "@theia/core": "1.73.0"
  },
  "theiaExtensions": [
    {
      "frontend": "lib/browser/my-frontend-module",
      "backend": "lib/node/my-backend-module"
    }
  ]
}
```

**Key fields**:
- `keywords: ["theia-extension"]` — marks it as a Theia extension (npm can recognize it)
- `theiaExtensions[].frontend` — frontend DI module entry
- `theiaExtensions[].backend` — backend DI module entry (optional)

### 4.2 Extension Load Order

1. When the Theia application starts, it scans `node_modules` for all packages with the `theia-extension` keyword
2. Load DI modules sorted by dependency topology
3. First load all Backend Modules → start backend services
4. Then load all Frontend Modules → render the frontend UI

### 4.3 Extension Development Constraints

| Constraint | Reason | OpenDIADS Rule |
|------|------|:----:|
| `@theia/*` must be declared as `peerDependencies` | Avoid npm installing physical copies | D96 |
| React imports must use `@theia/core/shared/react` | Avoid multiple React instances in the bundle | D97 |
| Extensions must not have a physical `node_modules/@theia` copy | Duplicate Symbols cause silent DI failure | D97 |
| Dependency resolution via `preserveSymlinks` + file: link | Official Theia standard pattern | D97 |
| `theia.target: "browser"` | PC+Web dual-end coexistence | D98 |

## 5. Widget System

### 5.1 Widget Types

| Widget | Base class | Purpose |
|--------|------|------|
| `ReactWidget` | BaseWidget + React | Custom React component rendering |
| `BaseWidget` | PhosphorJS Widget | Non-React traditional Widget |
| `NavigatorWidget` | TreeWidget | File browser |
| `EditorWidget` | BaseWidget | Text editor container (Monaco) |
| `GLSPDiagramWidget` | ReactWidget | GLSP graphical editor |

### 5.2 ReactWidget Pattern

```typescript
@injectable()
export class MyWidget extends ReactWidget {
    static readonly ID = 'my-widget';

    @postConstruct()
    protected init(): void {
        this.id = MyWidget.ID;
        this.title.label = 'My Widget';
        this.title.closable = true;
        this.update();  // ← key: triggers React rendering
    }

    render(): React.ReactNode {
        return <MyComponent />;
    }
}
```

**OpenDIADS pitfall**: a ReactWidget created via `new` does not trigger `@postConstruct()` — you must obtain the instance through the DI container, or manually call `this.update()` inside `onAfterAttach(msg)`.

### 5.3 ApplicationShell

`ApplicationShell` manages the IDE's Dock Panel layout:
- `mainPanel` — editor area (center)
- `leftPanel` / `rightPanel` — sidebars
- `bottomPanel` — bottom panel (terminal, problems, output)
- `topPanel` — top toolbar

```typescript
@inject(ApplicationShell)
protected readonly shell: ApplicationShell;

// Open a Widget
this.shell.addWidget(widget, { area: 'main' });
this.shell.activateWidget(widget);
```

## 6. Command and Menu System

### 6.1 Command Registration

```typescript
export const MyCommand: Command = {
    id: 'my-extension:doSomething',
    label: 'Do Something'
};

@injectable()
export class MyCommandContribution implements CommandContribution {
    registerCommands(registry: CommandRegistry): void {
        registry.registerCommand(MyCommand, {
            execute: () => { /* ... */ }
        });
    }
}
```

### 6.2 Menu Registration

```typescript
@injectable()
export class MyMenuContribution implements MenuContribution {
    registerMenus(menus: MenuModelRegistry): void {
        menus.registerMenuAction(CommonMenus.EDIT_FIND, {
            commandId: MyCommand.id,
            label: 'Do Something'
        });
    }
}
```

## 7. File Service and Custom Editors

### 7.1 Custom Editor Registration

Custom editors (such as the GLSP diagram editor) are registered via the `OpenHandler` interface:

```typescript
@injectable()
export class MyEditorOpenHandler implements OpenHandler {
    readonly id = 'my-editor';
    
    canHandle(uri: URI): number {
        return uri.path.ext === '.myext' ? 1000 : 0;
    }
    
    async open(uri: URI): Promise<EditorWidget> {
        const widget = new MyEditorWidget(uri);
        await widget.init();
        return widget;
    }
}
```

### 7.2 GLSP Integration Pattern

The GLSP editor uses the `GLSPDiagramLanguage` + `DiagramOpener` pattern:

```typescript
export const LdLanguage: GLSPDiagramLanguage = {
    contributionId: 'opendiads-ld',
    label: 'LD Editor',
    diagramType: 'ld-diagram',
    fileExtensions: ['.ld']
};

@injectable()
export class LdTheiaFrontendModule extends GLSPTheiaFrontendModule {
    readonly diagramLanguage = LdLanguage;
    
    bindDiagramConfiguration(context: ContainerContext): void {
        context.bind(DiagramConfiguration).to(LdDiagramConfiguration);
    }
}
```

## 8. Communication Protocol

### 8.1 JSON-RPC (Frontend ↔ Backend)

```
Frontend Service Proxy (auto-generated)
        ↕ JSON-RPC over WebSocket
Backend Service Implementation (ConnectionHandler)
```

```typescript
// common/ — shared interface definitions
export const MyService = Symbol('MyService');
export interface MyService {
    doSomething(param: string): Promise<Result>;
}

// node/ — backend implementation
@injectable()
export class MyServiceBackend implements MyService, JsonRpcServer<MyServiceClient> {
    async doSomething(param: string): Promise<Result> { ... }
}

// browser/ — frontend proxy (auto-generated via JsonRpcProxy)
@injectable()
export class MyServiceProxy implements MyService {
    constructor(@inject(MyService) protected readonly proxy: JsonRpcProxy<MyService>) {}
    async doSomething(param: string) { return this.proxy.doSomething(param); }
}
```

## 9. Common Pitfalls (OpenDIADS Experience-Verified)

### 9.1 Symbol Duplication (D97)

**Problem**: a physical `node_modules/@theia/core` copy in an extension causes esbuild to bundle it as a standalone module instance → `Symbol("FrontendApplicationContribution")` is duplicated → DI fails silently

**Diagnosis**: `grep -c 'Symbol("FrontendApplicationContribution")' lib/frontend/bundle.js` must = 1

**Fix**: delete all physical `node_modules/` copies in extensions, resolving all dependencies through the app's `node_modules/`

### 9.2 React Multiple Instances

**Problem**: an extension imports directly from `"react"` → multiple React instances in the bundle → hooks return null

**Fix**: uniformly use `import React from '@theia/core/shared/react'`

### 9.3 @injectable Duplication

**Problem**: npm installs different versions of `@theia/core` for different `@theia/*` sub-packages → decorator duplication in the inversify container

**Fix**: pin exact versions + npm dedupe

### 9.4 Browser Mode 404

**Problem**: `@eclipse-glsp/theia-integration` binds `BackendApplicationServer` first but does not include `express.static`

**Fix**: unconditionally call `defaultServeStatic(app)` in the main `main.js`, bypassing the `isBound` check

### 9.5 Stale Build Artifacts

**Problem**: after modifying `.ts` source but not recompiling → `lib/*.js` is the old version → the fix does not take effect

**Fix**: after modifying source, run `npm run build`, and verify with `grep -c 'newMethodName' lib/**/*.js`

## 10. Reference Value for OpenDIADS

### 10.1 Validated Patterns

| Pattern | OpenDIADS Application | Status |
|------|-------------|:----:|
| DI container + ContainerModule | Studio extension architecture | ✅ |
| FrontendApplicationContribution | LD/FBD tool panel initialization | ✅ |
| ReactWidget | HMI Designer, Signal Browser, Debug Panel | ✅ |
| GLSPTheiaFrontendModule | LD/FBD GLSP editor | ✅ |
| GLSPSocketServerContribution | GLSP Server process management | ✅ |
| file: link + preserveSymlinks | Extension dependency resolution | ✅ |
| theia.target: "browser" | PC+Web dual-end deployment | ✅ |

### 10.2 Architecture Decision Reference

1. **GLSP integration**: Theia's `GLSPTheiaFrontendModule` + `GLSPDiagramConfiguration` pattern is the standard path for graphical editor integration
2. **DI container**: InversifyJS's `ContainerModule` pattern achieves a fully pluggable architecture; new OpenDIADS extensions should follow this pattern
3. **Dual-end strategy**: the `theia.target = "browser"` + Electron thin-shell pattern has been validated as feasible
4. **Extension dependencies management**: the `peerDependencies` + exact-version `overrides` strategy is the key to resolving dependency conflicts

> **Document version**: v1.0
> **Generated date**: 2026-07-30
> **Reference sources**: Eclipse Theia official site documentation (theia-ide.org/docs/architecture/, /docs/authoring_extensions/, /docs/frontend_application_contribution/), Eclipse Theia GitHub (eclipse-theia/theia), OpenDIADS Theia migration experience (D71, D95-D100), GLSP node-json-theia template source (v2.7.0)