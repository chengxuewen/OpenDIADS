# OpenDIADS HAL Protocol Design

> Provenance: reference-port from the donor corpus (see `PROVENANCE.md`); donor design, not an OpenDIADS ruling surface.


> Generation date: 2026-07-09
> Design goal: unify the native HAL protocol, so that later ports of LinuxCNC / OpenPLC / ROS2 / dora-rs functionality integrate natively

---

## Design Principles

The OpenDIADS HAL protocol does not bridge external protocols -- it is itself a native protocol with sufficient expressive power. When porting LinuxCNC, OpenPLC, ROS2, dora-rs functionality, the ported code is reworked to use OpenDIADS HAL as its native communication layer.

**Core idea: cover every communication mode of the four systems with the smallest possible set of orthogonal primitives.**

---

## 1. Three Communication Primitives

```
┌───────────────────────────────────────────────────────┐
│                OpenDIADS HAL Protocol                 │
│                                                       │
│  ┌───────────┐  ┌───────────────┐  ┌───────────────┐  │
│  │  Signal   │  │ StreamChannel │  │      RPC      │  │
│  │           │  │               │  │               │  │
│  │ 1W / NR   │  │  NW / NR      │  │  request/reply│  │
│  │ periodic  │  │  buffer +     │  │  timeout +    │  │
│  │ refresh   │  │  backpressure │  │  idempotency  │  │
│  │ low       │  │  high         │  │  low          │  │
│  │ latency   │  │  throughput   │  │  frequency    │  │
│  └─────┬─────┘  └───────┬───────┘  └───────┬───────┘  │
│        │                │                  │          │
│  ┌─────┴────────────────┴──────────────────┴──────┐   │
│  │          unified type system (14 kinds)        │   │
│  │  + fixed-length scalar (8/16/32/64 bit)        │   │
│  │  + variable-length Blob / Array<T>             │   │
│  └───────────────────────┬────────────────────────┘   │
│                          │                            │
│  ┌───────────────────────┴────────────────────────┐   │
│  │        amw (OpenDIADS Middleware)              │   │
│  │    HalTransport  +  HalDiscovery                │   │
│  └───────────────────────┬────────────────────────┘   │
│                          │                            │
│  ┌─────────┬─────────────┼──────────────┬──────────┐  │
│  │InProc   │  amw_zenoh  │  amw_dds     │  amw_*   │  │
│  │Phase1   │  Phase2+    │  (future)    │ (future) │  │
│  └─────────┴─────────────┴──────────────┴──────────┘  │
└───────────────────────────────────────────────────────┘
```

### Signal — control signal

The base element of control signals. Single writer, multiple readers, no buffer (a new value overwrites the old one); the design target is the **lowest possible latency**.

```yaml
Signal:
  writers: 1                # only one writer allowed
  readers: 1..N             # any number of readers
  semantics: latest-value   # keep only the latest value, history not readable
  consumer_modes:
    - push: "subscribe registers callback, publish invokes it synchronously (RT thread, zero latency)"
    - pull: "read_signal reads the latest cache (Supervisor/HMI, at self-defined frequency)"
    - pull_batch: "snapshot_signals batch snapshot (monitor panel, wildcard matching)"
  buffer: none              # no queue buffer
  update_model: push        # writer pushes to all readers when writing
  buffer: none              # no queue buffer
  typical_size: < 1KB
  typical_latency:
    InProc:   < 1μs    (Typed API, no serialization, same process)
    UDS:      ~10μs   (6–30μs, PREEMPT_RT, <1KB message)
    Zenoh:    ~100μs  (50–500μs, 1Gbps Ethernet, <64KB)
  use_cases:
    - axis position, velocity, acceleration
    - temperature sensor readings
    - limit switch states
    - digital I/O points
    - configuration parameter change notification
```

### StreamChannel — data stream

A data channel oriented at high throughput and multiple producers/consumers. It has a buffer queue and supports backpressure.

