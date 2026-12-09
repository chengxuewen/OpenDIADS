> Split from docs/hal-detailed-design.md (2026-07-15)

## 2. amw Middleware Abstraction Layer

### 2.1 Design Goals

Following the design philosophy of ROS2 `rmw` (ROS Middleware), OpenDIADS defines the `amw` (OpenDIADS Middleware) abstraction layer, decoupling the three communication primitives and the discovery mechanism of the HAL from concrete transport implementations. A different implementation does not change the API, reserving room for replacing Zenoh in the future (e.g. DDS, MQTT).

amw consists of three peer traits:
- **HalTransport**: data plane — the underlying transport for Signal / StreamChannel / RPC
- **HalDiscovery**: control plane — registration and lookup of Signal / StreamChannel
- **HalQoS**: service plane — Deadline / Liveliness / Security Domain (see §3 for details)

```
        ┌──────────────────────────────────┐
        │    AmwMiddleware (composite)     │
        │                                  │
        │  HalTransport    data plane      │
        │  HalDiscovery    control plane   │
        │  HalQoS          service plane   │
        └──────────┬───────────────────────┘
                   │
     ┌─────────────┼─────────────┐
     │             │             │
┌────┴─────┐ ┌─────┴──────┐ ┌───┴──────────┐
│amw_inproc│ │ amw_zenoh  │ │amw_* (future)│
│(Phase 1) │ │ (Phase 2+) │ │  DDS / MQTT  │
└──────────┘ └────────────┘ └──────────────┘
```

### 2.2 HalTransport — Transport Abstraction (Data Plane)

```rust
/// Transport abstraction — data plane: underlying transport for Signal / StreamChannel / RPC
trait HalTransport: Send + Sync {
    // ═══ Signal: single writer, multiple readers, latest value overwrites ═══
    fn publish_signal(&self, name: &str, value: HalValue) -> Result<()>;
    fn subscribe_signal(
        &self, name: &str, cb: SignalCallback
    ) -> Result<Subscription>;

    // Pull: read the latest value without registering a callback (Supervisor/HMI)
    fn read_signal(
        &self, name: &str
    ) -> Result<Option<(HalValue, Timestamp)>>;

    // Pull batch: batch snapshot (wildcard matching)
    fn snapshot_signals(
        &self, pattern: &str
    ) -> Result<Vec<(String, HalValue, Timestamp)>>;

    // ═══ StreamChannel: multiple writers, multiple readers, buffered ═══
    fn create_stream(
        &self, name: &str, cfg: StreamConfig
    ) -> Result<Box<dyn StreamWriter>>;
    fn open_stream(
        &self, name: &str
    ) -> Result<Box<dyn StreamReader>>;

    // ═══ RPC: request/reply ═══
    fn expose_rpc(
        &self, method: &str, handler: RpcHandler
    ) -> Result<()>;
    fn call_rpc(
        &self, method: &str, params: &[u8], timeout_ms: u64
    ) -> Result<Vec<u8>>;
}

type SignalCallback = Box<dyn Fn(&HalValue, Timestamp) + Send + Sync>;
type RpcHandler    = Box<dyn Fn(&[u8]) -> Result<Vec<u8>> + Send + Sync>;
```

### 2.3 HalDiscovery — Discovery Abstraction (Control Plane)

```rust
/// Discovery abstraction — control plane: registration and lookup of Signal / StreamChannel
trait HalDiscovery: Send + Sync {
    fn register(
        &self, kind: PrimitiveKind, name: &str, meta: Metadata
    ) -> Result<()>;
    fn unregister(
        &self, kind: PrimitiveKind, name: &str
    ) -> Result<()>;
    fn lookup(
        &self, kind: PrimitiveKind, pattern: &str
    ) -> Vec<DiscoveryEntry>;
    fn watch(
        &self, kind: PrimitiveKind, pattern: &str,
        cb: DiscoveryCallback
    ) -> Result<WatchHandle>;
}

#[derive(Clone, Debug)]
enum PrimitiveKind { Signal, StreamChannel }

struct DiscoveryEntry {
    name: String,
    kind: PrimitiveKind,
    type_info: HalPinType,
    transport: String,        // "inproc" | "zenoh" | ...
    transport_handle: String, // UDS path or Zenoh keyexpr
    metadata: Metadata,       // description, unit, range, etc.
}

type DiscoveryCallback = Box<dyn Fn(DiscoveryEvent) + Send + Sync>;
enum DiscoveryEvent { Added(DiscoveryEntry), Removed(DiscoveryEntry) }
```

