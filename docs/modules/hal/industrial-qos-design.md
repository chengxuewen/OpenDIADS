# OpenDIADS Industrial QoS Design

> Provenance: reference-port from the donor corpus (see `PROVENANCE.md`); donor design, not an OpenDIADS ruling surface.


> Generated: 2026-07-09
> Design goal: define the `HalQoS` trait as the third pole of amw, unifying the three dimensions Deadline / Liveliness / Security Domain, on par with HalTransport / HalDiscovery

---

## Design Principles

QoS in an industrial control system is not DDS's reliable/best-effort/durability — those are message-middleware concepts. Industrial QoS centers on three things:

1. **Data timeliness**: can the encoder still work? (Deadline)
2. **Device liveness**: is the device still connected? (Liveliness)
3. **Security isolation**: is cell_1's data safe? (Security Domain)

The three execute at different levels (RT data plane, non-RT control plane, static configuration plane), but conceptually they belong to the same concern: **quality of service**. A single `HalQoS` trait unifies them, so they do not scatter across different modules.

---

## 1. The HalQoS Trait

```rust
/// Quality-of-service abstraction — on par with HalTransport (data plane) and HalDiscovery (control plane)
///
/// Each amw implementation decides for itself how to implement each dimension:
/// - amw_inproc:   Deadline uses the RT tick, no Liveliness (single process), no Security
/// - amw_zenoh:    Deadline uses a Zenoh timer, native Liveliness, Security via keyexpr prefix
/// - amw_dds future: Deadline/Liveliness use DDS QoS, Security uses Partition
trait HalQoS: Send + Sync {

    // ═══ Deadline: data plane, RT cycle level ═══

    /// Register maximum-update-interval monitoring for a signal.
    ///
    /// amw resets the timer internally on every publish_signal(name).
    /// When elapsed > max_interval_ms, cb is called synchronously within the current RT tick,
    /// without going through the Supervisor and without async.
    fn watch_deadline(
        &self,
        name: &str,
        max_interval_ms: u64,
        cb: DeadlineCallback,
    ) -> Result<DeadlineHandle>;


    // ═══ Liveliness: control plane, non-RT ═══

    /// Enable a heartbeat for this component. amw sends one every period_ms.
    /// When a heartbeat is lost, other components notice it via check_liveliness.
    fn enable_liveliness(
        &self,
        component: &str,
        period_ms: u64,
    ) -> Result<()>;

    /// Query the liveness of another component.
    /// The current component needs no direct Signal connection — a pure control-plane query.
    fn check_liveliness(&self, component: &str) -> LivenessStatus;


    // ═══ Security Domain: configuration plane, static ═══

    /// Set the security domain of the current node.
    /// The Transport layer uses this marker to isolate data.
    fn set_security_domain(&self, domain: &str) -> Result<()>;

    /// Get the current security domain. Empty string = default domain (globally visible).
    fn security_domain(&self) -> String;
}
```

### Type definitions

```rust
type DeadlineCallback = Box<dyn Fn(&str) + Send + Sync>;
// parameter: Signal name. The callback runs synchronously inside the RT thread; no async, no blocking I/O

struct DeadlineHandle {
    signal_name: String,
    // monitoring is cancelled automatically on Drop
}

#[derive(Clone, Debug, PartialEq)]
enum LivenessStatus {
    Alive,
    Missing { last_seen_ms: u64 },
    Unknown,
}
```

---

## 2. amw Architecture Update

```
        ┌───────────────────────────────────────────┐
        │        AmwMiddleware (composition)        │
        │                                           │
        │ HalTransport    transport — data plane    │
        │ HalDiscovery    discovery — control plane │
        │ HalQoS          quality — service plane   │
        └─────────────────────┬─────────────────────┘
                              │
            ┌─────────────────┤─────────────────┐
            │                 │                 │
            ▼                 ▼                 ▼
    ┌──────────────┐  ┌──────────────┐  ┌──────────────┐
    │  amw_inproc  │  │  amw_zenoh   │  │amw_* (future)│
    └──────────────┘  └──────────────┘  └──────────────┘
```

```rust
/// Composite trait — use this one at call sites
trait AmwMiddleware: HalTransport + HalDiscovery + HalQoS {
    fn shutdown(&self) -> Result<()>;
    fn metrics(&self) -> AmwMetrics;
}
```

---

## 3. Differences Between Implementations

| | amw_inproc | amw_zenoh | amw_dds (future) |
|---|---|---|---|
| **Deadline** | Tick timer inside the RT thread | Zenoh built-in timer + callback | DDS Deadline QoS |
| **Liveliness** | Meaningless (same process shares a lifetime) | Zenoh `liveliness::declare_token` | DDS Liveliness QoS |
| **Security Domain** | Meaningless (naturally isolated within a process) | keyexpr prefix `{domain}/` | DDS Partition |

### amw_zenoh Deadline implementation

