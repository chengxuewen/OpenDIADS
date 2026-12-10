# OpenDIADS HAL Error Model Design

> Provenance: reference-port from the donor corpus (see `PROVENANCE.md`); donor design, not an OpenDIADS ruling surface.


> Generated: 2026-07-15
> Design goal: define the error classification, handling strategy, state machine transitions, and escalation path for HAL communication primitives, ensuring error handling is predictable, observable, and recoverable

---

## Design Principles

1. **Layered handling**: errors are handled at the layer that produced them and do not leak into upper abstractions
2. **Recoverability first**: recoverable errors are not escalated; unrecoverable ones fail fast
3. **Observability**: every error type has a unique error code, with accompanying metrics and audit records
4. **Non-blocking RT path**: error handling does not block the RT thread (SCHED_FIFO); error escalation goes through the control plane

---

## 1. Error Classification and Hierarchy

```
HAL Error Hierarchy
│
├── E1: Type error (TypeError)
│   ├── PayloadTypeMismatch    — Signal write type does not match the declared type
│   └── IncompatibleUnion      — FlatBuffers union parse failed
│
├── E2: Transport error (TransportError)
│   ├── PublishFailed          — publish_signal write failed
│   ├── SubscribeFailed        — subscribe_signal registration failed
│   ├── StreamWriteFailed      — StreamChannel write failed
│   ├── StreamReadFailed       — StreamChannel read failed
│   └── Disconnected           — transport connection dropped
│
├── E3: Resource error (ResourceError)
│   ├── QueueOverflow          — StreamChannel queue overflow
│   ├── QueueFullBackpressure  — queue full in backpressure mode
│   ├── BufferExhausted        — SHM buffer pool exhausted
│   └── TooManySubscribers     — Signal subscriber limit exceeded
│
├── E4: Discovery error (DiscoveryError)
│   ├── SignalNotFound         — subscribing/reading a Signal that does not exist
│   ├── StreamNotFound         — opening a StreamChannel that does not exist
│   ├── RegistrationConflict   — registration conflict for a Signal with the same name
│   └── WatchFailed            — discovery watch registration failed
│
└── E5: Scheduling error (SchedulingError)
    ├── DeadlineViolated       — Signal exceeded the maximum update interval
    ├── TickMissed             — RT thread period overrun
    └── WatchdogTriggered      — component heartbeat lost
```

```rust
/// The unified HAL error type
#[derive(Clone, Debug, thiserror::Error)]
enum HalError {
    #[error("type mismatch: expected {expected}, got {actual}")]
    TypeError { expected: HalPinType, actual: HalPinType, signal: String },

    #[error("publish failed: {signal} — {reason}")]
    PublishFailed { signal: String, reason: String },

    #[error("stream write failed: {stream} — {reason}")]
    StreamWriteFailed { stream: String, reason: String },

    #[error("transport disconnected: {endpoint}")]
    Disconnected { endpoint: String },

    #[error("queue overflow: {stream} — dropped {dropped} messages")]
    QueueOverflow { stream: String, dropped: u64 },

    #[error("signal not found: {signal}")]
    SignalNotFound { signal: String },

    #[error("deadline violated: {signal} — last update {elapsed_ms}ms ago")]
    DeadlineViolated { signal: String, elapsed_ms: u64 },
}
```

---

## 2. Signal Write Failure Handling

A Signal is a single-writer, multi-reader communication primitive. Write failures typically occur at the transport layer (out of memory, UDS dropped, SHM exhausted).

### Local write (InProc)

```rust
impl AmwInproc {
    fn publish_signal(&self, name: &str, value: HalValue) -> Result<(), HalError> {
        let signal = self.signals.get(name).ok_or(
            HalError::SignalNotFound { signal: name.to_string() }
        )?;

        // type check
        if value.pin_type() != signal.declared_type {
            return Err(HalError::TypeError {
                expected: signal.declared_type,
                actual: value.pin_type(),
                signal: name.to_string(),
            });
        }

        // write the latest value
        *signal.last_value.lock() = Some(value);

        // notify all subscribers
        // ponytail: synchronous call, zero latency inside the RT thread. Subscriber callbacks must not block
        let subscribers = signal.subscribers.lock().clone();
        for cb in subscribers {
            cb(signal.last_value.lock().as_ref().unwrap());
        }

        Ok(())
    }
}
```

