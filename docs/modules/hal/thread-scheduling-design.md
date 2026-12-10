# OpenDIADS Thread Scheduling Model Design

> Provenance: reference-port from the donor corpus (see `PROVENANCE.md`); donor design, not an OpenDIADS ruling surface.


> Generated: 2026-07-09
> Design goal: fuse the LinuxCNC function list + the ROS2 control pipeline + the OpenPLC scan barrier + dora-rs event-driven model into a unified model of industrial deterministic scheduling

---

## 1. Reference System Analysis

### 1.1 LinuxCNC — explicit ordered function list

LinuxCNC's HAL thread model is the **closest to OpenDIADS requirements** among all reference systems.

**Data structures**:

```c
// hal_priv.h — LinuxCNC kernel data structures
typedef struct {
    hal_list_t links;               // doubly-linked circular list node
    void *funct;                    // function pointer
    void *arg;                      // function argument
    hal_compiled_funct_t *funct_ptr; // function object reference
    hal_thread_t *owner;            // owning thread
} hal_funct_entry_t;

typedef struct {
    hal_list_t links;
    hal_list_t *funct_list;         // function entry list head
    int uses_fp;                    // whether floating point is used
    long int period;                // thread period (ns)
    int priority;                   // RT priority (SCHED_FIFO)
    int task_id;                    // RTAPI task ID
    long int runtime;               // execution time of this round (ns)
    long int maxtime;               // maximum execution time (ns)
} hal_thread_t;
```

**Execution order**: `hal_add_funct_to_thread(name, thread, position)` inserts a function at a given position in the `funct_list` linked list. At runtime the list is executed strictly in order, with no priority preemption.

```c
// hal_lib.c — thread main loop
for (funct_entry = thread->funct_list;
     funct_entry != NULL;
     funct_entry = funct_entry->next) {
    start = rtapi_get_time();
    funct_entry->funct(funct_entry->arg);
    stop = rtapi_get_time();
    funct_entry->runtime = stop - start;  // measure execution time
}
```

**Period constraint**: a thread period must be an integer multiple of the base period; Rate Monotonic scheduling analysis is applied.

**Reentrant flag**: `reentrant=0` → the function may belong to only one thread (safe by default); `reentrant≠0` → it may be added to multiple threads (the user must ensure thread safety themselves).

**Dynamic adjustment**: at runtime `halcmd` adds/removes functions and modifies thread configuration through shared memory.

**Overrun detection**: exposed as HAL pins (thread runtime / maxtime), does not trigger an active action.

---

### 1.2 ROS2 — priority polling + ros2_control workaround

ROS2 has three executors, of which `EventsCBGExecutor` is the modern RT version:

| Executor | Model | RT suitability |
|--------|------|-----------|
| `SingleThreadedExecutor` | single-thread polling of wait_set | ❌ |
| `MultiThreadedExecutor` | N threads sharing a lock, callback groups control concurrency | ⚠️ priority inversion risk |
| `EventsCBGExecutor` | event-driven, pluggable scheduler | ✅ best |

**ROS2 callback groups provide no ordering guarantee**. The official documentation states explicitly:
> "callbacks in the executor are no longer ordered consistently, even within the same entity."

`get_next_ready_executable` picks the next executable item by the priority `timers → subscriptions → services → clients → waitables`, but this is a **category priority**, not an **identity priority**.

**The key insight of ros2_control**: **bypass the ROS executor and run the read→update→write pipeline on a dedicated RT thread**:

```cpp
// ros2_control_node.cpp — dedicated RT thread
std::thread cm_thread([cm, thread_priority]() {
    realtime_tools::configure_sched_fifo(thread_priority);  // SCHED_FIFO 50
    while (rclcpp::ok()) {
        cm->read(time, period);      // read all hardware state
        cm->update(time, period);    // run all controllers in order
        cm->write(time, period);     // write all commands
        sleep_for_periodic_cycle();  // rate regulation (incl. overrun skip)
    }
});
```

The controller `update()` order = load order. Sub-stepping is supported (different controllers with different update rates).

**Overrun handling**: skip late cycles, catch up to the current time. No watchdog reset.

---

