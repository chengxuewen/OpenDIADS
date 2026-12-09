> Split from docs/hal-detailed-design.md (2026-07-15)

## 10. Multi-Language Strategy

> Design goal: define the HAL's multi-language support layered strategy, RT thread pure Rust, cross-language via FlatBuffers

---

## Design Principles

The language needs of industrial automation systems are layered, and a single scheme cannot satisfy all scenarios:

1. **RT data surface**: microsecond-level determinism, only one language allowed — Rust
2. **I/O communication**: needs cross-process, zero-copy serialization — FlatBuffers
3. **Control surface / HMI**: multi-language convenience first — FlatBuffers + any language

**Core idea: Rust is the first citizen. FlatBuffers is the cross-language bridge. Do not introduce scripting languages into the RT thread.**

---

## 1. Three-Layer Language Strategy

```
┌──────────────────────────────────────────────────────────┐
│             HAL Multi-Language Architecture              │
│                                                          │
│  ┌─────────────────────────────────────────────────────┐ │
│  │              FlatBuffers Schema (.fbs)              │ │
│  │    hal_value.fbs, signal.fbs, component.fbs, ...    │ │
│  └──────────┬──────────────────────────────────────────┘ │
│             │   flatc --{lang}                           │
│             ▼                                            │
│  ┌─────────────────────────────────────────────────────┐ │
│  │ Generated code: Rust | C++ | Python | Node.js | ... │ │
│  └─────────────────────────────────────────────────────┘ │
│                                                          │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐    │
│  │ L1: RT Data  │  │ L2: I/O Comm │  │ L3: Ctrl Sfc │    │
│  │              │  │              │  │              │    │
│  │  Rust Typed  │  │ FlatBuffers  │  │ FlatBuffers  │    │
│  │ API (InProc) │  │   over UDS   │  │  over Zenoh  │    │
│  │    < 1μs     │  │    ~10μs     │  │    ~100μs    │    │
│  │              │  │              │  │              │    │
│  │  Rust only   │  │  Rust + C++  │  │   Any lang   │    │
│  └──────────────┘  └──────────────┘  └──────────────┘    │
└──────────────────────────────────────────────────────────┘
```

| Layer | Purpose | Language | Communication | Latency | Phase |
|----|------|------|---------|------|-------|
| **L1** | RT data surface | Rust | Typed API (InProcess, no serialization) | < 1μs | Phase 1 |
| **L2** | I/O communication | Rust, C++ | FlatBuffers over UDS | ~10μs | Phase 2 |
| **L3** | Control surface / HMI | Python, Node.js, Go, ... | FlatBuffers over Zenoh | ~100μs | Phase 3+ |

---

## 2. L1: RT Data Surface — Rust Exclusive

### Why Only Rust

| Requirement | Rust | C++ | Python | Go |
|------|------|-----|--------|-----|
| No GC pause | ✅ | ✅ | ❌ GC + GIL | ✅ concurrent GC |
| Compile-time memory safety | ✅ borrow checker | ❌ manual management | — | — |
| SCHED_FIFO determinism | ✅ | ✅ (needs mlockall + arena alloc) | ❌ | ❌ GC non-deterministic |
| Zero-overhead cross-function call | ✅ InProcess Typed API | ✅ FFI (1–5μs overhead) | ❌ 50–500μs | ❌ cgo overhead |
| Type safety across threads | ✅ Send + Sync trait | ❌ manual guarantee | — | ❌ runtime check |

**Rust is the only language that can achieve hard real-time without "trusting the developer".** C++ theoretically can (LinuxCNC proves it), but requires team-level memory safety discipline + arena allocator + mlockall + strict code review; the effort and missed-detection rate are far higher than Rust.

### C++ FFI Bridge (L2 Only, Not L1)

```rust
// controller/hal-ffi/src/lib.rs — C FFI boundary
#[no_mangle]
pub extern "C" fn hal_signal_read_pin(
    handle: *const HalSignalHandle,
    pin_name: *const c_char,
    value_out: *mut f64,
) -> i32 {
    // FFI boundary: C call enters Rust HAL Core
    // Latency: 1–5μs (crossing FFI boundary + string conversion)
    let signal = unsafe { &*handle };
    let name = unsafe { CStr::from_ptr(pin_name) };
    match signal.read_pin(name.to_str().unwrap()) {
        Ok(v) => { unsafe { *value_out = v }; 0 }
        Err(_) => -1,
    }
}
```

**C++ via FFI is recommended only for L2 I/O communication (non-RT thread)** — if existing C++ driver libraries (such as the EtherCAT master) need to interface directly with the HAL.

---

## 3. L2: I/O Communication — FlatBuffers over UDS

### Why FlatBuffers

| | FlatBuffers | Protobuf | Cap'n Proto | Bare struct |
|---|---|---|---|---|
| Zero-copy read | ✅ | ❌ (needs deserialize) | ✅ | ✅ |
| No heap allocation (read) | ✅ | ❌ | ✅ | ✅ |
| Cross-language code quality | ✅ excellent | ✅ excellent | ⚠️ uneven | ❌ manual |
| Generated code size | 4KB | 61KB | Medium | 0KB (no generator) |
| Languages supported | 15 (official) | 11+ | 8+ | — |
| Official benchmark | decode 3,700× faster than Protobuf | — | — | — |

**Source**: flatbuffers.dev official benchmark (1M operations)

### Phase 2 UDS Communication

