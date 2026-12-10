# OpenDIADS Real-Time Memory and Schedulability Design

> Provenance: reference-port from the donor corpus (see `PROVENANCE.md`); donor design, not an OpenDIADS ruling surface.


> Generated: 2026-07-09
> Design goal: zero heap allocation on the RT hot path + Rate Monotonic schedulability guarantees

---

## 1. RT Memory Management

### 1.1 Reference: LinuxCNC `hal_malloc()`

LinuxCNC is the most mature RT memory management scheme among all reference systems. Core characteristics:

```
┌────────────────────────────────────────────────┐
│  shm segment (fixed at compile time, e.g. 256KB)│
│                                                │
│  ┌──────┐ ┌──────┐ ┌──────┐ ┌────────────────┐ │
│  │ pin1 │ │ pin2 │ │ sig1 │ │      free      │ │
│  └──────┘ └──────┘ └──────┘ └────────────────┘ │
│                                                │
│  initf phase: hal_malloc() carves from free     │
│  RT cycle:    never calls hal_malloc()          │
│  shutdown:    no release (permanent allocation) │
└────────────────────────────────────────────────┘
```

- All Pins, Signals, and Parameters are allocated inside the shared memory segment
- Allocation happens once in `initf` (initialization function); the RT hot path allocates nothing
- `mlockall(MCL_CURRENT|MCL_FUTURE)` prevents page faults
- RTAPI task creation verifies that all memory is locked

### 1.2 OpenDIADS Approach: Preallocated Pool + mlockall

Borrowing LinuxCNC's "preallocate — zero allocation on the hot path" pattern, OpenDIADS replaces the C shared memory segment with Rust's `PreAllocPool`.

#### Data Structures

```rust
// controller/hal-core/src/pool.rs

use std::sync::Mutex;

/// Preallocated object pool — analogous to the LinuxCNC shm segment
///
/// Key properties:
///   1. capacity is fixed and never grows (prevents Vec::push → realloc inside an RT cycle)
///   2. free-slot tracking (LIFO free stack, O(1) alloc/free)
///   3. no Drop semantics (objects return to free_slots, memory is not released)
pub struct PreAllocPool<T> {
    items: Vec<Option<T>>,    // fixed-capacity array, never grows
    free_slots: Vec<usize>,   // free-slot stack (LIFO)
    max_capacity: usize,
}

impl<T> PreAllocPool<T> {
    /// Create a fixed-capacity pool, allocating all memory at once
    pub fn new(capacity: usize) -> Self {
        let mut items = Vec::with_capacity(capacity);
        // Fill every slot (empty slot)
        for _ in 0..capacity {
            items.push(None);
        }
        let free_slots: Vec<usize> = (0..capacity).rev().collect();

        PreAllocPool {
            items,
            free_slots,
            max_capacity: capacity,
        }
    }

    /// O(1) take a slot from the free stack (not an RT hot path; only called in activateComponent)
    pub fn alloc(&mut self, item: T) -> Result<usize, PoolError> {
        let slot = self.free_slots.pop()
            .ok_or(PoolError::Exhausted(self.max_capacity))?;
        self.items[slot] = Some(item);
        Ok(slot)
    }

    /// O(1) return a slot (not an RT hot path; only called in deactivateComponent)
    pub fn free(&mut self, slot: usize) -> Result<(), PoolError> {
        if slot >= self.items.len() || self.items[slot].is_none() {
            return Err(PoolError::DoubleFree(slot));
        }
        self.items[slot] = None;
        self.free_slots.push(slot);
        Ok(())
    }

    /// O(1) immutable borrow (RT hot-path safe — no allocation)
    pub fn get(&self, slot: usize) -> Option<&T> {
        self.items.get(slot).and_then(|o| o.as_ref())
    }

    /// O(1) mutable borrow (RT hot-path safe — no allocation)
    pub fn get_mut(&mut self, slot: usize) -> Option<&mut T> {
        self.items.get_mut(slot).and_then(|o| o.as_mut())
    }
}

#[derive(Debug)]
pub enum PoolError {
    Exhausted(usize),      // pool full
    DoubleFree(usize),     // double return
}
```

#### HalCore Integration

