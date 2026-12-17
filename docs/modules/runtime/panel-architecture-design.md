# Panel Architecture Design (Contract Reference — former OpenDIADS AUDEDeck)

> Provenance: reference-port from the donor corpus (see `PROVENANCE.md`); donor design, not an OpenDIADS ruling surface.
>
> OpenDIADS ruling overlay (D119/D191/D207/D212/D219/D221/D224/D225): this donor panel
> contract is external/host/L5 reference input only (D119 froze studio/ld-editor references).
> All panel privileged operations (force/clear, variable write, pause/resume/step/breakpoints,
> stop/restart/reload/update) pass through the D191 security gateway with D207 synchronous
> durable fail-closed privileged audit and never become direct raw core writes (D125 API-only).
> Panel monitoring/values use the D219 debug model: running online views/snapshots carry
> tick/generation/state/source/stale tags with D214 force-overlaid authoritative values;
> authoritative consistent snapshots exist only through the public debug API when the task/
> controller is PAUSED or STOPPED; raw frozen ctx/live offsets are used only suspended/
> stopped; typed variable/force/safe/readback validation follows D224/d202. Diagnostic
> timelines, epochs and loss counters follow D212/D225; panel/log/MCAP adapters preserve
> seq gaps/timeline/loss and never claim privileged-audit evidence from diagnostic records.
> D221 lifecycle resets/invalidation of debug/UI snapshots applies on reset/reload/warm
> update/rollback.


> ⛔ **D117 (2026-09-23)**: This document is a **contract-side** document. AUDEDeck and the Studio HMI designer have been removed from the repository; the Panel implementation is maintained by an **external project**, and this document serves as its implementation reference. The contract-side constraint on this repository is in `the donor's hmi-spec (not ported; donor-only reference)` (IPC 0x16/0x17/0x18 + Config Barrier + Role::Hmi).

**Generated**: 2026-07-19
**Revised**: 2026-07-21

> ℹ️ 2026-07 point-in-time record: Studio has migrated to Theia (D71). ⛔ After D117, `AUDEDeck` and `packages/studio-core/` in this document are **logical component names**, referring to the corresponding implementation of the external Panel project, and no longer represent paths in this repository (the application described in the old text "provided by 3rdparty/AUDEDeck/" has been deleted; "@opendiads/deck-core" is a naming draft that never landed, the actual package was formerly studio-core).

**Dependency decisions**: D64 (Role::HMI), D65 (Panel independent process principle, ⛔ ownership superseded by D117), D66 (Transport layer), D68 (HMI layout deployment), D62 (SignalBridge Hybrid), D63 (cycle-boundary batch), D17 (Config Barrier)
**Reference**: `docs/modules/runtime/ipc-security-design.md`, `the donor's studio-theia-migration spec (not ported; donor-only reference)`
**Design goal**: AUDEDeck runs the HMI layout as an independent operator process, distinct from the Studio designer
|           Studio IDE                 │      │       AUDEDeck          │
│   (developer tool — offline design)  │      │   (operator tool — online monitoring)  │
│                                      │      │                             │
│  · HMI Designer → produces HmiLayout │──────│→ loads HmiLayout (readonly)  │
│  · IEC compiler/debugger             │      │  · real-time signal bridge (subscribe/poll) │
│  · project management/deployment     │      │  · operator login/permissions │
│  · protocol adapter config           │      │  · alarm management/trend recording │
│                                      │      │  · multi-screen navigation │
└──────────────────────────────────────┘      └─────────────────────────────┘
          │        shared layer                       │         connection layer
          ├── widgets/ (React components)             ├── UDS (local Runtime)
          ├── types/hmi.ts (HmiLayout)                ├── WebSocket (remote Runtime)
          └── YAML parser                             └── SimulationHarness (simulation)
