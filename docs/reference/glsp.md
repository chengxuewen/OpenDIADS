# Eclipse GLSP — Graphical Editor Framework

> Competitor reference document — industrial control / automation industry
> Research date: 2026-07-30
> Version: GLSP 2.x (currently 2.7.x, 2.8.0-next in development)
> License: EPL-2.0 / GPL-2.0 Classpath Exception (GPLCP)
> Status: active reference

---

## 1. Product profile

| Dimension | Details |
|------|------|
| Official site | https://projects.eclipse.org/projects/ecd.glsp |
| GitHub organization | https://github.com/eclipse-glsp (30+ repos) |
| License | EPL-2.0 / GPL-2.0 Classpath Exception |
| Community size | GitHub ~233 stars (main repository), 40+ npm packages |
| Documentation | https://www.eclipse.org/glsp/documentation/ |
| Languages | Java (glsp-server) + TypeScript (glsp-client, theia-integration) |
| npm prefix | `@eclipse-glsp/*` |
| Build systems | pnpm workspace (TypeScript repos); Maven (Java repos) |

GLSP (Graphics, Layout, Styling, and Presentation) is a **complete graphical editor framework** under the Eclipse Foundation, offering a full-stack solution ranging from the low-level graphics engine to IDE integration, and from protocol definition to a code-generation CLI.

**OpenDIADS research focus**: GLSP is the core framework for the OpenDIADS LD/FBD GLSP editor migration (D92). This document focuses on repository structure, the Theia integration pattern, differences in the sprotty fork, template structure, and the pitfalls encountered in the actual OpenDIADS migration.

---

## 2. Repository structure

### 2.1 Repository overview

| Repository | Purpose | Tech stack | Language | Stars |
|------|------|--------|------|-------|
| glsp | meta repository (README, CI config) | — | TS | 233 |
| glsp-client | client core + examples | pnpm workspace | TS | 51 |
| glsp-server-node | Node.js server + examples | pnpm workspace | TS | 23 |
| glsp-server | Java server core | Maven | Java | 45 |
| glsp-server-core | Java server base components | Maven | Java | — |
| glsp-core | core framework (client + TS/Node server) | pnpm workspace | TS | 1 |
| glsp-theia-integration | Theia integration | pnpm workspace | TS | 23 |
| glsp-vscode-integration | VS Code extension | pnpm workspace | TS | 26 |
| glsp-eclipse-integration | Eclipse IDE integration | Maven | Java | 9 |
| glsp-examples | 4 project templates | mixed | mixed | 53 |
| glsp-website-source | website sources | Vite/Docker | HTML | 2 |
| glsp-playwright | E2E test library | pnpm workspace | TS | 1 |
| glsp-tools | code generation tools (glsp-cli, glsp-maven-plugin) | Maven | Java | — |
| .github | GitHub Actions workflows | — | — | 0 |
| .eclipsefdn | Eclipse Foundation configuration | — | Jsonnet | 0 |

### 2.2 Relationships between repositories

```
                         ┌─────────────────────┐
                         │    glsp-client      │  ← TypeScript client core
                         │    (@eclipse-glsp/  │
                         │     client, protocol│
                         │     , sprotty)      │
                         └──────────┬──────────┘
                                    │ JSONRPC 2.0
                         ┌──────────┴──────────┐
                         │    transport layer  │
                         │  WebSocket/Socket.IO│
                         │  MCP/JSONRPC/SSE    │
                         └──────────┬──────────┘
                                    │
              ┌─────────────────────┼─────────────────────┐
              │                     │                     │
    ┌─────────┴─────────┐  ┌─────────┴─────────┐  ┌────────┴──────────┐
    │ glsp-server-node  │  │ glsp-server       │  │ glsp-tools        │
    │ (TS server)       │  │ (Java server)     │  │ (glsp-cli)        │
    └───────────────────┘  └───────────────────┘  └───────────────────┘
              │
              │ integrated into the IDE
              ▼
    ┌───────────────────────────────────────────────────┐
    │ glsp-theia-integration  (Theia integration)       │
    │ glsp-vscode-integration (VS Code integration)     │
    │ glsp-eclipse-integration (Eclipse IDE integration)│
    └───────────────────────────────────────────────────┘
```

### 2.3 Repository positioning

- **glsp-client**: the single client core. Contains `@eclipse-glsp/client` (DiagramEngine, ModelManager, FeatureRegistry), `@eclipse-glsp/protocol` (JSONRPC protocol definitions), and a rendering layer based on the `@eclipse-glsp/sprotty` fork. It is the **only client dependency** of the OpenDIADS GLSP extension.
- **glsp-server-node**: TypeScript server, providing `@eclipse-glsp/server`, `@eclipse-glsp/server-protocol`, `@eclipse-glsp/server-api` and others. It is the reference template for the OpenDIADS scenario (napi-rs bridge).
- **glsp-server (Java)**: Java server, providing `DiagramService`, `CommandStack`, `ActionManager`, `ModelState`. Commonly used by large projects in industrial scenarios.
- **glsp-theia-integration**: the core repository for Theia integration. Provides `@eclipse-glsp/theia-integration` (frontend widget) and Theia backend contributions (starting the GLSP server). OpenDIADS integrates through this package.
- **glsp-tools**: code generation tools, `glsp-cli` (Yeoman generator) and `glsp-maven-plugin` (Maven integration), capable of generating template projects.