### 1.3 OpenPLC v3 — single-threaded scan cycle + I/O barrier

```c
// main.cpp — OpenPLC main loop
clock_gettime(CLOCK_MONOTONIC, &cycle_start);

updateBuffersIn();              // read physical I/O → input image
updateBuffersIn_MB();           // read Modbus slave → input image

pthread_mutex_lock(&bufferLock);     // ═══ scan barrier ═══
    config_run__(__tick++);          // execute all PLC logic
pthread_mutex_unlock(&bufferLock);   // ═══ scan barrier ═══

updateBuffersOut_MB();          // write output image → Modbus slave
updateBuffersOut();             // write output image → physical I/O

sleep_until(&timer_start, common_ticktime__);  // absolute-time sleep
```

**Key design**: `bufferLock` is the **scan barrier** — it guarantees that while the PLC logic executes, the I/O image is not modified by background threads (Modbus server, Web server). This is the core feature of industrial PLCs for decades.

**Single-task limitation**: OpenPLC v3 has no multi-task scheduling; all user code is compiled into a single C function `config_run__()`. The GCD dispatcher is planned for the v4 release but has not yet been published as a standalone repository.

**Overrun**: only diagnostic logs (cycle max/min/avg), no active response. `SCHED_FIFO 30` + `mlockall` provide basic RT hardening.

---

### 1.4 dora-rs — data-driven, no fixed period

dora-rs is **event-driven**: the operator process reads input events from the `EventStream` and executes only when data arrives; there is no fixed period.

```rust
// typical operator main loop
while let Some(event) = event_stream.next().await {
    match event {
        Event::Input { id, data, metadata } => {
            let output = process(data);
            outputs.send(output)?;
        }
        Event::Stop(_) => break,
    }
}
```

**Execution order**: no global ordering guarantee. The dataflow DAG defines routing through a YAML descriptor (`camera/image → detection/image`), but there is no scheduling order between independent operators.

**The `--rt` flag**: affects only the daemon main thread (`SCHED_FIFO 50`), not the operator processes. CPU affinity is declared per node via `cpu_affinity: [0, 1]`.

**Backpressure mechanism**: `QueuePolicy::DropOldest` (default queue capacity 10, drops the oldest when full) + `QueuePolicy::Backpressure` (allows growing to 10× capacity, drops and logs an error at the hard limit).

---

## 2. Four-System Comparison Matrix

| | LinuxCNC | ROS2 | OpenPLC v3 | dora-rs |
|---|---|---|---|---|
| **Scheduling model** | explicit ordered function list | priority polling + callback groups | single-threaded scan cycle | data-driven, no period |
| **Determinism** | ✅ high (order explicit) | ⚠️ low (best effort) | ✅ high (fixed order) | ❌ no guarantee |
| **Multi-task** | ✅ N threads, integer-multiple periods | ✅ MultiThreadedExecutor | ❌ single task | ✅ N processes |
| **I/O barrier** | ❌ none (signals write/read at will) | ❌ none | ✅ bufferLock | ❌ none |
| **Overrun handling** | ✅ exposes runtime pin | ✅ skip cycle + catch up | ❌ diagnostic logs only | ✅ DropOldest backpressure |
| **Dynamic adjustment** | ✅ halcmd at runtime | ❌ takes effect on restart | ❌ fixed at compile time | ✅ YAML reload |
| **Function/component source** | C function pointer | C++ callback | MatIEC-generated C | Rust async fn |
| **Cross-entity communication** | shared-memory Signal | DDS topic | not needed (single thread) | daemon message routing |
| **Period constraint** | integer multiple of base period | none | single tick | none |

---

## 3. OpenDIADS Hybrid Scheme

### 3.1 Design principles

1. **Control path** (RT thread): determinism first — borrow the LinuxCNC explicit function list + the ROS2 control pipeline
2. **I/O path** (I/O thread): consistency first — borrow the OpenPLC scan barrier
3. **Data-flow path** (Stream Worker): throughput first — borrow dora-rs event-driven
4. **Configuration path** (RPC): safety first — borrow LinuxCNC halcmd dynamic adjustment

### 3.2 Architecture overview