```

**Core principles**:
- **Designer writes, panel reads** — Panel does not modify HmiLayout; signal binding happens at design time
- **Shared components, isolated bridge** — Widget rendering reuses Studio; the signal bridge (SignalBridge) is Panel-exclusive
- **Independent process** — Panel deploys independently as a Tauri app or Web PWA, not embedded in the Studio window

---

> **D227-D251 ruling sync (2026-12-17, informative; implementation owed):** D239 keys/session/
> authn/replay contract and D240 safety-stop priority define panel privileged vs safety paths;
> D241 requires privacy/redaction/retention and secure-by-default endpoints (non-loopback needs
> explicit auth+TLS/mTLS+limits), excluding secrets/PII from exports/logs; D242 treats panel/
> DAP/CLI inputs as untrusted with bounds and path confinement; D238's threat model scopes the
> panel/gateway trust boundary; D244 places standard host adapters at host/L5; D247 requires
> negative/security tests; D251 sequences panel/debug slices after the walking skeleton and
> links D230 ledger rows. D191/D207/D219/D221/D224/D225 rules remain in force.

## 1. Five-layer architecture

```
┌──────────────────────────────────────────────────────────────────────────────┐
│                          OpenDIADS AUDEDeck Shell                          │
│                                                                               │
│  ┌───────────────────────────┐    ┌───────────────────────────────────────┐  │
│  │     Plugin System          │    │        Navigation Manager             │  │
│  │  · OperatorLogin           │    │  · SceneRegistry (Screen[])           │  │
│  │  · AlarmManager            │    │  · Screen stack (push/pop)            │  │
│  │  · TrendRecorder           │    │  · Navigation guard (login required)  │  │
│  │  · MultiScreenNav          │    │  · Parameter passing (screen args)    │  │
│  └─────────────┬─────────────┘    └──────────────────┬────────────────────┘  │
│                │                                     │                        │
│  ┌─────────────▼─────────────────────────────────────▼────────────────────┐  │
│  │                   Widget Renderer (via PanelRenderer)                      │  │
│  │  · import from packages/studio-core/widgets/  (7 widgets)                 │  │
│  │  · WidgetProps: { signalValue, ... } — widget does not perceive signal source │  │
│  │  · pure-function components, zero Tauri dependency, both sides share the same code │  │
│  │  · Panel overlay layers: AlarmBanner, LoginOverlay, NavigationBar                │  │
│  └─────────────────────────────┬──────────────────────────────────────────┘  │
│                                │                                              │
│  │                       Signal Bridge (SignalProvider)                       │  │
│  │  · LocalSignalProvider  (UDS, 10ms polling, < 20ms latency)                  │  │
│  │  · WsSignalProvider     (WebSocket push, LAN < 25ms)                     │  │
│  │  · SimSignalProvider    (SimulationHarness, in-process)                       │  │
│  │  · subscribe / unsubscribe / write / snapshot / onUpdate                  │  │
│  └─────────────────────────────┬──────────────────────────────────────────┘  │
│                                │                                              │
│  ┌─────────────────────────────▼──────────────────────────────────────────┐  │
│  │                          Transport                                       │  │
│  │  · RuntimeClient (UDS) — LocalSignalProvider wrapper                      │  │
│  │  · WebSocket Client      — WsSignalProvider wrapper                          │  │
│  │  · SimulationHarness      — SimSignalProvider wrapper                        │  │
│  └─────────────────────────────────────────────────────────────────────────┘  │
└──────────────────────────────────────────────────────────────────────────────┘
```

| Layer | Responsibility | Dependency | Relationship to Studio |
|---|------|------|:---:|
| **Panel Shell** | startup flow, full-screen mode, Operational Mode lock, emergency stop button | PlatformAdapter | **Panel-exclusive** |
| **Plugin System** | operator login, alarm management, trend, multi-screen navigation — four built-in plugins | SignalBridge, NavigationManager | **Panel-exclusive** (references Studio PluginRegistry interface, but does not share instances) |
| **Widget Renderer** | PanelRenderer loads HmiLayout YAML, iterates widgets[], injects 7 widgets as `{ signalValue }` | packages/studio-core/ (components), SignalProvider (signal values) | **Shared components** — widget code comes from packages/studio-core, reused with zero modification |
| **SignalProvider** | subscribe / unsubscribe / write / snapshot / onUpdate — acquisition and update of signal values | RuntimeClient (UDS) / WebSocket / SimulationHarness | **Panel-exclusive** — Studio obtains signal values via Theia Backend Service (napi-rs) |
| **Transport** | RuntimeClient (UDS) / WebSocket Client / SimulationHarness — encapsulated internally by SignalProvider | each SignalProvider implementation internally holds | **non-independent layer** — encapsulated by LocalSignalProvider/WsSignalProvider |

---

## 2. Relationship between Panel and Studio

### 2.1 Shared layer

```
┌───────────────────────────────────────────────────────┐
│              packages/studio-core/                     │
│                                                       │
│  src/widgets/  ─────────────────► 7 Widget components     │
│    GaugeWidget / TrendWidget / TankWidget              │
│    IndicatorWidget / ButtonWidget / DisplayWidget      │
│    TextWidget                                         │
│  src/types/hmi.ts  ───────────► HmiLayout types     │
│                                                       │
│  WidgetProps interface:                                    │
│    { signalValue: HalValue | undefined, ... }     │
│  · widget does not perceive signal source (pure-function component) │
│  · zero Tauri dependency, both sides import directly                       │
│                                                       │
│  Panel usage: PanelRenderer loops to render widgets              │
│  Studio usage: HmiCanvas embeds widgets (with drag/resize)       │
└───────────────────────────────────────────────────────┘
```

**Sharing strategy**:
- Widget components are maintained unified in `packages/studio-core/`, Panel imports directly
- WidgetProps interface unified: `{ signalValue, ... }`, widget does not perceive signal source
- Studio side provides signalValue via `useHmiSignal` Hook (Tauri invoke `read_signal`)
- Panel side provides signalValue via `usePanelSignal` Hook (SignalBridge subscribe)
- **same name, different Hook implementation** — widget code zero-modification, both sides inject different signal sources

**Studio components Panel does not need**:
- HmiCanvas (drag/resize/select — editor-exclusive)
- PropertyPanel (property editing — editor-exclusive)
- WidgetPalette (widget drag-in — editor-exclusive)

**Overlay components Panel adds**:
- `PanelRenderer`: loads HmiLayout YAML → iterates widgets[] → renders widgets
- `AlarmBanner`: alarm overlay layer (top or popup), driven by AlarmManager plugin
- `NavigationBar`: bottom/side screen switch bar, driven by MultiScreenNav plugin
- `LoginOverlay`: operator login overlay layer, driven by OperatorLogin plugin

### 2.2 Difference matrix

| Dimension | Studio (designer) | AUDEDeck (operator) |
|------|----------------|----------------------|
| **User role** | engineer / developer | operator (Operator) |
| **HMI layout** | edit, save, delete | read-only load |
| **Signal connection** | bind fixed values via HmiCanvas property panel | real-time subscribe/write via SignalBridge |
| **Process model** | single-window IDE (multi-panel) | full-screen independent process (kiosk mode) |
| **UI mode** | IDE layout (editor+browser+terminal) | full-screen operator interface (no editor chrome) |
| **Plugin** | ST Compiler, LD Editor, Debug, etc. | OperatorLogin, AlarmManager, TrendRecorder |
| **Authentication** | HMAC Role::Engineer (Tauri process) | HMAC Role::Operator (operator credential) |
| **Deployment** | developer workstation (Tauri) | operator station (Tauri) or remote browser (Web PWA) |
| **IPC method** | all 19 methods (including deploy/debug) | only read/write/snapshot + new subscribe |

### 2.3 Code reuse topology

```
apps/studio/
  └── src/
      ├── components/widgets/         ←─ extracted to packages/studio-core/
      └── types/hmi.ts                ←─ imported from packages/studio-core/

