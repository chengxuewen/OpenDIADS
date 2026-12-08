# dora-rs (Dataflow-Oriented Robotic Architecture)

> This document is an OpenDIADS project reference document. It systematically reviews dora-rs's technical architecture, dataflow model, communication mechanisms and design philosophy, providing a reference comparison for OpenDIADS's HAL and Runtime design.
>
> Last updated: 2026-07-13

---

## 1. Product profile

### 1.1 Basic information

| Dimension | Description |
|------|------|
| **Full name** | DORA — Dataflow-Oriented Robotic Architecture |
| **Project name** | dora-rs (distinguished from the original Python version dora; denotes the Rust rewrite) |
| **Founder** | Haixuan Xavier Tao, Chinese-French, former BCG/BNP Paribas consultant, open-source contributor in the Rust and ML fields |
| **Organization** | dora-rs (GitHub organization), maintained by the community |
| **First release** | 2022-02-17 (GitHub repository created) |
| **Open-source license** | Apache 2.0 |
| **Programming language** | 100% Rust core (Rust edition 2024), supports Python/C/C++ operators |
| **GitHub Stars** | 3,841 (as of 2026-07) |
| **GitHub Forks** | 414 |
| **Open Issues** | 122 |
| **Main contributors** | phil-opp (2,195 commits), haixuanTao (1,896 commits), heyong4725 (214 commits) |
| **Code scale** | about 772 source files, repository size ~25MB |
| **Community** | Discord server, GitHub Discussions |
| **Website** | https://dora-rs.ai |

### 1.2 Product positioning and core value proposition

dora-rs is a **dataflow-oriented robotics middleware framework**, positioned as a high-performance alternative to ROS2.

**Core value proposition:**

- **Extreme performance**: through Apache Arrow zero-copy shared memory, achieving latency 10-17× faster than ROS2 Python
- **Simplified development**: declarative YAML dataflow definition, single CLI tool for full lifecycle management
- **Multi-language fusion**: Rust/Python/C/C++ operators can be freely mixed in the same dataflow
- **Production-ready**: built-in fault tolerance, distributed deployment, real-time support, record/replay, dynamic topology and other industrial-grade features
- **Agentic Engineering (AI-driven engineering)**: the project itself has a large amount of its coding, review and refactoring work done by AI Agents, with human maintainers setting direction and gatekeeping

**Official slogan:** "Agentic Dataflow-Oriented Robotic Architecture — a 100% Rust framework for building real-time robotics and AI applications."

### 1.3 Target user groups

| User type | Typical scenario | Depth of use |
|----------|---------|----------|
| Robotics startup companies | AMR/AGV product prototypes, AI inference pipelines | High (core runtime) |
| AI research labs | multimodal perception fusion, large-model inference | Medium-high (Python API mainly) |
| ROS2 migration users | migrating from ROS2 to a high-performance Rust environment | Medium (gradual migration via ROS2 Bridge) |
| Embedded/edge computing | NVIDIA Jetson, ARM edge devices | Medium (supports ARM64/ARM32) |
| Industrial automation | real-time control, high-throughput data acquisition | Low (incomplete ecosystem, lacks PLC/DCS integration) |
| Academic research | middleware performance comparison, zero-copy communication research | Medium (arXiv paper published in 2025) |

### 1.4 Key development milestones

| Year | Milestone |
|------|--------|
| 2022-02 | GitHub repository created, first commit |
| 2022-2023 | Python version dora prototype period, validating feasibility of the dataflow model |
| 2023-2024 | Rust rewrite (dora-rs) core development, introducing Apache Arrow and Zenoh |
| 2025-xx | arXiv paper "DORA: Dataflow Oriented Robotic Architecture" published, systematically comparing ROS1/ROS2/CyberRT, proving up to 31.4× reduction in data transfer latency |
| 2025-2026 | dora 1.0 milestone: adding Service/Action/Streaming communication modes, fault tolerance, distributed cluster, soft real-time, dynamic topology, record/replay, Node Hub package manager |
| 2026-07 | continuously active development, 3,841 Stars, active community daily |

### 1.5 Open-source ecosystem governance

- **Maintenance mode**: AI Agent-driven engineered development ("Agentic Engineering"), where AI Agents handle code generation, review, refactoring and testing, and human maintainers set direction
- **QA system**: three-tier QA (`qa-fast` ~15s / `qa-full` ~5-10min / `qa-deep` ~15min), including `cargo-audit`, `cargo-deny`, `cargo-llvm-cov` (diff-coverage 70% gate), `cargo-mutants` (mutation testing), `proptest` (property testing), `miri` (UB detection), `cargo-semver-checks`
- **CI/CD**: two levels, PR-gated (every PR must be tested) and Nightly-gated (daily scheduled)
- **Release channels**: crates.io (`dora-cli`), PyPI (`dora-rs`), platform install scripts (macOS/Linux/Windows)

---

## 2. Technical characteristics

### 2.1 Core architecture

dora-rs adopts a **four-layer architecture**, managing the dataflow lifecycle through a Coordinator (coordinator) + Daemon (daemon process) + Node (node) three-tier runtime + Zenoh data plane partition model.

```
┌──────────────────────────────────────────────────────────────────┐
│                             dora CLI                             │
│            (build, run, stop, monitor, debug, deploy)            │
└────────────────────────────┬─────────────────────────────────────┘
                             │ WebSocket (port 6013)
                             ▼
┌──────────────────────────────────────────────────────────────────┐
│                           Coordinator                            │
│  - dataflow lifecycle mgmt (cross-host orchestration)            │
│  - persistent state storage (redb backend, default)              │
│  - Daemon auto-reconnect (exponential backoff)                   │
│  - OpenTelemetry tracing + metrics                               │
└────────────────────────────┬─────────────────────────────────────┘
                             │ WebSocket
      ┌──────────────────────┼──────────────────────┐
      ▼                      ▼                      ▼
┌────────────────────┐ ┌────────────────────┐ ┌────────────────────┐
│   Daemon (host A)  │ │   Daemon (host B)  │ │   Daemon (host C)  │
│  - node lifecycle  │ │                    │ │                    │
│  - message routing │ │                    │ │                    │
│  - Zenoh SHM mgmt  │ │                    │ │                    │
└──────┬─────────────┘ └──────┬─────────────┘ └──────┬─────────────┘
      │                      │                      │
      │ Zenoh SHM            │ Zenoh Pub/Sub        │ Zenoh SHM
      │ (same host, >4KB)    │ (cross-host)         │
      ▼                      ▼                      ▼
┌──────────┐           ┌──────────┐           ┌──────────┐
│  Node 1  │           │  Node 2  │           │  Node 3  │
│ (Rust)   │           │ (Python) │           │  (C++)   │
└──────────┘           └──────────┘           └──────────┘
```

