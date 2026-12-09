# OpenDIADS HAL Architecture Comparison Analysis

> Generated: 2026-07-09
> Compared reference systems: LinuxCNC, ROS2/ros2_control, dora-rs, OpenPLC, CODESYS, TwinCAT
> Comparison dimensions: data types, Pin/Signal model, component lifecycle, serialization, transport layer, thread model, Sans-I/O, lock model, multi-language support, PLC architecture

---

## 1. Data Types and Pin/Signal Model

### Current State

OpenDIADS uses **FlatBuffers HALValue** (6 kinds: Bit/Float/S32/U32/S64/U64) + **Pin → Signal** one-way multi-reader model.

### Comparison

| Dimension | LinuxCNC | ROS2 | dora-rs | OpenPLC | **OpenDIADS** |
|------|----------|------|---------|---------|-------------|
| Type count | **8 kinds** (incl. HAL_PORT) | CDR auto-generated | Arrow columnar | IEC types (BOOL/BYTE/WORD/DWORD/LREAL) | **6 kinds** |
| Pin direction | IN/OUT/IO tri-state | Command (write) vs State (read) separated | Input/output ports | LOCATED VAR (%I/%Q/%M) | **IN/OUT/IO** |
| Signal semantics | **Shared memory**, single-writer multi-reader | DDS topic, multi-writer multi-reader | Arrow stream, multi-writer multi-reader | No signal concept (direct I/O mapping) | **Similar to LinuxCNC**, single-writer multi-reader |

**LinuxCNC signal source (`hal.h:296-300`)**:
> "only one HAL_OUT pin is permitted per signal"

### Judgment

✅ **Borrowing the "single-writer multi-reader" model from LinuxCNC** → reasonable. PLC's LOCATED variable model suits ladder diagrams rather than general automation. ROS2's multi-writer model (DDS) adds unnecessary complexity.

⚠️ **Missing HAL_PORT type?** LinuxCNC's `HAL_PORT` (port-parallel I/O) is useful for industrial control. But the FlatBuffers design can be extended later; it does not currently block the implementation.

---

## 2. Component Lifecycle

### Current State

OpenDIADS uses the **ROS2 lifecycle model**: `Unconfigured → Inactive → Active → Error → Finalized`, 6 callbacks.

### Comparison

| System | Lifecycle | Complexity |
|------|----------|--------|
| **LinuxCNC** | `init()` / `exit()` | **Minimal** (load-and-use) |
| **ROS2** | 6 states: Unconfigured → Inactive → Active → Finalized | **Standard** |
| **dora-rs** | register→subscribe→processing loop→complete + restart policy | **Medium** |
| **OpenPLC** | No explicit lifecycle, plugin `init()`/`start_loop()`/`stop_loop()` | **Simple** |
| **OpenDIADS** | Same as ROS2 | **Standard** |

**The source of LinuxCNC's simplicity**: at machine startup it loads the HAL configuration, and runs until shutdown. There is simply no need to "stop then restart midway".

### Judgment

⚠️ **ROS2 lifecycle may be too heavy.** Industrial control scenarios differ from robotics: you rarely need to "stop then reactivate" a driver at runtime. Suggestions:

- Keep `onConfigure/onActivate/onDeactivate` → useful for hot-plug
- **Consider cutting the `Error → Recover` path** → LinuxCNC's approach is: on error, `exit()` directly and let the Supervisor restart the whole Controller process. This is more reliable than component-level recovery, because the error state may pollute shared memory.
- **Refer to dora-rs's restart policy** (Never / OnFailure / Always) → more pragmatic than ROS2's Error recovery.

---

## 3. Serialization Format

### Current State

OpenDIADS chooses **FlatBuffers**.

### Comparison

| System | Serialization | Zero-parse cost | Schema evolution | Zero-copy | Ecosystem |
|------|--------|-----------|------------|--------|------|
| **LinuxCNC** | **No serialization** (shared-memory bare pointers) | N/A | None | ✅ | — |
| **ROS2** | CDR (IDL-generated) | ❌ needs deserialization | Fragile | Limited (in-process) | Huge |
| **dora-rs** | **Apache Arrow** (columnar) | ✅ zero deserialization | Weak | ✅ Zenoh SHM | Growing |
| **OpenPLC** | None (direct `IEC_BOOL*` pointer) | N/A | None | N/A | — |
| **OpenDIADS** | **FlatBuffers** | ✅ zero-parse | ✅ strong | Phase 4 uses Zenoh SHM | Small |