### Write failure recovery strategy

| Failure cause | Behavior | Recovery |
|---------|------|---------|
| Type mismatch | Reject the write, return `TypeError` | The writer fixes the type declaration or the written value |
| Signal does not exist | Reject the write, return `SignalNotFound` | Wait for registration (dynamic discovery scenario) or fix the configuration |
| Memory allocation failure | Drop the write, increment the `publish_dropped` metric | Retry on the next cycle (the RT path does not panic) |
| Subscriber callback panic | catch_unwind, isolate the offending subscriber | Remove that subscriber, record an audit event |

### Write failure metrics

```rust
struct SignalMetrics {
    /// Total number of writes
    publishes_total: AtomicU64,
    /// Number of failed writes
    publishes_failed: AtomicU64,
    /// Number of type mismatches
    type_mismatches: AtomicU64,
    /// Current number of subscribers
    active_subscribers: AtomicU32,
    /// Number of callback panics (accumulated after isolation)
    subscriber_panics: AtomicU64,
}
```

---

## 3. StreamChannel Overflow Recovery

StreamChannel has three queue policies (`DropOldest`, `Backpressure`, `DropNewest`); the behavior after an overflow depends on the chosen policy.

### State machine

```
                      ┌──────────────┐
                      │    Normal    │
                      │(normal write)│
                      └───────┬──────┘
                              │
            ┌─────────────────┤─────────────────┐
            │                 │                 │
            ▼                 ▼                 ▼
    ┌──────────────┐  ┌──────────────┐  ┌──────────────┐
    │  DropOldest  │  │  DropNewest  │  │ Backpressure │
    │ drop oldest  │  │ drop newest  │  │ block write  │
    └───────┬──────┘  └───────┬──────┘  └───────┬──────┘
            │                 │                 │
            ▼                 ▼                 │
    ┌──────────────┐  ┌──────────────┐
    │drop callback │  │drop callback │
    │  on_drop()   │  │  on_drop()   │
    └───────┬──────┘  └───────┬──────┘
            │                 │                 │
            └─────────────────┴─────────────────│
                              │
                              ▼
                      ┌──────────────┐
                      │   Recovery   │
                      │ (queue free) │
                      └───────┬──────┘
                              │
                              ▼
                      ┌──────────────┐
                      │    Normal    │
                      └──────────────┘
```

### Overflow notification

Regardless of the policy, an overflow fires a `StreamOverflow` alarm Signal:

```rust
struct StreamChannel {
    name: String,
    queue: VecDeque<StreamMessage>,
    config: StreamConfig,
    /// Name of the overflow alarm Signal (optional)
    overflow_signal: Option<String>,
    metrics: StreamMetrics,
}

impl StreamChannel {
    fn push(&mut self, msg: StreamMessage) -> Result<(), HalError> {
        if self.queue.len() < self.config.queue_depth as usize {
            self.queue.push_back(msg);
            return Ok(());
        }

        // queue is full, handle according to policy
        match self.config.overflow_policy {
            OverflowPolicy::DropOldest => {
                self.queue.pop_front();
                self.queue.push_back(msg);
                self.metrics.dropped_oldest.fetch_add(1, Ordering::Relaxed);
                self.notify_overflow("drop_oldest");
            }
            OverflowPolicy::DropNewest => {
                // drop the new message directly, leave the queue untouched
                self.metrics.dropped_newest.fetch_add(1, Ordering::Relaxed);
                self.notify_overflow("drop_newest");
            }
            OverflowPolicy::Backpressure => {
                // the writer should check the returned OverflowError and wait
                return Err(HalError::StreamWriteFailed {
                    stream: self.name.clone(),
                    reason: "queue full, backpressure active".to_string(),
                });
            }
        }
        Ok(())
    }

    fn notify_overflow(&self, policy: &str) {
        if let Some(ref signal) = self.overflow_signal {
            // write the alarm Signal for the monitoring system to consume
            // this Signal resets automatically after some time
            // use try_publish so the alarm itself cannot fail
            let _ = self.amw.publish_signal(signal, HalValue::String(format!(
                "overflow:{}:dropped_at={}", policy, now_ms()
            )));
        }
    }
}
```

