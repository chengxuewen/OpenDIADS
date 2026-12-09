> Split from docs/hal-detailed-design.md (2026-07-15)

## 11. Porting Integration Strategy

Each ported system function picks the most suitable primitive according to its communication
characteristics. Below describes "how a ported function integrates with OpenDIADS HAL" -- not
bridging an external protocol.

### 11.1 Porting LinuxCNC Functionality

LinuxCNC's HAL and OpenDIADS HAL are highly isomorphic (both are single-writer multi-reader Signal
plus thread-function scheduling).

```
LinuxCNC motion planner (ported as an OpenDIADS Component)
  │
  │  pin: axis.0.position  (F64, OUT)  →  OpenDIADS Signal "motion.axis.0.pos"
  │  pin: axis.0.enable    (Bool, IN)  →  OpenDIADS Signal "motion.axis.0.enable"
  │  pin: axis.0.velocity  (F64, OUT)  →  OpenDIADS Signal "motion.axis.0.vel"
  │
  │  function: servo-thread.update()   →  OpenDIADS RT thread schedule table
  │    ┌─ read IN pins
  │    ├─ compute
  │    └─ write OUT pins
  │
  │  halcmd commands (load/unload/link/...)
  │    →  OpenDIADS RPC: loadComponent / linkPin / addThread
```

- Signal 1:1 mapping (LinuxCNC pin → OpenDIADS Signal)
- LinuxCNC function list → OpenDIADS RT thread `update()` schedule table
- LinuxCNC halcmd → OpenDIADS RPC

| LinuxCNC halcmd | OpenDIADS HAL | Notes |
|---|---|---|
| `halcmd loadrt comp` | RPC `loadComponent(name, type, config)` | Load a realtime component |
| `halcmd addf comp.func thread` | RPC `addFunction(component, func, thread)` | Add function to the RT thread |
| `halcmd delf comp.func thread` | RPC `removeFunction(component, func, thread)` | Remove function from the thread |
| `halcmd net sig pin1 pin2` | RPC `newSignal(name)` + `linkPin(pin, sig)` (x2) | Create signal and link Pins |
| `halcmd setp pin value` | RPC `configureComponent(name, {pin: value})` | Set a Pin value |
| `halcmd show thread` | RPC `getSnapshot` → `threads[].metrics` | Inspect RT thread state |
| `halcmd show signal` | RPC `getSnapshot` → `signals[]` | Inspect all signals |
| `halcmd start` / `halcmd stop` | RPC `activateComponent` / `deactivateComponent` | Start/stop a component |
| `halcmd loadusr prog` | Supervisor subprocess launch | Userspace helper program |
| `halcmd unloadrt comp` | RPC `unloadComponent(name)` | Unload a component |

### 11.2 Porting OpenPLC Functionality

OpenPLC runs in units of a scan cycle, which does not suit per-pin mapping.

```
OpenPLC IEC runtime (ported as an OpenDIADS Component)
  │
  │  Task Main: period 10ms
  │
  │  before scan:
  │    Signal<Array<S32>> "plc.rack0.input_image"   ← batch read from I/O driver
  │                                    (1024 S32 = 4KB, one Signal update)
  │
  │  execution:
  │    IEC program reads/writes %IW0..%IW1023, %QW0..%QW1023
  │    (internally direct memory access to image table, does not cross HAL)
  │
  │  after scan:
  │    Signal<Array<S32>> "plc.rack0.output_image"  → write to I/O driver
  │
  │  single-point I/O monitoring (optional):
  │    Signal<Bool> "plc.rack0.slot3.di5"           ← single digital input
  │    (extracted from image table, for HMI/SCADA use)
```

- Whole-table I/O per scan cycle: `Array<S32>` batch transfer (2 messages/cycle, not 8192)
- Single-point monitoring (for HMI): extracted from the image table into standalone Signals (on demand, not default)
- Inside the IEC program: direct memory access to the image table, not crossing HAL (maximum performance)

### 11.3 Porting ROS2 Functionality

ROS2 has three communication modes, each mapped to one of OpenDIADS's three primitives:

```
ROS2 ported node
  │
  ├── topic /scan (sensor_msgs/LaserScan, 40Hz, ~4KB/frame)
  │     →  StreamChannel<Array<F32>> "lidar.scan.ranges"
  │        rationale: high frequency, medium-large data, multiple consumers likely
  │
  ├── topic /cmd_vel (geometry_msgs/Twist, 20Hz, 48 bytes)
  │     →  Signal "robot.cmd_vel"  (struct of 6 F64)
  │        rationale: low frequency, small message, single producer, latest value only
  │
  ├── topic /joint_states (sensor_msgs/JointState, 100Hz)
  │     →  StreamChannel<Array<F64>> "robot.joint_states"
  │        rationale: high frequency, batched array, full time series needed
  │
  └── service /get_map (nav_msgs/GetMap, once per ~10s, MB-scale response)
        →  RPC "get_map" → Blob (map data)
           rationale: request/reply semantics, low frequency, large payload
```

- Control topics (low speed, value updates): **Signal**
- Perception topics (high frequency, batched, large messages): **StreamChannel**
- Service: **RPC**

### 11.4 Porting dora-rs Functionality

The dora-rs dataflow model maps directly:

```
dora-style operator (ported as an OpenDIADS Component)
  │
  ├── input stream: camera/image (Arrow IPC buffer, ~2MB/frame, 30Hz)
  │     →  StreamChannel<Blob> "camera.image"
  │        rationale: large payload, zero-copy, buffering needed
  │
  ├── output stream: detection/bboxes (Array<F32>, ~1KB/frame)
  │     →  StreamChannel<Array<F32>> "detection.bboxes"
  │        rationale: batched output, downstream may have multiple consumers
  │
  └── config: runtime parameters (threshold, model_path)
        →  Signal<F32> "detector.confidence_threshold"
        →  Signal<Blob> "detector.model_path" (read-only, set at startup)
```

- Arrow buffer → `Blob` (zero-copy pass-through, HAL does not parse the Arrow format)
- Structured output → `Array<F32>`
- Runtime parameters → `Signal` (single value, latest-wins, change notification supported)

### 11.5 Multi-Language Latency Budget

| Language | API binding | Signal (latency) | StreamChannel (latency) | Use case |
|------|---------|:---:|:---:|------|
| **Rust** | Native typed API | < 1μs | 0 overhead | RT control (Controller, Driver) |
| **C/C++** | FFI | 1–5μs | +5μs | RT control / legacy code porting |
| **Node.js** | napi-rs | 10–50μs | +50μs | Configuration plane (Supervisor), HMI (Panel) |
| **Python** | PyO3 + numpy memoryview | 50–500μs | +100μs | SCADA monitoring, offline analysis, data science |

**Note**: Python latency comes from the GIL plus PyO3 call overhead. For high-throughput
StreamChannel scenarios (> 100 MB/s), a Rust/C++ consumer is recommended; use Python only for
low-frequency monitoring. The numpy memoryview zero-copy path avoids per-element Python object
allocation.

---