---

## 3. Technical architecture

### 3.1 Overall architecture

```
┌────────────────────────────────────────────────────────────────────┐
│ CLIENT LAYER (TypeScript, runs in browser/Electron)                │
│  ┌───────────────────────────────────────────────────────────────┐ │
│  │ @eclipse-glsp/client — core engine                            │ │
│  │  • DiagramEngine       — event-driven rendering engine        │ │
│  │  • ModelManager        — manages GModel (graphical model)     │ │
│  │  • FeatureRegistry     — registers Feature (move/select/zoom) │ │
│  │  • ActionDispatcher    — clientAction → server                │ │
│  └───────────────────────────────────────────────────────────────┘ │
│  ┌───────────────────────────────────────────────────────────────┐ │
│  │ @eclipse-glsp/sprotty — Sprotty fork (view layer)             │ │
│  │  • SGraphView / SNodeView / SEdgeView — render nodes/edges    │ │
│  │  • ViewRegistry        — type → IView mapping                 │ │
│  │  • ActionDispatcher    — event dispatch (fork-specific)       │ │
│  │  • IView / INotify     — rendering interfaces                 │ │
│  └───────────────────────────────────────────────────────────────┘ │
│  ┌───────────────────────────────────────────────────────────────┐ │
│  │ @eclipse-glsp/theia-integration — Theia integration           │ │
│  │  • GLSPSocketServerContribution — Theia backend lifecycle     │ │
│  │  • GLSPDiagramWidget       — ReactWidget-wrapped editor       │ │
│  │  • GlspEditorContribution  — file open/save/dirty state       │ │
│  └───────────────────────────────────────────────────────────────┘ │
├────────────────────────────────────────────────────────────────────┤
│ TRANSPORT LAYER (cross-layer)                                      │
│  WebSocket · Socket.IO · MCP RPC · JSONRPC · SSE                   │
├────────────────────────────────────────────────────────────────────┤
│ SERVER LAYER (TypeScript / Java)                                   │
│  ┌───────────────────────────────────────────────────────────────┐ │
│  │ glsp-server-node (TypeScript)                                 │ │
│  │  • @eclipse-glsp/server        — server core                  │ │
│  │  • @eclipse-glsp/server-api    — server interface defs        │ │
│  │  • @eclipse-glsp/server-protocol — server protocol defs       │ │
│  │  • @eclipse-glsp/server-theia  — Theia backend integration    │ │
│  └───────────────────────────────────────────────────────────────┘ │
│  ┌───────────────────────────────────────────────────────────────┐ │
│  │ glsp-server-java (Java)                                       │ │
│  │  • DiagramService   — core service                            │ │
│  │  • CommandStack     — command management (undo/redo)          │ │
│  │  • ActionManager    — Action → Response routing               │ │
│  │  • ModelState       — server-side model state                 │ │
│  │  • DefaultModelState — default JSON model implementation      │ │
│  └───────────────────────────────────────────────────────────────┘ │
└────────────────────────────────────────────────────────────────────┘
```

### 3.2 npm package matrix

#### glsp-client repository (pnpm workspace)

| Package name | Description |
|------|------|
| `@eclipse-glsp/client` | client core (DiagramEngine, ModelManager, FeatureRegistry) |
| `@eclipse-glsp/protocol` | shared JSONRPC protocol (action, model, response types) |
| `@eclipse-glsp/sprotty` | Sprotty fork (ViewRegistry, ActionDispatcher, IView) |
| `@eclipse-glsp/sprotty-svg` | SVG renderer |
| `@eclipse-glsp/sprotty-html` | HTML node renderer |
| `@eclipse-glsp/sprotty-gl` | WebGL renderer |
| `@eclipse-glsp/sprotty-debug` | debugging UI (Model Explorer, Log Viewer) |
| `@eclipse-glsp/sprotty-vscode` | VS Code editor integration |
| `glsp-workflow-example` | workflow example |
| `glsp-mcp-example` | MCP connector example |

#### glsp-server-node repository (pnpm workspace)

| Package name | Description |
|------|------|
| `@eclipse-glsp/server` | server core (DiagramService implementation) |
| `@eclipse-glsp/server-protocol` | server protocol definitions |
| `@eclipse-glsp/server-api` | server interface API |
| `@eclipse-glsp/server-theia` | Theia backend integration |
| `@eclipse-glsp/server-socketio` | Socket.IO transport implementation |
| `@eclipse-glsp/server-socket` | WebSocket transport implementation |
| `@eclipse-glsp/server-sse` | Server-Sent Events transport |
| `@eclipse-glsp/server-jsonrpc` | JSONRPC transport implementation |

#### glsp-theia-integration repository (pnpm workspace)