**Communication protocol at each layer:**

| Layer | Protocol | Purpose |
|----|------|------|
| CLI ↔ Coordinator | WebSocket (port 6013) | build, run, stop commands |
| Coordinator ↔ Daemon | WebSocket | node creation, dataflow lifecycle |
| Daemon ↔ Daemon | Zenoh | distributed cross-host communication |
| Node ↔ Node (same host, >4KB) | Zenoh SHM | direct zero-copy data plane |
| Daemon ↔ Node | shared memory / TCP | control plane + small message delivery |

### 2.2 Key components

| Component | Responsibility | Running mode |
|------|------|----------|
| **Coordinator** (coordinator) | Orchestrates dataflow lifecycle across Daemons. Persistent redb state storage (default), auto-reconnect after Daemon disconnect. Supports HA (high availability). | standalone process |
| **Daemon** (daemon process) | Manages and spawns nodes on a single machine. Message routing and Zenoh SHM data plane management. | standalone process (one per host) |
| **Runtime** (runtime) | In-process Operator execution engine. Multiple Operators share one Runtime process, avoiding per-Operator process overhead. | embedded in Daemon or standalone |
| **Node** (node) | Standalone process that communicates through inputs/outputs. Written in Rust/Python/C/C++. | standalone process |
| **Operator** (operator) | Lightweight function running inside a Runtime. Faster than a Node (no process overhead), suitable for simple transformation logic. | in-process (shared Runtime) |

### 2.3 Communication mechanisms

#### 2.3.1 Communication mode overview

dora-rs 1.0 supports four communication modes (all HTTP loosely-coupled modes, implemented on metadata key, requiring no changes to daemon or protocol):

| Mode | Purpose | Implementation | Benchmark vs ROS2 |
|------|------|----------|----------|
| **Topic** (topic) | publish/subscribe dataflow (default) | direct pub/sub | ROS2 Topic |
| **Service** (service) | request/reply | `request_id` metadata association | ROS2 Service |
| **Action** (action) | goal/feedback/result (cancellable) | `goal_id` + `goal_status` metadata | ROS2 Action |
| **Streaming** (streaming) | token-by-token generation | `session_id` + `seq` + `fin` + `flush` metadata | — (unique to dora) |

#### 2.3.2 Data plane transport strategy

dora-rs automatically selects the optimal transport path based on message size and location:

| Scenario | Transport method | Latency characteristics |
|------|---------|---------|
| Same host, message > 4KB | **Zenoh SHM zero-copy shared memory** | direct memory mapping, no serialization overhead |
| Same host, message ≤ 4KB | **TCP + bincode serialization** | low overhead, about microseconds |
| Cross-host | **Zenoh Pub/Sub** (automatically degrades to network transport) | depends on network quality |
| GPU data | **CUDA IPC zero-copy** | direct GPU memory sharing |

**Key design:**
- **4KB threshold**: Zenoh SHM is less efficient than TCP for small messages, so messages below 4KB take the TCP path
- **Daemon bypass**: same-host messages larger than 4KB go directly from Node to Node over Zenoh SHM, bypassing the Daemon, reducing latency by 35% and improving throughput by 3-10×
- **Automatic degradation**: cross-host switches automatically from SHM to Zenoh network Pub/Sub

#### 2.3.3 Apache Arrow zero-copy data format

One of dora-rs's core innovations is end-to-end use of the Apache Arrow columnar memory format:

```
┌──────────────────────────────────────────────────────────────┐
│                     Sender Node/Operator                     │
│                                                              │
│  1. Create Arrow Array (write directly into memory)          │
│  2. send_output("output_name", arrow_array)                  │
│                                                              │
│  → zero serialization: Arrow data already in unified memory  │
└───────────────────────┬──────────────────────────────────────┘
                        │ Zenoh SHM (zero-copy shared memory)
                        ▼
┌──────────────────────────────────────────────────────────────┐
│                    Receiver Node/Operator                    │
│                                                              │
│  1. event = node.recv()                                      │
│  2. arrow_array = event["value"]                             │
│  3. read Arrow column data directly (no deserialization)     │
│                                                              │
│  → zero deserialization: direct access to Arrow data in SHM  │
└──────────────────────────────────────────────────────────────┘
```

**Comparison with traditional middleware (such as ROS2 DDS):**

| Dimension | dora-rs (Arrow) | ROS2 (DDS/CDR) |
|------|-----------------|-----------------|
| Serialization | zero (Arrow memory format is the transport format) | CDR binary serialization |
| Deserialization | zero (read memory directly) | full deserialization rebuilds the object |
| CPU utilization | near zero | >30% CPU for large messages |
| Cross-language sharing | Arrow C Data Interface (shared by all bindings) | each language deserializes independently |
| Memory copy count | 0 (same host, >4KB) | 2-3 times |
| Format self-description | optional (Arrow IPC framing) | depends on .msg/.idl files |
| Fan-out efficiency | O(1) per receiver (Arc-wrapped) | one copy per receiver |

#### 2.3.4 Input queue and backpressure strategy

Each node's input can be configured through a YAML queue strategy:

```yaml
inputs:
  data:
    source: producer/output
    queue_size: 10          # buffer size
    queue_policy: drop_oldest  # policy when the queue is full
    input_timeout: 5.0      # circuit-breaker timeout (seconds)
```

