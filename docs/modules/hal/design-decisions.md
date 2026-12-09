> Split from docs/hal-detailed-design.md (2026-07-15)

# Design Decision Record


### 17.1 Protocol and Communication Primitives

| Decision | Rationale |
|------|------|
| Signal / StreamChannel are not merged | Control signals (zero buffering, low latency) and data streams (buffered, high throughput) cannot be reconciled — the ten-year lesson of ROS2 |
| RPC is not split into a pair of Signals | Splitting loses timeouts, idempotency, and request/response correlation — unacceptable for configuration operations |
| No unified cross-language RPC | RPC is used only on the control plane (JSON-RPC 2.0); the data plane uses Signal / StreamChannel + FlatBuffers |
| FlatBuffers for HAL-native scalars, Blob passes through Arrow/Protobuf | Small control messages use FlatBuffers for zero-copy scalar access; large payloads go through Blob passthrough (HAL does not parse Arrow IPC / Protobuf / CAN frames). Follows the equivalent design decision in dora-rs |
| SHM threshold set to 4KB | Follows dora-rs ZERO_COPY_THRESHOLD; small messages are simpler over UDS/TCP |

### 17.2 amw Middleware

| Decision | Rationale |
|------|------|
| amw abstraction layer (HalTransport + HalDiscovery + HalQoS) | Follows the ROS2 rmw pattern. Transport/discovery/QoS implementations are replaceable (Zenoh ↔ DDS ↔ MQTT) with an unchanged API. Zenoh is wired in from Phase 2, so Phase 1→4 requires zero migration |
| Discovery via Zenoh instead of the Supervisor | A single-machine Supervisor becomes a bottleneck in cross-machine Phase 3. Zenoh key expressions natively support hierarchical discovery + liveliness monitoring |
| HalQoS as an independent trait (not mixed into HalTransport) | Separation of concerns. Liveliness is control plane, Security is configuration plane — different responsibilities from Transport's data plane |
| HalQoS is peer to HalTransport/HalDiscovery | Consistent with the amw abstraction layer — three traits, one AmwMiddleware composite |
| Deadline monitoring on the RT data plane | Encoder disconnect → triggers within the same RT cycle; Supervisor latency is unacceptable |
| Liveliness on the control plane | Component heartbeat loss is not a microsecond-scale event; Zenoh handles it natively, 100ms granularity is sufficient |
| Security Domain on the configuration plane | Pure meta tagging, zero runtime overhead; static isolation, does not participate in the RT path |
| Each amw implementation interprets HalQoS itself | Same philosophy as HalTransport/HalDiscovery. inproc having no Liveliness is semantically correct, not a missing feature |
| No DDS-style QoS mapping (reliable/best-effort, etc.) | OpenDIADS Signal is natively latest-value, StreamChannel has QueuePolicy. That is another dimension; do not mix them |

### 17.3 Type System

| Decision | Rationale |
|------|------|
| Extend types to 14 rather than only adding F32 | IEC 61131-3 needs S8/U8/S16/U16/TIME/DATE/TOD/DT; cannot rely on "use a bigger type as a fallback" — that breaks semantics and wastes bandwidth |
| Add String as a distinct type | Semantically different from Blob (text vs opaque bytes); the HMI needs to distinguish them. Dedicated for PLC alarm messages, device names, recipe names |
| Do not add WSTRING | Unified UTF-8 encoding; where UTF-16 is needed, the consumer converts |
| Do not add TIME/DATE/TOD/DT; use existing numeric types | Each PLC runtime has a different internal representation; HAL should stay encoding-agnostic. Type conversion is the responsibility of the IEC runtime layer |
| Blob does not participate in type inference | HAL does not parse Blob contents; the format is negotiated by producer and consumer, avoiding HAL becoming another DDS |
| Array<T> uses count + elements rather than a FlatBuffers vector | Keeps the length-prefixed format consistent with Blob, simplifying the SHM zero-copy path |
| BYTE/WORD/DWORD/LWORD are not independent; use U8/U16/U32/U64 | HAL values have types but no modifiers; bit-string semantics are maintained by the consumer |
| Bit-level access does not enter the HAL type system | A PLC's `%MW0.3` (WORD bit 3) is mapped by the Studio compiler to a separate `Signal<Bool>`; HAL is unaware of bit offsets |
| RETAIN variables are not at the HAL layer | Persistence is managed by the Component itself (file/SQLite); HAL only transports runtime values |

