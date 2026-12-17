# OpenDIADS Runtime Observability Design

> Provenance: reference-port from the donor corpus (see `PROVENANCE.md`); donor design, not an OpenDIADS ruling surface.
>
> OpenDIADS runtime ruling overlay (D35/D50/D144/D156/D186/D207/D225): the C89 core
> diagnostic ring is one shared ring serialized through the bounded `opendiads_sync.h`
> short critical section (D144/D215), with a fixed 32-byte self-describing v2 record
> (D186), overwrite-oldest/newest-window retention, append-only kind/domain/status/payload
> registry with reserved partitions, explicit timeline/epoch marker records plus host-side
> controller-tick-to-monotonic/wall-clock mapping metadata (core never reads wall clock),
> and layered loss/drop accounting (ring overwrite/truncation, per-reader seq gap, pre-ring
> source/queue/coalescing/snapshot-pool and export-adapter drops) with D176 snapshot/accessor
> APIs (D225). The diagnostic/telemetry channel is asynchronous RT-safe and droppable with
> explicit loss counters/alerts and can never serve as privileged-audit evidence; privileged
> audit is the separate synchronous durable append-only tamper-evident fail-closed channel
> of D191/D206/D207 with host time + controller tick + timeline identity. The donor health/
> metrics/alerting/UI material in this file remains host/L5 reference input only; where it
> disagrees with the D-rulings, the rulings and `docs/contracts/opendiads-bc-v2.md` win.


> Generated: 2026-07-15
> Design goal: Define a unified observability architecture for the Runtime's six modules (Agent/Runtime/Panel/Gateway/Remote/Edge) — health check endpoints, Prometheus metrics, structured logs, alert routing, and the AmwMetrics core structure

---

> **D227-D251 ruling sync (2026-12-17, informative; implementation owed):** D241 requires
> diagnostic/telemetry/audit data classification/minimization/redaction with no secrets, tokens,
> keys or PII in rings/logs/exports/traces, explicit access/retention/rotation/deletion and
> resource limits, and optional listeners default-off or loopback-only (non-loopback requires
> explicit config + auth + TLS/mTLS per D239 + limits); D238's threat model covers these trust
> boundaries; D240 keeps safety-stop paths independent of audit/telemetry availability; D247
> requires negative/privacy/retention tests at the layered verification tiers; D251 places
> observability slices behind the walking skeleton and its D230 ledger rows. D225 kind/timeline/
> loss APIs and the D207 audit/diagnostic split remain unchanged.

## Design Principles

Observability for an industrial control system differs from an internet backend. An RT control loop cannot trigger heap allocation during metric collection, and cannot block the cycle on log writes.

1. **Zero intrusion into the RT path** — the Runtime's SCHED_FIFO threads do not participate in any observability IO. Metric sampling happens in a non-RT callback after the cycle ends
2. **Multi-level sampling** — the RT path uses atomic counters (lock-free), non-RT paths write Prometheus directly, the control plane uses structured logs
3. **Offline tolerance** — a temporarily unavailable collector (Prometheus) does not affect Runtime operation. Metrics are buffered in a ring buffer and discarded automatically after disconnection
4. **Semantic stability** — metric names and labels do not change within a MAJOR version. Metric changes follow the FlatBuffers Schema versioning contract of D24

Reference: D16 (industrial QoS three-layer enforcement), D30 (three-layer QA system), `docs/modules/hal/industrial-qos-design.md` §Deadline

---

## 1. Architecture Overview