### Circuit breaker protection

When the consumers of a StreamChannel fail repeatedly, the circuit breaker trips:

```rust
struct CircuitBreaker {
    /// Threshold of consecutive failures
    max_consecutive_failures: u32,
    /// Cooldown time (ms)
    cooldown_ms: u64,
    state: AtomicU8,  // 0=Closed, 1=Open, 2=HalfOpen
    failure_count: AtomicU32,
    last_open_ms: AtomicU64,
}

impl CircuitBreaker {
    fn record_failure(&self) {
        let count = self.failure_count.fetch_add(1, Ordering::Relaxed) + 1;
        if count >= self.max_consecutive_failures {
            self.state.store(1, Ordering::Release); // Open
            self.last_open_ms.store(now_ms(), Ordering::Release);
            // ponytail: after tripping, drop messages; do not block the writer
        }
    }

    fn is_open(&self) -> bool {
        if self.state.load(Ordering::Acquire) == 0 {
            return false; // Closed
        }
        let elapsed = now_ms() - self.last_open_ms.load(Ordering::Acquire);
        if elapsed >= self.cooldown_ms {
            // Half-Open: allow one probe message
            self.state.compare_exchange(1, 2, Ordering::AcqRel, Ordering::Relaxed).ok();
            return false;
        }
        true
    }
}
```

---

## 4. Transport Disconnect State Machine

The amw transport layer (UDS / Zenoh) may disconnect because of a network interruption, a peer process crash, a timeout, and so on.

```
                      ┌──────────────┐
                      │  Connected   │
                      │ (normal run) │
                      └───────┬──────┘
                              │ link down or timeout
                              ▼
                      ┌──────────────┐
                      │ Disconnected │
                      │ (reconnect)  │
                      └───────┬──────┘
                              │
            ┌─────────────────┤─────────────────┐
            │                 │                 │
           auto             manual             never
            ▼                 ▼                 ▼
    ┌──────────────┐  ┌──────────────┐  ┌──────────────┐
    │ Reconnecting │  │   Waiting    │  │     Dead     │
    │  (backoff)   │  │    (RPC)     │  │   (reload)   │
    └───────┬──────┘  └───────┬──────┘  └──────────────┘
            │                 │
            └─────────────────┘
                              │
                        reconnect ok
                              │
                              ▼
                      ┌──────────────┐
                      │  Connected   │
                      │(re-subscribe)│
                      └──────────────┘
```

### Reconnect logic

```rust
#[derive(Clone, Debug, PartialEq)]
enum TransportState {
    Connected,
    Disconnected { since_ms: u64, retry_count: u32 },
    Reconnecting { attempt: u32, backoff_ms: u64 },
    Dead,
}

struct TransportReconnector {
    state: Mutex<TransportState>,
    max_retries: u32,           // default 10 attempts
    base_backoff_ms: u64,       // default 100ms
    max_backoff_ms: u64,        // default 30s
}

impl TransportReconnector {
    fn on_disconnect(&self) {
        let mut state = self.state.lock();
        *state = TransportState::Disconnected {
            since_ms: now_ms(),
            retry_count: 0,
        };
        // trigger reconnect
        self.schedule_reconnect();
    }

    fn schedule_reconnect(&self) {
        let mut state = self.state.lock();
        match *state {
            TransportState::Disconnected { retry_count, .. } if retry_count < self.max_retries => {
                let backoff = std::cmp::min(
                    self.base_backoff_ms * 2u64.pow(retry_count),
                    self.max_backoff_ms,
                );
                *state = TransportState::Reconnecting {
                    attempt: retry_count + 1,
                    backoff_ms: backoff,
                };
                // schedule the reconnect on the control-plane thread, never blocking the RT thread
                let _ = self.reconnect_tx.send(ReconnectCmd {
                    attempt: retry_count + 1,
                    backoff_ms: backoff,
                });
            }
            _ => {
                *state = TransportState::Dead;
            }
        }
    }

    fn on_reconnect_success(&self) {
        let mut state = self.state.lock();
        *state = TransportState::Connected;
        // re-subscribe every Signal
        // re-open the StreamChannels
        // refresh the discovery cache
    }
}
```