### Judgment

✅ **FlatBuffers is the correct choice.** Reasons:
- **vs Arrow**: Arrow is better for data-stream/ML scenarios (columnar aggregation); FlatBuffers is better for control messages (small structured data packets). OpenDIADS's control signals (Pin updates) are small messages, not large array streams.
- **vs CDR**: FlatBuffers has schema evolution capability; CDR does not (changing `.msg` files requires regenerating all code).
- **vs zero-serialization (LinuxCNC approach)**: LinuxCNC does not need serialization because all components **share memory in the same address space**. OpenDIADS has cross-process/cross-host needs, so serialization is unavoidable.

⚠️ **The biggest bottleneck is why Phase 1 (In-Process) does not also use bare pointers?** LinuxCNC's high performance comes precisely from "zero-copy shared memory". OpenDIADS's Typed API has already achieved in-process zero-serialization, but the documentation should more explicitly state: "In-Process mode does not go through FlatBuffers; it reads and writes Rust memory directly."

---

## 4. Real-Time Thread Model

### Current State

OpenDIADS: **I/O thread (tokio CPU0-1) + RT thread (sync SCHED_FIFO CPU2-3)**, ThreadConfig includes period_us + priority + cpu_affinity.

### Comparison

| System | Thread model | RT guarantee |
|------|----------|---------|
| **LinuxCNC** | RTAPI function list, hardware timer triggered, thread period must be integer multiples | **Hard real-time** (PREEMPT_RT/RTAI/Xenomai) |
| **ROS2** | nanosleep while loop + PREEMPT_RT kernel | **Soft real-time** (measured <100μs jitter) |
| **dora-rs** | tokio async + mlockall + SCHED_FIFO | **Soft real-time** (10-17x ROS2, but not hard real-time) |
| **OpenPLC** | GCD scheduler + SCHED_FIFO 99 + mlockall | **Soft real-time** |
| **TwinCAT** | **Kernel-mode timer**, preempts Windows scheduler | **Hard real-time** (μs level) |
| **OpenDIADS** | Separated I/O + RT thread, CPU isolation | **Soft real-time** (target sub-millisecond) |

**LinuxCNC's "thread period must be integer multiples" constraint (`hal.h:747-763`)**:
> "threads must be created in order from fastest to slowest, and all periods must be integer multiples of the fastest"

### Judgment

✅ **Separating I/O and RT threads is correct.** dora-rs does this too (tokio async handles events + `--rt`-flagged RT thread).

⚠️ **Missing LinuxCNC's "thread function list" concept.** LinuxCNC's HAL thread is essentially an **execution order table** (function list); components register functions to the thread, and the thread calls them in order. This model is more deterministic than "independent threads + channel communication" — there is no context-switch overhead. Suggestion to add in the docs: the RT thread internally is also a **function scheduling table** (like LinuxCNC), not an independent task.

⚠️ **Thread period constraint?** LinuxCNC forces all periods to be integer multiples. OpenDIADS does not raise this constraint. Within a single-process Controller this is easy to guarantee; across multi-process Controllers it needs consideration. Suggest annotating this limitation in the documentation.

---

## 5. Transport Layer

### Current State

OpenDIADS 4-stage: In-Process <1μs → UDS+FlatBuffers ~10μs → Zenoh TCP ~100μs → Zenoh SHM ~1μs.

### Comparison

| System | Same-host IPC | Cross-host | Zero-copy |
|------|----------|------|--------|
| **LinuxCNC** | **Shared memory** (all components in the same process space) | ❌ not supported | ✅ |
| **ROS2** | DDS (in-process optimized, same-node only) | ✅ DDS | ❌ |
| **dora-rs** | Zenoh SHM (≥4KB) + TCP (<4KB) | ✅ Zenoh | ✅ |
| **OpenPLC** | **Bare pointers** (image table shared memory) | ❌ not supported | ✅ |
| **OpenDIADS** | UDS+FlatBuffers | ✅ Zenoh TCP | Phase 4 |