```
┌────────────────────────────────────────────────────────┐
│                  OpenDIADS Thread Model                │
│                                                        │
│  ┌────────────────────────────────────────────────┐   │
│  │  RT thread (SCHED_FIFO, CPU pin, mlockall)       │   │
│  │                                                  │   │
│  │  Every cycle:                                    │   │
│  │  1. read_barrier()    ← OpenPLC scan barrier     │   │
│  │     ├─ snapshot all IN Signals (freeze local)    │   │
│  │     ├─ lock I/O image table (blocks I/O thread)  │   │
│  │     └─ release I/O lock                          │   │
│  │                                                  │   │
│  │  2. for func in funct_list: ← LinuxCNC order     │   │
│  │       result = func.update() ← ROS2 pipeline     │   │
│  │       if error: log & escalate                   │   │
│  │                                                  │   │
│  │  3. write_barrier()   ← OpenPLC scan barrier     │   │
│  │     ├─ atomically publish all OUT Signals        │   │
│  │     ├─ lock I/O image table                      │   │
│  │     ├─ write changes into I/O image              │   │
│  │     └─ release I/O lock                          │   │
│  │                                                  │   │
│  │  4. sleep_until(next_period)                     │   │
│  │     ├─ if overrun: skip late cycle + ALARM Signal│   │
│  │     └─ measure cost → Signal (thread.runtime)    │   │
│  └────────────────────────────────────────────────┘   │
│                                                        │
│  ┌────────────────────────────────────────────────┐   │
│  │  I/O thread (tokio async, event-driven)          │   │
│  │  - drive comms (Modbus, CAN, EtherCAT, ...)      │   │
│  │  - write shared I/O image table                  │   │
│  │  - data-driven, event-triggered ← dora-rs style  │   │
│  └────────────────────────────────────────────────┘   │
│                                                        │
│  ┌────────────────────────────────────────────────┐   │
│  │  Stream Worker Pool (thread pool)                │   │
│  │  - high-throughput streams (point cloud,         │   │
│  │    image, high-rate sampling)                    │   │
│  │  - event-driven, no fixed period ← dora-rs       │   │
│  │  - backpressure: QueuePolicy                     │   │
│  │    (DropOldest / Backpressure)                   │   │
│  └────────────────────────────────────────────────┘   │
│                                                        │
│  ┌────────────────────────────────────────────────┐   │
│  │  Supervisor thread (Node.js)                     │   │
│  │  - process lifecycle management                  │   │
│  │  - config hot reload                             │   │
│  │  - HAL snapshot subscribe (100ms interval)       │   │
│  └────────────────────────────────────────────────┘   │
└────────────────────────────────────────────────────────┘
```

### 3.3 Core data structures

```rust
// controller/hal-core/src/thread.rs

/// Thread configuration
struct HalThread {
    name: String,
    period_us: u32,
    priority: i32,
    cpu_affinity: Vec<i32>,
    is_base_period: bool,           // whether this is the base period (other threads = N × this)
    functions: Vec<ThreadFunction>, // ← ordered list, LinuxCNC funct_list
    state: ThreadState,
    metrics: ThreadMetrics,
}

/// A single function entry within a thread
struct ThreadFunction {
    component: String,              // component name
    phase: FunctionPhase,           // read / update / write
    after: Vec<String>,             // optional dependency declaration
}

enum FunctionPhase {
    Read,                           // inside read_barrier
    Update,                         // computation phase
    Write,                          // inside write_barrier
}

enum ThreadState {
    Created,
    Running,
    Overrun { skipped_cycles: u64 },
    Error { message: String },
    Stopped,
}

struct ThreadMetrics {
    runtime_ns: u64,                // cost of this round
    runtime_max_ns: u64,            // historical maximum
    overrun_count: u64,             // cumulative overrun count
    cycle_count: u64,               // cumulative cycle count
}
```

### 3.4 Thread main loop implementation

