# OpenDIADS Scan Barrier and Real-Time Synchronization Design

> Provenance: reference-port from the donor corpus (see `PROVENANCE.md`); donor design, not an OpenDIADS ruling surface.


> Generated: 2026-07-09
> Design goal: industrial-grade I/O consistency — borrow the OpenPLC scan barrier, build it into the thread model, and do not expose it as a HAL protocol primitive

---

## 1. Problem: why a scan barrier is needed

### 1.1 LinuxCNC as a counter-example

LinuxCNC **has no scan barrier**. Signals can be read and written at any time; there is no concept of a "read in → freeze → compute → write out" phase.

```
servo-thread:  read signal "axis.0.pos" → compute → write signal "axis.0.cmd"
motion-thread: read signal "axis.0.cmd" → compute → write signal "axis.0.pos"
```

The two threads access the same signal interleaved, and the timing depends on luck. LinuxCNC relies on the single-writer convention and the atomicity of shared memory to avoid the problem — not a mechanism, but a convention.

### 1.2 Concurrent write scenario from a background thread

```
I/O thread (tokio):      Modbus TCP slave data arrives → write I/O image table
RT thread (SCHED_FIFO):  PLC logic is executing, reading the I/O image table
```

If the I/O image is modified by a background thread while the PLC logic executes, the result is indeterminate — it may read half-new, half-old data.

### 1.3 Cross-Component output atomicity

```
RT thread:
  Component A.write() → write Signal "axis.0.pos"
  Component B.write() → write Signal "axis.0.cmd"
```

If A's write has already been pushed to subscribers while B has not yet written, subscribers see the output of half a cycle. **Multiple OUT Signals must be published atomically at once when write_barrier ends.**

---

## 2. Design: two-layer barrier, built into the thread loop

### 2.1 The barrier is not exposed to Components

The `read()` / `update()` / `write()` methods of `HalComponent` are **pure computation functions**. Whoever develops a Component does not need to know that locks, barriers or caches exist:

```rust
trait HalComponent: Send + Sync {
    fn read(&mut self) -> Result<()> { Ok(()) }
    fn update(&mut self) -> Result<()>;
    fn write(&mut self) -> Result<()> { Ok(()) }
}
```

The barrier is internal control logic of `HalThread::run()`, transparent to Components:

```rust
impl HalThread {
    fn run(&mut self, hal: &HalCore) {
        loop {
            // ═══════════════════════════════════════
            // Phase 1: READ BARRIER
            // ═══════════════════════════════════════

            // 1a. freeze all subscribed Signals into the thread-local cache
            //     for the rest of the cycle, reads of the same Signal return this snapshot
            let signal_snapshot = hal.snapshot_in_signals(&self.subscribed_signals);

            // 1b. lock the I/O image table
            //     the background I/O thread waits for this lock to be released before writing
            let io_guard = image_table.lock_read();

            // 1c. execute components with phase=Read in funct_list order
            for func in self.functions.iter().filter(|f| f.phase == FunctionPhase::Read) {
                let comp = hal.get_component(&func.component)?;
                comp.read()?;  // the Component reads the snapshot, no need to be aware of locks
            }

            drop(io_guard);  // release the I/O lock — I/O access by non-phase=Read is allowed


            // ═══════════════════════════════════════
            // Phase 2: UPDATE (no barrier)
            // ═══════════════════════════════════════

            // Components read and write signal values through the HalCore API
            // the value written by Component A is visible to Component B (within the same cycle)
            for func in self.functions.iter().filter(|f| f.phase == FunctionPhase::Update) {
                let comp = hal.get_component(&func.component)?;
                comp.update()?;
            }


            // ═══════════════════════════════════════
            // Phase 3: WRITE BARRIER
            // ═══════════════════════════════════════

            // 3a. execute components with phase=Write in funct_list order
            for func in self.functions.iter().filter(|f| f.phase == FunctionPhase::Write) {
                let comp = hal.get_component(&func.component)?;
                comp.write()?;
            }

            // 3b. lock the I/O image table and write the changes
            let mut io_guard = image_table.lock_write();
            hal.flush_to_io_image()?;
            drop(io_guard);

            // 3c. atomically publish all OUT Signals (push once to all subscribers)
            hal.flush_out_signals()?;
            //     subscribers always see the output of a complete cycle, never a half


            // ═══════════════════════════════════════
            // Phase 4: SLEEP
            // ═══════════════════════════════════════
            sleep_until(next_period)?;
        }
    }
}
```