### Judgment

✅ **The 4-stage evolution path is clear and reasonable.** Learning dora-rs's Zenoh SHM is correct — dora-rs has already validated the 10-17x latency advantage in production environments.

⚠️ **LinuxCNC's insight: single-host scenarios do not need serialization.** LinuxCNC proves that "all components sharing memory in the same address space" is the fastest. OpenDIADS's `HalCore` (Sans-I/O) design correctly captures this: Typed API in-process calls do not need FlatBuffers.

⚠️ **dora-rs's 4KB zero-copy threshold is worth referencing.** dora-rs uses TCP for messages under 4KB, and only switches to SHM for larger ones. OpenDIADS can do similarly: control signals (tens of bytes) go via UDS, video/point-cloud (several MB+) goes via SHM.

---

## 6. Sans-I/O Design

### Current State

OpenDIADS's `HalCore` explicitly adopts **Sans-I/O** (no I/O core; I/O is handled by the external Transport layer).

### Comparison

| System | Sans-I/O? | Evidence |
|------|-----------|------|
| **dora-rs** | ✅ operator trait is a pure synchronous `on_input` callback | `architecture.md` |
| **LinuxCNC** | ✅ HAL core has no socket, I/O is handled by `halcmd` / `halrmt` | `hal_lib.c` |
| **OpenDIADS** | ✅ explicitly declares Sans-I/O | `architecture.md:498-515` |

### Judgment

✅ **Completely correct.** Sans-I/O is a pattern jointly validated by dora-rs and LinuxCNC. Testability + RT safety + transport-agnostic.

---

## 7. Lock Model

### Current State

OpenDIADS: `LockLevel` enum (None/Load/Config/Params/Run/All), referencing LinuxCNC.

### Comparison

**LinuxCNC has no formalized lock levels.** Searching LinuxCNC source finds no LockLevel concept. Its "lock" is implicit: `hal_malloc()` has no free (the whole HAL is destroyed only when the last component exits), `hal_exit()` atomically removes all pin/parameter/function.

### Judgment

⚠️ **LockLevel is OpenDIADS's innovation, but its necessity needs verification.** LinuxCNC does not need formalized lock levels because:
- Configuration is completed at startup via `halcmd` scripts (one-time)
- At runtime only the RT thread reads/writes pins, with no concurrent modification
- No component is "stopped in an intermediate state"

OpenDIADS introduces LockLevel because it **supports runtime dynamic reconfiguration** (hot loading). If this requirement really exists, LockLevel is justified. But if Phase 1-2 does not implement hot reconfiguration, it can be simplified to LinuxCNC's style: stop Controller → reconfigure → restart.

**Suggestions:**
- Phase 1-2: cut LockLevel, use LinuxCNC's "configure at init, immutable at runtime"
- Phase 3+: introduce LockLevel again when hot reconfiguration is needed

---

## 8. Multi-Language Support

### Comparison

| System | Language | Cross-language mechanism |
|------|------|-----------|
| **LinuxCNC** | C (core) + Python (user-space components) | Shared-memory pointers (same host) |
| **dora-rs** | Rust + Python(PyO3) + C/C++(FFI) | **Apache Arrow** (zero-copy cross-language) |
| **OpenPLC** | C++ (core) + Python (plugins) | Image table bare pointers |
| **OpenDIADS** | Rust (core) + Node.js(napi-rs) + Python(PyO3) + C/C++(FFI) | **FlatBuffers** (zero-parse) + Thin Client |

### Judgment

✅ **Thin Client design is correct.** dora-rs's success has validated the feasibility of the "Rust core + multi-language binding" pattern.

⚠️ **dora-rs's Arrow cross-language zero-copy is worth studying.** Arrow's biggest advantage: Python/PyO3 and Rust can share the same block of memory data without copying. OpenDIADS's FlatBuffers is great for Node.js (napi-rs) and good for Python. Key difference: Arrow is better for bulk data streams; FlatBuffers is better for discrete messages.