### Data strategy during a disconnect

| Primitive | Behavior during disconnect | Behavior after reconnect |
|------|-------------|-----------|
| Signal | The write side keeps overwriting the latest value (in-memory buffer) | The read side receives the latest value; intermediate values are lost (Signal semantics) |
| StreamChannel | The write side buffers (bounded); an overflow of the backlog triggers DropOldest | The read side continues from the breakpoint (if persistence is configured); otherwise the backlog is dropped |
| RPC | The call immediately returns `Disconnected` | The caller retries |
| Discovery | The discovery cache is frozen and not updated | Refresh the discovery cache, re-watch |

---

## 5. Type Mismatch Handling

Type mismatches occur at several HAL layers, from FlatBuffers parsing down to the Pin-level type declaration.

### Detection layers

```
Layer 1: FlatBuffers parse layer
  └─ union field parse failure → throw IncompatibleUnion
  └─ field type does not match the schema → throw ParseError

Layer 2: HalTransport layer
  └─ on publish_signal, the value type does not match the Signal's declared type → TypeError
  └─ on StreamChannel write, the element type does not match StreamConfig → TypeError

Layer 3: Pin mapping layer
  └─ on linkPin, the two Pin types disagree → LinkError
  └─ implicit type conversion requested but unsupported → ConversionError
```

### Type conversion rules

OpenDIADS does no implicit type conversion. A type mismatch is always an error; it is never silently converted.

```rust
/// Check whether two HalPinType values are compatible
fn check_type_compatibility(
    declared: HalPinType,
    provided: HalPinType,
) -> Result<(), HalError> {
    match (declared, provided) {
        // exact match
        (a, b) if a == b => Ok(()),
        // special case: Blob can carry any type (but the consumer must negotiate the format)
        (HalPinType::Blob, _) => Ok(()),
        (_, HalPinType::Blob) => Ok(()),
        // every other case → reject
        (expected, actual) => Err(HalError::TypeError {
            expected,
            actual,
            signal: String::new(),
        }),
    }
}
```

### Propagation of a type mismatch

```
Type mismatch on Signal publish
  │
  ├─ Writer: receives the TypeError error code
  │    └─ The writer fixes it itself (or drops this write)
  │
  ├─ Reader: unaffected, keeps seeing the old value
  │    └─ The reader does not perceive the type mismatch event
  │
  └─ Monitoring system: metrics.type_mismatches increments
       └─ Deadline monitoring does not fire (the old value is not updated, but the Signal has not timed out)
```

---

## 6. Error Escalation Path

Some errors permit a certain number of retries within the recoverable range; beyond the threshold they escalate to a higher severity level.

### Escalation thresholds

| Error type | Counting window | Threshold | Escalation action |
|---------|---------|------|---------|
| PublishFailed | 60s | 10 times | Log Warning → Error; notify the Supervisor |
| QueueOverflow | 60s | 5 times | Log Info → Warning; expansion recommended |
| TypeMismatch | 300s | 3 times | Log Warning → Error; isolate the writer |
| Disconnected | 300s | 3 times | Automatic reconnect → human intervention |
| DeadlineViolated | 1 time | 1 time | Trigger the RT callback (emergency stop) |

### Escalation implementation

```rust
struct ErrorEscalator {
    counters: HashMap<ErrorKind, SlidingWindowCounter>,
    escalation_signal: Box<dyn Fn(ErrorKind, Severity) + Send + Sync>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum ErrorKind {
    PublishFailed, QueueOverflow, TypeMismatch, Disconnected,
}

#[derive(Clone, Debug, PartialEq)]
enum Severity {
    /// Recoverable, metrics only
    Info,
    /// Needs attention, written to the audit log
    Warning,
    /// Affects operation, notify the Supervisor
    Error,
    /// Safety related, triggers an emergency stop
    Critical,
}

impl ErrorEscalator {
    fn record(&mut self, kind: ErrorKind) -> Severity {
        let count = self.counters.entry(kind).or_default();
        count.add(now_ms());

        let severity = match kind {
            ErrorKind::PublishFailed if count.rate() > 10.0 => Severity::Error,
            ErrorKind::QueueOverflow if count.rate() > 5.0 => Severity::Warning,
            ErrorKind::TypeMismatch if count.rate() > 3.0 => Severity::Error,
            ErrorKind::Disconnected => Severity::Critical,
            _ => Severity::Info,
        };

        if severity >= Severity::Warning {
            (self.escalation_signal)(kind, severity.clone());
        }
        severity
    }
}
```