```rust
// controller/hal-core/src/lib.rs

pub struct HalCore {
    // Preallocated pools — allocated once at init according to hal_config
    pins: PreAllocPool<HalPin>,              // default 10000
    signals: PreAllocPool<HalSignal>,         // default 5000
    components: PreAllocPool<Box<dyn HalComponent>>, // default 200

    // Signal indexes — HashMap may allocate during the activate phase
    // (not an RT hot path, used only in Component lifecycle callbacks)
    pin_index: HashMap<String, usize>,
    signal_index: HashMap<String, usize>,
    component_index: HashMap<String, usize>,

    // Thread funct_list — with_capacity at init, no grow
    threads: HashMap<String, HalThread>,
}

impl HalCore {
    pub fn new(config: HalConfig) -> Self {
        let hal = HalCore {
            pins: PreAllocPool::new(config.max_pins),
            signals: PreAllocPool::new(config.max_signals),
            components: PreAllocPool::new(config.max_components),
            pin_index: HashMap::new(),
            signal_index: HashMap::new(),
            component_index: HashMap::new(),
            threads: HashMap::new(),
        };

        // mlockall — prevent page faults in RT cycles
        #[cfg(target_os = "linux")]
        unsafe {
            libc::mlockall(libc::MCL_CURRENT | libc::MCL_FUTURE);
        }

        hal
    }
}
```

#### Configuration File

```yaml
# hal_config.yaml
hal:
  max_pins: 10000
  max_signals: 5000
  max_components: 200
  max_threads: 16
  max_stream_channels: 256
  prealloc_pool: true    # enforce preallocation; forbid hot-path Vec growth
```

### 1.3 Memory Discipline

| Rule | Mechanism | Detection |
|------|------|------|
| Zero heap allocation on the RT hot path | Code review + CI lint forbidding `Box::new` / `Vec::push` / `String::new` inside `update()` methods | `cargo clippy -- -W clippy::all` + custom lint |
| Preallocated pool cannot grow | `PreAllocPool` capacity fixed; `alloc()` returns an error when the pool is full | checked at `activateComponent()` |
| Page-fault protection | `mlockall(MCL_CURRENT\|MCL_FUTURE)` | startup log + `/proc/{pid}/status` VmLck verification |
| No Drop on the hot path | objects return to free_slots, memory is not released | `free()` called at `deactivateComponent()`, `drop()` is empty |
| Stack variable size limit | large objects (>1KB) must go on the heap (preallocated pool) | code review |
| Vec capacity pre-declared | every `Vec::new()` replaced with `Vec::with_capacity(n)` | clippy `vec_init_then_push` lint |

### 1.4 Differences from LinuxCNC

| | LinuxCNC `hal_malloc` | OpenDIADS `PreAllocPool` |
|---|---|---|
| Allocation timing | `initf` initialization function | `activateComponent()` / YAML configuration |
| RT hot path | ❌ never allocates | ❌ never allocates |
| Release | ❌ unsupported | ✅ `deactivateComponent()` → `free()` returns the slot |
| Pool size | shared memory segment size at compile time | config file `hal_config.max_pins` |
| Page-fault protection | ✅ RTAPI `mlockall` | ✅ `mlockall` + `madvise(WILLNEED)` |
| Cross-process visibility | ✅ shared memory | ❌ single process (cross-process via Zenoh Signal) |

---

## 2. Thread Period Constraints

### 2.1 Reference: LinuxCNC Rate Monotonic

LinuxCNC requires that every thread period be an integer multiple of the base period. This is the precondition for **Rate Monotonic Scheduling (RMS)** schedulability analysis.

```c
// hal_lib.c — period validation in hal_create_thread
if (period_ns % base_period_ns != 0) {
    rtapi_print("ERROR: period must be integer multiple of base period\n");
    return -EINVAL;
}
```

Without this constraint, there is no way to guarantee that low-priority long-period threads are not starved by high-priority short-period threads.

### 2.2 OpenDIADS Approach: Declarative + Compile-Time Validation

```rust
impl HalCore {
    fn validate_periods(&self) -> Result<()> {
        // Find the base period
        let base = self.threads.values()
            .find(|t| t.base_period)
            .ok_or(Error::NoBasePeriod)?
            .period_us;

        // Verify every thread period = N × base
        for thread in self.threads.values() {
            if thread.period_us % base != 0 {
                return Err(Error::PeriodNotMultiple {
                    thread: thread.name.clone(),
                    period: thread.period_us,
                    base,
                });
            }
            // Verify period ≥ 1ms (below this SCHED_FIFO gives no real advantage)
            if thread.period_us < 1000 {
                return Err(Error::PeriodTooShort {
                    thread: thread.name.clone(),
                    period: thread.period_us,
                });
            }
        }

        Ok(())
    }
}
```