| Package name | Description |
|------|------|
| `@eclipse-glsp/theia-integration` | Theia integration core (DiagramWidget, GLSPSocketServerContribution) |
| `@eclipse-glsp/theia-protocol-connector` | Theia ↔ Server protocol bridge |
| `@eclipse-glsp/theia-socket-connector` | Socket.IO connector |
| `@eclipse-glsp/theia-mcp-connector` | MCP connector |
| `@eclipse-glsp/theia-quick-open` | Theia Quick Open integration |

### 3.3 Versions

| Repository | Current version |
|------|----------|
| glsp-client | 2.7.0 (released), 2.8.0-next (main branch) |
| glsp-server-node | 2.7.0 (released), 2.8.0-next (main branch) |
| glsp-theia-integration | 2.7.0 (released), 2.8.0-next (main branch) |
| glsp-core | 2.8.0-next (main branch) |

### 3.4 Core components

| Component | Layer | Description |
|------|-----|------|
| **DiagramEngine** | Client | core engine, manages ModelManager + FeatureRegistry + ActionDispatcher |
| **ModelManager** | Client | manages GModel (graphical model), handles modelUpdate sent by the server |
| **ActionDispatcher** | Client | sends clientAction (user input) to the server |
| **FeatureRegistry** | Client | manages the Feature set (move, select, hover, zoom, etc.) |
| **Feature** | Client | a single interaction capability (onEvent, activate/deactivate) |
| **ViewRegistry** | Client | manages the type → IView mapping (renders a specific node type) |
| **IView** | Client | rendering interface (configureModelElement → SVG/HTML) |
| **DiagramService** | Server | server core, receives actions and returns responses |
| **CommandStack** | Server | command management (undo/redo), based on the Command pattern |
| **ActionManager** | Server | Action → Response routing |
| **ModelState** | Server | server-side graphical model state (DefaultModelState) |
| **GLSPSocketServerContribution** | Theia Backend | Theia lifecycle integration, starts the GLSP server subprocess |
| **GLSPDiagramWidget** | Theia Frontend | ReactWidget-wrapped graphical editor |
| **GlspEditorContribution** | Theia Frontend | file open/save/dirty state management |


---

## 4. Key features

### 4.1 Full graphical editor stack

GLSP provides a full-stack solution from **low-level graphics rendering** to **IDE integration**, and is the most complete open-source graphical editor framework in the industrial field:

| Layer | Provided by GLSP | Currently missing in OpenDIADS |
|------|-----------|-----------------|
| Graphics engine | DiagramEngine (event-driven rendering) | manual SVG state management |
| Model management | ModelManager (GModel lifecycle) | no unified model |
| Command framework | CommandStack (undo/redo, Command pattern) | manual JSON snapshots |
| Interaction layer | FeatureRegistry (move/select/zoom/rotate) | manual event binding |
| View system | ViewRegistry (type→IView mapping) | manual rendering logic |
| Protocol layer | JSONRPC 2.0 (clientAction↔server response) | none |
| Backend framework | DiagramService / ActionManager | none |
| IDE integration | Theia / VS Code / Eclipse | must be implemented in-house |
| Code generation | glsp-cli (Yeoman templates) | none |

### 4.2 Rendering backend separation

Through the three rendering backends `@eclipse-glsp/sprotty-svg`, `@eclipse-glsp/sprotty-html` and `@eclipse-glsp/sprotty-gl`, SVG, HTML and WebGL rendering modes are supported; the renderer is fully separated from the model/logic and can be switched by configuration.

### 4.3 Command framework

`CommandStack` (server side) provides undo/redo based on the Command pattern, supporting `CommandStackAccessor.execute(...)` to execute arbitrary commands and `commandStack.undo()` / `redo()` for reverse execution. OpenDIADS currently maintains JSON snapshots manually; the GLSP command framework is an **out-of-the-box replacement**.

### 4.4 Multiple transports

Multiple transport protocols are supported between client and server: WebSocket, Socket.IO, Server-Sent Events (SSE), JSONRPC, and the MCP (Model Context Protocol) connector. OpenDIADS uses Socket.IO (through `@eclipse-glsp/server-socketio`).

### 4.5 Code generation

`glsp-cli` (Yeoman generator) provides 4 templates:
- `empty`: completely blank, built from scratch
- `tasklist`: lightweight task list example
- `full`: complete graphical editor (with all Features)
- `full-java`: complete graphical editor + Java backend

### 4.6 Debugging tools

`@eclipse-glsp/sprotty-debug` provides Model Explorer (tree-style model browsing) and Log Viewer (action/response logs), built into all example projects. After the migration, OpenDIADS can use this tool directly to debug LD/FBD diagram models.

---

## 5. Deep analysis of the Sprotty fork

### 5.1 Why the fork