---

## 9. PLC Architecture vs OpenDIADS HAL

### OpenPLC I/O Mapping Model

```
Ladder/ST → IECVar(.so) ←LOCATED→ image table ←mutex→ Plugin driver ←bus→ hardware
```

Advantages: declarative; the PLC program only sees variables; the underlying Modbus/EtherCAT stack is transparently handled by the driver.

Disadvantages: **inflexible** — it cannot directly control protocol-stack behavior, and cannot implement custom HAL topologies.

### Judgment

✅ **OpenDIADS should not use the PLC I/O mapping model.** Reasons:
- OpenDIADS is not pure PLC — it covers robotics, measurement and control, and host computers
- PLC's "LOCATED variable" model is a shackle for general automation
- OpenDIADS's Typed HAL API + FlatBuffers is more flexible

✅ **But borrow PLC's "driver registry" concept**: OpenDIADS's DriverRegistry (7 kinds of drivers) corresponds to OpenPLC's Plugin system and TwinCAT's IO Device registry. This direction is correct.

---

## 10. Comprehensive Assessment

### ✅ Correct Designs

| Design | Borrowed from | Why correct |
|------|----------|---------|
| **Single-writer multi-reader Signal model** | LinuxCNC | Avoids the complexity of ROS2 DDS multi-writer |
| **FlatBuffers serialization** | Self-developed | Zero-parse + Schema evolution > CDR; more suited to control messages > Arrow |
| **Sans-I/O core** | dora-rs + LinuxCNC | Testable + RT safe + transport-agnostic |
| **4-stage evolution** | dora-rs (Zenoh SHM) | Proven low-latency path |
| **Multi-language Thin Client** | dora-rs (PyO3 + FFI) | Proven production pattern |
| **I/O + RT thread separation** | dora-rs + ROS2 | The RT thread must be synchronous |

### ⚠️ Designs Needing Revision

| Problem | Suggestion | Reference |
|------|------|------|
| **ROS2 lifecycle too heavy** (6 states + Error recovery) | Phase 1-2 simplifies to `init → active → exit`; cut Error→Recover, let Supervisor restart | LinuxCNC `init/exit` |
| **LockLevel introduced too early** | Phase 1-2 use "configure at startup, immutable" mode; add LockLevel in Phase 3+ | LinuxCNC implicit lock |
| **Missing RT thread function list** | Explicitly declare that the RT thread internally is a function scheduling table (not an async task); components register `update()` to the thread | LinuxCNC function list |
| **Thread period constraint not declared** | Add constraint: all thread periods must be integer multiples of the base thread period | LinuxCNC `hal_create_thread` |
| **4KB SHM threshold** | Reference dora-rs: use UDS/TCP below the threshold, switch to SHM above it | dora-rs `ZERO_COPY_THRESHOLD` |
| **Missing supervisor control-plane access rights** | Reference dora-rs Daemon model: the Supervisor should have read-only access to HAL snapshots | dora-rs Daemon + Coordinator |

### 🔴 Blanks Needing Filling

| Blank | Why important | Reference |
|------|-----------|------|
| **PLC integration path unclear** | OpenDIADS claims to cover soft PLC but has no IEC 61131-3 runtime plan | OpenPLC `strucpp` / CODESYS |
| **EtherCAT driver planning missing** | The standard bus for hard real-time control | TwinCAT ESC / OpenPLC ethercat proc |
| **Deterministic memory allocation has no scheme** | The RT thread must not `malloc`; the docs do not mention preallocation strategy | LinuxCNC `hal_malloc()` (one-time allocation, never freed) |

---

## Summary

OpenDIADS's HAL design direction is correct — taking the essence from LinuxCNC (single-writer multi-reader Signal), dora-rs (Sans-I/O + Zenoh SHM), and ROS2 (lifecycle). The main problem is **phased over-design**: ROS2's complex lifecycle and formalized LockLevel are not needed in Phase 1-2; it is suggested to first simplify to LinuxCNC's "startup configuration + run + exit" model, and extend later.

Needing supplementation: RT memory preallocation strategy, EtherCAT planning, PLC runtime integration path.