packages/studio-core/                ←─ unified shared library (ready)
  └── src/
      ├── types/
      │   └── hmi.ts                 # HmiLayout + HmiWidgetState + HmiWidgetType
      │                              # WidgetProps: { signalValue, ... }
      └── widgets/
          ├── GaugeWidget.tsx
          ├── ButtonWidget.tsx
          ├── TrendWidget.tsx
          ├── TankWidget.tsx
          ├── IndicatorWidget.tsx
          ├── TextWidget.tsx
          └── DisplayWidget.tsx

3rdparty/AUDEDeck/                  ←─ new Tauri app
  └── src/
      ├── shell/
      │   ├── PanelShell.tsx         # full-screen shell (no IDE chrome)
      │   └── NavigationManager.ts   # screen switching
      ├── bridge/
      │   ├── SignalBridge.ts        # signal bridge core
      │   ├── usePanelSignal.ts      # Panel-version signalValue Hook
      │   └── TransportFactory.ts    # UDS / WS / Sim auto-select
      ├── plugins/
      │   ├── plugin-registry.ts     # references Studio PluginRegistry
      │   ├── operator-login/
      │   ├── alarm-manager/
      │   ├── trend-recorder/
      │   └── multi-screen-nav/
      └── renderer/
          └── PanelRenderer.tsx      # loads YAML → iterates widgets → <Widget signalValue={...} />

---

## 3. Panel Plugin Model

### 3.1 Relationship with Studio PluginRegistry

Panel's Plugin System **references** but is not a subclass/inheritance of Studio PluginRegistry. Both share the same lifecycle pattern (`activate/deactivate`) and Manifest structure, but Panel's plugin context is different:

```typescript
// Panel-exclusive — different from Studio's PluginContext
interface PanelPluginContext {
  readonly pluginId: string;
  readonly signalProvider: SignalProvider;   // signal read/write + subscribe (core capability)
  readonly navManager: INavigationManager; // screen navigation
  readonly alarmBus: IAlarmBus;            // alarm event bus
  readonly platform: IPlatformAdapter;     // PC/Web adapter (shares interface with Studio)
  readonly storage: IPanelStorage;         // persistent storage (alarm logs, trend data)
}
```

### 3.2 Four built-in plugins

```
┌──────────────────────────────────────────────────────────┐
│               Panel Plugin System                         │
│                                                          │
│  ┌────────────────┐  ┌────────────────┐                  │
│  │ OperatorLogin  │  │ AlarmManager   │  built-in plugin │
│  │                │  │                │                  │
│  │ · credential verification │  │ · threshold check     │  P1 phase:         │
│  │ · session management │  │ · confirm/mute    │  all implemented as │
│  │ · auto lock screen │  │ · alarm log     │  Application internal │
│  │ · permission layering │  │ · alarm bus     │  logic        │
│  └────────┬───────┘  └───────┬────────┘  replaceable as standalone plugin in P2+  │
│           │                  │                            │
│  ┌────────┴───────┐  ┌──────┴─────────┐                  │
│  │ TrendRecorder  │  │ MultiScreenNav │                   │
│  │                │  │                │                   │
│  │ · signal snapshot timer │  │ · Screen registration  │                  │
│  │ · rolling buffer    │  │ · Push/Pop     │                  │
│  │ · persistent export    │  │ · parameter passing     │                  │
│  │ · replay      │  │ · navigation guard     │                  │
│  └────────────────┘  └────────────────┘                  │
└──────────────────────────────────────────────────────────┘
```

### 3.3 Plugin interface definition

```typescript
interface PanelPluginManifest {
  id: string;                       // "opendiads.panel.operator-login"
  displayName: string;              // "Operator Login"
  version: string;                  // SemVer
  type: "builtin" | "external";    // built-in vs external
  activationEvents: PanelActivationEvent[];
  requires?: string[];              // dependent Signal names (e.g. requires: ["system.alarm.*"])
}

type PanelActivationEvent =
  | "onPanelStartup"                // activate immediately after Panel startup
  | "onAuthenticated"               // after operator login
  | "onSignalChange:{pattern}"      // when the specified signal changes
  | "onAlarmRaised"                 // when an alarm is triggered
  | "onScreenChange";               // when the screen switches

interface PanelPlugin {
  readonly manifest: PanelPluginManifest;
  activate(context: PanelPluginContext): Promise<void>;
  deactivate(): Promise<void>;
}

// plugins can register UI contributions via context
interface PanelPluginContext {
  // ... basic fields ...
  registerOverlay(component: React.ComponentType): void;      // overlay layer (alarm popup, login screen)
  registerStatusBarItem(item: StatusBarItem): void;            // status bar item
  registerToolbarAction(action: ToolbarAction): void;          // toolbar action
  registerHeaderWidget(widget: React.ComponentType): void;     // top-area widget
}
```