```rust
// controller/hal-core/src/thread.rs

impl HalThread {
    fn run(&mut self, hal: &HalCore, image_table: &IoImageTable) {
        // set RT scheduling
        configure_sched_fifo(self.priority)?;
        mlockall(MCL_CURRENT | MCL_FUTURE)?;
        pin_to_cpus(&self.cpu_affinity)?;

        let period = Duration::from_micros(self.period_us as u64);
        let mut next_wake = Instant::now();

        while self.state == ThreadState::Running {
            // ═══ Phase 1: Read Barrier ═══
            let snapshot = image_table.lock_read()?;
            for func in self.functions.iter().filter(|f| f.phase == FunctionPhase::Read) {
                let comp = hal.get_component(&func.component)?;
                comp.read()?;
            }
            drop(snapshot);

            // ═══ Phase 2: execute in funct_list order ═══
            for func in self.functions.iter().filter(|f| f.phase == FunctionPhase::Update) {
                let t0 = Instant::now();
                let comp = hal.get_component(&func.component)?;
                let result = comp.update();
                self.metrics.runtime_ns += t0.elapsed().as_nanos() as u64;

                if let Err(e) = result {
                    log::error!("Component {} update failed: {}", func.component, e);
                }
            }

            // ═══ Phase 3: Write Barrier ═══
            let mut snapshot = image_table.lock_write()?;
            for func in self.functions.iter().filter(|f| f.phase == FunctionPhase::Write) {
                let comp = hal.get_component(&func.component)?;
                comp.write()?;
            }
            hal.flush_out_signals()?;    // atomic publish
            drop(snapshot);

            // ═══ Phase 4: Sleep ═══
            next_wake += period;
            let now = Instant::now();

            if now > next_wake {
                // overrun: skip late cycles
                let missed = ((now - next_wake).as_nanos()
                    / period.as_nanos()) as u64 + 1;
                next_wake += period * (missed as u32);

                self.metrics.overrun_count += missed;
                self.state = ThreadState::Overrun {
                    skipped_cycles: self.metrics.overrun_count,
                };

                // ALARM Signal — overrun warning
                hal.publish_signal(
                    &format!("{}.overrun", self.name),
                    HalValue::Bool(true),
                )?;
            } else {
                hal.publish_signal(
                    &format!("{}.overrun", self.name),
                    HalValue::Bool(false),
                )?;
            }

            // expose runtime metrics
            self.metrics.runtime_max_ns =
                self.metrics.runtime_max_ns.max(self.metrics.runtime_ns);
            self.metrics.cycle_count += 1;

            hal.publish_signal(
                &format!("{}.runtime_ns", self.name),
                HalValue::U64(self.metrics.runtime_ns),
            )?;
            hal.publish_signal(
                &format!("{}.runtime_max_ns", self.name),
                HalValue::U64(self.metrics.runtime_max_ns),
            )?;

            self.metrics.runtime_ns = 0;
            std::thread::sleep(next_wake - Instant::now());
        }
    }
}
```

### 3.5 Design decisions

| Decision | Source | Rationale |
|------|------|------|
| **explicit funct_list** | LinuxCNC | industrial-grade determinism: order is declared explicitly, auditable, verifiable, queryable via halcmd |
| **read→update→write three phases** | ROS2 control | phase separation makes I/O read, logic computation and I/O write independently testable and traceable |
| **scan barrier read_barrier / write_barrier** | OpenPLC | the I/O image is frozen during logic execution, preventing concurrent modification by background threads (Modbus/Web) |
| **overrun skip + ALARM Signal** | ROS2 control | more robust than OpenPLC logs-only, more active than LinuxCNC pins-only |
| **integer-multiple period constraint** | LinuxCNC | prerequisite for Rate Monotonic schedulability analysis, prevents priority inversion caused by period drift |
| **Reentrant flag** | LinuxCNC | `reentrant=0` safe default (single thread), advanced users opt in (`reentrant≠0`) |
| **I/O thread event-driven** | dora-rs | non-RT communication should not occupy an RT period; the async I/O thread runs independently |
| **Stream Worker event-driven** | dora-rs | high-throughput data streams (point cloud, image) should not crowd out the control period |
| **runtime metrics exposed as Signals** | LinuxCNC | `thread.runtime_ns`, `thread.runtime_max_ns`, `thread.overrun` visible through HAL |
| **dynamic add/remove functions** | LinuxCNC | RPC commands (`addFunction`, `removeFunction`, `reorderFunction`) + configuration file |