```yaml
StreamChannel:
  writers: 1..N             # multiple writers allowed
  readers: 1..N             # multiple readers allowed
  semantics: ordered-queue  # ordered buffering, depth configurable
  queue_policies:
    DropOldest:    "drop the oldest message when the queue is full"
    Backpressure:  "block the writer when the queue is full"
    DropNewest:    "drop the newest message when the queue is full"

  # failure protection (dora-rs reference)
  error_policy:
    on_consumer_error: Notify   # Block | Drop | Notify
                                 # Notify: drop message + Signal alarm

  circuit_breaker:
    enabled: false               # Phase 1-2 default off
    max_consecutive_failures: 3
    cooldown_ms: 5000
    on_open: Notify              # on trip: Notify | Panic | Ignore

  typical_size: 1B ~ 100MB
    DropOldest:    "drop the oldest message when the queue is full"
    Backpressure:  "block the writer when the queue is full"
    DropNewest:    "drop the newest message when the queue is full"
  typical_size: 1B ~ 100MB
    DropOldest:    "drop the oldest message when the queue is full"
    Backpressure:  "block the writer when the queue is full"
    DropNewest:    "drop the newest message when the queue is full"
  typical_size: 1B ~ 100MB
  shm_threshold: 4KB        # >= 4KB goes over Zenoh SHM zero-copy
  typical_throughput: 100+ MB/s (Zenoh SHM)
  use_cases:
    - point cloud data (LiDAR)
    - image stream (Camera)
    - high-speed sampled data (ADC time series)
    - log stream
    - oscilloscope waveform data
```

### RPC — request/reply

Used for configuration commands, service calls, and other scenarios that need request-reply semantics.

```yaml
RPC:
  pattern: request/reply
  request_id: auto-increment u64
  timeout: configurable per-call (default 5000ms)
  idempotency: optional boolean flag
    - true:  configuration operation, safe to retry
    - false: control operation, must not be retried
  use_cases:
    - load/unload/configure components
    - dynamically create Signal and StreamChannel
    - query component state (getSnapshot)
    - ROS2 service equivalent call
    - LinuxCNC halcmd equivalent command
```

### Why not merge Signal and StreamChannel?

The lesson the ROS2 community spent ten years proving: control signals and stream data are **two different kinds of thing**.

| | Signal | StreamChannel |
|---|---|---|
| Writers | 1 | N |
| Buffer | none (latest value overwrites) | yes (queue, depth configurable) |
| Loss policy | not supported (always overwrite) | DropOldest / Backpressure / DropNewest |
| Typical size | < 1KB | 1B ~ 100MB |
| Who needs it | LinuxCNC, OpenPLC, ROS2 control | ROS2 perception, dora-rs, data acquisition |

Merging would mean: Signal scenarios get dragged down by Stream's buffering overhead (unacceptable), or Stream scenarios get their data eaten by Signal's overwrite semantics (even less acceptable).

---

## 2. Middleware Abstraction Layer (amw)

### Design goal

Following the design philosophy of ROS2 `rmw` (ROS Middleware), OpenDIADS defines the `amw` (OpenDIADS Middleware) abstraction layer, decoupling HAL's three communication primitives and the discovery mechanism from the concrete transport implementation. Swap the implementation without swapping the API, leaving room to replace Zenoh in the future (e.g. DDS, MQTT).

```
        ┌──────────────────────────────────┐
        │         amw API (trait)           │
        │  HalTransport + HalDiscovery      │
        └──────────┬───────────────────────┘
                   │
     ┌─────────────┼─────────────┐
     │             │             │
┌────┴─────┐ ┌─────┴──────┐ ┌───┴───────────┐
│ amw_inproc│ │ amw_zenoh  │ │ amw_* (future) │
│ (Phase 1) │ │ (Phase 2+) │ │  DDS / MQTT    │
└──────────┘ └────────────┘ └────────────────┘
```

### HalTransport — transport abstraction (data plane)

```rust
/// Transport abstraction — data plane: the underlying carrier for Signal / StreamChannel / RPC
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

    // ═══ StreamChannel: multiple writers/readers, buffered ═══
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

### HalDiscovery — discovery abstraction (control plane)

```rust
/// Discovery abstraction — control plane: registration and lookup for Signal / StreamChannel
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