### 2.2 The two-layer barrier

| Barrier | Protection scope | Locked object | Duration |
|------|---------|---------|---------|
| **Signal snapshot** | all subscribed IN Signals | thread-local cache (copy-on-read) | the whole cycle |
| **I/O image lock** | shared I/O image table | `IoImageTable::lock_read()` / `lock_write()` | during Phase 1 + Phase 3 |

The Signal snapshot is **lightweight**: the value is copied into the local cache once, and subsequent `read()` calls read the cache directly. No continuous locking is needed.

The I/O image lock is **precisely scoped**: it is taken only in the `read()` phase and the `write()` phase; no lock is taken in the `update()` phase (the background I/O thread may write freely, and Components do not read from the I/O image).

### 2.3 Why synchronization primitives are not exposed as HAL protocol primitives

| If exposed as a HAL primitive | Consequence |
|-------------------|------|
| `Barrier::new(n).wait()` | HAL becomes a distributed scheduler, violating the Sans-I/O principle. If one Component dies, everything stalls |
| `Latch::count_down()` | distributed coordination, introduces network partition risk, Paxos/Raft-level complexity |
| `Semaphore` / `Mutex` exposed to Components | rate inversion (priority inversion), deadlock, and Component developers may not understand RT synchronization |

**Principle: synchronization is an internal detail of the thread implementation, not the responsibility of the HAL protocol.** The HAL protocol expresses only data flow (Signal / StreamChannel / RPC), not synchronization semantics.

---

## 3. The Component developer's view

A Component developer **never touches a lock** and does only three things:

1. **Declare phase affiliation** — attach Component methods to `phase: read` / `phase: update` / `phase: write` in `threads.yaml`

```yaml
# threads.yaml
threads:
  - name: plc-scan-thread
    period_us: 10000
    functions:
      - { component: plc-runtime,    phase: read }
      - { component: modbus-bridge,  phase: read }
      - { component: plc-runtime,    phase: update }
      - { component: plc-runtime,    phase: write }
      - { component: modbus-bridge,  phase: write }
```

2. **Read I/O in `read()`** — `HalCore` returns snapshot values automatically

3. **Write I/O in `write()`** — the written values take effect atomically at `flush_out_signals()`

---

## 4. Comparison with other systems

| | LinuxCNC | OpenPLC | ROS2 control | OpenDIADS |
|---|---|---|---|---|
| Signal consistency | no guarantee (signals readable/writable any time) | ✅ bufferLock | ❌ none (DDS topic independent) | ✅ Signal snapshot |
| I/O image consistency | ❌ no I/O image concept | ✅ bufferLock | ✅ read/write phase separation | ✅ IoImageTable lock |
| Multiple OUT Signal atomic publish | per-pin writes | per-I/O writes | per-controller write() | ✅ flush_out_signals() |
| Transparent to developers | no (must know the convention) | no (lock in main.cpp) | inherited from controller_manager | ✅ Components do not touch locks |

---

## 5. Design decisions

| Decision | Rationale |
|------|------|
| Signal snapshot — copy-on-read | lightweight, no continuous locking, equivalent to OpenPLC bufferLock but thread-friendly |
| I/O image lock held only in Phase 1 + 3 | during Phase 2 (update) the I/O thread can read/write freely, maximizing throughput |
| atomic push of multiple OUT Signals | `flush_out_signals()` pushes once, ensuring subscribers see the complete cycle output |
| do not expose Barrier/Latch/Semaphore as HAL primitives | the HAL protocol should not bear scheduling or synchronization responsibilities, otherwise it violates the Sans-I/O principle |
| Components do not touch locks | Component developers need not understand RT synchronization — they only declare phase affiliation |