### 3.4 Plugin data flow

```
┌───────────────────────────────────────────────────────────┐
│                      SignalProvider                        │
│                                                           │
│  signalValues: Map<string, string>  (maintained via onUpdate) │
│       │                                                   │
│       ├──► AlarmManager listens "*.alarm.*" → threshold check │
│       │       └── alarmBus.raise(AlarmEvent)              │
│       │                                                   │
│       ├──► TrendRecorder subscribes trend signals → periodic snapshot │
│       │       └── storage.appendTrendPoint(signal, value)  │
│       │                                                   │
│       └──► PanelRenderer.onUpdate → setSignalValues       │
│               └── <Widget signalValue={value} />           │
└───────────────────────────────────────────────────────────┘
```

---

## 4. SignalProvider — Signal Bridge core interface

### 4.1 SignalProvider interface (TypeScript)

```typescript
interface SignalUpdate {
  name: string;
  value: string;          // HalValue serialized as string, Widget parses itself
  timestampMs: number;
}

interface SignalProvider {
  /** Subscribe to a group of signals, returning a map of initial values */
  subscribe(signals: string[]): Promise<Map<string, string>>;
  /** Unsubscribe a single signal */
  unsubscribe(signal: string): Promise<void>;
  /** Write a signal value */
  write(signal: string, value: string): Promise<void>;
  /** Batch snapshot (wildcard matching) */
  snapshot(pattern: string): Promise<Map<string, string>>;
  /** Register update callback, returns cancel function */
  onUpdate(cb: (updates: SignalUpdate[]) => void): () => void;
}
```

**Design points**:
- Panel TypeScript layer uses `string` to represent signal values (avoids HalValue type cross-language dependency)
- Widget components receive via WidgetProps.signalValue (string), parse themselves into number/boolean/string
- `onUpdate` is a push callback, triggered by UDS push frames in LocalSignalProvider, and by WS messages in WsSignalProvider
- `subscribe` returns an initial snapshot, ensuring widgets display current values immediately when mounted

### 4.2 Three Provider implementations

| Provider | Transport | Update mechanism | Latency | Use case |
|----------|------|---------|:---:|------|
| **LocalSignalProvider** | UDS (RuntimeClient) | 10ms polling + 0x16 SIGNAL_PUSH frame | < 20ms | local operator station (Tauri) |
| **WsSignalProvider** | WebSocket `ws://host:9080/signals` | WS native message push | LAN < 25ms | remote Web operator (PWA) |
| **SimSignalProvider** | SimulationHarness (in-process) | function call, zero latency | ~0μs | simulation/development mode |

```typescript
// LocalSignalProvider internal structure
class LocalSignalProvider implements SignalProvider {
  private client: RuntimeClient;       // UDS connection
  private pollingTimer: number | null;    // setInterval handle
  private listeners: Set<(updates: SignalUpdate[]) => void>;
  private cache: Map<string, string>;

  async subscribe(signals: string[]): Promise<Map<string, string>> {
    // 1. send METHOD_SUBSCRIBE_SIGNAL (0x14)
    // 2. fetch initial value response
    // 3. add to polling set
    // 4. on SIGNAL_PUSH (0x16) unsolicited frame → notify listeners
  }

  private handlePushFrame(payload: Uint8Array): void {
    // decode push frame → SignalUpdate[] → update cache → notify listeners
  }
}
```

### 4.3 Subscription lifecycle on screen switch

```
Screen A (TankOverview) → Screen B (ConveyorStatus) switch:

1. NavigationManager triggers "onScreenChange"
2. PanelRenderer extracts required signals from new HmiLayout:
   oldSignals = ["tank.level", "tank.temp", "pump.speed"]    (Screen A signal binding)
   newSignals = ["conveyor.speed", "motor.current", "sensor.prox"] (Screen B)

3. SignalProvider.unsubscribe() oldSignals (unsubscribe one by one)
4. SignalProvider.subscribe(newSignals) → fetch initial values
5. SignalProvider.onUpdate() continuously receives value changes
6. PanelRenderer unmounts Screen A components, mounts Screen B components

Switch time target: < 50ms (subscribe operation) + component mount time
```

### 4.4 Panel Shell rendering flow — SignalProvider → Widget