```
                     ┌─────────────────────────────────────┐
                     │          Observability Stack         │
                     │                                     │
                     │  ┌──────────┐  ┌──────────────────┐ │
                     │  │ Prometheus│  │  Alertmanager     │ │
                     │  │  (pull)   │  │  (routing)        │ │
                     │  └────┬─────┘  └─────────┬─────────┘ │
                     │       │                   │           │
                     │       ▼                   ▼           │
                     │  ┌─────────────────────────────────┐  │
                     │  │       Unified Metrics Bus        │  │
                     │  │   (amw StreamChannel + UDS)      │  │
                     │  └────┬────┬────┬────┬────┬────┬────┘  │
                     │       │    │    │    │    │    │        │
                     │       ▼    ▼    ▼    ▼    ▼    ▼        │
                     │  ┌────┬────┬────┬────┬────┬────┐       │
                     │  │Sup │Ctrl│Panel│Gate│Rem │Edge│       │
                     │  └────┴────┴────┴────┴────┴────┘       │
                     │                                     │
                     │  ┌──────────────────────────────────┐│
                     │  │  Structured Log Pipeline          ││
                     │  │  (module -> stdout -> journald    ││
                     │  │   -> Loki/Splunk)                 ││
                     │  └──────────────────────────────────┘│
                     └─────────────────────────────────────┘
```

Three independent data planes:

| Data plane | Transport | Purpose | RT impact |
|------------|-----------|---------|-----------|
| **Metrics** | amw StreamChannel + Prometheus pull | numeric time series (CPU/cycle/temperature) | collected only outside the cycle |
| **Logs** | stdout -> journald -> aggregator | event-type text (startup/alert/error) | written by non-RT threads |
| **Alerts** | Alertmanager | threshold trigger -> notification | fully asynchronous |

---

## 2. Health Check Endpoints

Every Runtime module exposes an HTTP health endpoint, aggregated uniformly by the Agent.

### 2.1 Common endpoint format

```
GET /healthz  → 200 OK + JSON body

HTTP/1.1 200 OK
Content-Type: application/json

{
  "module": "controller",
  "status": "healthy",
  "uptime_seconds": 84321,
  "version": "0.1.0",
  "checks": {
    "rt_thread": { "status": "ok", "jitter_ns": 1230 },
    "hal_ready":  { "status": "ok" },
    "streams":    { "status": "ok", "active": 7 }
  },
  "last_config_barrier": "2026-07-15T10:30:00Z"
}
```

### 2.2 Per-module endpoints

| Module | Endpoint | Custom checks | Consequence of failure |
|--------|----------|---------------|------------------------|
| **Agent** | `GET /healthz` | all subprocesses alive, systemd watchdog registered | trigger systemd restart |
| **Runtime** | `GET /healthz` | RT thread jitter < 50μs, no cycle overrun, all Signals within deadline | emergency stop -> safe state |
| **Panel** | `GET /healthz` | Tauri window responsive, StructuredStream connection healthy | restart Panel process |
| **Gateway** | `GET /healthz` | external connection count, message queue depth < 1000 | automatic reconnect |
| **Remote** | `GET /healthz` | WebRTC signaling healthy | drop remote session |
| **Edge** | `GET /healthz` | collection cycle healthy, local cache watermark < 80% | degraded collection |

### 2.3 Health states

```
healthy   → all checks pass
degraded  → some non-critical checks fail (e.g. remote unavailable)
critical  → critical check fails (e.g. RT thread overloaded)
```

The Agent aggregates whole-module health every 5 seconds and updates the `health.supervisor.system` Signal.

---

## 3. Prometheus Metrics

### 3.1 Architecture

Prometheus uses pull mode. Every module exposes an HTTP metrics endpoint (default `:9100` + `per-module offset`), and the Agent aggregates the exporter addresses.

```
Module         Port offset    Example port
Agent   +0          :9100
Runtime   +1          :9101
Panel        +2          :9102
Gateway      +3          :9103
Remote       +4          :9104
Edge         +5          :9105
```

All metrics use `opendiads_` as the namespace prefix.

### 3.2 Common metrics

```
# HELP opendiads_build_info build version and compile time
# TYPE opendiads_build_info gauge
opendiads_build_info{version="0.1.0", commit="36de3e7", rustc="1.85.0"} 1

# HELP opendiads_uptime_seconds runtime since process start
# TYPE opendiads_uptime_seconds counter
opendiads_uptime_seconds{module="controller"} 84321

# HELP opendiads_health_status current health state (1=healthy, 2=degraded, 3=critical)
# TYPE opendiads_health_status gauge
opendiads_health_status{module="controller"} 1

# HELP opendiads_memory_bytes process RSS memory
# TYPE opendiads_memory_bytes gauge
opendiads_memory_bytes{module="controller"} 16777216
```