```yaml
# I/O communication between Controller and Supervisor
transport: UDS + FlatBuffers
latency: ~10μs (6–30μs, PREEMPT_RT)
languages: Rust, C++
data: Signal values, StreamChannel frames, RPC requests
```

### Code Generation Example

```bash
# Generate multi-language bindings from .fbs
flatc --rust   -o src/generated/ hal_value.fbs signal.fbs
flatc --cpp    -o include/generated/ hal_value.fbs signal.fbs
flatc --python -o py_bindings/ hal_value.fbs signal.fbs
```

---

## 4. L3: Control Surface / HMI — FlatBuffers over Zenoh + Any Language

### Supported Languages

| Language | FlatBuffers code quality | Recommended for |
|------|---------------------|---------|
| **Rust** | Excellent | L1 RT data surface |
| **C++** | Excellent | L2 I/O driver |
| **C** | Good | Embedded HAL |
| **Python** | Good | Test scripts, data collection, configuration tools |
| **Node.js / TS** | Good | Studio IDE, HMI Panel, Web monitoring |
| **Go** | Good | Gateway, Remote proxy |
| **Java / Kotlin** | Good | Enterprise integration |
| **C#** | Good | Windows HMI (industrial tradition) |

**Full list of 15 officially supported languages**: C++, C, C#, Go, Java, JavaScript/TypeScript, Python, Rust, Dart, Kotlin, Swift, PHP, Lua, Lobster, Nim

### Language Latency Budget Table

| Language + binding | Typical latency | Applicable scenarios | Non-applicable scenarios |
|----------------|---------|-----------------|-----------|
| **Rust Typed API** | < 1μs | Hard real-time control | — |
| **C++ FFI** | 1–5μs | I/O driver (existing C++ code) | RT thread core logic |
| **Node.js (napi-rs)** | 10–50μs | Studio backend, configuration management | RT data surface |
| **Python (PyO3+numpy)** | 50–500μs | Testing, data collection, HMI scripts | RT data surface, high-throughput stream |
| **Python (FlatBuffers)** | 100–1000μs | Cross-host configuration, monitoring panel | RT data surface |
| **Go (FlatBuffers)** | 10–100μs | Gateway, Remote proxy | RT data surface |

---

## 5. Scheme Evaluation: Rejection Items

| Scheme | Rejection reason | Source |
|------|---------|------|
| **WASM/WASI Component Model** | JIT non-deterministic (cannot SCHED_FIFO), canonical ABI goes through copy (non-zero-copy), zero industrial RT cases, WASI Preview 2 only stable in 2024 Q4 | WASI.dev |
| **gRPC (Protobuf)** | HTTP/2 + TLS overhead, 50–200μs RTT, unsuitable for microsecond-level control. Python decoding is 3,700× slower | gRPC performance docs + flatbuffers.dev benchmark |
| **Pure IPC + IDL (ROS2 mode)** | Rust loses its InProcess < 1μs advantage — all languages flattened to IPC ~10μs. codegen chain (rosidl 6 backends) maintenance burden is heavy | ros2/rosidl repo source |
| **Cap'n Proto** | Cross-language zero-copy not achievable (must be same language, same process). C/Python plugins are partial implementations (serialization only, no RPC) | capnproto.org/otherlang.html |
| **Embedded scripting (Lua/Rhai/Python)** | Can only use a specific scripting language, not "multi-language". Python GIL blocks RT. Complex algorithms not suited for scripting | LinuxCNC classicladder source |
| **Apache Thrift** | Binary protocol does not provide RT advantage. Protobuf lightweighting is better (LITE runtime) | Thrift vs Protobuf ecosystem comparison |

---

## 6. Phased Language Support

| Phase | New language | Approach | Scenario |
|-------|---------|------|------|
| **Phase 1** | Rust | Typed API (InProcess) | RT thread |
| **Phase 2** | Rust, C++ | FlatBuffers over UDS | I/O driver communication |
| **Phase 3** | Python | PyO3 (L3 control surface) | Testing, configuration tools |
| **Phase 3** | Node.js, TypeScript | napi-rs (L3) | Studio IDE |
| **Phase 4** | Go | FlatBuffers over Zenoh | Gateway proxy |
| **Phase 5** | C# (community contribution) | FlatBuffers | Windows HMI |

---

## 7. Design Decision Record

| Decision | Reason |
|------|------|
| Rust is the only language for the RT data surface | The only language that can achieve hard real-time without "trusting the developer". C++ could go via FFI but used outside the RT thread |
| FlatBuffers is the cross-language bridge | Zero-copy, zero heap, 15 languages, 3,700× faster than Protobuf. Schema is documentation is contract |
| Do not introduce scripting languages into the RT thread | Python GIL + VM overhead = 50–500μs, breaks microsecond-level determinism. LinuxCNC likewise keeps Python in a non-RT task |
| C++ FFI is only for the I/O driver layer | Provides an integration path for existing C++ driver libraries (EtherCAT master etc.), but not recommended for RT core logic |
| Do not introduce gRPC/Thrift | Microsecond-level control cannot withstand HTTP/2 + TLS overhead. The non-RT layer already has JSON-RPC covering the control surface |
| Do not introduce the WASM Component Model | JIT non-determinism + zero industrial RT cases. Tracked as long-term (Phase 4+), not the current direction |
| Open languages phase by phase | First Rust (L1), then C++ (L2 driver), then Python/Node (L3 configuration), finally Go/Java (L3 enterprise integration) |

---