| Parameter | Type | Default | Description |
|------|------|--------|------|
| `queue_size` | int | 10 | input buffer size |
| `queue_policy` | string | `drop_oldest` | `drop_oldest`: drop the oldest message. `backpressure`: buffer up to 10× then drop and log ERROR |
| `input_timeout` | float | — | circuit-breaker timeout. If no message arrives within this time, Daemon closes the input and the node receives an `InputClosed` event |

#### 2.3.5 Arrow IPC Framing

By default, output uses the **raw Arrow buffer layout** (zero-copy, no schema overhead). For scenarios requiring schema introspection or cross-language tool interoperability, Arrow IPC framing can be enabled:

```yaml
- id: sensor
  path: ./sensor
  outputs:
    - image
  output_framing:
    image: arrow-ipc    # raw (default) or arrow-ipc
```

When `arrow-ipc` is enabled, data is serialized to the Arrow IPC stream format (schema + record batches). The receiver automatically detects and decodes via the `_framing` metadata key.

### 2.4 Type system

dora-rs provides an **optional type annotation** system, statically checked at build time and validation time, with zero runtime overhead by default:

#### 2.4.1 Standard type library

| Category | Type | Arrow base type | Description |
|------|------|---------------|------|
| **std/core/v1** | Float32, Float64, Int32, Int64, UInt8, UInt32, UInt64, String, Bytes, Bool | corresponds to Arrow scalar types | standard scalar types |
| **std/math/v1** | Vector3, Quaternion, Pose, Transform | Struct | 3D math types |
| **std/control/v1** | Twist, JointState, Odometry | Struct | control and odometry |
| **std/media/v1** | Image, CompressedImage, PointCloud, AudioFrame | Struct / LargeBinary | media and sensor data |
| **std/vision/v1** | BoundingBox, Detection, Segmentation | Struct | vision detection results |

#### 2.4.2 Type URN format

```
std/<category>/v<version>/<TypeName>
```

Supports parameterized types: `std/media/v1/AudioFrame[sample_type=f32]`

#### 2.4.3 Type compatibility rules

| From | To | Description |
|----|-----|------|
| UInt8 → UInt32 → UInt64 | unsigned integer automatic widening |
| Int32 → Int64 | signed integer automatic widening |
| Float32 → Float64 | floating-point automatic widening |
| Any → Bytes | universal sink |

**Validation commands:**
```bash
dora validate dataflow.yml              # static check (warnings)
dora validate --strict-types dataflow.yml  # CI mode: warnings treated as errors
DORA_RUNTIME_TYPE_CHECK=warn dora run ...   # runtime check (warning mode)
DORA_RUNTIME_TYPE_CHECK=error dora run ...  # runtime check (error mode)
```

### 2.5 Operator lifecycle

#### 2.5.1 Node (standalone process) lifecycle

```
┌─────────┐    ┌──────────┐    ┌──────────┐    ┌──────────┐
│  INIT   │───►│ RUNNING  │───►│ STOPPING │───►│ STOPPED  │
└─────────┘    └──────────┘    └──────────┘    └──────────┘
                    │
                    │ abnormal exit
                    ▼
              ┌──────────┐
              │ RESTART? │──── yes ───► INIT (per restart_policy)
              └──────────┘
                    │ no
                    ▼
              ┌──────────┐
              │  FAILED  │
              └──────────┘
```

**Fault-tolerance strategy (restart_policy):**

| Strategy | Behavior |
|------|------|
| `never` (default) | no automatic restart |
| `on-failure` | restart only on non-zero exit code |
| `always` | restart on any exit (except user stop) |

**Exponential backoff configuration:**
```yaml
- id: sensor
  path: ./sensor
  restart_policy: on-failure
  max_restarts: 5
  restart_delay: 1.0         # 1s, 2s, 4s, 8s, 16s
  max_restart_delay: 30.0    # capped at 30s
  restart_window: 300.0      # 5 restarts / 5-minute window
  health_check_timeout: 30.0 # kill process if no communication for 30s
```

#### 2.5.2 Node event loop (Python API example)

```python
from dora import Node
import pyarrow as pa

node = Node()

# way one: for loop (blocking event receive)
for event in node:
    if event["type"] == "INPUT":
        data = event["value"].to_pylist()
        result = process(data)
        node.send_output("result", pa.array(result))
    elif event["type"] == "STOP":
        break
    elif event["type"] == "INPUT_CLOSED":
        # input closed by circuit breaker, graceful degradation
        handle_degradation(event["id"])
    elif event["type"] == "ERROR":
        log_error(event["data"])

# way two: non-blocking polling
event = node.try_recv()  # returns None or an event immediately
```

**Event types (Event Types):**

| Event type | Trigger condition | Description |
|---------|---------|------|
| `INPUT` | input port receives a message | `event["id"]` is the input name, `event["value"]` is the Arrow Array |
| `STOP` | stop signal received | the node should exit the loop |
| `INPUT_CLOSED` | input circuit-breaker timeout | `event["id"]` identifies the closed input |
| `ERROR` | error event | `event["data"]` contains error information |

#### 2.5.3 Operator (in-process operator)

The Operator runs inside the Runtime process's Tokio async runtime, sharing the same event loop:

```yaml
# single operator
- id: detector
  operator:
    python: detect.py
    build: pip install ultralytics
    inputs:
      image: camera/frames
    outputs:
      - bbox

# multiple operators sharing a Runtime
- id: runtime-node
  operators:
    - id: preprocessor
      shared-library: ./libpreprocess.so
      inputs:
        raw: sensor/data
      outputs:
        - processed
    - id: analyzer
      shared-library: ./libanalyze.so
      inputs:
        data: runtime-node/preprocessor/processed
      outputs:
        - result
```

**Operator vs Node selection strategy:**

| Scenario | Choice | Reason |
|------|------|------|
| simple data transformation | Operator | no process overhead, zero IPC latency |
| compute-intensive | Rust Operator | avoids the Python GIL |
| Python glue logic | Python Operator | fast prototyping |
| needs independent lifecycle/isolation | Node | standalone process, fault isolation |
| cross-machine deployment | Node | can be scheduled to different hosts |

### 2.6 Scheduling model