### 17.4 Thread Scheduling

| Decision | Source | Rationale |
|------|------|------|
| Explicit funct_list | LinuxCNC | Industrial-grade determinism: order is explicitly declared, auditable, verifiable, and queryable |
| read→update→write three phases | ROS2 control | Phase separation makes I/O reads, logic computation, and I/O writes independently testable and traceable |
| Scan barrier read_barrier / write_barrier | OpenPLC | The I/O image is frozen during logic execution, preventing concurrent modification by background threads |
| Overrun skip + ALARM Signal | ROS2 control | More robust than OpenPLC's log-only approach, more proactive than LinuxCNC's pin-only approach |
| Period integer-multiple constraint | LinuxCNC | A prerequisite for Rate Monotonic schedulability analysis, preventing priority inversion caused by period drift |
| Reentrant flag | LinuxCNC | `reentrant=0` is the safe default (single-threaded); advanced users opt in (`reentrant≠0`) |
| I/O thread is event-driven | dora-rs | Non-RT communication should not occupy the RT cycle; the async I/O thread runs independently |
| Stream Worker is event-driven | dora-rs | High-throughput data streams (point clouds, images) should not crowd out the control cycle |
| Runtime metrics exposed as Signals | LinuxCNC | `thread.runtime_ns`, `thread.runtime_max_ns`, `thread.overrun` are visible through HAL |
| dynamic add/remove functions | LinuxCNC | RPC commands (`addFunction`, `removeFunction`, `reorderFunction`) + configuration file |

### 17.5 Scan Barrier

| Decision | Rationale |
|------|------|
| Signal snapshot — copy-on-read | Lightweight, no continuous locking needed, equivalent to OpenPLC bufferLock but more thread-friendly |
| I/O image lock held only in Phase 1 + 3 | During Phase 2 (update) the I/O thread can read and write freely, maximizing throughput |
| Atomic push of multiple OUT Signals | `flush_out_signals()` pushes all at once, guaranteeing subscribers see the complete cycle output |
| Do not expose Barrier/Latch/Semaphore as HAL primitives | The HAL protocol should not take on scheduling or synchronization responsibilities, otherwise it violates the Sans-I/O principle |
| Components do not touch locks | Component developers need not understand RT synchronization — they only declare phase ownership |

### 17.6 Config Barrier and LockLevel

| Decision | Rationale |
|------|------|
| Config Barrier rather than live application | Mid-cycle configuration change = segfault risk. Queue + batch application at cycle boundaries is the minimal safety guarantee |
| LockLevel from runtime lock → permission grading | LinuxCNC's LockLevel relies on the developer voluntarily calling at the right time; OpenDIADS as a multi-process system must enforce it |
| The `Run` level rejects all RPC (including parameter modification) | LinuxCNC allows changing parameters during Run (hal_set_pin), but that is the safe default of a single-process model. A multi-process Supervisor must explicitly downgrade to `Params` before allowing it |
| Config Generation increment + Signal acknowledgement | Asynchronous systems must be observable — the Supervisor cannot rely on "it probably took effect". Incrementing the G number + a Signal provides deterministic acknowledgement |
| pending_config uses a bounded channel | Prevents the Supervisor from piling up configuration commands indefinitely. Queue full → ConfigQueueFull error (the Supervisor retries itself) |
| The downgrade path forces deactivateComponent | Prevents a half-initialized component from entering the RT cycle due to a lock downgrade at runtime — stop all components first, then change configuration |

### 17.7 Real-Time Memory and Scheduling