### 2.4 AmwFactory — Unified Entry Point

```rust
/// Factory trait — each amw implementation provides one factory
trait AmwFactory: Send + Sync {
    fn create(&self, config: AmwConfig) -> Result<Box<dyn AmwMiddleware>>;
    fn name(&self) -> &str;  // "inproc" | "zenoh" | "dds" | ...
}

/// Composite trait — use this at call sites (three parts: Transport + Discovery + QoS)
trait AmwMiddleware: HalTransport + HalDiscovery + HalQoS {
    fn shutdown(&self) -> Result<()>;
    fn metrics(&self) -> AmwMetrics;
}
```

/// Observability metrics
#[derive(Clone, Debug, Default)]
struct AmwMetrics {
    pub messages_published: u64,
    pub messages_received: u64,
    pub bytes_transmitted: u64,
    pub bytes_received: u64,
    pub active_connections: u32,
    pub queue_depth_current: u32,
    pub errors_total: u64,
}

/// Audit log trait — immutable append-only audit trail
/// Phase 1: stdout/JSON, Phase 2: syslog/journald
trait AuditLog: Send + Sync {
    fn record(&self, event: AuditEvent);
    fn flush(&self) -> Result<()>;
}

/// Audit event structure (IEC 62443 compliance)
#[derive(Clone, Debug, Serialize)]
struct AuditEvent {
    pub timestamp: String,        // ISO 8601
    pub actor: String,            // acting subject (user/service/component)
    pub action: String,           // operation (loadComponent/configure/link/...)
    pub resource: String,         // operation target
    pub result: AuditResult,
    pub metadata: BTreeMap<String, String>,
}

#[derive(Clone, Debug, Serialize)]
enum AuditResult {
    Success,
    Denied { reason: String },
    Failed { error: String },
}

// AmwMiddleware trait supplement
trait AmwMiddleware: HalTransport + HalDiscovery + HalQoS {
    fn shutdown(&self) -> Result<()>;
    fn metrics(&self) -> AmwMetrics;
    fn audit_log(&self) -> &dyn AuditLog;  // added
}
```

### 2.5 Phased Implementation

| Phase | amw implementation | Discovery | Transport |
|------|---------|------|------|
| Phase 1 | `amw_inproc` | none (known at Component compile time, direct Typed API) | InProcess, no serialization |
| Phase 2 | `amw_zenoh` | Zenoh key-value store (`hal/registry/signal/**`) | UDS + FlatBuffers |
| Phase 3 | `amw_zenoh` (same) | Zenoh key-value store (cross-machine) | Zenoh TCP |
| Phase 4 | `amw_zenoh` (same) | Zenoh key-value store (same) | Zenoh SHM |

**Discovery flow example (Zenoh)**:

```rust
// Component A at startup — register
let amw: Box<dyn AmwMiddleware> = zenoh_factory.create(config)?;
amw.register(Signal, "motion.axis.0.pos", Metadata {
    hal_type: HalPinType::F64,
    unit: Some("mm"),
    ..Default::default()
})?;

// Component B at startup — look up and subscribe
let entries = amw.lookup(Signal, "motion/**");
for e in entries {
    amw.subscribe_signal(&e.name, signal_callback)?;
}

// Dynamically wait for additions — watch callback
amw.watch(Signal, "motion/**", Box::new(|event| match event {
    Added(entry)  => { amw.subscribe_signal(&entry.name, cb).ok(); }
    Removed(entry) => { /* Component A died, clean up */ }
}))?;
```

**Why not use the Supervisor as the registry**: workable in a single-machine model, but in Phase 3 (cross-machine) the Supervisor becomes a bottleneck. `amw_zenoh` is wired to Zenoh from Phase 2, so Phase 1→2→3→4 has no architectural migration.

---