### 3.3 Runtime-specific metrics

```
# HELP opendiads_rt_cycle_jitter_ns RT thread cycle jitter (nanoseconds)
# TYPE opendiads_rt_cycle_jitter_ns gauge
opendiads_rt_cycle_jitter_ns{thread="control_loop"} 1230

# HELP opendiads_rt_cycle_duration_ns RT thread actual single-cycle execution time (nanoseconds)
# TYPE opendiads_rt_cycle_duration_ns gauge
opendiads_rt_cycle_duration_ns{thread="control_loop"} 87500

# HELP opendiads_rt_overrun_total cumulative count of RT thread cycle overruns
# TYPE opendiads_rt_overrun_total counter
opendiads_rt_overrun_total{thread="control_loop"} 0

# HELP opendiads_signal_deadline_miss_total cumulative count of Signal update deadline misses
# TYPE opendiads_signal_deadline_miss_total counter
opendiads_signal_deadline_miss_total{signal="encoder.position"} 0

# HELP opendiads_config_barrier_total cumulative count of Config Barrier applications
# TYPE opendiads_config_barrier_total counter
opendiads_config_barrier_total{status="applied"} 42

# HELP opendiads_func_list_call_count call count of a single function in the function list
# TYPE opendiads_func_list_call_count counter
opendiads_func_list_call_count{function="pid_update"} 123456
```

### 3.4 Agent-specific metrics

```
# HELP opendiads_supervisor_subprocess_up subprocess liveness (1=up, 0=down)
# TYPE opendiads_supervisor_subprocess_up gauge
opendiads_supervisor_subprocess_up{module="controller"} 1
opendiads_supervisor_subprocess_up{module="panel"} 1
opendiads_supervisor_subprocess_up{module="gateway"} 1

# HELP opendiads_supervisor_subprocess_restarts_total cumulative subprocess restart count
# TYPE opendiads_supervisor_subprocess_restarts_total counter
opendiads_supervisor_subprocess_restarts_total{module="controller"} 1

# HELP opendiads_health_aggregate whole-module aggregate health level (1=all_healthy, 2=any_degraded, 3=any_critical)
# TYPE opendiads_health_aggregate gauge
opendiads_health_aggregate{cluster="production"} 1
```

### 3.5 Gateway-specific metrics

```
# HELP opendiads_gateway_upstream_latency_ms upstream MES/ERP latency (milliseconds)
# TYPE opendiads_gateway_upstream_latency_ms gauge
opendiads_gateway_upstream_latency_ms{upstream="mes"} 42

# HELP opendiads_gateway_message_queue_depth internal message queue depth
# TYPE opendiads_gateway_message_queue_depth gauge
opendiads_gateway_message_queue_depth{queue="to_mes"} 128

# HELP opendiads_gateway_connection_up external connection state
# TYPE opendiads_gateway_connection_up gauge
opendiads_gateway_connection_up{target="mes.plant1"} 1
```

### 3.6 Panel / Remote / Edge specific metrics

```
# HELP opendiads_panel_fps Panel HMI render frame rate
# TYPE opendiads_panel_fps gauge
opendiads_panel_fps{window="main"} 60

# HELP opendiads_edge_collector_gap_ns maximum deviation of the collection cycle from its expected value
# TYPE opendiads_edge_collector_gap_ns gauge
opendiads_edge_collector_gap_ns{collector="temperature"} 5000

# HELP opendiads_edge_cache_bytes edge cache occupied bytes
# TYPE opendiads_edge_cache_bytes gauge
opendiads_edge_cache_bytes{collector="temperature"} 4194304
```

---

## 4. Structured Logs

### 4.1 Log format

All modules output JSON structured logs to stdout uniformly. The Agent collects and forwards them to the centralized log platform (Loki / Splunk).