### 2.3 RMS Utilization Analysis (optional)

```rust
/// Rate Monotonic utilization bound test
///
/// Liu & Layland bound: U ≤ n(2^(1/n) - 1)
/// where n = number of threads, U = Σ(Ci/Ti) = sum of per-thread utilization
fn rms_utilization_bound(num_threads: usize) -> f64 {
    let n = num_threads as f64;
    n * (2.0_f64.powf(1.0 / n) - 1.0)
}

fn analyze_schedulability(threads: &[HalThread]) -> Result<()> {
    let total_utilization: f64 = threads.iter()
        .map(|t| t.metrics.runtime_max_ns as f64 / (t.period_us as f64 * 1000.0))
        .sum();

    let bound = rms_utilization_bound(threads.len());

    if total_utilization > bound {
        log::warn!(
            "RMS utilization {:.2}% exceeds theoretical bound {:.2}% — ",
            "system may miss deadlines under worst-case phasing",
            total_utilization * 100.0,
            bound * 100.0,
        );
        // does not block activation — the bound is sufficient but not necessary
    }

    if total_utilization > 0.69 {
        // as n → ∞ the bound = ln(2) ≈ 0.693
        log::warn!("Utilization exceeds ln(2) threshold");
    }

    Ok(())
}
```

### 2.4 Full Constraint Checklist

| Constraint | Validation timing | Action on violation | Source |
|------|---------|---------|------|
| Thread period = N × base period | `activateComponent()` | reject activation | LinuxCNC |
| Base period exists and is unique | same as above | reject startup | LinuxCNC |
| Period ≥ 1ms | same as above | reject activation | ROS2 control practice |
| CPU affinity does not overlap the base thread | same as above | warning (allowed but high risk) | LinuxCNC |
| Priority decreasing (short period → high priority) | same as above | warning | RMS theorem |
| All functions complete within the base period | runtime | `Overrun` state + ALARM Signal | this design |
| RMS utilization ≤ 0.69 | `activateComponent()` | warning only | Liu & Layland |
| `mlockall` succeeds | RT thread creation | reject startup | LinuxCNC |

### 2.5 Configuration File Example

```yaml
# threads.yaml
scheduling:
  base_period_us: 1000       # base period 1ms
  rms_analysis: warn         # schedulability analysis mode: off | warn | strict

threads:
  - name: servo-thread
    period_us: 1000          # ✅ 1 × base
    priority: 50
    cpu_affinity: [2, 3]
    base_period: true

  - name: motion-thread
    period_us: 1000          # ✅ 1 × base
    priority: 55
    cpu_affinity: [2]

  - name: plc-scan-thread
    period_us: 10000         # ✅ 10 × base
    priority: 45
    cpu_affinity: [0, 1]

  - name: safety-thread
    period_us: 5000          # ✅ 5 × base
    priority: 60
    cpu_affinity: [4]

# ❌ the following will be rejected:
#
# bad-thread-1:
#   period_us: 7300          # ❌ not an integer multiple of 1000
#
# bad-thread-2:
#   period_us: 500           # ❌ < 1ms
```

---

## 3. Design Decisions

| Decision | Rationale |
|------|------|
| PreAllocPool — fixed capacity, never grows | prevents `Vec::push` in RT cycles from triggering realloc; modeled on the LinuxCNC shm segment |
| Free-slot stack (LIFO) | O(1) alloc/free, better cache locality than a free list |
| HashMap allocated only during the activate phase | lifecycle callbacks are not an RT hot path, so one-shot allocation is allowed |
| `mlockall` + `madvise(WILLNEED)` | page-fault protection validated by LinuxCNC |
| Integer-multiple period constraint | precondition for RMS schedulability analysis; twenty years of DL experience in LinuxCNC |
| Hard period ≥ 1ms limit | SCHED_FIFO jitter grows significantly below 1ms; Linux RT_PREEMPT practice |
| RMS utilization analysis warns only | the Liu & Layland bound is sufficient but not necessary; strict rejection would block deployment of valid systems |
| Priority decreasing (short period → high priority) | optimal Rate Monotonic strategy, the default choice for all hard RT systems |

| Minimum 64B padding between adjacent Signals (recommended) | two high-frequency Signals in the same SHM segment landing in one cache line (64B) means writing one invalidates the other's cache line → false sharing. Recommend 64B padding, with independent SHM segments for high-frequency Signals |