The GLSP team forked the sprotty implementation of [eclipse-sirius/sirius-web](https://github.com/eclipse-sirius/sirius-web) and created `@eclipse-glsp/sprotty`. The main motivations for the fork:

1. **Decoupling from the GLSP protocol**: native sprotty (eclipse/sprotty) manipulates DOM elements directly, whereas GLSP needs to overlay `GModelIndex` on top of sprotty (server-sent model → client view); the fork modifies the `IView.configureModelElement` interface to support the GLSP model.
2. **DI injection system**: the fork introduces Inversify DI, where each view is registered into `ViewRegistry` via `@injectable()`; native sprotty has no DI support.
3. **Integration with the GLSP server**: the fork provides `GLSPDiagramEngine` (a concept absent from native sprotty), which automatically handles the complete action→server→response→modelUpdate→reconfigure cycle.

**Key fact**: native `sprotty` (eclipse/sprotty) and `@eclipse-glsp/sprotty` are two independent packages and are **incompatible**. Decision D99 is based exactly on this — mix-importing sprotty (features) and @eclipse-glsp/sprotty (views) is the OpenDIADS compromise.

### 5.2 Detailed sprotty fork differences

| Feature | Native sprotty (eclipse/sprotty) | @eclipse-glsp/sprotty (fork) |
|------|-------------------------------|------------------------------|
| DI system | none | Inversify (`@injectable`) |
| ViewRegistry | manual registration | automatic discovery by the DI container |
| Integration with GLSP server | none | `GLSPDiagramEngine` automatically handles action dispatch |
| `IView.configureModelElement` | native sprotty interface | extended interface, supports `configureModelElement` + `configureFeature` |
| ActionDispatcher | standalone | integrated with the GLSP action system |
| NPM package name | `sprotty` | `@eclipse-glsp/sprotty` |
| Maintainer | eclipse-sirius team | GLSP team |
| Stars | 329 | built into the glsp-client repository |

### 5.3 The actual OpenDIADS mixed-import approach

Because of decision D99, OpenDIADS adopts a mixed import strategy:

```typescript
// FROM @eclipse-glsp/sprotty (views + DI)
import { SGraphView, PolylineEdgeView } from '@eclipse-glsp/sprotty';
import { configureModelElement } from '@eclipse-glsp/sprotty';

// FROM sprotty (features)
import { selectFeature, moveFeature, hoverFeature } from 'sprotty';
```

**Reasons**:
- the features of `@eclipse-glsp/sprotty` are re-exported through CJS `__exportStar`, so after esbuild bundling `DEFAULT_FEATURES` may be `undefined`
- importing directly from subpaths is more reliable: `import { SGraphView } from 'sprotty/lib/graph/views'`

### 5.4 D99 decision record

```markdown
## D99: GLSP module isolation — sprotty vs @eclipse-glsp/sprotty
- **Date**: 2026-07-30
- **Decision**: import configureModelElement and the view classes (SGraphView, PolylineEdgeView) from
  @eclipse-glsp/sprotty to ensure DI Symbol consistency; import features (selectFeature, moveFeature,
  etc.) from sprotty to avoid the undefined DEFAULT_FEATURES error
- **Rationale**: @eclipse-glsp/sprotty is GLSP's fork of sprotty and uses different DI Symbols
  (ViewRegistration, ActionDispatcher, etc.). Importing views from sprotty registers them on the wrong
  Symbol and they are invisible to ViewRegistry. But the features of @eclipse-glsp/sprotty are
  re-exported through CJS __exportStar, so after esbuild bundling DEFAULT_FEATURES may be undefined
- **Approach**: mixed imports: views from @eclipse-glsp/sprotty, features from sprotty
```

---

## 6. Template project structure and Theia integration pattern

### 6.1 Template projects (glsp-examples)

The `glsp-examples` repository provides 4 templates, covering every scenario from building from scratch to full IDE integration:

| Template | Description | Number of dependencies | Suited for |
|------|------|-----------|------|
| `empty` | completely blank, depends only on `@eclipse-glsp/client` + `@eclipse-glsp/protocol` | 3 core packages | building from scratch, minimal dependencies |
| `tasklist` | lightweight task list example, including full client + server + Theia integration | 10+ packages | rapid prototyping |
| `full` | complete graphical editor with all Features (move/select/zoom/rotate/hover) | 15+ packages | production-grade editors |
| `full-java` | complete editor + Java backend (`DiagramService`, `CommandStack`) | 15+ packages | industrial-grade Java projects |

**Template structure**:

```
glsp-examples/
├── tasklist/
│   ├── packages/
│   │   ├── client/          ← @eclipse-glsp/client integration
│   │   │   ├── index.ts     ← entry: DiagramEngine configuration
│   │   │   ├── views/       ← IView implementations
│   │   │   └── model-state.ts ← DefaultModelState (frontend state)
│   │   ├── server/          ← glsp-server-node integration
│   │   │   ├── diagram-service.ts ← DiagramService implementation
│   │   │   ├── actions/     ← ActionHandler implementations
│   │   │   └── model-state.ts ← server-side ModelState
│   │   └── theia/           ← theia-integration integration
│   │       ├── frontend/    ← Theia frontend extension
│   │       └── backend/     ← Theia backend extension
│   └── package.json
├── full/
│   ├── packages/
│   │   ├── client/          ← with all Features (move/select/zoom/rotate)
│   │   ├── server/          ← with full ActionHandler implementation
│   │   └── theia/           ← Theia integration
└── full-java/
    ├── packages/
    │   ├── client/          ← same as full
    │   └── server/          ← Java backend (Maven)
```

### 6.2 Theia integration pattern

GLSP Theia integration works through the following flow:

```
User opens a .ld file
  → GlspEditorContribution.getFileExtension() matches 'ld'
  → GlspEditorContribution.editorCreated() opens the editor
  → Theia frontend creates the GLSPDiagramWidget
  → GLSPSocketServerContribution starts the server subprocess
  → client DiagramEngine connects to the server over WebSocket
  → RequestModelAction → RequestModelHandler.execute()
  → RequestModelHandler.reportModelLoading()
  → load the .ld file → generate GModel → send modelUpdate → client renders
```

**Integration points (OpenDIADS reference)**:

1. **Frontend Module**: DI bindings (`DISymbol`, `GLSPDiagramWidget`, `GlspEditorContribution`)
2. **Backend Module**: `GLSPSocketServerContribution` registration (specifying the server entry path and subprocess configuration)
3. **File Extension**: `GlspEditorContribution.getFileExtension()` returns `'ld'`, triggering the file association

### 6.3 Key file list (Theia integration)

| File | Description |
|------|------|
| `packages/theia/frontend/index.ts` | Theia frontend extension entry (ReactWidget rendering, DiagramEngine configuration) |
| `packages/theia/frontend/frontend-module.ts` | DI binding file |
| `packages/theia/backend/backend-module.ts` | Theia backend contribution (GLSPSocketServerContribution) |
| `packages/client/index.ts` | client entry (DiagramEngine, ModelManager, FeatureRegistry) |
| `packages/client/views.ts` | IView implementations (`configureModelElement`) |
| `packages/server/index.ts` | server entry (`launchLdServer()`, `LdDiagramModule`) |
| `packages/server/diagram-service.ts` | DiagramService implementation |
| `packages/server/actions/` | ActionHandler implementations (RequestModelHandler, etc.) |

---

## 7. Current state and ecosystem

### 7.1 Repository structure

- **Eclipse Foundation project**, 30+ repositories, dual system of pnpm workspace (TypeScript) + Maven (Java)
- **Core repositories**: `glsp-client` (51 stars), `glsp-theia-integration` (23 stars), `glsp-examples` (53 stars)
- **Code generation**: `glsp-cli` (Yeoman generator), `glsp-maven-plugin` (Maven)
- **E2E testing**: `glsp-playwright` (dedicated Playwright test library)

### 7.2 Ecosystem positioning

GLSP is the **only** framework under the Eclipse Foundation that provides a complete graphical editor stack. Compared with Sirius Web (semantic-model oriented) and Kite (archived), GLSP covers **all layers** from rendering to IDE integration.

**Competitor comparison**:

| Framework | Full stack | Theia integration | Code generation | Verified in industrial projects |
|------|------|-----------|---------|------------|
| Eclipse GLSP | ✅ complete | ✅ native | ✅ glsp-cli | ✅ Neuron (GLSP integration verified) |
| Sirius Web | ✅ complete | ✅ native | ✅ | ⚠️ semantic-model oriented |
| Sprotty | ❌ rendering only | ⚠️ manual | ❌ | ✅ widely used |



---

## 7. Current state and ecosystem

### 7.1 Repository structure

- **Eclipse Foundation project**, 30+ repositories, dual system of pnpm workspace (TypeScript) + Maven (Java)
- **Core repositories**: glsp-client (51 stars), glsp-theia-integration (23 stars), glsp-examples (53 stars)
- **Code generation**: glsp-cli (Yeoman generator), glsp-maven-plugin (Maven)
- **E2E testing**: glsp-playwright (dedicated Playwright test library)

### 7.2 Ecosystem positioning

GLSP is the only framework under the Eclipse Foundation that provides a complete graphical editor stack. Compared with Sirius Web (semantic-model oriented) and Kite (archived), GLSP covers all layers from rendering to IDE integration.

| Framework | Full stack | Theia integration | Code generation | Verified in industrial projects |
|------|------|-----------|---------|------------|
| Eclipse GLSP | ✅ complete | ✅ native | ✅ glsp-cli | ✅ Neuron |
| Sirius Web | ✅ complete | ✅ native | ✅ | ⚠️ semantic-model oriented |
| Sprotty | ❌ rendering only | ⚠️ manual | ❌ | ✅ widely used |

### 7.3 Community activity

- GitHub Issues: about 200 open issues (as of 2026-07)
- Release frequency: 2.7.0 released in 2026 (2.0 in 2023-10)
- Contributors: 30+ active contributors, mainly from Eclipse Foundation members (Siemens, Bosch, SAP and others)
- Discussion: Eclipse mailing lists + GitHub Discussions + Stack Overflow

---

## 8. OpenDIADS migration analysis

### 8.1 Current state of OpenDIADS

| Component | Current in OpenDIADS | Provided by GLSP |
|------|-------------|----------|
| Frontend editor | LdEditorWidget (929 lines, React+SVG) | GLSPDiagramWidget (automatic integration) |
| Diagram model management | manual JSON state management | ModelManager (GModel lifecycle) |
| undo/redo | LdGModelState (118 lines, JSON snapshots) | CommandStack (Command pattern) |
| Rendering engine | manual SVG DOM manipulation | DiagramEngine + ViewRegistry |
| Interaction layer | manual event binding (touch/click) | FeatureRegistry (move/select/zoom) |
| IDE integration | manual onStart() → initializeLayout() | GlspEditorContribution (automatic file association) |
| Dirty state | none | automatic (dirty state tracking) |
| File opening | manual instantiation by LdEditorWidget | automatic (.ld extension match) |
| Tool palette | LdPaletteWidget (created via new) | GLSPPalette (automatic registration) |

### 8.2 Dead code / unimplemented items found

| Dead code / missing | File | Description |
|------------|------|------|
| LdSprottyDiagramWidget | opendiads-ld-glsp/src/ | exported but never instantiated by the DI container |
| sprotty-theia | package.json | depends on sprotty-theia ^0.12.0, deprecated in GLSP 2.x |
| @eclipse-glsp/client | package.json | package does not exist in node_modules |
| @eclipse-glsp/protocol | package.json | same as above |
| @eclipse-glsp/server-node | package.json | same as above |
| server/index.ts | opendiads-ld-glsp/src/server/ | defines launchLdServer() but is never called |
| theiaExtensions | package.json | no backend entry registered |

### 8.3 Migration benefits

- remove ~929 lines of LdEditorWidget, replaced by automatic GLSP integration
- remove ~118 lines of LdGModelState, replaced by CommandStack
- ModelManager automatically handles the modelUpdate → reconfigure() cycle
- FeatureRegistry provides out-of-the-box move/select/zoom/hover
- automatic dirty state tracking and save functionality
- Command-pattern-based undo/redo, with no manual snapshots
- the .ld extension automatically triggers the GLSP editor
- @eclipse-glsp/sprotty-debug provides Model Explorer and Log Viewer

### 8.4 Migration costs

- learning cost: the full GLSP stack (client/server/theia-integration)
- sprotty fork confusion: sprotty and @eclipse-glsp/sprotty are incompatible, requiring the D99 mixed imports
- DI binding: every view needs @injectable() and registration in the DI container
- a standalone GLSP server subprocess (Node.js)
- napi-rs bridge: GLSP server → Rust compiler isolated through worker_threads (D94)
- esbuild is unreliable for CJS __exportStar exports, requiring subpath imports
- 26 Playwright E2E tests need to be rewritten

---

## 9. Migration implementation steps

### 9.1 Phase 0: infrastructure validation

| Step | Description | File |
|------|------|------|
| P0.1 | remove sprotty-theia, install @eclipse-glsp/theia-integration | opendiads-ld-glsp/package.json |
| P0.2 | install @eclipse-glsp/client, @eclipse-glsp/protocol, @eclipse-glsp/server | opendiads-ld-glsp/package.json |
| P0.3 | create the server directory structure (diagram-service.ts, actions/) | opendiads-ld-glsp/src/server/ |
| P0.4 | register the Theia backend entry (theiaExtensions) | opendiads-ld-glsp/package.json |
| P0.5 | verify tsc --noEmit reports no errors | — |

### 9.2 Phase 1: client implementation

| Step | Description | File |
|------|------|------|
| P1.1 | implement LdDiagramEngine (DiagramEngine + ModelManager + FeatureRegistry) | opendiads-ld-glsp/src/client/ |
| P1.2 | implement LD views (configureModelElement, reusing ld-views.tsx SVG components) | opendiads-ld-glsp/src/client/ld-views.ts |
| P1.3 | implement LdPaletteWidget (through the DI container) | opendiads-ld-glsp/src/client/ |
| P1.4 | implement the Theia frontend module (DI bindings) | opendiads-ld-glsp/src/client/frontend-module.ts |
| P1.5 | implement GlspEditorContribution (.ld file association) | opendiads-ld-glsp/src/client/ |

### 9.3 Phase 2: server implementation

| Step | Description | File |
|------|------|------|
| P2.1 | implement LdDiagramService | opendiads-ld-glsp/src/server/ |
| P2.2 | implement RequestModelHandler (.ld → GModel) | opendiads-ld-glsp/src/server/actions/ |
| P2.3 | implement ModelState | opendiads-ld-glsp/src/server/ |
| P2.4 | implement WorkerPool (compilation executed in a worker) | opendiads-ld-glsp/src/server/ |
| P2.5 | implement the napi-rs bridge | opendiads-ld-glsp/src/server/ |
| P2.6 | register StatusActionNoOpHandler | opendiads-ld-glsp/src/server/ |

### 9.4 Phase 3: FBD replication

| Step | Description | File |
|------|------|------|
| P3.1 | copy the LD client to FBD, modify the views (function blocks) | opendiads-fbd-glsp/src/client/ |
| P3.2 | copy the LD server to FBD | opendiads-fbd-glsp/src/server/ |
| P3.3 | modify GlspEditorContribution to support the .fbd extension | opendiads-fbd-glsp/src/client/ |

**Total schedule**: estimated 10-15 days (including test rewriting)

---

## 10. Actual migration pitfalls

### 10.1 GLSP server stdout is consumed by the port discovery mechanism

- Problem: console.log() does not output to the Theia log in the GLSP server process
- Cause: GLSPSocketServerContribution reads stdout for port discovery, and other lines are discarded
- Solution: must use console.error() (stderr)
- Prohibition: do not use console.log() for debugging in GLSP server code

### 10.2 StatusAction dispatch failure prevents loadSourceModel from being called

- Problem: after opening a .ld file, loadSourceModel() is never called
- Cause: RequestModelActionHandler.execute() calls reportModelLoading() to dispatch a StatusAction; without a handler it throws GLSPServerError
- Solution: register StatusActionNoOpHandler

### 10.3 undefined edge type causes GModelIndex to throw

- Problem: GModelIndex.doIndex() throws "type property must not be undefined"
- Cause: edges in the .ld JSON file lack the type field
- Solution: edge.type ?? 'edge:wire'

### 10.4 esbuild CJS named exports are unreliable

- Problem: import { SGraphView } from 'sprotty' is undefined after esbuild bundling
- Cause: sprotty is a CJS module, export * from './graph/views' re-export, and esbuild is unreliable for CJS
- Solution: import directly from subpaths: import { SGraphView } from 'sprotty/lib/graph/views'

### 10.5 GLSP view classes must be @injectable

- Problem: error "Views should be @injectable"
- Solution: add the @injectable() decorator to all view classes

### 10.6 GLSP server process cannot be killed by port

- Problem: kill $(lsof -t -i:3100) only terminates the Theia backend
- Solution: ps aux | grep 'ld-glsp.*server/index' | awk '{print $2}' | xargs kill

---

## 11. Market positioning

| Dimension | Details |
|------|------|
| Positioning | industrial-grade complete graphical editor framework (full stack) |
| Price | open source and free (EPL-2.0) |
| Target customers | industrial/automation projects that need a graphical editor |
| Competitors | Sirius Web, Sprotty, Eclipse IDE |
| Strengths | full-stack coverage, native Theia integration, code generation, multi-transport support |
| Weaknesses | Java backend is unfriendly to Rust, sprotty fork confusion, small community |

---

## 12. Product highlights

1. Complete full stack: from the low-level graphics engine to IDE integration, no need to assemble multiple frameworks
2. Native Theia integration: automatically handles file opening, dirty state, saving
3. Command framework: Command-pattern-based undo/redo
4. Multi-transport support: WebSocket, Socket.IO, SSE, JSONRPC, MCP
5. Code generation: glsp-cli provides 4 templates
6. Debugging tools: Model Explorer + Log Viewer built in
7. Rendering separation: three switchable backends SVG/HTML/WebGL
8. DI system: Inversify DI container, automatic view discovery
9. Eclipse Foundation backing: industrial-grade project, long-term maintenance guarantee

---

## 13. Reference value for OpenDIADS

GLSP is the direct technical foundation for the OpenDIADS LD/FBD GLSP editor migration (D92).

### 13.1 Architecture reference

- Full-stack architecture (§3.1): the OpenDIADS migration needs to cover three layers — client (DiagramEngine + ViewRegistry), server (DiagramService + CommandStack), and Theia integration (GLSPSocketServerContribution)
- Template structure (§6.1): the tasklist template is the minimal runnable reference for the OpenDIADS migration, and the full template provides the complete Feature set
- Theia integration pattern (§6.2): register GlspEditorContribution (.ld file association) and GLSPSocketServerContribution (server startup)

### 13.2 Implementation reference

- sprotty fork differences (§5.2): the D99 mixed-import approach is currently the optimal solution
- Code generation (§4.5): glsp-cli templates can reduce boilerplate code

### 13.3 Migration pitfalls

- 6 pitfalls found (stdout consumption, StatusAction, edge type, CJS exports, @injectable, process kill), all of which need to be resolved before the formal migration
- D99 decision (§5.4): mixed imports are a verified approach

### 13.4 Migration benefits for OpenDIADS

- remove about 1047 lines (929 lines of LdEditorWidget + 118 lines of LdGModelState)
- gain out-of-the-box features such as undo/redo, dirty state, file association and debugging tools
- GLSP framework updates upgrade automatically; OpenDIADS only needs to bump the dependency versions

---

## 14. Deep analysis of the node-json-theia template

> Based on source analysis of `eclipse-glsp/glsp-examples/project-templates/node-json-theia` (v2.7.0) on 2026-07-30

### 14.1 Four-package architecture

```
tasklist-browser-app/   — Theia browser application (theia build + esbuild)
tasklist-glsp-server/   — Node.js GLSP server (tsc + webpack bundling)
tasklist-glsp-client/   — Sprotty client views (tsc compile only)
tasklist-theia/         — Theia glue layer (tsc, depends on client + server)
```

**Build chain**: `tsc -b` (project references) → `webpack` (server bundling) → `theia build` (browser application). The root `tsconfig.json` uses `@eclipse-glsp/ts-config` composite project references.

### 14.2 Key server patterns

**DiagramModule registration**:
```typescript
@injectable()  // ← required! GLSP resolves DiagramModule through DI
export class TaskListDiagramModule extends DiagramModule {
    readonly diagramType = 'tasklist-diagram';
    
    protected bindSourceModelStorage() { return TaskListStorage; }
    protected bindModelState() { return { service: TaskListModelState }; }
    protected bindGModelFactory() { return TaskListGModelFactory; }
    
    protected override configureActionHandlers(binding): void {
        super.configureActionHandlers(binding);
        binding.add(ComputedBoundsActionHandler);  // ← required: layout computation
    }
}
```

**SourceModelStorage (the correct loadSourceModel implementation)**:
```typescript
@injectable()
export class TaskListStorage extends AbstractJsonModelStorage {
    @inject(TaskListModelState)
    protected override modelState: TaskListModelState;

    loadSourceModel(action: RequestModelAction): void {
        const sourceUri = this.getSourceUri(action);  // ← extract the URI from the Action
        const taskList = this.loadFromFile(sourceUri, TaskList.is);  // ← read file + type validation
        this.modelState.updateSourceModel(taskList);  // ← store + index
    }
}
```

**Key detail**: `AbstractJsonModelStorage` already provides base methods such as `getSourceUri()`, `loadFromFile(uri, typeGuard)` and `writeFile()`. `loadFromFile` reads the JSON file and calls the type guard for validation — no need for manual `fs.readFileSync`.

### 14.3 Key client patterns

**Client DI module (the correct import style)**:
```typescript
import { 
    configureDefaultModelElements,  // ← registers all standard views such as SGraphView
    configureModelElement,
    ConsoleLogger, DefaultTypes, 
    initializeDiagramContainer, LogLevel, TYPES
} from '@eclipse-glsp/client';  // ← everything imported from @eclipse-glsp/client

const taskListDiagramModule = new ContainerModule((bind, unbind, isBound, rebind) => {
    context = { bind, unbind, isBound, rebind };
    configureDefaultModelElements(context);  // ← registers the standard views
    configureModelElement(context, DefaultTypes.LABEL, GLabel, GLabelView);
});
```

**Key finding**: the official template **never imports directly from `sprotty`**. All sprotty symbols are obtained indirectly through `@eclipse-glsp/client`, ensuring DI Symbol consistency.

### 14.4 Key Theia integration patterns

**GLSPDiagramConfiguration (connecting the client to the server)**:
```typescript
@injectable()
export class TasklistDiagramConfiguration extends GLSPDiagramConfiguration {
    readonly diagramType = TaskListLanguage.diagramType;

    override configureContainer(container: Container, ...containerConfiguration): void {
        initializeTasklistDiagramContainer(container, ...containerConfiguration);
    }
}
```

**GLSPSocketServerContribution (server process management)**:
```typescript
@injectable()
export class TaskListServerContribution extends GLSPSocketServerContribution {
    readonly id = TaskListLanguage.contributionId;

    createContributionOptions() {
        return {
            executable: MODULE_PATH,  // ← require.resolve('tasklist-glsp-server')
            socketConnectionOptions: { port: getPort(PORT_ARG_KEY, DEFAULT_PORT) },
            additionalArgs: ['--no-consoleLog', '--fileLog', '--logDir', LOG_DIR]
        };
    }
}
```

**Key detail**: the server is a standalone process whose lifecycle `GLSPSocketServerContribution` manages automatically. `executable` points to the webpack-bundled JS file. stdout is used for port discovery (other output is discarded).

### 14.5 CSS injection pattern

The official template `import`s CSS directly in the client DI module — far simpler than a self-built `injectCssVariables()` method:

```typescript
import 'balloon-css/balloon.min.css';
import '../css/diagram.css';
```

### 14.6 Operation handling pattern

```typescript
@injectable()
export class CreateTaskHandler extends JsonCreateNodeOperationHandler {
    readonly elementTypeIds = [DefaultTypes.NODE];

    override createCommand(operation: CreateNodeOperation): MaybePromise<Command | undefined> {
        return this.commandOf(() => {
            this.modelState.sourceModel.tasks.push({ ... });  // ← mutation wrapped in commandOf
        });
    }
}
```

`this.commandOf()` wraps the mutation into a reversible Command and automatically integrates it into the GLSP Undo/Redo system.

*This document is based on actual research into the official Eclipse GLSP repositories on 2026-07-30, covering 30+ repositories, 24 npm packages, 4 project templates and 6 actual migration pitfalls.*

*References: github.com/eclipse-glsp, eclipse.org/glsp/documentation/, projects.eclipse.org/projects/ecd.glsp, npmjs.com/org/eclipse-glsp*