```
{
  "ts": "2026-07-15T10:30:00.123456Z",
  "level": "info",
  "module": "controller",
  "thread": "control_loop",
  "msg": "Config barrier applied",
  "fields": {
    "barrier_id": 42,
    "lock_level": "config",
    "changes": 3
  }
}
```

### 4.2 Log levels

| Level | Meaning | Example scenario |
|-------|---------|------------------|
| `error` | functionality unavailable, requires manual intervention | Runtime cycle overrun, Signal deadline miss |
| `warn` | functionality degraded, can recover automatically | Gateway reconnect after disconnect, Panel frame rate drop |
| `info` | normal event, records state transition | Config Barrier applied, subprocess start/stop |
| `debug` | debugging detail, disabled in production | single function execution time, Signal value change |

### 4.3 Log sampling and rate limiting

RT path logs must be sampled — a single cycle overrun may produce thousands of log records per second.

```
// Runtime log sampling strategy
// - error level is not filtered (its occurrence rate is already low)
// - warn level at most 1 record per 10 seconds (rate limit)
// - info level output only on state transition
// - debug level disabled in production
```

### 4.4 Log aggregation

```
Runtime  ──stdout──┐
Panel       ──stdout──┤
Gateway     ──stdout──┤→ Agent collect ──→ Fluentd/Loki ──→ Grafana
Remote      ──stdout──┤
Edge        ──stdout──┘
```

The Agent injects `cluster` / `host` / `instance_id` labels into each log record before forwarding.

---

## 5. Alert Routing

### 5.1 Alert classification

| Level | Response time | Notification method | Example |
|-------|--------------|--------------------|---------|
| **P0** | immediate | phone + SMS + ticket | Runtime crash, device out of control |
| **P1** | 5 minutes | SMS + IM | RT thread overrun, critical Signal lost |
| **P2** | 30 minutes | IM | Gateway disconnected, memory above threshold |
| **P3** | business day | ticket | Panel low frame rate, Edge high cache watermark |

### 5.2 Prometheus Alerting Rules

```yaml
# prometheus-rules.yaml — OpenDIADS alert rules

groups:
  - name: opendiads_controller
    interval: 10s
    rules:
      - alert: RuntimeOverrun
        expr: opendiads_rt_overrun_total > 0
        for: 5s
        labels:
          severity: p1
          module: controller
        annotations:
          summary: "Runtime RT thread cycle overrun"
          description: "module={{ $labels.module }} thread={{ $labels.thread }} overrun"

      - alert: RuntimeJitterHigh
        expr: opendiads_rt_cycle_jitter_ns > 50000
        for: 10s
        labels:
          severity: p2
          module: controller
        annotations:
          summary: "RT thread jitter too high"
          description: "currently {{ $value }}ns, threshold 50000ns"

      - alert: SignalDeadlineMiss
        expr: opendiads_signal_deadline_miss_total > 0
        for: 5s
        labels:
          severity: p1
          module: controller
        annotations:
          summary: "Signal update deadline miss"

  - name: opendiads_supervisor
    interval: 10s
    rules:
      - alert: SubprocessDown
        expr: opendiads_supervisor_subprocess_up == 0
        for: 5s
        labels:
          severity: p0
          module: supervisor
        annotations:
          summary: "subprocess {{ $labels.module }} is not running"

      - alert: HealthAggregateCritical
        expr: opendiads_health_aggregate == 3
        for: 5s
        labels:
          severity: p0
          module: supervisor
        annotations:
          summary: "Runtime cluster health state is critical"

  - name: opendiads_gateway
    interval: 15s
    rules:
      - alert: GatewayDisconnected
        expr: opendiads_gateway_connection_up == 0
        for: 30s
        labels:
          severity: p2
          module: gateway
        annotations:
          summary: "Gateway connection to {{ $labels.target }} is down"
```

### 5.3 Alertmanager routing