### AmwFactory — uniform entry point

```rust
/// Factory trait — every amw implementation provides one factory
trait AmwFactory: Send + Sync {
    fn create(&self, config: AmwConfig) -> Result<Box<dyn AmwMiddleware>>;
    fn name(&self) -> &str;  // "inproc" | "zenoh" | "dds" | ...
}

/// Composite trait — take this one at the use site
trait AmwMiddleware: HalTransport + HalDiscovery {
    fn shutdown(&self) -> Result<()>;
    fn metrics(&self) -> AmwMetrics;
}
```

### Phased implementation

| Phase | amw implementation | Discovery | Transport |
|-------|--------------------|-----------|-----------|
| Phase 1 | `amw_inproc` | none (known at Component compile time, direct Typed API) | InProcess, no serialization |
| Phase 2 | `amw_zenoh` | Zenoh key-value store (`hal/registry/signal/**`) | UDS + FlatBuffers |
| Phase 3 | `amw_zenoh` (same) | Zenoh key-value store (cross-host) | Zenoh TCP |
| Phase 4 | `amw_zenoh` (same) | Zenoh key-value store (same) | Zenoh SHM |

**Discovery flow example (Zenoh)**:

```rust
// When Component A starts — register
let amw: Box<dyn AmwMiddleware> = zenoh_factory.create(config)?;
amw.register(Signal, "motion.axis.0.pos", Metadata {
    hal_type: HalPinType::F64,
    unit: Some("mm"),
    ..Default::default()
})?;

// When Component B starts — look up and subscribe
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

**Why not use Supervisor as the registration center**: on a single-host model it works, but in Phase 3 across hosts Supervisor becomes a bottleneck. `amw_zenoh` hooks into Zenoh from Phase 2 on, so Phase 1→2→3→4 needs no architectural migration.

---

## 3. Unified Type System

The current FlatBuffers schema has only 6 scalar types, not enough to express the full IEC 61131-3 type set + LinuxCNC HAL_PORT + raw byte streams.

### Extension plan: 14 types

```
HALValue (FlatBuffers union) {

  // ═══ scalar (11 kinds) ═══
  Bool       // boolean
             //   IEC 61131-3: BOOL
             //   LinuxCNC:    HAL_BIT

  S8         // signed 8-bit
             //   IEC 61131-3: SINT

  U8         // unsigned 8-bit
             //   IEC 61131-3: USINT, BYTE

  S16        // signed 16-bit
             //   IEC 61131-3: INT

  U16        // unsigned 16-bit
             //   IEC 61131-3: UINT, WORD

  S32        // signed 32-bit
             //   IEC 61131-3: DINT
             //   LinuxCNC:    HAL_S32

  U32        // unsigned 32-bit
             //   IEC 61131-3: UDINT, DWORD
             //   LinuxCNC:    HAL_U32, HAL_PORT

  S64        // signed 64-bit
             //   IEC 61131-3: LINT
             //   LinuxCNC:    HAL_S64

  U64        // unsigned 64-bit
             //   IEC 61131-3: ULINT, LWORD
             //   LinuxCNC:    HAL_U64

  F32        // 32-bit float
             //   IEC 61131-3: REAL
             //   LinuxCNC:    HAL_FLOAT

  F64        // 64-bit float
             //   IEC 61131-3: LREAL


  // ═══ variable-length container (2 kinds) ═══
  Blob       // raw byte block
             //   format: u32 length + u8[length] payload
             //   carries:
             //     - OpenPLC image table (IEC_BOOL*[BUFFER_SIZE][8])
             //     - dora-rs Arrow IPC buffer
             //     - custom protocol frames (Modbus PDU, CAN frame)
             //     - binary payloads without schema
             //   Zero-copy: over Zenoh SHM the Blob data stays in shared memory, readers do not copy

  Array<T>   // homogeneous bulk array
             //   format: u32 pad(4B) + u32 count + T[count] elements
             //         pad keeps T[0] aligned on an 8-byte boundary (needed by F64)
             //   carries:
             //     - ROS2 sequence<float64> (bulk joint angles)
             //     - multi-axis position sync (6 axes F64 x N steps)
             //     - high-speed sampled time series (1000 ADC readings)
             //     - OpenPLC rack I/O image (bulk S32)
}
```

### Why add Blob?

OpenPLC's image table is essentially `IEC_BOOL *bool_input[1024][8]` -- a bitmap, not structured data. If HAL demanded per-Pin mapping, that would be 1024 x 8 = 8192 `Bool` Signals, far too heavy. `Blob` lets the ported OpenPLC runtime say: "this 8KB of memory is rack 0's input image", and then read it directly through shared memory, with no per-pin traversal of HAL.

The same holds for dora-rs's Arrow IPC buffer -- the format is negotiated upstream, HAL does not parse it, it only transports it.

### Why add Array<T>?

Three scenarios need bulk transport:

1. **ROS2 `sequence<float64>`**: 64 joint angles published in bulk, one message does it
2. **Multi-axis position sync**: 6 axes updated atomically within an RT period, cannot be split apart
3. **High-speed sampling**: 1000 ADC readings per 1ms, one `Array<U16>` instead of 1000 Signals

---

## 4. Porting Integration Plan

Each ported system function picks the most suitable primitive according to its own communication characteristics. Below we describe "how a ported function hooks up to OpenDIADS HAL" -- not bridging an external protocol.

### Porting LinuxCNC functionality

LinuxCNC's HAL and OpenDIADS HAL are highly isomorphic (both are single-writer multi-reader Signal + thread function scheduling).

```
LinuxCNC motion planner (ported as OpenDIADS Component)
  │
  │  pin: axis.0.position  (F64, OUT)  →  OpenDIADS Signal "motion.axis.0.pos"
  │  pin: axis.0.enable    (Bool, IN)  →  OpenDIADS Signal "motion.axis.0.enable"
  │  pin: axis.0.velocity  (F64, OUT)  →  OpenDIADS Signal "motion.axis.0.vel"
  │
  │  function: servo-thread.update()   →  OpenDIADS RT thread schedule table
  │    ┌─ read IN pins
  │    ├─ compute
  │    └─ write OUT pins
  │
  │  halcmd commands (load/unload/link/...)
  │    →  OpenDIADS RPC: loadComponent / linkPin / addThread
