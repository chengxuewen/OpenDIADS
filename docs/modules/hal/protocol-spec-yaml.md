# OpenDIADS HAL Protocol Specification (YAML)

> Provenance: reference-port from the donor corpus (see `PROVENANCE.md`); donor design, not an OpenDIADS ruling surface.


> Split from docs/hal-detailed-design.md (2026-07-15)

## 15. Protocol Specification (YAML)

```yaml
hal_protocol_version: 2

primitives:
  signal:
    writers: 1
    readers: "1..N"
    semantics: latest_value
    consumer_modes: [push, pull, pull_batch]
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
    size_range: "1B..100MB"
    naming: "domain.stream_name"

  rpc:
    pattern: request_reply
    request_id: uint64 (auto_increment)
    timeout_ms: configurable (default 5000)
    idempotency_flag: optional boolean
    partial_failure: not_supported (all_or_nothing)

qos:
  deadline:
    scope: per_signal
    granularity: millisecond
    on_violation: callback_in_rt_tick
    implementation:
      amw_inproc: rt_tick_timer
      amw_zenoh: zenoh_timer_callback
      amw_dds: dds_deadline_qos

  liveliness:
    scope: per_component
    detection:
      - check_liveliness(component_name) -> LivenessStatus
      - zenoh_liveliness_token (amw_zenoh)
    heartbeat_loss_handling: application_defined

  security_domain:
    scope: per_node
    isolation:
      amw_inproc: none
      amw_zenoh: keyexpr_prefix
      amw_dds: dds_partition

parameter_system:
  schema:
    per_component: ParamDef[]  # Component declares its parameters
    fields:
      - name: parameter name (camelCase)
      - param_type: HalPinType
      - default: default value (optional)
      - min/max: range constraint (optional for numeric types)
      - required: whether mandatory
      - version: schema version number (increment on change)
  validation:
    on_configure: automatic validation on the RPC side
      - whether required fields are present
      - whether the type matches param_type
      - whether the range is within [min, max]
      - whether the version is compatible (mismatch → warning)
  persistence:
    owner: Supervisor
    format: component_params.yaml
    lifecycle: injected at loadComponent → updated at configureComponent
  studio_ui:
    auto_generate: generate configuration forms from ParamDef[]

middleware:
  amw:
    design: "modeled on ROS2 rmw; transport, discovery and QoS decoupled"
    traits:
      - HalTransport: "data plane — publish/subscribe Signal, StreamChannel create/open, expose/call RPC"
      - HalDiscovery: "control plane — register/unregister/lookup/watch"
      - HalQoS: "service plane — deadline/liveliness/security_domain"
    implementations:
      - name: amw_inproc
        phase: 1
        discovery: none
        qos: deadline(rt_tick_timer), liveliness(none), security_domain(none)
        transport: InProcess (typed API, no serialization)
      - name: amw_zenoh
        phase: "2..4"
        discovery: "Zenoh key-value store (hal/registry/**)"
        qos: "deadline(zenoh_timer_callback), liveliness(zenoh_token), security_domain(keyexpr_prefix)"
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
    - { name: String, schema: "byte_length(u32) + data(u8[])", note: "UTF-8 encoded, isomorphic to Blob but semantically text" }
    - { name: Blob, schema: "length(u32) + data(u8[])" }
    - { name: Array, schema: "pad(u32) + count(u32) + elements(T[])", note: "pad aligns T to an 8-byte boundary" }

metadata:
  timestamp_source: [monotonic, ptp, ntp]
    phase_1_2: monotonic   # single-host CLOCK_MONOTONIC suffices
    phase_3_plus: ptp       # cross-host needs PTP/IEEE 1588
    fallback: ntp           # degrade to NTP when PTP is unavailable (ms level)
    field: Signal.meta.timestamp_source   # each Signal may specify this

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
      condition: "PREEMPT_RT kernel, messages < 1KB"
      scope: single_host
    - phase: 3
      mode: Zenoh TCP
      serialization: FlatBuffers over Zenoh
      latency: "~100μs (typical), 50–500μs (range)"
      condition: "1Gbps Ethernet, messages < 64KB"
      scope: multi_host
    - phase: 4
      mode: Zenoh SHM
      serialization: FlatBuffers (small), raw SHM (Blob/Array >= 4KB)
      latency: "~1μs* (zero-copy Blob), ~10μs (FlatBuffers small message)"
      condition: "* only Blob/Array >= 4KB take the zero-copy path"
      guarantees:
  single_writer: "Zenoh guarantees a single publisher per keyexpr at any moment; InProc is guaranteed by Arc<RwLock<>>"
```

---