```yaml
# alertmanager.yaml — alert silencing and routing
route:
  receiver: default
  group_by: ['module', 'severity']
  group_wait: 10s
  group_interval: 5m
  repeat_interval: 1h
  routes:
    - match:
        severity: p0
      receiver: p0-phone
      repeat_interval: 5m
    - match:
        severity: p1
      receiver: p1-sms
    - match:
        severity: p2
      receiver: p2-im

receivers:
  - name: default
    webhook_configs:
      - url: 'http://ops-manager:9093/webhook'

  - name: p0-phone
    webhook_configs:
      - url: 'http://phone-gateway:8080/call'
    # actual integration is Twilio / Alibaba Cloud voice notification

  - name: p1-sms
    webhook_configs:
      - url: 'http://sms-gateway:8080/send'

  - name: p2-im
    webhook_configs:
      - url: 'http://im-bot:8080/alert'
    # WeCom / Slack / DingTalk bot
```

---

## 6. AmwMetrics Core Structure

AmwMetrics is the metric collector embedded in amw_inproc, designed for RT safety — all statistics use atomic operations and a lock-free ring buffer.

### 6.1 Rust structure definition

```rust
/// Metric collector embedded in amw_inproc.
///
/// Design constraints:
/// - no heap allocation (pre-allocated slab)
/// - does not block the RT thread (all write operations are relaxed atomic stores)
/// - sampled reads are completed on a non-RT thread (Prometheus exporter goroutine)
pub struct AmwMetrics {
    // === common counters (relaxed atomic, RT safe) ===

    /// RT cycle execution count since process start
    cycles_completed: AtomicU64,

    /// cumulative RT cycle overrun count
    overrun_count: AtomicU64,

    /// cumulative Signal deadline miss count
    deadline_miss_count: AtomicU64,

    /// Config Barrier successful application count
    config_barriers_applied: AtomicU64,

    // === ring buffers (lock-free read/write) ===

    /// jitter samples of the most recent N cycles (ns)
    /// write: RT thread writes the current slot every cycle
    /// read:  Prometheus exporter reads the whole buffer to compute p50/p95/p99
    jitter_ring: RingBuffer<u64, 1024>,

    /// execution time samples of the most recent N cycles (ns)
    duration_ring: RingBuffer<u64, 1024>,

    // === state (relaxed atomic, instantaneous snapshot) ===

    /// current health level
    health_status: AtomicU8,

    /// subprocess liveness bitmap (Agent-specific)
    subprocess_bitmap: AtomicU64,

    /// number of active StreamChannels bound to the Runtime
    active_streams: AtomicU32,
}
```

### 6.2 Key methods

```rust
impl AmwMetrics {
    /// Create a new instance. Pre-allocated, triggers no subsequent heap allocation.
    pub fn new() -> Self { /* ... */ }

    // ═══ called by the RT thread (lock-free, O(1)) ═══

    /// Record cycle completion. Called once by the RT thread at the end of every cycle.
    /// duration_ns: actual execution time of this cycle
    #[inline]
    pub fn record_cycle(&self, duration_ns: u64) {
        self.cycles_completed.fetch_add(1, Ordering::Relaxed);
        self.duration_ring.write(duration_ns);
        // jitter = |actual cycle - expected cycle|
        let jitter = duration_ns.abs_diff(self.expected_period_ns.load(Ordering::Relaxed));
        self.jitter_ring.write(jitter);
        if jitter > self.expected_period_ns.load(Ordering::Relaxed) {
            self.overrun_count.fetch_add(1, Ordering::Relaxed);
        }
    }

    /// Record a Signal deadline miss. Triggered by the HalQoS callback in the RT thread.
    #[inline]
    pub fn record_deadline_miss(&self) {
        self.deadline_miss_count.fetch_add(1, Ordering::Relaxed);
    }

    // ═══ called by non-RT threads (exporter goroutine) ═══

    /// Collect and export Prometheus metrics.
    /// This method is called on a dedicated exporter thread, a non-RT context.
    pub fn export_prometheus(&self) -> String {
        // read atomic counters + ring buffer snapshots
        // return Prometheus text format
    }

    /// Reset all counters (used to zero them after a health state transition)
    pub fn reset(&self) {
        // atomic store 0 + ring buffer clear
    }
}
```

### 6.3 RingBuffer design