```

- Signal 1:1 mapping (LinuxCNC pin → OpenDIADS Signal)
- LinuxCNC function list → OpenDIADS RT thread `update()` schedule table
- LinuxCNC halcmd → OpenDIADS RPC

| LinuxCNC halcmd | OpenDIADS HAL | Note |
|---|---|---|
| `halcmd loadrt comp` | RPC `loadComponent(name, type, config)` | load a realtime component |
| `halcmd addf comp.func thread` | RPC `addFunction(component, func, thread)` | add function to an RT thread |
| `halcmd delf comp.func thread` | RPC `removeFunction(component, func, thread)` | remove function from a thread |
| `halcmd net sig pin1 pin2` | RPC `newSignal(name)` + `linkPin(pin, sig)` (x2) | create a signal and connect pins |
| `halcmd setp pin value` | RPC `configureComponent(name, {pin: value})` | set a Pin value |
| `halcmd show thread` | RPC `getSnapshot` → `threads[].metrics` | inspect RT thread state |
| `halcmd show signal` | RPC `getSnapshot` → `signals[]` | inspect all signals |
| `halcmd start` / `halcmd stop` | RPC `activateComponent` / `deactivateComponent` | start/stop components |
| `halcmd loadusr prog` | Supervisor subprocess launch | user-space helper program |
| `halcmd unloadrt comp` | RPC `unloadComponent(name)` | unload a component |

### Porting OpenPLC functionality

OpenPLC runs in scan-cycle units, so per-pin mapping does not fit.

```
OpenPLC IEC runtime (ported as OpenDIADS Component)
  │
  │  Task Main: period 10ms
  │
  │  before scan:
  │    Signal<Array<S32>> "plc.rack0.input_image"   ← bulk read from the I/O driver
  │                                    (1024 S32 = 4KB, one Signal update)
  │
  │  execute:
  │    IEC program reads/writes %IW0..%IW1023, %QW0..%QW1023
  │    (internally accesses the image table directly in memory, without traversing HAL)
  │
  │  after scan:
  │    Signal<Array<S32>> "plc.rack0.output_image"  → write to the I/O driver
  │
  │  single-point I/O monitoring (optional):
  │    Signal<Bool> "plc.rack0.slot3.di5"           ← single digital input
  │    (extracted from the image table, for HMI/SCADA use)