```
┌─────────────────────────────────────────────────────────────────┐
│  PanelShell                                                      │
│                                                                  │
│  componentDidMount / useEffect:                                  │
│    1. TransportFactory.create(config) → SignalProvider           │
│    2. SignalProvider.onUpdate(handleSignalUpdates) register callback │
│                                                                  │
│  ┌───────────────────────────────────────────────────────────┐  │
│  │  PanelRenderer                                             │  │
│  │                                                            │  │
│  │  state:                                                    │  │
│  │    hmiLayout: HmiLayout           (loaded from YAML)            │  │
│  │    signalValues: Map<string, string>  (current signal value cache)       │  │
│  │                                                            │  │
│  │  render():                                                 │  │
│  │    hmiLayout.widgets.map(w => {                            │  │
│  │      const signalValue = w.signal                           │  │
│  │        ? signalValues.get(w.signal) ?? null                 │  │
│  │        : null;                                              │  │
│  │      return <WidgetComponent                                │  │
│  │        key={w.id}                                          │  │
│  │        signalValue={signalValue}  ←inject into Widget            │  │
│  │        label={w.label}                                     │  │
│  │        config={w.config}                                   │  │
│  │        width={w.size.width}                                │  │
│  │        height={w.size.height}                              │  │
│  │      />                                                     │  │
│  │    })                                                       │  │
│  │                                                            │  │
│  │  handleSignalUpdates(updates: SignalUpdate[]):             │  │
│  │    setSignalValues(prev => {                               │  │
│  │      const next = new Map(prev);                           │  │
│  │      for (const u of updates) next.set(u.name, u.value);   │  │
│  │      return next;    // immutable update, triggers React re-render        │  │
│  │    });                                                      │  │
│  └───────────────────────────────────────────────────────────┘  │
│                                                                  │
│  ┌───────────────────────────────────────────────────────────┐  │
│  │  Widget (from packages/studio-core/)                       │  │
│  │                                                            │  │
│  │  interface WidgetProps {                                   │  │
│  │    signalValue: string | null;   ← PanelRenderer injection       │  │
│  │    label: string;                                          │  │
│  │    config: Record<string, unknown>;                        │  │
│  │    width: number;                                          │  │
│  │    height: number;                                         │  │
│  │  }                                                         │  │
│  │                                                            │  │
│  │  Widget internally does:                                           │  │
│  │  · parseFloat(signalValue) → number (Gauge/Tank/Trend)     │  │
│  │  · signalValue → boolean (Indicator)                       │  │
│  │  · signalValue → string display (Display/Text)             │  │
│  └───────────────────────────────────────────────────────────┘  │
└─────────────────────────────────────────────────────────────────┘
```

**Data flow path**:
```
Runtime RT Cycle
  │
  ├─ Signal value change (Engine internal)
  │
  ├─ IPC Server at cycle boundary (Config Barrier) packs changes → SIGNAL_PUSH frame
  │    (or polling timer triggers → read_signal fetch)
  │
  ├─ SignalProvider receives update
  │    LocalSignalProvider: UDS frame → decode → SignalUpdate[]
  │    WsSignalProvider: WS message → JSON.parse → SignalUpdate[]
  │
  └─ SignalProvider.onUpdate callback → PanelRenderer.setState
       → React immutable update → Widget re-render (only components whose signalValue changed)
```

---

## 5. Transport layer (internal to SignalProvider)

The Transport layer is no longer exposed as an independent interface — each SignalProvider implementation internally encapsulates transport details:

| SignalProvider | Internal Transport | Authentication |
|---------------|---------------|------|
| LocalSignalProvider | RuntimeClient (UDS) via `crates/opendiads-controller-client` | HMAC Role::HMI, TTL 1h |
| WsSignalProvider | WebSocket `ws://host:9080/signals` | WS handshake HMAC token verification |
| SimSignalProvider | SimulationHarness (in-process function call) | no authentication |