### Escalation notification path

```
record error → SlidingWindowCounter counting
  │
  ├─ Info:    metrics increment only, no extra event
  ├─ Warning: write to the audit log + component log
  ├─ Error:   write to the audit log + notify the Supervisor over RPC
  │            The Supervisor decides whether to replace the component or run degraded
  └─ Critical: notify the Supervisor + fire the emergency-stop Signal
               (RT path: write the emergency-stop Signal synchronously within the same cycle)
```

---

## 7. Error Code Summary

```yaml
hal_error_codes:
  E001: { name: TYPE_MISMATCH,          severity: Error,   recovery: automatic }
  E002: { name: SIGNAL_NOT_FOUND,       severity: Info,    recovery: automatic }
  E003: { name: STREAM_NOT_FOUND,       severity: Info,    recovery: automatic }
  E004: { name: PUBLISH_FAILED,         severity: Warning, recovery: retry }
  E005: { name: SUBSCRIBE_FAILED,       severity: Warning, recovery: retry }
  E006: { name: QUEUE_OVERFLOW,         severity: Warning, recovery: automatic }
  E007: { name: BACKPRESSURE_ACTIVE,    severity: Info,    recovery: backoff }
  E008: { name: DISCONNECTED,           severity: Error,   recovery: reconnect }
  E009: { name: REGISTRATION_CONFLICT,  severity: Error,   recovery: manual }
  E010: { name: DEADLINE_VIOLATED,      severity: Critical, recovery: immediate }
  E011: { name: BUFFER_EXHAUSTED,       severity: Error,   recovery: retry }
  E012: { name: CIRCUIT_BREAKER_OPEN,   severity: Warning, recovery: cooldown }
  E013: { name: WATCHDOG_TRIGGERED,     severity: Critical, recovery: restart }
  E014: { name: INCOMPATIBLE_UNION,     severity: Error,   recovery: automatic }
  E015: { name: TOO_MANY_SUBSCRIBERS,   severity: Info,    recovery: manual }
```

---

## 8. Design Decision Record

| Decision | Rationale |
|------|------|
| Errors are layered into five classes (type/transport/resource/discovery/scheduling) | Each class has a different handling strategy and escalation path, which is clearer after layering. TypeError is fixed automatically, TransportError reconnects, SchedulingError takes the emergency path |
| A Signal write failure does not notify subscribers | Subscribers see the cached latest value, not the write event. A write failure does not affect readers, which lowers coupling |
| StreamChannel overflow notification reuses the alarm Signal | It reuses the existing Signal mechanism, so the monitoring system needs no extra adaptation. The alarm Signal resets automatically, avoiding residual state |
| A transport disconnect reconnects with exponential backoff | Industrial network interruptions are usually transient (cable jitter, switch restart), and exponential backoff avoids a reconnect storm. After the threshold of 10 attempts the state becomes Dead, preventing an infinite reconnect loop |
| Type mismatches are not implicitly converted | Implicit conversion (S32→F64, U16→S32) can cause precision loss or overflow in industrial scenarios. An explicit error lets developers spot configuration problems earlier |
| Error escalation uses a SlidingWindowCounter | A fixed-window counter can miss high-density errors at the window boundary. A sliding window reflects the current error rate more accurately |
| RT callbacks do not handle error recovery | The RT thread (SCHED_FIFO) cannot perform blocking operations (reconnect, disk I/O, RPC calls). All error recovery runs on the control plane |
| Phase 1 circuit breaker is off by default | In the single-process (InProc) scenario a consumer failure does not affect other consumers. Only the cross-process scenario (Phase 2+) needs circuit breaker protection |