```

- Whole-table I/O per scan cycle: `Array<S32>` bulk transport (2 messages/cycle instead of 8192)
- Single-point monitoring (for HMI): extracted from the image table into standalone Signals (on demand, not by default)
- Inside the IEC program: direct memory access to the image table, no HAL traversal (maximum performance)

### Porting ROS2 functionality

ROS2 has three communication modes, each mapped onto one of OpenDIADS's three primitives:

```
ROS2 ported node
  │
  ├── topic /scan (sensor_msgs/LaserScan, 40Hz, ~4KB/frame)
  │     →  StreamChannel<Array<F32>> "lidar.scan.ranges"
  │        reason: high frequency, medium-large data, possibly many consumers
  │
  ├── topic /cmd_vel (geometry_msgs/Twist, 20Hz, 48 bytes)
  │     →  Signal "robot.cmd_vel"  (struct of 6 F64)
  │        reason: low frequency, small message, single producer, only latest value needed
  │
  ├── topic /joint_states (sensor_msgs/JointState, 100Hz)
  │     →  StreamChannel<Array<F64>> "robot.joint_states"
  │        reason: high frequency, bulk array, full time series needed
  │
  └── service /get_map (nav_msgs/GetMap, ~10s per call, MB-level response)
        →  RPC "get_map" → Blob (map data)
           reason: request/reply semantics, low frequency, large payload
```

- Control topics (low speed, value updates): **Signal**
- Perception topics (high frequency, bulk, large messages): **StreamChannel**
- Services: **RPC**

### Porting dora-rs functionality

dora-rs's dataflow model maps directly:

```
dora-style operator (ported as OpenDIADS Component)
  │
  ├── input stream: camera/image (Arrow IPC buffer, ~2MB/frame, 30Hz)
  │     →  StreamChannel<Blob> "camera.image"
  │        reason: large payload, zero copy, buffering needed
  │
  ├── output stream: detection/bboxes (Array<F32>, ~1KB/frame)
  │     →  StreamChannel<Array<F32>> "detection.bboxes"
  │        reason: bulk output, possibly multiple downstream consumers
  │
  └── config: runtime parameters (threshold, model_path)
        →  Signal<F32> "detector.confidence_threshold"
        →  Signal<Blob> "detector.model_path" (read-only, set at startup)