```rust
/// Lock-free single-writer multi-reader ring buffer.
/// write: RT thread (single producer).
/// read:  Prometheus exporter (single consumer).
struct RingBuffer<T, const N: usize> {
    slots: [UnsafeCell<MaybeUninit<T>>; N],
    write_index: AtomicU64,
}

impl<T: Copy, const N: usize> RingBuffer<T, N> {
    /// Written by the RT thread. O(1), relaxed atomic, never blocks.
    fn write(&self, value: T) {
        let idx = self.write_index.fetch_add(1, Ordering::Relaxed) % N as u64;
        unsafe { (*self.slots[idx as usize].get()).write(value); }
    }

    /// Read the current snapshot. Returns an ordered array plus the valid write count.
    fn snapshot(&self) -> Vec<T> {
        let count = min(self.write_index.load(Ordering::Acquire), N as u64);
        (0..count).map(|i| {
            unsafe { (*self.slots[i as usize].get()).assume_init() }
        }).collect()
    }
}
```

**C89 translation (D35, amended D144/D156/D186/D225)**: the donor Rust single-writer
sketch above is superseded for the RTE core. The core ring is one shared controller ring
written by the scheduler, host bus-fault path and task threads; every write and snapshot
takes the bounded port short critical section through `opendiads_sync.h` (D144/D215), so
there are no locks/heap on the RT path and writes are O(1)/nonblocking. Each record is the
fixed 32-byte self-describing v2 record (seq/tick u64, task_id u16, kind/error_domain/
status/version/record_size, payload_a/b; D186) stored little-endian with 4-byte alignment;
retention is overwrite-oldest and snapshots return the chronological newest window with
written/overwritten/truncated/window-seq metadata and reader-owned seq-gap loss accounting.
D225 fixes the append-only kind/domain/status/payload registry with reserved ownership
partitions, timeline/epoch marker records plus snapshot clock-mapping metadata (controller
tick at snapshot + host monotonic sample + optional calibrated wall clock with source/skew/
NTP-jump/uncalibrated flags), and layered pre-ring/export drop counters/APIs. Unknown
version/size is rejected/adapted; unknown kinds pass through/ignore by layer and are never
reinterpreted. Readers live host-side (Rust L5) and snapshot into preallocated buffers.
**Acceptance criterion (D35/D144/D186/D225)**: two ring snapshots taken back-to-back MUST
show written monotonically non-decreasing; overwrite/truncation/per-reader-gap formulas
MUST match D186; a torn/sequence-jump record MUST be discarded by the reader; unknown
version/size rejected; D215 concurrent multi-writer/snapshot tests and D225 kind/timeline/
clock-mapping/loss tests are owed with the ring v2 implementation.

**Drain face (V14, updated by D50/D186/D225)**: the ring drains host-side (Rust L5 tooling);
the own format is the source of truth (D50), with a symbol sidecar and host-side export to
MCAP/CSV/text. Exporters dispatch on record `(version, record_size)`, map the v2 32-byte
fields/kind tables to MCAP schemas/channels, preserve sequence gaps, loss counters and
timeline/epoch identity, record the host clock-mapping method (D225), and report their own
drops to diagnostic counters/status; diagnostic exports are never privileged-audit
evidence (D207). Raw records + ID + timestamp discipline stays; all formatting/compression/
rendering is host-side; the core gains nothing over the ring beyond the D225 record kinds/
timeline markers/loss counters.

**Transport and mapping (V34, 2026-12-10)**: each tier rides its own pipe -- the MCU
tier reuses the D34 GDB-stub serial channel (framed record stream; realtime carries the
low-rate summary only -- error codes/watchdog events -- while the full dump is pulled
post-mortem via the ctx-read primitive), the Linux/desktop tiers ride the D44 zenoh
diagnostic topic (full-rate realtime), and any tier accepts an offline dump file.
The log-to-name mapping never lives on the device: the D37 compiler symbol table ships
beside the .hex as the sidecar (`.hex` + `.symbols` deployed as one batch -- the V5
deploy-artifact family); the analysis face = dump + symbol table + timestamps, three
inputs, human-readable view. Bandwidth IS the tier: MCU realtime = summaries, full
dumps post-mortem; desktop = full realtime.