| Decision | Rationale |
|------|------|
| PreAllocPool — fixed capacity, never grows | Prevents `Vec::push` in the RT cycle from triggering realloc; follows LinuxCNC shm segment |
| Free-slot stack (LIFO) | O(1) alloc/free; cache locality better than a free list |
| HashMap allocated only during the activate phase | Lifecycle callbacks are not an RT hot path; one-time allocation is allowed |
| `mlockall` + `madvise(WILLNEED)` | Page-fault prevention scheme validated by LinuxCNC |
| Period integer-multiple constraint | A prerequisite for RMS schedulability analysis; LinuxCNC's twenty years of DL experience |
| Hard limit of period ≥ 1ms | SCHED_FIFO jitter increases significantly below 1ms; Linux RT_PREEMPT practice |
| RMS utilization analysis warns only | The Liu & Layland bound is sufficient but not necessary; strict rejection would block deployment of valid systems |
| Decreasing priority (short period = high priority) | The optimal Rate Monotonic policy, the default choice of all hard RT systems |

### 17.8 I/O Mapping

| Decision | Rationale |
|------|------|
| IoImageTable is not part of the HAL protocol | HAL only transports values and does not care about the source. Mapping is an internal concern of the driver layer |
| Logical-physical separation | Upper-layer programs need zero modification when the bus is replaced |
| AddressSpace enum rather than Array only | MODBUS discrete/coil/register have different semantics; EtherCAT PDO is a structured offset |
| Multi-register merge (len > 1) | 32-bit values spanning two MODBUS registers are very common |
| SDO / named subindex extension | EtherCAT SDO has a subindex; PROFINET has named paths |
| Snapshot rather than point-by-point transfer | Consistency guarantee — a snapshot of the entire domain at one instant, not pin by pin |
| Multi-Resource isolation via security_domain | IEC 61131-3 has multiple CPUs (Resources) sharing one Configuration. Each Resource is mapped to an independent Component, naturally isolated via `security_domain` + keyexpr prefix, with no new HAL primitive needed |

### 17.9 ROS2 Actions

| Decision | Rationale |
|------|------|
| Do not introduce a 4th primitive | Action = RPC + StreamChannel + Signal composition. A new primitive would bloat the amw trait with 5 methods |
| ActionBuilder in packages/ rather than HAL Core | Action is an application-layer concept and should not be mandatory in the HAL protocol layer |
| State uses Signal rather than StreamChannel | State is a single value (latest value overwrites), not a stream. Signal semantics match exactly |
| Feedback uses StreamChannel rather than Signal | Feedback needs the complete time series (progress tracking); intermediate values cannot be dropped |
| ActionComponent trait independent of HalComponent | Not all Components support Action. PLC scan and servo thread do not need Action |
| action_id generated by the Server (UUID v4) | Avoids Client conflicts and supports idempotent deduplication |

### 17.10 Functional Safety

| Decision | Rationale |
|------|------|
| Black channel architecture | The IEC 61508 / EN 50159 standard model. The channel is unreliable; the safety layer guarantees safety |
| `safety_integrity` is metadata tagging only | Routing/logging/monitoring use it to distinguish safety signals, but HAL makes no safety judgement |
| Safety frames transported as Blob | The safety protocol (CRC + sequence number + timeout) is handled by the safety runtime layer; HAL does not parse it |
| STO uses an independent physical path | Safety outputs do not pass through non-safety systems — industrial standard practice |
| No SIL claim | Certification requires thousands of person-months of engineering; claiming it would mislead users and cause danger |
| No CRC / redundant voting / watchdog | These are responsibilities of the safety layer; the HAL layer meddling is a safety anti-pattern |

### 17.11 Latency and Validation

| Decision | Rationale |
|------|------|
| Latency claims carry preconditions | < 1μs is a design target, not an implementation guarantee. Every latency figure must state its preconditions (kernel, message size, hardware) and typical range |
| Latency must be verifiable | Every transport mode's latency claim ships with a validation method (criterion bench / linux-perf / tcpdump / rdtsc), with results written to the audit report |

### 17.12 Parameter System

| Decision | Rationale |
|------|------|
| Parameter system uses a declarative schema | ParamDef[] declares parameter name, type, range, required, version. configureComponent RPC validates automatically. The Supervisor handles persistence |