```

- Arrow buffer → `Blob` (zero-copy transfer, HAL does not parse the Arrow format)
- Structured output → `Array<F32>`
- Runtime parameters → `Signal` (single value, latest value overwrites, change notification supported)

---

## 5. Phased Implementation Route

| Phase | Milestone | Verification |
|-------|-----------|--------------|
| **Phase 1** | Extend the type system to 14 kinds, update the FlatBuffers schema | serialization/deserialization unit tests cover all types |
| **Phase 2** | Implement the Signal primitive (InProcess + UDS transport) | two Components exchange Pin values over Signal, latency < 10μs |
| **Phase 3** | Implement the StreamChannel primitive + three QueuePolicies | producer 10MB/s → consumer with zero frame loss |
| **Phase 4** | Implement the RPC primitive (timeout, idempotency) | loadComponent → configureComponent → activateComponent flow |
| **Phase 5** | Port the LinuxCNC motion planner to validate the Signal model | 6-axis trajectory published over Signal, completed within an RT period |
| **Phase 6** | Port the OpenPLC IEC runtime to validate Array + Blob | ladder-diagram scan-cycle I/O transported over Array<S32> |
| **Phase 7** | Port a ROS2 node to validate the three primitives working together | all topics + services communicate over OpenDIADS HAL |
| **Phase 8** | Port a dora-rs operator to validate StreamChannel high throughput | 2MB/frame camera stream transferred zero-copy |

---

### Multi-language latency budget

| Language | API binding | Signal (latency) | StreamChannel (latency) | Suitable scenario |
|----------|-------------|:---:|:---:|------|
| **Rust** | native Typed API | < 1μs | 0 overhead | RT control (Controller, Driver) |
| **C/C++** | FFI | 1–5μs | +5μs | RT control / legacy code porting |
| **Node.js** | napi-rs | 10–50μs | +50μs | configuration plane (Supervisor), HMI (Panel) |
| **Python** | PyO3 + numpy memoryview | 50–500μs | +100μs | SCADA monitoring, offline analysis, data science |

**Note**: Python latency comes from the GIL + PyO3 call overhead. For StreamChannel high-throughput (> 100 MB/s) scenarios, a Rust/C++ consumer side is recommended; Python only for low-frequency monitoring. The numpy memoryview zero-copy path avoids per-element Python object allocation.

---

## 6. Protocol Specification (YAML)

```yaml
hal_protocol_version: 2

primitives:
  signal:
    writers: 1
    readers: "1..N"
    semantics: latest_value
    consumer_modes: [push, pull, pull_batch]
    buffer: none
    buffer: none
    update_on_write: true
    buffer: none
    buffer: none
    update_on_write: true
    buffer: none
    update_on_write: true
    size_range: "1B..64KB"
    naming:
    signal:
      pattern: "component.[interface.]name"
      canonical: lowercase
      component: { charset: "[a-z0-9][a-z0-9-]*", max: 64, reserved: [hal, amw, system, _] }
      interface: { charset: "[a-z0-9][a-z0-9-]*", max: 32, optional: true }
      name: { charset: "[a-z0-9_]+", max: 64 }
    stream:
      pattern: "domain.stream_name"
      canonical: lowercase
      domain: { charset: "[a-z0-9][a-z0-9-]*", max: 32 }
      stream_name: { charset: "[a-z0-9_]+", max: 64 }

  stream_channel:
    writers: "1..N"
    readers: "1..N"
    semantics: ordered_queue
    queue_depth: configurable (default 256)
    overflow_policy: [DropOldest, Backpressure, DropNewest]
    error_policy:
      on_consumer_error: Notify
    circuit_breaker:
      enabled: false
      max_consecutive_failures: 3
      cooldown_ms: 5000
      on_open: Notify
    shm_threshold_bytes: 4096
    shm_threshold_bytes: 4096
    shm_threshold_bytes: 4096
    size_range: "1B..100MB"
    naming: "domain.stream_name"

  rpc:
    pattern: request_reply
    request_id: uint64 (auto_increment)
    timeout_ms: configurable (default 5000)
    idempotency_flag: optional boolean
    partial_failure: not_supported (all_or_nothing)

parameter_system:
  schema:
    per_component: ParamDef[]  # a Component declares its parameters
    fields:
      - name: parameter name (camelCase)
      - param_type: HalPinType
      - default: default value (optional)
      - min/max: range constraint (numeric types, optional)
      - required: whether it must be supplied
      - version: schema version number (incremented on change)
  validation:
    on_configure: automatic validation on the RPC side
      - whether required fields are present
      - whether the type matches param_type
      - whether the range is within [min, max]
      - whether the version is compatible (mismatch → warning)
  persistence:
    owner: Supervisor
    format: component_params.yaml
    lifecycle: injected on loadComponent → updated on configureComponent
  studio_ui:
    auto_generate: generate the config form from ParamDef[]