dora-rs adopts **event-driven + timer hybrid scheduling**:

#### 2.6.1 Event-driven (default)

```
Node blocks and waits in the event loop:
  node.recv() → receive INPUT event → run processing logic → output → keep waiting
```

- **No fixed period**: executes only when data arrives, consumes no CPU when idle
- **Applicable scenarios**: AI inference pipelines, sensor data processing, event response

#### 2.6.2 Timer-driven

Through the built-in timer node, tick events are sent to operators at a fixed frequency:

```yaml
inputs:
  tick: dora/timer/millis/100   # fires every 100ms
  fast: dora/timer/hz/30        # fires at 30Hz (~33ms)
```

The timer appears as an `INPUT` event at the Node/Operator and can be mixed with other data inputs.

#### 2.6.3 Soft real-time support

```bash
dora run dataflow.yml --rt          # mlockall + SCHED_FIFO
```

CPU affinity can be configured in YAML:

```yaml
- id: realtime-controller
  path: ./controller
  cpu_affinity: [0, 1]     # bind to CPU cores 0 and 1 (Linux only)
```

#### 2.6.4 Non-blocking event loop

Zenoh publish operations are offloaded to a dedicated drain task, so control commands can respond within <500ms even under high data throughput. Internally, flume's lock-free channel is used for inter-thread communication.

### 2.7 Language support

| Language | Node API | Operator API | Status | Implementation |
|------|----------|-------------|------|----------|
| **Rust** | `dora-node-api` (crate) | `dora-operator-api` (crate) | first-class citizen | native Rust |
| **Python** ≥ 3.11 | `pip install dora-rs` | included | first-class citizen | PyO3 (Rust→Python FFI) |
| **C** | `dora-node-api-c` | `dora-operator-api-c` | supported | C FFI |
| **C++** | `dora-node-api-cxx` | `dora-operator-api-cxx` | supported | CXX bridge (Rust↔C++ FFI) |
| **ROS2** ≥ Foxy | `dora-ros2-bridge` | — | experimental | bidirectional bridging |

**Platform support matrix:**

| Platform | Rust/Python | C/C++ |
|------|-------------|-------|
| Linux x86_64/ARM64/ARM32 | PR-gated (every PR forced to test) | Nightly-gated |
| macOS ARM64 | Nightly-gated (daily scheduled test) | Best effort |
| Windows x86_64 | Best effort | Best effort |
| WSL x86_64 | Best effort | Best effort |

### 2.8 Dataflow definition (YAML configuration)

dora-rs's dataflow is declaratively defined through a YAML file, describing a directed graph (Directed Graph), also called a **Pipeline**:

```yaml
# yaml-language-server: $schema=https://raw.githubusercontent.com/dora-rs/dora/main/dora-schema.json

nodes:
  # camera node: 50ms periodic capture using the built-in timer
  - id: camera
    build: pip install opencv-video-capture
    path: opencv-video-capture
    inputs:
      tick: dora/timer/millis/50
    outputs:
      - image
    env:
      CAPTURE_PATH: 0
      IMAGE_WIDTH: 640
      IMAGE_HEIGHT: 480

  # YOLO detection node: receives image, outputs detection boxes
  - id: object-detection
    build: pip install dora-yolo
    path: dora-yolo
    inputs:
      image: camera/image          # subscribe to camera's image output
    outputs:
      - bbox
    env:
      MODEL_PATH: yolov8n.pt

  # visualization node: receives image and detection result
  - id: plot
    build: pip install dora-rerun
    path: dora-rerun
    inputs:
      image: camera/image
      boxes2d: object-detection/bbox

  # logger node: records detection result, supports fault-tolerant restart
  - id: logger
    path: ./logger
    inputs:
      bbox: object-detection/bbox
    send_stdout_as: logs
    min_log_level: info
    restart_policy: on-failure
    max_restarts: 3
    outputs:
      - logs
```

**Node configuration field summary:**

| Field | Type | Required | Description |
|------|------|------|------|
| `id` | string | **yes** | unique identifier, cannot contain `/` |
| `path` | string | — | executable file or script path |
| `module` | string | — | module reference path (mutually exclusive with `path`) |
| `hub` | string | — | Hub package reference (mutually exclusive with `path`/`git`/`build`) |
| `git` | string | — | Git repository URL |
| `build` | string | — | build command (executed during `dora build`) |
| `inputs` | map | — | input subscription mapping |
| `outputs` | list | — | output port list |
| `env` | map | — | environment variables |
| `operator` / `operators` | object/list | — | in-process operator configuration |
| `restart_policy` | string | — | restart strategy |
| `cpu_affinity` | list | — | CPU affinity binding |
| `ros2` | object | — | ROS2 bridge configuration |

**Built-in timers:**
- `dora/timer/millis/<N>` — fires every N milliseconds
- `dora/timer/hz/<N>` — fires at frequency N Hz

**Built-in log aggregation:**
```yaml
inputs:
  all_logs: dora/logs               # all nodes, all levels
  errors:   dora/logs/error         # error+ level only
  sensor:   dora/logs/info/sensor   # specified node, info+ level
```

#### 2.8.1 Modules — reusable subgraphs

Extract a sub-dataflow into a standalone YAML file, expanded at compile time with zero runtime overhead:

```yaml
# modules/navigation.module.yml
module:
  name: nav_stack
  inputs: [goal_pose]
  outputs: [cmd_vel]

nodes:
  - id: planner
    path: ./planner
    inputs:
      goal: $PARAM_GOAL_POSE
    outputs:
      - plan
  - id: controller
    path: ./controller
    inputs:
      plan: nav_stack/planner/plan
    outputs:
      - cmd_vel

# referenced from the main dataflow
nodes:
  - id: robot
    module: modules/navigation.module.yml
    inputs:
      goal_pose: localization/goal
    params:
      max_speed: "2.0"
```

#### 2.8.2 Dynamic topology

Supports dynamically adding/removing nodes and edges on a running dataflow:

```bash
dora node add --from-yaml new_node.yml
dora node remove <node-id>
dora node connect <src> <dst>
dora node disconnect <src> <dst>
```

---