---
```

### 5.2 Three implementations


---

## 6. Deployment topology

### 6.1 Topology A: local operator station (PC)

```
┌──────────────────────────────────────────────────────────────┐
│                  Operator Workstation                          │
│                                                               │
│  ┌──────────────────────────────────┐  ┌──────────────────────┐  │
│  │        AUDEDeck (Tauri)     │  │  Runtime       │  │
│  │                                  │  │  (independent process)        │  │
│  │  Panel Shell  Widget Renderer    │  │                   │  │
│  │       │            │             │  │  Runtime Engine    │  │
│  │  Plugin Sys    Signal Bridge     │  │  IPC Server       │  │
│  │       │            │             │  │  Modbus/HART      │  │
│  │       └────────────┼─────────────┼──┤  Adapters         │  │
│  │                    │             │  │                   │  │
│  │              UdsTransport ───────┼──┤ UDS: /tmp/opendiads- │  │
│  │              (HMAC Role::HMI)    │  │ controller.sock   │  │
│  └──────────────────────────────────┘  └────────┬─────────┘  │
│                                                 │             │
│                                        Modbus RTU/TCP        │
│                                        HART 4-20mA            │
│                                                 │             │
│                                        ┌────────┴─────────┐  │
│                                        │  PLC / DCS / I/O │  │
│                                        │  field devices          │  │
│                                        └──────────────────┘  │
└──────────────────────────────────────────────────────────────┘
```

**Characteristics**:
- Panel and Runtime co-deployed on the same machine (same industrial PC or edge gateway)
- Communication latency ~10μs (UDS)
- Operator role Role::HMI, permissions: readSignal (monitoring scope), signalSnapshot, writeSignal limited to specific button signals
- Authentication: SO_PEERCRED + HMAC SessionToken (TTL: 1h)

### 6.2 Topology B: remote Web operator (Browser)

```
┌──────────────────────────┐         ┌──────────────────────────────┐
│   Remote Browser          │         │    Edge Runtime            │
│                           │         │                              │
│  AUDEDeck (PWA)      │   WSS   │  ┌────────────────────────┐  │
│                           │◄────────┼──┤  IPC Server              │  │
│  Panel Shell              │         │  │                          │  │
│  Widget Renderer          │         │  │  UDS Listener            │  │
│  Signal Bridge            │         │  │  + WebSocket Server      │  │
│  WsTransport              │         │  │  (new WS endpoint)          │  │
│                           │         │  │  · ws://0.0.0.0:9090/   │  │
│  PlatformAdapter          │         │  │    panel                 │  │
│  (mode: "web")            │         │  │  · HMAC authentication             │  │
│                           │         │  │  · TLS (production env)        │  │
│  · fetch() HTTP           │         │  └───────────┬────────────┘  │
│  · IndexedDB VFS          │         │              │               │
│  · ServiceWorker          │         │        Runtime Engine        │
│    (offline cache)        │         │        Modbus/HART           │
└──────────────────────────┘         └──────────────────────────────┘
```

**Characteristics**:
- Panel deploys as PWA in the browser (tablet, thin client)
- WebSocket push implements low-latency signal updates
- Feature degradation: no native FS, no system tray, PTY unavailable (does not affect operator features)
- Security: WSS + HMAC SessionToken + optional mTLS (references Zenoh mTLS certificate structure)

### 6.3 Topology C: simulation/development mode

```
┌──────────────────────────────────────────────┐
│            Developer Workstation              │
│                                               │
│  ┌──────────────────────────────────────┐    │
│  │        AUDEDeck (Tauri)         │    │
│  │                                      │    │
│  │  Panel Shell                         │    │
│  │  Widget Renderer                     │    │
│  │  Signal Bridge                       │    │
│  │       │                              │    │
│  │  SimTransport                        │    │
│  │       │                              │    │
│  │       └──────────────┐               │    │
│  └──────────────────────┼───────────────┘    │
│                         │                     │
│  ┌──────────────────────┼───────────────┐    │
│  │  SimulationHarness   │               │    │
│  │                      │               │    │
│  │  · VirtualModbusTcp  │               │    │
│  │  · VirtualHARTDevice │               │    │
│  │  · FaultInjection    │               │    │
│  │  · SceneRecorder     │               │    │
│  │                      │               │    │
│  │  Runtime Engine      │               │    │
│  │  (same process — simulation mode)  │               │    │
│  └──────────────────────────────────────┘    │
└──────────────────────────────────────────────┘
```

**Characteristics**:
- Panel + Runtime Engine + SimulationHarness all run in the same process
- Zero network overhead, one-key launch: `cargo run --bin opendiads-panel -- --sim`
- Supports scene record/replay — operator UI can verify offline with recorded data flows
- Main uses: HMI layout verification, operator training, alarm logic testing

---

## 7. Integration with IPC Server (donor reference; D191/D207/D219/D224/D225 overlay above governs)

### 7.1 Panel usage of existing IPC methods

| Method ID | Method name | Panel use | Notes |
|:---:|--------|:---:|------|
| 0x01 | AUTH_REQUEST | ✅ | Role::HMI authentication |
| 0x02 | CONFIG_COMMAND | ❌ | Panel does not send config commands |
| 0x03 | READ_SIGNAL | ✅ | single-signal polling read (degraded mode) |
| 0x04 | WRITE_SIGNAL | ✅ | button-triggered write operation |
| 0x05 | HEALTH_QUERY | ✅ | connection health check |
| 0x06 | SIGNAL_SNAPSHOT | ✅ | batch initial value fetch on screen load |
| 0x07-0x13 | LOAD_PROGRAM ~ ROLLBACK_SWAP | ❌ | all rejected by HMI role permission matrix |

### 7.2 New IPC methods

The existing IPC protocol only supports request-response mode; Panel needs **push subscription** to reduce polling overhead. Add 3 methods:

#### METHOD_SUBSCRIBE_SIGNAL (0x14)

```
Request:
  [2B count: u16 LE]                        // number of subscribed signals
  [count × (
    [2B name_len: u16 LE]                   // signal name length
    [name_len bytes]                        // signal name (UTF-8)
  )]

Response (immediate):
  [1B status: u8]                           // STATUS_OK or STATUS_ERROR
  [2B count: u16 LE]                        // number of initial values returned
  [count × (
    [2B name_len: u16 LE]                   // signal name length
    [name_len bytes]                        // signal name
    [encoded HalValue]                      // current value
  )]
```

**Behavior contract**:
- After subscribe, immediately return current values of all signals (initial snapshot)
- Runtime side maintains `active_subscriptions: HashSet<String>` per connection
- Per-connection max subscriptions 500 (prevents operator mistakenly subscribing to all signals)

#### METHOD_UNSUBSCRIBE_SIGNAL (0x15)

```
Request:
  [2B count: u16 LE]                        // number of signals to unsubscribe (0 = all)
  [count × (
    [2B name_len: u16 LE]
    [name_len bytes]
  )]

Response:
  [1B status: u8]                           // STATUS_OK / STATUS_ERROR
```

**Behavior contract**:
- `count = 0` unsubscribes all subscriptions of this connection
- On connection disconnect, subscriptions are auto-cleaned (no explicit unsubscribe needed)

#### METHOD_SIGNAL_PUSH (0x16) — Unsolicited Server Frame

This method has **no client request**; the server actively pushes at cycle boundaries. Frame format:

```
Frame (unsolicited, server → client):
  [4B total_len LE][1B method_id=0x16][1B status=0x00][N bytes payload]
  
  Payload format:
  [2B update_count: u16 LE]                 // update count of this push
  [update_count × (
    [2B name_len: u16 LE]                   // signal name length
    [name_len bytes]                        // signal name
    [encoded HalValue]                      // new value
  )]
```

**Behavior contract**:
- Server batches changed signals at Runtime Engine cycle boundary (Config Barrier)
- Pushes only to connections subscribed to the corresponding signals
- If the same signal changes multiple times within a cycle, only the final value is pushed
- Client `LocalSignalProvider` listens to this frame, decodes it, triggers `onUpdate` callback

### 7.3 Runtime-side subscription implementation points

```rust
// crates/opendiads-controller/src/ipc.rs added