middleware:
  amw:
    design: "references ROS2 rmw; transport and discovery are decoupled"
    traits:
      - HalTransport: "data plane — publish/subscribe Signal, StreamChannel create/open, expose/call RPC"
      - HalDiscovery: "control plane — register/unregister/lookup/watch"
      - HalQoS: "service plane — deadline/liveliness/security_domain"
      - HalTransport: "data plane — publish/subscribe Signal, StreamChannel create/open, expose/call RPC"
      - HalDiscovery: "control plane — register/unregister/lookup/watch"
      - HalTransport: "data plane — publish/subscribe Signal, StreamChannel create/open, expose/call RPC"
      - HalDiscovery: "control plane — register/unregister/lookup/watch"
    implementations:
      - name: amw_inproc
        phase: 1
        discovery: none
        qos: deadline(rt_tick_timer), liveliness(none), security_domain(none)
        transport: InProcess (typed API, no serialization)
        phase: 1
        discovery: none
        transport: InProcess (typed API, no serialization)
        phase: 1
        discovery: none
        transport: InProcess (typed API, no serialization)
      - name: amw_zenoh
        phase: "2..4"
        discovery: "Zenoh key-value store (hal/registry/**)"
        qos: "deadline(zenoh_timer_callback), liveliness(zenoh_token), security_domain(keyexpr_prefix)"
        transport: "UDS → Zenoh TCP → Zenoh SHM"
        phase: "2..4"
        discovery: "Zenoh key-value store (hal/registry/**)"
        transport: "UDS → Zenoh TCP → Zenoh SHM"
        phase: "2..4"
        discovery: "Zenoh key-value store (hal/registry/**)"
        transport: "UDS → Zenoh TCP → Zenoh SHM"

types:
  scalars:
    - { name: Bool, width: 1 }
    - { name: S8,   width: 8,  signed: true }
    - { name: U8,   width: 8,  signed: false }
    - { name: S16,  width: 16, signed: true }
    - { name: U16,  width: 16, signed: false }
    - { name: S32,  width: 32, signed: true }
    - { name: U32,  width: 32, signed: false }
    - { name: S64,  width: 64, signed: true }
    - { name: U64,  width: 64, signed: false }
    - { name: F32,  width: 32, float: true }
    - { name: F64,  width: 64, float: true }

containers:
    - { name: Blob, schema: "length(u32) + data(u8[])" }
    - { name: Array, schema: "pad(u32) + count(u32) + elements(T[])", note: "pad aligns T to an 8-byte boundary" }

metadata:
  timestamp_source: [monotonic, ptp, ntp]
    phase_1_2: monotonic   # single host, CLOCK_MONOTONIC is enough
    phase_3_plus: ptp      # cross-host needs PTP/IEEE 1588
    fallback: ntp          # fall back to NTP (ms level) when PTP is unavailable
    field: Signal.meta.timestamp_source   # each Signal may specify it
    - { name: Blob, schema: "length(u32) + data(u8[])" }
    - { name: Array, schema: "pad(u32) + count(u32) + elements(T[])", note: "pad aligns T to an 8-byte boundary" }
    - { name: Blob, schema: "length(u32) + data(u8[])" }
    - { name: Array, schema: "pad(u32) + count(u32) + elements(T[])", note: "pad aligns T to an 8-byte boundary" }

transport:
  phases:
    - phase: 1
      mode: InProcess
      serialization: none (Typed API)
      latency: "< 1μs"
      condition: "same-process function call, no serialization overhead"
    - phase: 2
      mode: UDS + FlatBuffers
      serialization: FlatBuffers over Unix Domain Socket
      latency: "~10μs (typical), 6–30μs (range)"
      condition: "PREEMPT_RT kernel, message < 1KB"
      scope: single_host
    - phase: 3
      mode: Zenoh TCP
      serialization: FlatBuffers over Zenoh
      latency: "~100μs (typical), 50–500μs (range)"
      condition: "1Gbps Ethernet, message < 64KB"
      scope: multi_host
    - phase: 4
      mode: Zenoh SHM
      serialization: FlatBuffers (small), raw SHM (Blob/Array >= 4KB)
      latency: "~1μs* (zero-copy Blob), ~10μs (small FlatBuffers message)"
      condition: "* only Blob/Array >= 4KB take the zero-copy path"
      guarantees:
  single_writer: "Zenoh guarantees a single publisher per keyexpr at any moment; InProc is guaranteed by Arc<RwLock<>>"