## 3. Feature overview

### 3.1 CLI tool overview

dora-rs provides a single CLI tool (`dora`) covering the full lifecycle:

| Functional domain | Command example | Description |
|--------|---------|------|
| **Lifecycle** | `dora run`, `dora up/start/stop/restart/down` | local run, distributed start/stop |
| **Build** | `dora build`, `dora validate` | dataflow build and validation |
| **Monitoring** | `dora list`, `dora logs`, `dora top` | dataflow list, logs, real-time resource monitoring TUI |
| **Topic inspection** | `dora topic list/echo/hz/info` | topic list, real-time data printing, frequency analysis, meta information |
| **Node management** | `dora node list/info/add/remove/connect/disconnect` | dynamic node management |
| **Parameter management** | `dora param list/get/set/delete` | runtime parameter management |
| **Record/replay** | `dora record`, `dora replay` | record messages to `.drec` files and replay |
| **Tracing** | `dora trace list/view` | distributed trace viewing |
| **Visualization** | `dora graph dataflow.yml --open` | generate Mermaid/HTML interactive topology graph |
| **Cluster** | `dora cluster up/status/down/install/upgrade` | multi-machine cluster management |
| **Diagnosis** | `dora doctor`, `dora status` | environment diagnosis, system health check |

### 3.2 Observability

| Capability | Implementation |
|------|----------|
| **Structured logging** | each node has independent logs, supports rotation (`max_log_size`), routing (`send_stdout_as`/`send_logs_as`), level filtering (`min_log_level`) |
| **Metrics** | OpenTelemetry metrics (`tracing` feature, enabled by default) |
| **Distributed tracing** | OpenTelemetry traces, view spans directly in the CLI (`dora trace list/view`) |
| **Real-time resource monitoring** | `dora top` TUI: CPU, memory, queue depth, network I/O, restart count, health status (across all hosts) |
| **Log aggregation** | built-in `dora/logs` topic automatically aggregates the whole dataflow's logs |

### 3.3 Record/Replay

```bash
# record all messages in the dataflow
dora record dataflow.yml

# replay recorded data (supports node substitution for regression testing)
dora replay recording.drec --substitute sensor=new_sensor
```