---

## 7. Per-Module Integration Matrix

| Module | Health endpoint | Prometheus | Structured logs | Alert participation | AmwMetrics |
|--------|----------------|-----------|-----------------|--------------------|-----------|
| Agent | ✅ `/healthz` | ✅ port +0 | ✅ stdout JSON | ✅ P0-P3 | ✅ subprocess bitmap |
| Runtime | ✅ `/healthz` | ✅ port +1 | ✅ stdout JSON (sampled) | ✅ P0-P2 | ✅ core struct |
| Panel | ✅ `/healthz` | ✅ port +2 | ✅ stdout JSON | ❌ (consume only) | ❌ |
| Gateway | ✅ `/healthz` | ✅ port +3 | ✅ stdout JSON | ✅ P2-P3 | ❌ |
| Remote | ✅ `/healthz` | ✅ port +4 | ✅ stdout JSON | ❌ | ❌ |
| Edge | ✅ `/healthz` | ✅ port +5 | ✅ stdout JSON | ✅ P3 | ❌ |

---

## 8. Implementation Phases

| Phase | Increment | Dependency |
|-------|-----------|------------|
| **Phase 1** | structured logs (all modules stdout JSON) + Runtime AmwMetrics basic version | Runtime module skeleton |
| **Phase 2** | Agent health endpoint + Prometheus exporter (Runtime metrics) | amw_inproc StreamChannel |
| **Phase 3** | whole-module health endpoints + Prometheus metrics + Alertmanager rules | Gateway external communication |
| **Phase 4** | Loki log aggregation + Grafana dashboard + alert history retention | logging infrastructure |

---

## 9. Related Documents

- `docs/architecture.md` §2 Runtime suite — Runtime module panorama
- `docs/modules/hal/industrial-qos-design.md` — HalQoS deadline and observability interaction
- `docs/modules/hal/amw-middleware-design.md` — amw StreamChannel as metric transport channel
- `docs/modules/runtime/upgrade-strategy.md` — versioning strategy for metrics and alert rules
- `docs/modules/hal/thread-scheduling-design.md` — RT thread scheduling and cycle measurement

## The `.odiag` dump format (D50 layer 1, landed P2-5; v2 export per D186/D225)

The binary host dump implemented in `crates/opendiads-diag/src/odiag.rs`. The landed ODG1
form is the v1 16-byte ring adapter:

```text
header:  magic "ODG1" (4) | record_count (u32 LE) | reserved (u32, must be 0)
record:  seq (u32 LE) | kind (u8) | pad (u8) | pad (u16) | a (u32) | b (u32)
```

A v1 record is 16 bytes matching the old C record shape; v2 ring records are the D186
32-byte self-describing layout (LE/4-byte aligned, per-record version=2/record_size=32)
and exports must dispatch by version/size, preserve seq/tick/gaps, timeline/epoch and
loss metadata (D186/D225), never reinterpret unknown fields. D225 timeline/clock-mapping
and loss-counter APIs plus v2 `.odiag`/MCAP mapping tests are owed; the donor text below
describes the v1 ODG1 round-trip/streaming properties.

Three properties the format exists to provide:

- **round-trip fidelity**: a dump reads back into identical records, so a session can be
  saved and resumed;
- **forward compatibility**: a record kind this build does not know is preserved as its own
  byte through a write and a read. A newer core's dump is not truncated by an older reader;
- **streaming**: the body is walked record by record (`odiag::Records`) so a converter's
  memory stays bounded however large the run was.

### Why conversion is lossy in one direction, on purpose

The CSV export carries the kind's NAME, not its byte. A kind this build cannot name therefore
cannot be exported and re-read: `csv::read` rejects an unknown name rather than mapping it to
something plausible. That asymmetry is deliberate -- the binary form is the truth (D50), CSV
is an exit -- and it is asserted in `tests/formats.rs` rather than left to be discovered.