```
```

---

## 7. Latency Verification Method

The latency claims rest on typical hardware and software conditions. Before actual deployment they must be verified by the following methods:

```yaml
validation_method:
  InProcess:
    tool: criterion bench
    metric: p50 / p95 / p99
    workload: 1M typed API publish/subscribe operations

  UDS:
    tool: linux-perf + Ftrace
    metric: p50 / p95 / p99 end-to-end latency
    workload: 256-byte FlatBuffers message, 100K times
    kernel: PREEMPT_RT

  Zenoh TCP:
    tool: tcpdump timestamp delta + zenoh ping benchmark
    metric: p50 / p95 / p99 RTT
    workload: 1KB–64KB message, 1Gbps Ethernet

  Zenoh SHM:
    tool: criterion bench + rdtsc delta
    metric: CPU cycles from publish → subscriber callback
    workload: 4KB–64MB Blob, same physical host
```

**Principle**: the latency numbers are design targets, not implementation guarantees. Verification results go into the audit report.

## 8. Design Decision Record

| Decision | Rationale |
|----------|-----------|
| Do not merge Signal / StreamChannel | Control signals (zero buffer, low latency) and data streams (buffered, high throughput) are irreconcilable — the ten-year ROS2 lesson |
| Extend types to 14 instead of only adding F32 | IEC 61131-3 needs S8/U8/S16/U16; you cannot fall back on "use a larger type" — that would break semantics and waste bandwidth |
| Blob does not enter type inference | HAL does not parse Blob content; the format is negotiated between producer and consumer, avoiding HAL becoming yet another DDS |
| Array<T> uses count + elements rather than a FlatBuffers vector | keeps the same prefix-length format as Blob, simplifying the SHM zero-copy path |
| HalQoS as the third pole of amw | Deadline/Liveliness/Security Domain is the core of industrial QoS, not the DDS-style reliable/best-effort. It stands as an independent trait level with HalTransport/HalDiscovery |
| RPC is not split into a pair of Signals | Splitting loses timeout, idempotency, request/response correlation — unacceptable for configuration operations |
| No cross-language RPC unification | RPC is used only on the control plane (JSON-RPC 2.0); the data plane uses Signal / StreamChannel + FlatBuffers |
| SHM threshold set to 4KB | references dora-rs's ZERO_COPY_THRESHOLD; small messages are simpler over UDS/TCP |
| amw abstraction layer (HalTransport + HalDiscovery + HalQoS) | references the ROS2 rmw pattern. Transport/discovery/QoS implementations are replaceable (Zenoh ↔ DDS ↔ MQTT) with an unchanged API. Zenoh hooks in from Phase 2, zero migration from Phase 1→4 |
| FlatBuffers for HAL-native scalars, Blob passthrough for Arrow/Protobuf | small control messages use FlatBuffers zero-copy scalar access; large payloads go through Blob passthrough (HAL does not parse Arrow IPC / Protobuf / CAN frame). References dora-rs's similar design decision |
| Discovery via Zenoh rather than Supervisor | single-host Supervisor becomes a bottleneck across hosts in Phase 3. Zenoh key expressions natively support hierarchical discovery + liveliness monitoring |
| Latency claims come with preconditions | < 1μs is a design target, not an implementation guarantee. Every latency row must state its preconditions (kernel, message size, hardware) and typical range |
| Latency must be verifiable | every transport mode's latency claim comes with a verification method (criterion bench / linux-perf / tcpdump / rdtsc); results go into the audit report |
| HalQoS's three dimensions execute in three layers | Deadline on the RT data plane (triggered in the same period), Liveliness on the control plane (native to Zenoh), Security Domain on the configuration plane (static tagging) |
| Parameter system is a declarative schema | ParamDef[] declares parameter name, type, range, required, version. configureComponent RPC validates automatically. Supervisor handles persistence |