The recording file format is `.drec` (dora's own format), supporting replay at arbitrary speed.

### 3.4 ROS2 bridge

dora-rs provides a **bidirectional zero-code ROS2 bridge**, which automatically completes DDS ↔ Arrow conversion when declared in YAML:

```yaml
# Topic bridge
- id: camera_bridge
  ros2:
    topic: /camera/image_raw
    message_type: sensor_msgs/Image
    direction: subscribe
  outputs:
    - image

# Service bridge
- id: add_service
  ros2:
    service: /add_two_ints
    service_type: example_interfaces/AddTwoInts
    role: server
  inputs:
    request: client_node/request
  outputs:
    - response

# Action bridge
- id: nav_action
  ros2:
    action: /navigate
    action_type: nav2_msgs/NavigateToPose
    role: client
  inputs:
    goal: planner/goal
  outputs:
    - feedback
    - result
```

Supported ROS2 QoS configuration: `reliable`, `durability`, `liveliness`, `lease_duration`, `keep_last`/`keep_all`, etc.

**Already-supported bridge methods:**
- Rust ROS2 topics, services, actions
- Python ROS2 integration
- C++ ROS2 integration
- YAML-based ROS2 topic/service/action bridge (zero code)

### 3.5 Node Hub (package manager, unstable)

A node package manager similar to npm/cargo:

```yaml
- id: detector
  hub: dora-yolo@^0.5   # auto-resolve version, download, type check
  inputs:
    image: camera/image
  outputs:
    - bbox
```

```bash
dora hub search yolo        # search nodes
dora hub info dora-yolo     # view package meta information
dora hub init               # initialize a node package
dora hub publish            # publish to the public registry
```

### 3.6 Distributed deployment

```bash
# start a cluster from cluster.yml
dora cluster up cluster.yml

# dataflow nodes can be scheduled to a specified host
- id: ml-inference
  _unstable_deploy:
    machine: gpu-server
    labels:
      gpu: "true"
    distribute: scp          # local / scp / http
  path: ./target/debug/inference
```

Label scheduling + SSH distribution + systemd service + rolling upgrade.

---

## 4. Current status and ecosystem

### 4.1 Version and activity

| Metric | Value |
|------|------|
| **GitHub Stars** | 3,841 |
| **GitHub Forks** | 414 |
| **Open Issues** | 122 |
| **Creation date** | 2022-02-17 |
| **Latest push** | 2026-07-13 (same day) |
| **Main language** | Rust (100% core) |
| **Total contributors** | ~70+ |
| **Top contributors** | phil-opp (2,195 commits), haixuanTao (1,896 commits) |
| **Rust ecosystem** | crates.io publishes `dora-cli`, `dora-node-api`, `dora-operator-api`, etc. |
| **Python ecosystem** | PyPI package `dora-rs` (note: not `dora`) |

### 4.2 Community ecosystem

| Channel | Activity |
|------|--------|
| **Discord** | main community exchange channel |
| **GitHub Discussions** | technical discussion and RFC |
| **GitHub Issues** | active bug reports and Feature Requests (122 open) |
| **External integrations** | ROS2, MAVLink 2, YOLO, Rerun, OpenCV, CUDA, LLM |

### 4.3 Industrial adoption

- **Robotics startups**: several robotics companies already use dora-rs as a ROS2 replacement at the prototype stage
- **Academic research**: arXiv paper "DORA: Dataflow Oriented Robotic Architecture" (2025), systematically comparing ROS1/ROS2/CyberRT
- **Industrial automation**: ecosystem not mature, lacks PLC/DCS/OPC UA integration, currently not the first choice for industrial control
- **AI inference**: Python operators can seamlessly interface with PyTorch, TensorFlow, ONNX Runtime

### 4.4 Known limitations

| Limitation | Description |
|------|------|
| **Limited RT support** | soft real-time (SCHED_FIFO + mlockall), not hard real-time (no PREEMPT_RT kernel binding), no WCET analysis |
| **Insufficient determinism guarantee** | the async Tokio runtime is inherently non-deterministic, and extra configuration is needed to meet industrial control requirements |
| **Incomplete ecosystem** | lacks industrial protocol support such as PLC/DCS/OPC UA/Modbus |
| **Stability** | 1.0 was just released, some features are marked `_unstable_` |
| **Immature C/C++ support** | C/C++ API is at Nightly-gated level, error handling incomplete |
| **Python depends on the GIL** | Python Operator shares the GIL, limiting compute-intensive tasks |
| **Coordinator single point** | although HA is supported, the Coordinator is still a logical single point (unlike ROS2's decentralized design) |

---

## 5. Market positioning

### 5.1 dora-rs vs ROS2

| Dimension | dora-rs 1.0 | ROS2 (Humble / Jazzy) |
|------|-------------|----------------------|
| **Runtime** | Rust async (Tokio) | C++ + Python (rclcpp/rclpy) |
| **Data plane** | Zenoh SHM + Apache Arrow | DDS (FastDDS/CycloneDDS, etc.) |
| **Data format** | Apache Arrow (zero serialization) | CDR serialization |
| **Latency (local, >4KB)** | ~500μs p50 | 1-10ms |
| **Cross-host latency** | moderate growth (linear) | sharp growth (when message >512KB) |
| **CPU overhead** | near zero (zero-copy) | >30% (for large messages) |
| **Communication modes** | 4 (Topic, Service, Action, Streaming) | 4 (Topic, Service, Action, Timer) |
| **Fault tolerance** | built-in restart strategy, circuit breaker, health check | basic lifecycle management |
| **Record/replay** | built-in `.drec` files | rosbag2 |
| **Dynamic topology** | runtime add/remove nodes and edges | partial (lifecycle nodes) |
| **Cluster management** | built-in SSH cluster, label scheduling | manual or external tools |
| **Real-time support** | SCHED_FIFO + mlockall + CPU affinity | rclcpp Executor (partial) |
| **Type system** | optional type annotations + static validation | IDL / .msg files (at compile time) |
| **Reusability** | YAML Module composition | ROS2 Package |
| **Ecosystem maturity** | young (772 source files, 45 examples) | mature (50,000+ source files, thousands of Packages) |
| **Industry adoption** | robotics startups, AI research | global robotics industry standard |
| **Learning curve** | low (YAML declarative) | high (many concepts, complex toolchain) |
| **Source file count** | ~772 | ~50,000+ |
| **Applicable stage** | fast prototyping, AI inference, high-performance scenarios | full lifecycle (research to mass production) |

### 5.2 dora-rs vs Zenoh

dora-rs treats Zenoh as one of its **underlying transport layers**, not a competitor:

- **Zenoh** is a general-purpose publish/subscribe middleware, providing primitives such as pub/sub, queryable and storage
- **dora-rs** builds a complete dataflow framework on top of Zenoh (node lifecycle, type system, CLI tools, monitoring, record/replay)
- dora-rs's Zenoh SHM data plane leverages Zenoh's shared memory capability, but uniformly wraps it under the Node API

**Relationship:** dora-rs is to Zenoh what ROS2 is to DDS — the upper-layer framework wraps the lower-layer middleware.

### 5.3 dora-rs vs NNG (nanomsg-next-generation)

| Dimension | dora-rs | NNG |
|------|---------|-----|
| **Positioning** | complete robotics middleware framework | lightweight message communication library |
| **Abstraction level** | dataflow graph + node lifecycle + CLI | Socket-level (pub/sub/pipeline/reqrep/survey, etc.) |
| **Applicable scenario** | complete runtime for robotics applications | embedded/system-level message communication |
| **Learning curve** | medium (needs to understand the dataflow model) | low (traditional Socket thinking) |
| **Supporting tools** | complete CLI toolchain | none (library only) |

### 5.4 Market positioning summary

```
                 complexity / feature richness
                       ▲
                       │
         ROS2 ●        │        ● dora-rs 1.0
        (full eco      │        (high perf +
         enterprise)   │         modern tooling)
                       │
                       │
                       │    ● Zenoh
                       │    (general middleware)
                       │
                       │ ● NNG
                       │ (lightweight comm lib)
                       └────────────────────► performance / latency
                       
  dora-rs position: a modern high-performance ROS2 replacement,
  fills the gap between "ROS2 too complex" and "Zenoh too low-level"
```

---

## 6. Product features

### 6.1 Apache Arrow zero-copy — the core competitive advantage

dora-rs's biggest differentiating advantage is its **end-to-end Apache Arrow zero-copy architecture**:

1. **At data creation time it is already in the Arrow columnar memory format** → no serialization needed
2. **Passed directly to the receiver via shared memory** → no deserialization needed
3. **The receiver directly accesses the Arrow memory layout** → zero CPU parsing overhead

Comparative experiments in the arXiv paper show that dora-rs's sender-side serialization overhead is comparable to ROS2 (both must write data into a unified memory layout), but **the receiver-side deserialization overhead is near zero**, while ROS2/CyberRT's deserialization CPU utilization exceeds 30%.

### 6.2 Rust safety + performance

- **100% Rust core**: memory safety, no data races (compile-time guaranteed)
- **Tokio async runtime**: non-blocking I/O, high concurrency
- **Lock-free channels** (flume): zero lock contention in inter-thread communication
- **Arc-wrapped Fan-out**: O(1) per receiver, versus O(n) copies in ROS2

### 6.3 Multi-language operators — zero switching cost

```
In the same dataflow:
  Rust Operator → compute-intensive inference
  Python Operator → fast-prototype glue logic
  C++ Operator → reuse of existing algorithm libraries
  C Operator → embedded driver integration
```

Operators in all languages share the same Arrow memory format, so data passed between operators in different languages incurs zero conversion overhead.

### 6.4 Simplicity — a stark contrast with ROS2

**The dora-rs way:**
```bash
dora run dataflow.yml        # one command starts the entire dataflow
```

**The ROS2 way:**
```bash
# each node must be started separately
ros2 run pkg node1 &
ros2 run pkg node2 &
ros2 run pkg node3 &
# a launch file is needed to manage the complex topology
```

**Comparison:**
- dora-rs has ~772 source files, ROS2 ~50,000+
- dora-rs has few concepts: Node, Input, Output, Dataflow
- ROS2 has many concepts: Node, Topic, Service, Action, Lifecycle, ComposableNode, QoS, RMW, DDS...

### 6.5 AI Agent-driven engineering

dora-rs itself is an example of collaborative AI Agent development:
- AI Agents handle code generation, review, refactoring and testing
- three-tier QA system automates quality assurance
- mutation testing, property testing, UB detection are comprehensively covered
- human maintainers only set direction and gatekeep merges

---

## 7. Reference value for OpenDIADS

### 7.1 Communication primitive comparison — dora-rs's Topic/Service/Action/Streaming vs OpenDIADS HAL's Signal/StreamChannel/RPC

OpenDIADS HAL explicitly lists dora-rs as one of its four major reference systems in its design. The following is a systematic comparison along the communication primitive dimension:

| Communication mode | dora-rs | OpenDIADS HAL | Key difference |
|---------|---------|-------------|---------|
| **Control signal** | Topic (pub/sub, default) | **Signal** (single-writer multi-reader, latest-value overwrite) | OpenDIADS's Signal semantics are more precise: limiting to a single writer + no buffering guarantees the determinism and lowest latency that industrial control requires. dora-rs's Topic is general pub/sub, not distinguishing control signals from streaming data |
| **High-throughput dataflow** | Topic (configurable queue_size + queue_policy) | **StreamChannel** (multi-writer multi-reader, explicit backpressure strategy) | OpenDIADS's StreamChannel explicitly distinguishes streaming data from signal data; dora-rs's Topic handles both uniformly |
| **Request/reply** | Service (metadata key `request_id`) | **RPC** (native request/reply + timeout + idempotency) | OpenDIADS's RPC is a native first-class citizen; dora-rs's Service is a metadata pattern on top of Topic |
| **Long task** | Action (metadata key `goal_id`/`goal_status`) | RPC + Signal composition | OpenDIADS implements it as RPC initiation + Signal feedback composition, with no dedicated abstraction |
| **Streaming response** | Streaming (metadata key `session_id`/`seq`/`fin`) | StreamChannel | OpenDIADS's StreamChannel supports this natively; dora-rs additionally adds session/chunk semantics |

**Core insight: OpenDIADS HAL's three-primitive design is more orthogonal and more precise than dora-rs**

dora-rs unifies all communication into a Topic + metadata key pattern, borrowing HTTP's loosely-coupled design philosophy. The advantage of this design is extreme simplicity (one primitive covers all scenarios); the cost is that distinguishing between different semantics relies on convention (metadata key) rather than the type system.

OpenDIADS HAL inherits the lessons validated by the ROS2 community over ten years (D10: Signal and StreamChannel must not be merged), and explicitly distinguishes three categories of communication at the protocol level:
- **Signal**: designed for control loops (1 writer, latest-value, no buffer)
- **StreamChannel**: designed for dataflows (N writer, buffered, backpressure)
- **RPC**: designed for configuration/commands (request/reply, timeout, idempotency)

**This design is more suitable for industrial control scenarios than dora-rs**, because industrial control has much higher requirements for latency determinism, no-data-loss guarantees and auditable configuration changes than robotics AI inference.

### 7.2 Apache Arrow zero-copy model — inspiration for OpenDIADS

**Borrowings in OpenDIADS HAL:**

1. **4KB SHM threshold** (explicitly referenced in `docs/modules/hal/`):
   ```yaml
   # OpenDIADS StreamChannel
   shm_threshold: 4KB        # >= 4KB goes through Zenoh SHM zero-copy
   ```
   Consistent with dora-rs's `ZERO_COPY_THRESHOLD` design.

2. **Blob pass-through mode** (`docs/modules/hal/multi-language-strategy.md`):
   ```
   Small control packets use FlatBuffers for zero-copy scalar access,
   large payloads go through Blob pass-through (HAL does not parse Arrow IPC / Protobuf / CAN frame).
   ```
   Referencing dora-rs's Arrow zero-deserialization design.

3. **Should Arrow be adopted comprehensively?**
   - **Advantage**: zero-copy cross-language sharing, suitable for high-throughput sensor data (point clouds, images)
   - **Disadvantage**: Arrow is a columnar format; FlatBuffers is more suitable for small scalar data (< 1KB) in industrial control (zero-copy random access to a single field)
   - **Conclusion**: OpenDIADS's current strategy is correct — small control packets use FlatBuffers (14 native HAL types), large payloads use Blob pass-through of Arrow/Protobuf

### 7.3 YAML graph definition — reference for OpenDIADS's configuration system

dora-rs's YAML declarative dataflow definition is an elegant design pattern:

```yaml
nodes:
  - id: node-a
    path: ./node-a
    outputs:
      - data
  - id: node-b
    path: ./node-b
    inputs:
      data: node-a/data     # declarative edge
```

**Reference value for OpenDIADS:**

- **OpenDIADS's Studio IDE** can adopt a similar declarative configuration pattern: users define Signal/StreamChannel/RPC connections visually in the IDE, and the underlying layer generates a topology description in YAML or a similar format
- **Type annotations**: dora-rs's optional type system (build-time validation + runtime check) can serve as a reference for OpenDIADS's 14-type annotation and validation mechanism
- **Module reuse**: dora-rs's Module mechanism (compile-time expansion) can provide design ideas for OpenDIADS's sub-topology reuse
- **Dynamic topology**: dora-rs's runtime add/remove node capability corresponds to OpenDIADS's RPC dynamic creation of Signal/StreamChannel (already listed in §1.4 RPC use_cases)

### 7.4 Multi-language operator model — impact on OpenDIADS D19

dora-rs's multi-language model is highly complementary to OpenDIADS's D19 decision (multi-language strategy = Rust Core + FlatBuffers):

| Dimension | dora-rs practice | OpenDIADS D19 decision | Insight |
|------|-------------|-----------------|------|
| **RT thread** | Rust exclusive (no GC/JIT/async runtime) | Rust exclusive (< 1μs) | consistent: RT threads can only be Rust |
| **I/O communication** | Python Operator >4KB automatically goes through Zenoh SHM | Rust + C++ FlatBuffers over UDS (~10μs) | dora-rs proves Python can participate in the I/O layer, but the GIL is the bottleneck (requires trade-off) |
| **Cross-language sharing** | Arrow C Data Interface (all bindings share the same memory) | FlatBuffers (scalar zero-copy) + Blob pass-through (large payloads) | both directions are consistent: avoid inter-language conversion through a unified memory format |
| **FFI bridging** | PyO3 (Rust→Python) + CXX (Rust→C++) + C FFI | Rust→C FFI→each language | dora-rs's mature PyO3/CXX solutions can serve as a reference for OpenDIADS |

**Key insights:**

1. **Python is usable on non-RT paths**: dora-rs proves that Python (via PyO3) can be used effectively on non-RT data processing and AI inference paths, as long as it does not enter the RT thread
2. **Arrow vs FlatBuffers are not mutually exclusive**: the two can be layered in the same system — FlatBuffers handles small scalar control messages (HAL native types), Arrow/Protobuf handles large payloads through Blob pass-through (see `docs/modules/hal/multi-language-strategy.md`)

### 7.5 Operator scheduling model — validation for OpenDIADS D13

OpenDIADS D13 designs a four-system hybrid thread scheduling model (RT thread + I/O thread + Stream Worker + event-driven), and dora-rs's practice provides important validation:

| OpenDIADS D13 scheduling path | Corresponding dora-rs practice | Validation conclusion |
|---------------------|-----------------|---------|
| **RT thread** (LinuxCNC explicit function list) | dora-rs: `--rt` flag (SCHED_FIFO + mlockall + CPU affinity) | dora-rs practice validates that **SCHED_FIFO + CPU affinity** is an effective soft real-time solution, but a PREEMPT_RT kernel is needed to reach hard real-time |
| **I/O thread** (dora-rs event-driven) | dora-rs: Tokio async I/O, event-driven Node loop | validates the judgment in `docs/modules/hal/thread-scheduling-design.md`: "dora-rs is event-driven, there is no fixed period" (lines 796-821) |
| **Stream Worker** (dora-rs-style event-driven) | dora-rs: Node blocks receiving events in a for loop | corresponds to OpenDIADS's "dataflow path throughput priority — borrow dora-rs event-driven" (line 839) |
| **Control period** (OpenPLC scan barrier) | dora-rs: timer `dora/timer/millis/N` | dora-rs's timer pattern can serve as a reference for periodic control, but lacks OpenPLC's scan barrier semantics |

**Core validation:**

dora-rs's Tokio async event loop performs excellently in **throughput-oriented** scenarios (dataflows, AI inference) (10-17x ROS2), but in **deterministic latency** scenarios (hard real-time control loops) it is inferior to a fixed-period RT thread model. This reinforces OpenDIADS D13's design: **three categories of execution requirements (hard real-time control / I/O communication / streaming data) cannot be put into the same scheduling model** — this is in stark contrast to dora-rs's design of unifying all communication as event-driven.

OpenDIADS's hybrid scheduling model is more suitable for industrial control scenarios, because it provides the most matching execution strategy for each category of workload, while dora-rs's unified event model better suits the data-driven nature of robotics AI applications.

### 7.6 Engineering practice reference

| dora-rs practice | What OpenDIADS can borrow |
|-------------|------------------|
| **Three-tier QA system** (qa-fast/qa-full/qa-deep) | as a reference model for OpenDIADS's CI/CD pipeline (currently OpenDIADS has no test infrastructure) |
| **Mutation testing + property testing + Miri UB detection** | best practice for quality assurance of high-performance/safety-critical systems |
| **Node Hub package manager** | provides design ideas for OpenDIADS's future component marketplace/app store |
| **Record/Replay** | a powerful tool for regression testing of industrial control systems |
| **`dora doctor` diagnostic tool** | self-diagnosis pattern for industrial deployment environments |
| **OpenTelemetry integration** | observability standard; OpenDIADS may consider introducing it in Phase 2+ |
| **Non-blocking event loop** (control commands respond in <500ms) | corresponds to OpenDIADS's Config Barrier + LockLevel (D17), ensuring control commands do not time out under high load |

### 7.7 Summary: the core value of dora-rs to OpenDIADS

| Domain | dora-rs contribution | How OpenDIADS absorbs it |
|------|-------------|-----------------|
| **Communication primitives** | Topic unified model | validated the necessity of OpenDIADS's three-primitive partition — industrial control needs more precise semantic distinction |
| **Zero-copy** | Arrow end-to-end zero-copy | borrow the 4KB SHM threshold + Blob pass-through mode, but FlatBuffers is better for small scalar data |
| **Configuration management** | YAML declarative + module reuse | provides design reference for the Studio IDE's topology editor |
| **Multi-language** | PyO3/CXX/C FFI bridging | validated that D19's Rust Core + FFI bridging strategy is feasible |
| **Scheduling** | Tokio event-driven | validated D13's layered scheduling design — event-driven suits I/O, not hard real-time |
| **Engineering** | three-tier QA + mutation testing + AI Agent collaboration | provides a reference model for OpenDIADS's engineering practice |

---

## Reference resources

- **GitHub**: https://github.com/dora-rs/dora
- **Official website**: https://dora-rs.ai
- **Python API**: https://dora-rs.ai/docs/guides/getting-started/conversation_py/
- **Rust API**: https://docs.rs/dora-node-api/latest/dora_node_api/
- **arXiv paper**: *DORA: Dataflow Oriented Robotic Architecture* (2025)
- **Discord**: https://discord.gg/6eMGGutkfE
- **Comparison page**: https://dora-rs.ai/comparison/
- **Founder LinkedIn**: https://www.linkedin.com/in/haixuan-xavier-tao-7460b1102

---

*This document was researched and written by an AI Agent as a technical reference for the OpenDIADS project. Where any information is inaccurate, the official dora-rs documentation prevails.*