### 3.6 Configuration file format (YAML)

```yaml
# threads.yaml — thread declaration
threads:
  - name: servo-thread
    period_us: 1000          # 1ms
    priority: 50             # SCHED_FIFO 50
    cpu_affinity: [2, 3]     # pin to CPU 2-3
    base_period: true        # base period, other threads = N × 1ms

  - name: plc-scan-thread
    period_us: 10000         # 10ms = 10 × base period
    priority: 45
    cpu_affinity: [0, 1]
    functions:
      - component: plc-runtime
        phase: read
      - component: modbus-bridge-rtu
        phase: read
      - component: plc-runtime
        phase: update
        after: ["plc-runtime.read", "modbus-bridge-rtu.read"]
      - component: plc-runtime
        phase: write
      - component: modbus-bridge-rtu
        phase: write

  - name: motion-thread
    period_us: 1000          # 1ms = base period (same frequency)
    priority: 55             # priority higher than servo-thread
    cpu_affinity: [2]        # shares CPU 2 with servo-thread, isolates CPU 3
    functions:
      - component: motion-command-handler
        phase: update
      - component: motion-controller
        phase: update
        after: ["motion-command-handler.update"]
      - component: pid-loop
        phase: update
        after: ["motion-controller.update"]
      - component: pwmgen
        phase: update
        after: ["pid-loop.update"]
      - component: pwmgen
        phase: write
        after: ["pwmgen.update"]

  - name: safety-thread
    period_us: 5000          # 5ms
    priority: 60             # highest priority
    cpu_affinity: [4]
    functions:
      - component: safety-monitor
        phase: read
      - component: safety-monitor
        phase: update
```

### 3.7 Differences from pure LinuxCNC

| | LinuxCNC | OpenDIADS |
|---|---|---|
| Execution model | `void funct(void *arg)` with no phase distinction | `read()` → `update()` → `write()` three phases |
| I/O consistency | signals readable/writable at any time, no barrier | explicit read_barrier / write_barrier |
| Overrun | only exposes runtime pin | skip cycle + ALARM Signal + degraded state |
| Function source | C function pointer + `hal_export_funct` | Rust `HalComponent` trait methods |
| Non-RT communication | naturally cross-thread through signals | dedicated I/O thread (event-driven) + Stream Worker Pool |
| Period constraint | runtime validation in `hal_create_thread` | declarative `after` dependencies + `activateComponent` DAG validation |
| Dynamic adjustment commands | `halcmd addf/delf` | JSON-RPC: `addFunction / removeFunction / reorderFunction` |
| Runtime query | `halcmd show thread` | `getSnapshot` returns threads + functions + metrics |
| Language | C | Rust (`HalCore`) |

### 3.8 Porting comparison

| Source system | Original mechanism | OpenDIADS counterpart |
|----------|---------|-------------|
| LinuxCNC `addf motion-controller servo-thread` | `hal_add_funct_to_thread` | `ThreadFunction { component, phase, after }` + YAML |
| LinuxCNC `halcmd show thread` | `do_show_cmd` → format `hal_thread_t` | `getSnapshot` → `ThreadMetrics` |
| LinuxCNC `halcmd delf` | `hal_del_funct_from_thread` | JSON-RPC `removeFunction(thread, component, phase)` |
| ROS2 control `controller->update()` | `for c in rt_controller_list { c->update() }` | `for func in funct_list { func.update() }` |
| ROS2 control `sleep_for_periodic_cycle` | absolute-time sleep + cycle skip | `sleep_until(next_period)` + `Overrun` state |
| OpenPLC `pthread_mutex_lock(&bufferLock)` | single mutex | `image_table.lock_read()/lock_write()` |
| OpenPLC `config_run__(__tick++)` | MatIEC-generated C function | `HalComponent::update()` |
| dora-rs `EventStream::next()` | event-driven I/O | I/O thread `tokio::select!` + Stream Worker Pool |
| dora-rs `QueuePolicy::DropOldest` | bounded queue | `StreamConfig.queue_policy` |