```rust
impl HalQoS for AmwZenoh {
    fn watch_deadline(&self, name: &str, max_interval_ms: u64,
                       cb: DeadlineCallback) -> Result<DeadlineHandle>
    {
        let deadline = DeadlineWatcher {
            signal_name: name.to_string(),
            max_interval: Duration::from_millis(max_interval_ms),
            last_update: Arc::new(AtomicU64::new(now_ms())),
            callback: cb,
        };

        // register into the internal tick loop
        let handle = self.deadlines.lock().insert(name.to_string(), deadline);

        Ok(DeadlineHandle {
            signal_name: name.to_string(),
        })
    }
}

// inside amw_zenoh: reset the timer on every publish_signal
impl AmwZenoh {
    fn publish_signal(&self, name: &str, value: HalValue) -> Result<()> {
        // 1. write the Signal
        self.signals.lock().insert(name.to_string(), value);

        // 2. if a deadline monitor exists, reset the timer
        if let Some(watcher) = self.deadlines.lock().get(name) {
            watcher.last_update.store(now_ms(), Ordering::Release);
        }

        Ok(())
    }

    // RT tick: check all deadlines
    fn check_all_deadlines(&self) {
        let deadlines = self.deadlines.lock();
        for (_, watcher) in deadlines.iter() {
            let elapsed = now_ms() - watcher.last_update.load(Ordering::Acquire);
            if elapsed > watcher.max_interval.as_millis() as u64 {
                (watcher.callback)(&watcher.signal_name);
            }
        }
    }
}
```

### amw_inproc Deadline implementation

```rust
impl HalQoS for AmwInproc {
    fn watch_deadline(&self, name: &str, max_interval_ms: u64,
                       cb: DeadlineCallback) -> Result<DeadlineHandle>
    {
        // within the same process, reuse the same thread's tick monitoring
        let deadline = DeadlineWatcher { /* same as above */ };
        // register into the RT thread's tick loop
        self.rt_loop_deadlines.lock().push(deadline);
        Ok(DeadlineHandle { signal_name: name.to_string() })
    }

    fn enable_liveliness(&self, _component: &str, _period_ms: u64) -> Result<()> {
        // in the same process, a component exit = a process exit, so no heartbeat is needed
        Ok(())
    }

    fn check_liveliness(&self, _component: &str) -> LivenessStatus {
        LivenessStatus::Unknown // no such concept in-process
    }

    fn set_security_domain(&self, _domain: &str) -> Result<()> { Ok(()) }
    fn security_domain(&self) -> String { String::new() }
}
```

---

## 4. Integration With the Existing Design

### Update points for hal-protocol-design.md

1. Add the `HalQoS` pole to the ASCII architecture diagram
2. In the amw chapter, the `AmwMiddleware` trait goes from two poles to three
3. Add a `qos` block to the YAML protocol specification
4. Update the design decision record:
   - Remove the "no QoS" decision
   - Add the "HalQoS as the third pole" decision
   - Add the "Deadline in the RT cycle, Liveliness on the control plane, Security on the configuration plane" decision

### Additions to the YAML protocol specification

```yaml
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
```

---

## 5. Usage Examples

### Encoder Deadline monitoring

```rust
// registered at Controller startup
let qos = amw.qos();

// the encoder axis position must update every 1ms; 5ms with no data → emergency stop
qos.watch_deadline(
    "encoder.axis.0.position",
    5, // max_interval_ms
    Box::new(|name| {
        // runs synchronously inside the RT thread
        // write the alarm Signal, which the motion-controller reads in the same cycle
        amw.publish_signal(
            &format!("{}.deadline_violated", name),
            HalValue::Bool(true),
        ).ok();
    }),
)?;
```

### E-stop button Liveliness

```rust
// the e-stop button Component enables it
qos.enable_liveliness("estop-button", 100)?; // 100ms heartbeat

// the safety controller checks every 500ms
let status = qos.check_liveliness("estop-button");
match status {
    LivenessStatus::Missing { last_seen_ms } if last_seen_ms > 500 => {
        // trigger a safety stop — not on the RT path
        safety_controller.emergency_stop();
    }
    _ => { /* normal */ }
}
```

### Security Domain isolation across production lines

```rust
// l1.control domain Supervisor
qos.set_security_domain("l1.control.reactor_a")?;
// every Signal automatically gains the keyexpr prefix (amw_zenoh)
// "encoder.axis.0.position" → "l1.control.reactor_a.encoder.axis.0.position"

// l3.supervisory domain Supervisor registers into a different domain
qos.set_security_domain("l3.supervisory.hmi")?;
// an l3.supervisory keyexpr lookup for "l1.control.*" → zero results
```

---

## 6. Design Decision Record

| Decision | Rationale |
|------|------|
| HalQoS as an independent trait (not mixed into HalTransport) | Separation of concerns. Liveliness is the control plane, Security is the configuration plane — different duties from Transport's data plane |
| HalQoS on par with HalTransport/HalDiscovery | Consistent with the amw abstraction layer — three traits, one AmwMiddleware composition |
| Deadline monitoring on the RT data plane | An encoder disconnect must fire within the same RT cycle; Supervisor latency is unacceptable |
| Liveliness on the control plane | A lost component heartbeat is not a microsecond-scale event; Zenoh handles it natively, and 100ms-scale is enough |
| Security Domain on the configuration plane | A pure meta marker, zero runtime overhead; static isolation, does not take part in the RT path |
| Each amw implementation interprets HalQoS on its own | Same philosophy as HalTransport/HalDiscovery. inproc having no Liveliness is semantically correct, not a gap |
| No DDS-style QoS mapping (reliable/best-effort etc.) | OpenDIADS Signals are natively latest-value, StreamChannel has QueuePolicy. That is another dimension; do not mix it in |