/// Per-connection subscription state
struct ConnectionSubs {
    /// Signals this connection is subscribed to (wildcard expanded)
    patterns: Vec<String>,
    /// Set of concrete signal names
    signals: HashSet<String>,
    /// Sender for push frames (UDS uses direct write, WS uses tx channel)
    push_sender: Option<std::sync::mpsc::Sender<PushUpdate>>,
}

struct PushUpdate {
    signal_name: String,
    value: HalValue,
}

impl IpcServer {
    /// Called by the engine at the end of each cycle (Config Barrier boundary)
    /// to push changed signals to subscribed connections.
    fn flush_subscriptions(&mut self) {
        let changed = self.engine.drain_changed_signals(); // Vec<(String, HalValue)>
        if changed.is_empty() { return; }

        for (conn_id, subs) in &self.subscriptions {
            let updates: Vec<_> = changed.iter()
                .filter(|(name, _)| subs.signals.contains(name.as_str()))
                .cloned()
                .collect();
            if !updates.is_empty() {
                self.send_push_frame(conn_id, 0x16 /* METHOD_SIGNAL_PUSH */, &encode_push_payload(&updates));
            }
        }
    }
}
```

**Key constraints**:
- Push is batch-sent at cycle boundary (Config Barrier), not immediately on signal change
- If the same signal changes multiple times within a cycle, only the final value is pushed
- Per-connection max subscriptions 500 (prevents operator mistakenly subscribing to all signals)

### 7.4 Permission matrix extension (donor reference; D191 gateway roles/audit overlay governs)

| Operation | Runtime | Agent | HMI (new) | Debug |
|------|:----------:|:----------:|:---:|:-----:|
| `subscribe_signal` (0x14) | yes | yes | **yes** | yes |
| `unsubscribe_signal` (0x15) | yes | yes | **yes** | yes |
| `SIGNAL_PUSH` (0x16, unsolicited) | n/a (server→client) | n/a | **receive** | n/a |
| `writeSignal` (0x04) | yes | yes | **yes (button-bound signals only)** | yes |
| `signalSnapshot` (0x06) | yes | yes | **yes (monitoring scope only)** | yes |

**HMI role writeSignal restriction**:
- Runtime side checks whether the write target signal is in the HMI-configured `writable_signals` list (extracted from the button widget signal bindings in HmiLayout)
- Non-button signals are rejected for writing (operator cannot modify control-logic signals via Panel)

---

## 8. Navigation Manager

### 8.1 Interface definition

```typescript
interface INavigationManager {
  readonly currentScreen: ScreenDescriptor | null;
  readonly screenStack: ScreenDescriptor[];

  registerScreen(screen: ScreenDescriptor): void;
  navigateTo(screenId: string, params?: Record<string, unknown>): void;
  goBack(): boolean;
  canGoBack(): boolean;
  getHomeScreen(): ScreenDescriptor | null;
  setHomeScreen(screenId: string): void;
  onBeforeNavigate(guard: (from: string, to: string) => boolean): void;
}

interface ScreenDescriptor {
  id: string;                              // "tank_overview"
  title: string;                           // "Tank Overview"
  layoutPath: string;                      // "screens/tank_overview.yaml"
  icon?: string;                           // Lucide icon name
  requiresAuth?: boolean;                  // whether login required (default true)
  params?: Record<string, unknown>;        // passed parameters
}
```

### 8.2 Multi-screen model

```
┌──────────────────────────────────────────────────────────┐
│  Panel Shell — NavigationManager                          │
│                                                          │
│  ScreenRegistry (static registration)                                │
│  ├── screen:tank_overview    → tank_overview.yaml        │
│  ├── screen:conveyor_status  → conveyor_status.yaml      │
│  ├── screen:alarm_summary    → alarm_summary.yaml        │
│  ├── screen:trend_viewer     → trend_viewer.yaml         │
│  └── screen:system_status    → system_status.yaml        │
│                                                          │
│  Screen Stack (runtime)                                    │
│  [tank_overview] → [conveyor_status] → [trend_viewer]   │
│      Home              push             push              │
│                                                          │
│  NavigationBar (fixed bottom/side)                             │
│  [← Back] [Home] [Alarms] [Screen1] [Screen2] [Screen3] ...    │
└──────────────────────────────────────────────────────────┘
```

---

## 9. Panel Shell UI layout

```
┌─────────────────────────────────────────────────────────────┐
│  Panel Shell (full-screen / kiosk mode)                             │
│                                                             │
│  ┌─────────────────────────────────────────────────────────┐│
│  │  Header Bar                                              ││
│  │  [🏭 Tank Farm]     Operator: Zhang San    ⏰ 14:32    🔔 3   ││
│  │  screen title            login user         clock        alarm count  ││
│  ├─────────────────────────────────────────────────────────┤│
│  │                                                         ││
│  │                    Canvas Area                           ││
│  │              (HmiLayout.canvasWidth × Height)            ││
│  │                                                         ││
│  │   ┌──────┐  ┌──────┐  ┌──────────┐  ┌────────────┐     ││
│  │   │Gauge │  │Tank  │  │ Indicator│  │   Trend    │     ││
│  │   │  45.2│  │  ███ │  │   ● OK   │  │  ╱╲ ╱╲    │     ││
│  │   │  kPa │  │ 72%  │  │          │  │ ╱    ╲   │     ││
│  │   └──────┘  └──────┘  └──────────┘  └────────────┘     ││
│  │                                                         ││
│  │   ┌──────────────┐  ┌────────┐                          ││
│  │   │  Display     │  │ Button │                          ││
│  │   │  Status: OK  │  │ [START]│                          ││
│  │   └──────────────┘  └────────┘                          ││
│  │                                                         ││
│  ├─────────────────────────────────────────────────────────┤│
│  │  Navigation Bar                                          ││
│  │  [◀ Back] [🏠 Home] [⚠ Alarms] [📊 Trends] [⚙ Sys]     ││
│  └─────────────────────────────────────────────────────────┘│
└─────────────────────────────────────────────────────────────┘
```

---

## 10. Implementation roadmap

> 🧊 **This section is qualified (D117/D119)**: the P1/P2 estimates below are the **former AUDEDeck implementation roadmap**, for **external Panel project reference** only, not this repository's schedule; the studio-core/AUDEDeck in the entries are logical names, and "ready/completed" indicates the status at that time. This repository's M1 operator side follows the MQTT/Grafana standard protocol route (D119).

### P1 (MVP — operator basic monitoring)

| Task | Est. | Dependency |
|------|:---:|------|
| `packages/studio-core/` widget components + HmiLayout types ready | 0d | none (completed) |
| `3rdparty/AUDEDeck/` Tauri app skeleton + PanelShell | 1d | studio-core |
| PanelRenderer (load YAML → SignalProvider.onUpdate → inject signalValue) | 1d | studio-core + SignalProvider interface |
| LocalSignalProvider implementation (RuntimeClient + 10ms poll + SIGNAL_PUSH frame handling) | 2d | IPC new methods |
| IPC Server adds 0x14 subscribe / 0x15 unsubscribe / 0x16 SIGNAL_PUSH | 2d | none |
| NavigationManager (screen registration/switching) | 1d | PanelRenderer |
| Integration test: Panel ←UDS→ Runtime ←Modbus→ VirtualDevice | 2d | all |
| Integration test: Panel ←UDS→ Runtime ←Modbus→ VirtualDevice | 2d | all |

**P1 total estimate: ~9d** (studio-core Widget library ready, saving 2d)

### P2 (remote monitoring + alarm)

| Task | Est. | Dependency |
|------|:---:|------|
| WsSignalProvider + Runtime WebSocket endpoint | 3d | P1 |
| OperatorLogin plugin (credential/session/lock screen) | 2d | P1 |
| AlarmManager plugin (threshold/confirm/log) | 3d | P1 SignalProvider |
| TrendRecorder plugin (periodic snapshot+buffer) | 2d | P1 SignalProvider |
| PWA offline support (ServiceWorker) | 2d | WsSignalProvider |

### P3 (full operator station)

| Task | Est. | Dependency |
|------|:---:|------|
| MultiScreenNav plugin (navigation guard+parameter passing) | 1d | P1 NavigationManager |
| External plugin SDK (community plugin support) | 3d | P2 plugin model |
| Operator audit log | 2d | P2 OperatorLogin |
| Screen permissions (screen visibility restricted by role) | 1d | P2 OperatorLogin |

---

## 11. Key design decisions

| ID | Decision | Rationale |
|----|------|------|
| **D60** | Panel reuses Studio widget components rather than rewriting | 7 widget types already implemented and tested; rewriting brings double maintenance cost |
| **D61** | Panel Plugin references Studio interface but does not inherit | Panel plugin context differs (SignalProvider vs Tauri invoke); forcing shared interfaces introduces unnecessary abstraction |
| **D62** | SignalProvider internally encapsulates three transport implementations | LocalSignalProvider (UDS 10ms poll + push), WsSignalProvider (WebSocket push), SimSignalProvider (in-process), exposing a unified SignalProvider interface externally |
| **D63** | SIGNAL_PUSH (0x16) batch-sent at cycle boundary | avoids jitter from per-signal pushes in the RT thread, consistent with Config Barrier design philosophy; unsolicited frames need no client polling |
| **D64** | HMI role writeSignal limited to button-bound signals | operator should not modify control logic via Panel, but needs start/stop button capability |
| **D65** | Panel as an independent Tauri app rather than Studio panel | operator station runs full-screen, should not embed IDE chrome; independent process can be deployed, upgraded, and crash-isolated separately |
| **D66** | SignalProvider interface unified across three transport implementations, Panel business code zero-awareness | LocalSignalProvider / WsSignalProvider / SimSignalProvider implement the same SignalProvider interface, PanelShell/PanelRenderer program via interface, switching transport requires no change to rendering logic |

---

## References

- `packages/studio-core/src/widgets/` — shared Widget component library (ready, WidgetProps: { signalValue, ... })
- `packages/studio-core/src/types/hmi.ts` — HmiLayout type definitions (ready)
- `docs/modules/studio/plugin-architecture-design.md` — Studio PluginRegistry reference model
- `docs/modules/runtime/ipc-security-design.md` — IPC security design (HMAC, role permissions)
- `crates/opendiads-controller/src/ipc.rs` — IPC Server existing 19 method implementations
- `crates/opendiads-controller-client/src/lib.rs` — RuntimeClient (UDS client, LocalSignalProvider wrapper)
- `docs/reference/ignition.md` — Ignition Perspective (Web-first HMI reference)
- `docs/reference/intouch.md` — InTouch (traditional SCADA HMI reference)