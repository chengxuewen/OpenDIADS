# ROS / ROS2 (Robot Operating System)

> This document is a OpenDIADS project reference document. It systematically reviews the technical architecture, communication model, ecosystem and design philosophy of ROS/ROS2, and provides a reference comparison for the design of the OpenDIADS Runtime and HAL.
>
> Last updated: 2026-07-13

---

## 1. Product Profile

### 1.1 Basic Information

| Dimension | Description |
|------|------|
| **Full name** | Robot Operating System (robot operating system) |
| **Developer** | Open Robotics (originally the Willow Garage project, now maintained by the Open Source Robotics Foundation / OSRF; part of the Linux Foundation Robotics Working Group since 2022) |
| **First release** | ROS1: 2007 (Willow Garage) |
| **ROS2 release** | 2017 (formal architecture design began in 2015) |
| **Open-source license** | ROS1: BSD license; ROS2: Apache 2.0 license |
| **Latest version** | ROS2 Jazzy Jalisco (2024-05, LTS until 2029), ROS2 Kilted Kaiju (2025, latest non-LTS rolling release) |
| **ROS1 status** | Final release Noetic Ninjemys (2020), EOL 2025-05, maintenance has stopped |

### 1.2 Product Positioning and Core Value Proposition

ROS/ROS2 is not an operating system in the traditional sense, but a **robotics middleware framework**, providing:

- **Standardized communication mechanisms**: publish/subscribe (pub/sub), request/response (service), and long-running goal-oriented task (action) communication between nodes
- **Hardware abstraction layer**: unified robot hardware interfaces through the `ros2_control` framework
- **Modular ecosystem**: thousands of functional packages, covering perception, planning, control, navigation, manipulation, and more
- **Toolchain**: visualization (RViz2), simulation (Gazebo), debugging (rqt, rosbag2), coordinate transformation (tf2)

Core value proposition: **"make robot development modular, reusable, and standardized"**, lowering the entry barrier for robot software development and improving code reuse.

### 1.3 Target User Groups

| User type | Typical scenario | Depth of use |
|----------|---------|----------|
| Academic research labs | Algorithm validation, prototyping, paper experiments | High (started with ROS1, migrating to ROS2) |
| Robot startups | Product prototypes, AMR navigation, robotic arm manipulation | Medium-high |
| Industrial automation companies | Production-line robots, AGV/AMR scheduling | Medium (often coexists with PLC) |
| Autonomous driving teams | Perception fusion, path planning, control | Medium (often combined with frameworks such as Autoware) |
| Embedded developers | MCU nodes (micro-ROS) | Low (need to understand DDS and RTOS) |

### 1.4 Open-Source Ecosystem Governance

- **ROS 2 Technical Steering Committee (TSC)**: technical decision-making body
- **ROS Enhancement Proposal (REP)**: design and specification change process
- **ROS 2 Distribution release mechanism**: one LTS release every 18 months, 5-year support cycle
- **ROS 2 Buildfarm**: CI/CD continuous integration build farm
- **ROS 2 Middleware Working Group**: middleware working group (RMW selection evaluation)

---

## 2. Technical Characteristics

### 2.1 Core Architecture Comparison: ROS1 vs ROS2

| Architecture feature | ROS1 | ROS2 |
|---------|------|------|
| **Transport protocol** | Custom TCPROS/UDPROS | DDS (OMG standard, RTPS wire protocol) |
| **Discovery mechanism** | Centralized ROS Master | Distributed DDS discovery (SPDP/SEDP) |
| **Single point of failure** | Yes (ROS Master crash makes the whole system unavailable) | No (peer-to-peer discovery) |
| **QoS configurability** | None (best-effort by default) | 10+ QoS policy dimensions per endpoint |
| **Security layer** | No native support | SROS2 (DDS-Security, X.509 authentication) |
| **Node lifecycle** | Unmanaged | 4-state managed lifecycle (optional) |
| **Actions** | Third-party (actionlib) | First-class communication primitive |
| **Multi-platform support** | Linux only | Linux, Windows, macOS, QNX, VxWorks |
| **Real-time OS support** | No | Partial (depends on vendor/executor configuration) |
| **RMW abstraction layer** | None | Yes (eProsima, Cyclone, Connext, Zenoh) |
| **Python client** | rospy | rclpy (rewritten, supports async) |
| **C++ client** | roscpp | rclcpp (rewritten, Executor model) |
| **Component composition** | No | Yes (Composable Node Containers) |

### 2.2 ROS2 Layered Architecture

ROS2 adopts a five-layer architecture design, from bottom to top:

```
Layer 5: Application Layer
  └─ User examples, tutorials, application code
      └─ Uses rclcpp/rclpy APIs

Layer 4: Client Libraries
  ├─ rclcpp (C++ client library, modern C++ features)
  ├─ rclpy (Python client library, Pythonic API)
  ├─ rclrs (Rust client library, community-maintained)
  ├─ ros2cli (command-line tool set)
  ├─ ros2 launch (launch system framework)
  └─ rosbag2 (message recording and playback)

Layer 3: Core Infrastructure
  ├─ rcl (C core implementation: nodes, pub/sub, services, timers, graph API)
  ├─ rmw (ROS Middleware Interface — abstract middleware interface)
  └─ rmw_implementation (runtime RMW selection)

Layer 2: Middleware Implementations
  ├─ Fast DDS (eProsima, Apache 2.0, default RMW)
  ├─ Cyclone DDS (Eclipse, EPL 2.0, focused on deterministic low latency)
  ├─ Connext DDS (RTI, commercial license, industrial grade)
  ├─ GurumDDS (GurumNetworks, commercial license, embedded)
  └─ Zenoh (Eclipse, EPL 2.0, binary release since Kilted)

Layer 1: Build & Support
  ├─ ament (CMake build system + code quality tools)
  ├─ colcon (multi-package build tool)
  └─ vendor packages (such as spdlog, yaml-cpp, console_bridge, etc.)
```

### 2.3 Communication Modes

ROS2 defines four communication primitives:

#### 2.3.1 Topic — asynchronous publish/subscribe

- **Communication mode**: publisher → subscriber, one-to-many
- **Data flow**: continuous streaming data (sensor data, state estimation, control commands)
- **Synchrony**: asynchronous
- **Feedback**: none
- **QoS configurable**: yes (reliable/best-effort, durability, deadline, lifespan, etc.)
- **Typical scenarios**: LiDAR point cloud (10Hz), camera image (30Hz), IMU data (100Hz)
- **Underlying implementation**: DDS DataWriter / DataReader communicate over the RTPS protocol
- **Message types**: defined through `.msg` files, rosidl generates language bindings

##### Complete path of Topic communication (taking C++ as an example):
```
Application:  rclcpp::Publisher::publish(msg)
    ↓
rcl:         rcl_publish()
    ↓
rmw:         rmw_publish()
    ↓
DDS:         DataWriter::write(sample)
    ↓
RTPS:        RTPS Writer sends DATA submessage
    ↓
Network:     UDP multicast / unicast (depending on QoS)
    ↓
RTPS:        RTPS Reader receives DATA submessage
    ↓
DDS:         DataReader::take()
    ↓
rmw:         rmw_take()
    ↓
rcl:         rcl_take()
    ↓
Application: rclcpp::Subscription::callback(msg)
```

#### 2.3.2 Service — synchronous request/response

- **Communication mode**: client → server, one-to-one
- **Data flow**: single request-response
- **Synchrony**: synchronous
- **Feedback**: none
- **Typical scenarios**: triggering calibration, querying parameters, performing one-off operations

#### 2.3.3 Action — long-running goal-oriented task

- **Communication mode**: client → server, with progress feedback and cancellation capability
- **Data flow**: goal → continuous feedback → final result
- **Synchrony**: asynchronous
- **Feedback**: periodic progress feedback + cancellable
- **Typical scenarios**: navigating to a goal point, robotic arm trajectory execution, autonomous exploration

#### 2.3.4 Parameter — configuration management

- **Communication mode**: get/set operations based on Service
- **Typical scenarios**: PID parameter tuning, controller configuration, node name/namespace
- **Parameter types**: bool, int, double, string, byte[], arrays of these types
- **Declaration method**: the node declares parameter descriptions at initialization (name, type, description, range constraints)
- **Dynamic parameters**: supports runtime parameter change callbacks (`on_set_parameters_callback`)
- **Parameter events**: parameter changes trigger event publication, which other nodes can subscribe to

#### 2.3.5 Node — computational unit

- A node is the most basic computational unit in ROS2
- Each node is an independent process (or a thread in a component container)
- Single responsibility: one LiDAR driver, one path planner, one motor controller
- Node namespace: supports hierarchical naming (`/robot1/lidar/scan`)
- Inter-node communication: decoupled through Topic / Service / Action

#### 2.3.5 Communication Mode Selection Matrix

| Usage scenario | Primitive | Synchronous? | Feedback? | Typical example |
|---------|------|-------|-------|---------|
| Continuous sensor data stream | Topic | No | No | LiDAR, camera |
| One-off hardware query | Service | Yes | No | Trigger calibration, status query |
| Long-running robot task | Action | No | Yes | Navigate to goal, grasp object |
| Parameter configuration | Parameter | Yes | No | PID parameter tuning |
| System-level event | Topic | No | No | Emergency stop, state change |

### 2.4 TF (Coordinate Transformation)

- **tf2**: time-aware coordinate transformation library
- Maintains a tree of transformation relationships between coordinate frames, with time buffering
- Static transform and dynamic transform
- Publication rate examples: `/tf` topic 100Hz, `/tf_static` published only on change
- Core capability: transformation computation between any two coordinate frames at any point in time

### 2.5 QoS (Quality of Service) Policies

ROS2's QoS is a core capability provided by DDS, configured independently per endpoint:

| QoS policy | Options | Description |
|---------|-------|------|
| **History** | Keep Last / Keep All | Keep the latest N / keep all messages |
| **Depth** | Integer (default 10) | Number of messages retained in Keep Last mode |
| **Reliability** | Best Effort / Reliable | Best-effort delivery / reliable delivery |
| **Durability** | Volatile / Transient Local | No persistence / replay to late-joining subscribers |
| **Deadline** | Duration | Maximum interval between message publications |
| **Lifespan** | Duration | Time for which a message is valid in the system |
| **Liveliness** | Automatic / Manual | Automatic detection / manual reporting of node liveness |

**Important constraint**: the QoS of Publisher and Subscriber must be compatible, otherwise communication cannot be established. Incompatible QoS configuration is one of the most common causes of silent communication failure in ROS2.

#### QoS Compatibility Matrix

The QoS of Publisher and Subscriber must be compatible to establish communication. The compatibility rules are as follows:

| QoS policy | Compatibility condition |
|---------|------|
| Reliability | Publisher ≥ Subscriber |
| Durability | Publisher ≥ Subscriber |
| Deadline | Publisher ≤ Subscriber |
| Liveliness | Publisher ≥ Subscriber |

**Note**: incompatible QoS configuration is the most common problem in ROS2 — P/S silently fail to connect.

#### Impact of QoS on Architecture

- **Best Effort + Volatile**: lowest latency, suitable for high-frequency sensors (LiDAR, IMU)
- **Reliable + Transient Local**: late joiners also receive data, suitable for maps/configuration
- **Deadline**: detect dropped nodes
- **Liveliness**: distributed system health monitoring

### 2.6 Node Lifecycle Management (Lifecycle)

ROS2 introduces the Managed Node model, defining 4 main states and explicit state transitions:

```
Unconfigured
  └─ configure() → Inactive
       ├─ activate() → Active
       ├─ deactivate() → Inactive
       └─ cleanup() → Unconfigured
            └─ shutdown() → Finalized
```

**Key value**:
- Sensors and hardware must complete initialization before the controller starts
- Supports ordered startup and shutdown sequences
- Error recovery (can return to Unconfigured from the ERROR state)
- The entire Nav2 stack uses Lifecycle management

### 2.7 Executor Model

The ROS2 Executor is responsible for callback scheduling:

| Executor type | Threads | Characteristics | Applicable scenario |
|---------------|-------|------|---------|
| SingleThreadedExecutor | 1 | Best determinism, no contention | Real-time control nodes |
| MultiThreadedExecutor | N | Parallel callback processing | Perception data fusion |
| StaticSingleThreadedExecutor | 1 | Static allocation, avoids runtime overhead | High-performance scenarios |

**Known issues**:
- The default MultiThreadedExecutor provides no rate-monotonic scheduling guarantee
- Priority inversion can occur under high callback load
- Widely criticized in academic literature

### 2.8 Composable Nodes (Node Composition)

#### Composable Node Implementation Principles

Component pattern: multiple nodes in the same process, communicating through shared memory
Loading method: static linking at compile time / dynamic loading via pluginlib
Applicable scenario: sensor-controller pipelines that require low latency
Limitation: currently only C++ is supported

- Multiple nodes can be loaded in the same process, communicating through shared memory
- Supports four composition modes: compile time, link time, load time, and runtime
- Reduces IPC overhead, improves throughput
- Currently only C++ is supported

### 2.9 Supported Hardware and Platforms

| Dimension | Support |
|------|---------|
| **Operating system** | Ubuntu 22.04/24.04 (main platform), Windows 10/11, macOS, Debian, RHEL |
| **Real-time OS** | QNX, VxWorks, Xenomai, PREEMPT_RT-patched Linux |
| **MCU** | FreeRTOS, Zephyr, NuttX via micro-ROS (minimum 50KB RAM) |
| **CPU architecture** | x86_64, ARM64, ARM32 |
| **DDS hardware acceleration** | Some DDS implementations support DDSI-RTPS over shared memory and RDMA |

### 2.10 Programming Language Support

| Language | Client library | Maturity | Description |
|------|---------|-------|------|
| C++ | rclcpp | **First-class** | Supports all features, real-time pipeline |
| Python | rclpy | **First-class** | Supports all features, but performance limited by the GIL |
| Rust | rclrs | Community-maintained | Developing rapidly, has ZeroDDS pure-Rust RMW |
| C | micro_ros | Embedded scenarios | MCU-specific |
| Others | Various community bindings | Experimental | See ros2 documentation |

---

## 3. Functionality Overview

### 3.1 Main Functional Modules

#### 3.1.1 Nav2 (Navigation2) — navigation framework

ROS2's production-grade navigation framework, replacing ROS1's `move_base`:

- **Architecture**: modular, plugin-based architecture based on behavior trees (BehaviorTree.CPP)
- **Core servers**:
  - **Planner Server**: global path planning (NavFn Dijkstra/A*, Smac Planner 2D/Hybrid-A*/Lattice, Theta*)
  - **Controller Server**: local trajectory control (DWB, Regulated Pure Pursuit, MPPI, TEB)
  - **Recovery Server**: recovery behaviors (spin, back_up, wait)
  - **Waypoint Follower**: multi-waypoint task execution
- **Lifecycle management**: all servers use Lifecycle nodes
- **Cost maps**: global cost map + local cost map, supporting multi-layer overlay

#### 3.1.2 MoveIt2 — motion planning framework

- The standard framework for robotic arm motion planning
- Provides inverse kinematics solvers, collision-aware path planning, grasp generation
- Trajectory execution integrated with real-time control
- Supports all mainstream industrial robotic arm platforms (UR, FANUC, ABB, KUKA, Franka Emika)
- Robots described through URDF/XACRO models

#### 3.1.3 ros2_control — real-time control framework

- Unified hardware interface abstraction layer
- Core components:
  - **Controller Manager (CM)**: manages the controller lifecycle, executes the control loop
  - **Resource Manager (RM)**: abstracts physical hardware, loads hardware component plugins
  - **Hardware Interface**: `SystemInterface`, `ActuatorInterface`, `SensorInterface`
  - **Controller Interface**: `ControllerInterface` base class
- **Control loop pipeline**: `read() → update() → write()`
  - `read()`: read state values from hardware
  - `update()`: controllers compute outputs from state and reference values
  - `write()`: write command values to hardware
- **Supports different update rates for different hardware components** (via the `rw_rate` parameter)
- **Real-time thread**: the control loop runs on the RT thread, ROS communication runs on non-RT threads

#### ros2_control Hardware Interface Lifecycle

Each hardware component follows a strict lifecycle:
on_init → parse URDF parameters
on_configure → open communication ports
on_activate → enable the driver, zero the encoder
read → read state from hardware (RT thread)
write → send commands to hardware (RT thread)
on_deactivate → send zero velocity, disable the driver
on_cleanup → close ports, release resources

Hardware interface types:
- SystemInterface: complete robot system (multiple joints)
- ActuatorInterface: single-degree-of-freedom actuator
- SensorInterface: sensor (read-only)

Real-time constraints:
- read/write execute on the SCHED_FIFO RT thread
- Must not allocate dynamic memory or block
- Typical periods: 100Hz=10ms, 1kHz=1ms
- The default 16ms latency timer of a USB serial port may exceed the entire period

Error handling:
- return ERROR → the controller stops
- Single dropped frames are buffered with a counter (ERROR is returned only after 5 consecutive occurrences)

#### 3.1.4 micro-ROS — embedded ROS2

- Extends ROS2 communication down to the MCU level
- Supports FreeRTOS, Zephyr, NuttX
- Runs with as little as 50KB RAM
- Supports publisher, subscriber, service, parameter, action
- Lightweight DDS implementation based on Zenoh-pico or Cyclone DDS

#### 3.1.5 Gazebo — simulation environment

- Gazebo Harmonic (released 2024) replaces Gazebo Classic
- Modular architecture: improved physics engine, rendering, sensor simulation
- Deep integration with ROS2 (`gazebo_ros_pkgs`)

#### 3.1.6 Other Key Modules

| Module | Function |
|------|------|
| **RViz2** | 3D visualization tool (robot model, sensor data, paths, maps) |
| **rqt** | GUI framework and plugins (rqt_graph, rqt_plot, rqt_reconfigure) |
| **rosbag2** | Message recording and playback (MCAP format support) |
| **ros2_tracing** | Low-level runtime analysis tracing |
| **SROS2** | Security: authentication, encryption, access control (DDS-Security) |
| **ros2cli** | Command-line tool set (ros2 topic, ros2 service, ros2 node, etc.) |
| **ros2 launch** | Multi-node launch system |
| **ros2 param** | Parameter management |
| **image_transport** | Image transport optimization |
| **tf2** | Coordinate transformation library |

### 3.2 Key Workflows

#### 3.2.1 Hardware Integration and Control Loop

```
┌─────────────────────────────────────────────────────┐
│  Controller Manager (real-time thread)               │
│                                                      │
│  while (running) {                                   │
│    read()     ← read state from hardware             │
│    update()   ← controller computes output (PID/MPC) │
│    write()    ← write commands to hardware           │
│    sleep(period)                                     │
│  }                                                   │
│                                                      │
│  (non-real-time thread) ROS communication:           │
│                /cmd_vel → realtime buffer            │
│                /joint_states ← realtime buffer       │
└─────────────────────────────────────────────────────┘
```

#### 3.2.2 Distributed Multi-Robot Deployment

```
┌─────── Robot 1 ───────┐    ┌─────── Robot 2 ───────┐
│  Node A ─── Topic ─── Node B │  │  Node C ─── Topic ─── Node D │
│        │                          │        │                     │
│    DDS Domain 1               │    DDS Domain 2              │
└─────────────────────────┘    └─────────────────────────┘
         │                              │
         └────────── Router/Firewall ───┘
                    │
              Zenoh/DDS Bridge
```

### 3.3 Extension Mechanisms and Package Management

- **Package**: the basic unit of ROS2, containing nodes, launch files, configuration
- **Package management tools**: `colcon` (build), `rosdep` (dependency management)
- **Plugin mechanism**: `pluginlib` for runtime dynamic plugin loading
- **IDL (Interface Definition Language)**: `.msg` (message), `.srv` (service), `.action` (action) files
- **Package registry**: index.ros.org, thousands of packages available

---

## 4. Current State and Ecosystem

### 4.1 Current Versions

| Distribution | Release date | Type | Support end | Key features |
|-------|---------|------|---------|---------|
| ROS2 Humble Hawksbill | 2022-05 | LTS | 2027-05 | Stable LTS, Kernel 5.15+ |
| ROS2 Iron Irwini | 2023-05 | Standard | 2024-11 | Transitional release |
| **ROS2 Jazzy Jalisco** | **2024-05** | **LTS** | **2029-05** | **Currently recommended LTS, Ubuntu 24.04** |
| ROS2 Kilted Kaiju | 2025-05 | Standard | 2026-11 | Latest release, Zenoh as one of the default RMWs |
| ROS2 Rolling Ridley | Rolling | Rolling | N/A | Development release, continuously integrates the latest features |

### 4.2 Activity Metrics

| Metric | Value (as of 2026) |
|------|-----------------|
| GitHub repositories | 200+ (ros2 organization) |
| Community packages | 2,000+ (index.ros.org) |
| GitHub Stars (ros2) | 8,000+ |
| Annual downloads | Tens of millions |
| Active contributors | Hundreds (Open Robotics + various companies + community) |
| User base | Hundreds of thousands of developers worldwide |

### 4.3 Ecosystem

| Category | Main components |
|------|---------|
| **Simulation** | Gazebo (official), Webots, CoppeliaSim, NVIDIA Isaac Sim |
| **Visualization** | RViz2, Foxglove Studio, PlotJuggler |
| **Navigation** | Nav2, Cartographer, SLAM Toolbox |
| **Manipulation** | MoveIt2, roboception, pilz_industrial_motion |
| **Control** | ros2_control, ros2_controllers (PID, diff_drive, joint_trajectory) |
| **Perception** | image_pipeline, depth_image_proc, point_cloud_transport |
| **Localization** | AMCL, NDT, robot_localization |
| **Security** | SROS2, DDS-Security |
| **Debugging** | rqt, ros2_tracing, rosbag2, Foxglove |
| **Embedded** | micro-ROS, micro_ros_arduino, Zephyr integration |
| **Autonomous driving** | Autoware (complete autonomous driving stack based on ROS2) |
| **Industrial** | ROS-Industrial (ROS-I), OPC UA integration |

### 4.4 Latest Development Trends

1. **ROS2 fully replaces ROS1**: ROS1 Noetic reached EOL in May 2025, the industry has fully migrated to ROS2
2. **Zenoh as an RMW option**: since Kilted, Zenoh has become one of the binary-released RMWs, adapting to WAN and cloud robotics scenarios
3. **rmw_unix_socket_cpp experimental version**: an RMW implementation using pure AF_UNIX datagrams, outperforming DDS at the 200-node scale
4. **Cloud robotics**: ROS2 deployment with Kubernetes and Docker containers is increasingly mature
5. **AI integration**: ROS2 integration with ML inference is getting tighter (ROS2 + TensorRT, ONNX Runtime)
6. **Safety certification**: ROS2's ongoing investment in functional safety (IEC 61508, ISO 26262)
7. **ROS 2 and ROS 1 bridge**: ros1_bridge supports topic and service bridging

---

## 5. Market Positioning

### 5.1 Main Application Industries

| Industry | Application scenario | Adoption rate |
|------|---------|-------|
| **Academic research** | Algorithm validation, prototyping, paper experiments | Extremely high (>90% of robotics labs use it) |
| **Mobile robots (AMR/AGV)** | Warehouse logistics, indoor delivery, inspection | High (Nav2 is the de facto standard) |
| **Industrial robotic arms** | Sorting, assembly, welding, painting | Medium-high (ROS-Industrial + MoveIt2) |
| **Autonomous driving** | Perception, planning, control | Medium (Autoware is based on ROS2) |
| **Service robots** | Cleaning, guidance, food delivery | High |
| **UAV/UGV** | Inspection, mapping, search and rescue | Medium (PX4-ROS2 bridge) |
| **Medical robots** | Surgical assistance, rehabilitation | Low (strict safety certification requirements) |
| **Space/extreme environments** | Planetary exploration, deep-sea operations | Low (but growing, NASA has evaluations) |

### 5.2 Competitor Comparison

| Comparison dimension | ROS2 | CyberRT (Baidu Apollo) | LCM (Lightweight Communications) | YARP | dora-rs |
|---------|------|----------------------|-----------------------------------|------|---------|
| **Communication model** | Topic/Service/Action | Channel/Service/Reader | Pub/Sub | Port/Channel | Dataflow graph |
| **Transport layer** | DDS / Zenoh | DDS (customized Fast DDS) | UDP Multicast | TCP/UDP | Zenoh SHM + shared memory |
| **Real-time performance** | Partial (PREEMPT_RT + tuning) | High (optimized for autonomous driving) | Low | Low | High (Rust core + zero-copy) |
| **Ecosystem scale** | Very large (2000+ packages) | Medium (Apollo scenarios) | Very small | Small (humanoid robots) | Early stage (growing fast) |
| **Multi-language** | C++, Python, Rust | C++, Python | C, Python, Java | C++, Python | Rust, Python, C, C++ |
| **Safety certification** | Partial (SROS2) | Partial (Apollo safety) | None | None | None |
| **Community size** | Very large (hundreds of thousands of developers) | Medium (Baidu ecosystem) | Very small | Small | Small (but active) |

### 5.3 Market Influence

- **De facto robotics middleware standard**: used by the vast majority of robotics research, startups, and some industrial scenarios
- **Academic citations**: the ROS paper has been cited more than 10,000 times
- **Commercialization**: several companies offer commercial products and support based on ROS2 (such as Apex.AI's Apex.OS, Canonical's ROS2 support)
- **Government projects**: NASA, ESA, the US Department of Defense and others all have ROS2-based projects

---

## 6. Product Highlights

### 6.1 Distributed Advantages Brought by the DDS Middleware

ROS2's most fundamental architectural change is switching from ROS1's centralized Master model to the DDS distributed model:

- **No single point of failure**: nodes discover each other peer-to-peer via DDS's SPDP (Simple Participant Discovery Protocol) and SEDP (Simple Endpoint Discovery Protocol)
- **Automatic discovery**: nodes automatically discover each other on the network, no centralized name service needed
- **QoS control**: each topic can independently configure reliability, durability, deadline, and other policies
- **Multi-vendor interoperability**: through the OMG DDS standard, implementations from different vendors can interoperate
- **Security integration**: DDS-Security provides authentication, encryption, access control

**But DDS also brings complexity**:
- Complex configuration (10+ QoS parameters, XML configuration files)
- O(N²) discovery storm at large-scale deployments (noticeable at 200+ nodes)
- DDS multicast discovery is unreliable across WiFi/WAN
- Limited service interoperability between different vendors

### 6.2 RMW Abstraction Layer

Through the RMW (ROS Middleware Interface) abstraction layer, ROS2 decouples the communication implementation from the upper-layer API:

```
Application Code (rclcpp/rclpy)
        │
        ▼
    rcl (C Client Library)
        │
        ▼
    rmw (Abstract Interface)
        │
        ├── rmw_fastrtps_cpp (Fast DDS)
        ├── rmw_cyclonedds_cpp (Cyclone DDS)
        ├── rmw_connextdds (Connext DDS)
        ├── rmw_gurumdds_cpp (GurumDDS)
        └── rmw_zenoh_cpp (Zenoh)
```

**Core operations defined by the RMW interface**:
- `init() / shutdown()`: initialize/shut down
- `create_publisher() / create_subscription()`: create publisher/subscriber
- `create_service() / create_client()`: create service/client
- `publish() / take()`: publish/receive messages
- `set_qos() / get_qos()`: QoS configuration
- `wait_for_discovery()`: wait for discovery to complete

**Impact of RMW selection**:
- Switching RMW only changes the environment variable `RMW_IMPLEMENTATION`
- Latency, throughput, and memory footprint differ significantly between RMWs
- Cyclone DDS: low latency, good determinism, high resource efficiency
- Fast DDS: feature-rich, default RMW, good community support
- Zenoh: WAN-friendly, lightweight, simple configuration

### 6.3 The read→update→write Pipeline of ros2_control

The control loop design of ros2_control is an important reference for OpenDIADS:

```
Controller Manager's update() method:
  1. read()   → read state from all hardware components
  2. update() → invoke computation of all active controllers
  3. write()  → write commands to all hardware components

Hardware component interface:
  ┌─────────────────────────────────────────┐
  │  Hardware Component                     │
  │  ├─ on_init()       // init parameters  │
  │  ├─ on_configure()  // open ports       │
  │  ├─ on_activate()   // activate hw      │
  │  ├─ read()          // read state (RT)  │
  │  ├─ write()         // write cmd (RT)   │
  │  ├─ on_deactivate() // deactivate hw    │
  │  └─ on_cleanup()    // release resources│
  └─────────────────────────────────────────┘

Interface types:
  ├─ SystemInterface: complete robot system (multiple joints)
  ├─ ActuatorInterface: single-degree-of-freedom actuator
  └─ SensorInterface: sensor (read-only)
```

**Key design points**:
- `read()` and `write()` execute on the real-time thread and must not allocate memory or block
- State/command interfaces are exposed through pointers (`export_state_interfaces()` / `export_command_interfaces()`)
- Controllers obtain exclusive access to command interfaces through the `claim` mechanism
- Supports different hardware components running at different rates (the `rw_rate` parameter)
- State publication happens on non-real-time threads via `HardwareStatus` messages

### 6.4 Successful Application Cases

| Case | Domain | Description |
|------|------|------|
| **NASA VIPER lunar rover** | Space exploration | ROS2-based lunar rover navigation and manipulation system |
| **Amazon Robotics** | Warehouse logistics | Large numbers of AMRs use the ROS2 navigation stack |
| **Toyota HSR** | Service robots | Humanoid assistive robot, ROS2-driven |
| **Festo bionic robots** | Industrial | Bionic arm and mobile platform |
| **Autoware** | Autonomous driving | Complete open-source autonomous driving stack based on ROS2 |
| **Indy Autonomous Challenge** | Racing | Autonomous racing competition, ROS2 as middleware |
| **Boston Dynamics Spot SDK** | Quadruped robots | Interact with Spot through the ROS2 interface |
| **Universal Robots** | Industrial robotic arms | ROS2 driver package (ur_robot_driver) |

### 6.5 Observability and Debugging Capabilities

ROS2 provides a rich set of observability tools, which have reference value for OpenDIADS Runtime debugging:

#### ros2_tracing

- Kernel-space and user-space tracing based on LTTng (Linux Trace Toolkit Next Generation)
- Can capture: DDS message send/receive timings, Executor callback scheduling, node lifecycle events
- Supports CTF (Common Trace Format) output, can integrate with tools such as Trace Compass
- ROS2 Jazzy introduced middleware send/receive timestamp recording

#### Foxglove Studio

- Modern ROS2 visualization tool, supports web and desktop
- Live connection or playback from MCAP files
- Supports custom panels (3D scenes, charts, tables, maps)
- Can connect to ROS2's `/diagnostics` topic for health monitoring

#### rosbag2 + MCAP

- The MCAP (Middleware Capture) format replaced the traditional ROS2 bag format
- Supports zero-copy writes, arbitrary indexing, compression
- Deep integration with Foxglove
- Can record DDS-level send/receive timestamps

#### Diagnostics and Monitoring

- `/diagnostics` topic: standardized device status reports (OK/WARN/ERROR/STALE)
- `diagnostic_updater`: C++ tool that periodically publishes diagnostic information
- `diagnostic_aggregator`: aggregates multiple diagnostic sources into system-level status
- HardwareStatus: status messages of ros2_control hardware components (temperature, voltage, error codes)

### 6.6 Safety and Security

#### SROS2 (Secure ROS 2)

SROS2 is ROS2's security framework, based on the DDS-Security standard:

- **Authentication**: PKI (public key infrastructure), X.509 certificates
- **Encryption**: DDS transport-layer encryption
- **Access Control**: fine-grained control based on permission files

  - Control which nodes can publish/subscribe to which topics
  - Control which nodes can call which services
  - Access policies based on Node Identity

**Security architecture**:

Security Enclave
  ├── identity certificate
  ├── permissions file
  │    ├── allow rules (publish, subscribe, service, action)
  │    └── deny rules
  └── governance file
       ├── encryption settings
       ├── discovery protection
       └── access control

**Applicable scenarios**:

- Multi-robot system isolation (different robots use different security enclaves)
- Industrial scenarios that need to prevent unauthorized access
- Safety-critical systems that need auditing and access control

### 6.7 ROS2 Practice in Industrial Scenarios

#### ROS-Industrial (ROS-I)

- ROS2 extensions specifically aimed at industrial automation
- Provides industrial robot drivers (ABB, FANUC, KUKA, Universal Robots, etc.)
- Industrial communication protocol bridging (EtherCAT, CANopen, Modbus, OPC UA)
- Industrial safety standards (IEC 61508 compatibility exploration)
- Supports point-to-point (P2P) and continuous path (CP) motion

#### PLC Integration

The integration of PLC (programmable logic controller) with ROS2 in industrial facilities is a key challenge:

- **Paradigm difference**: ROS2's DDS publish/subscribe model vs the PLC's cyclic scan execution model
- **Bridging options**:
  - OPC UA bridge (ROS2-OPC UA integration)
  - Modbus TCP bridge
  - EtherCAT slave simulation
- **OpenDIADS reference**: OpenDIADS's Runtime needs to handle similar industrial protocol integration
  ROS2-Industrial's bridging approach is worth referencing

#### Containerized Deployment

- Docker containers have become the standard deployment method for ROS2 applications
- Multi-stage builds: minimize image size, separate build and runtime dependencies
- Docker Compose multi-container orchestration
- Kubernetes cluster management (K8s + ROS2 automatic discovery challenges)
- Combined with the Zenoh RMW, better suited to cloud-native deployment
---

## 7. Reference Value for OpenDIADS

### 7.1 Comparative Analysis of the RMW Abstraction Layer and OpenDIADS amw

ROS2's RMW and OpenDIADS's amw (OpenDIADS Middleware) are highly similar in design philosophy; the core goal of both is to **decouple the communication implementation from the upper-layer API**.

| Comparison dimension | ROS2 RMW | OpenDIADS amw (planned) |
|---------|---------|-------------------|
| **Abstraction layer position** | Between rcl and the DDS implementation | Between the HAL core and transport backends |
| **Core interfaces** | publish/subscribe, request/reply | HalTransport + HalDiscovery + HalQoS |
| **Transport backends** | Fast DDS, Cyclone DDS, Zenoh, Connext | amw_inproc (Phase 1), amw_zenoh (Phase 2) |
| **QoS abstraction** | Exposed through DDS QoS | HalQoS three dimensions (deadline/liveliness/security_domain) |
| **Discovery mechanism** | Through DDS SPDP/SEDP | HalDiscovery interface, replaceable |
| **Runtime switching** | Through the environment variable `RMW_IMPLEMENTATION` | To be confirmed |
| **Replaceability** | Application code needs no modification | Design goal: application code needs no modification |

**Lessons OpenDIADS can borrow**:
- The RMW C-language interface design (`rmw.h`) is a production-proven abstraction pattern
- The runtime selection mechanism for RMW switching (environment variable + dynamic library loading)
- The RMW implementations' Quality Declaration and buildfarm testing
- **Avoid**: the excessive complexity of DDS QoS (a common problem in the ROS2 community); OpenDIADS's HalQoS keeping three minimal dimensions is the right choice

### 7.2 Communication Model Comparison

| OpenDIADS primitive | ROS2 equivalent primitive | Similarity | Difference |
|--------------|--------------|--------|------|
| **Signal** (single-writer multi-reader latest-value overwrite) | Topic (publish/subscribe) | High: one-to-many asynchronous communication | Signal emphasizes latest-value overwrite (last-value), Topic has Keep Last/Keep All options |
| **StreamChannel** (multi-writer multi-reader buffered queue) | Topic (with reliable QoS) | Medium: buffered message queue | StreamChannel has an explicit queue policy, ROS2 controls it through QoS depth |
| **RPC** (remote procedure call) | Service (request/response) | High: synchronous request-response | RPC is closer to function-call semantics |
| No direct equivalent | Action (long-running goal-oriented task) | — | OpenDIADS does not treat Action as an independent primitive; it is realized by combining RPC + StreamChannel |

**Key differences**:
- ROS2's Action is an independent first-class primitive; OpenDIADS covers it with RPC + StreamChannel
- ROS2's Topic has rich QoS configuration (10+ dimensions); OpenDIADS's HalQoS has only three dimensions
- ROS2 achieves automatic discovery through DDS; OpenDIADS's HalDiscovery is still in design

### 7.3 Reference of the read→update→write Pipeline of ROS2 control

The real-time control loop design of ros2_control is an important reference for the OpenDIADS Runtime:

| OpenDIADS concept | ROS2 control counterpart | Reference value |
|-------------|------------------|---------|
| RT thread scheduling | linuxcnc explicit function list | Existing decision D13, combining LinuxCNC + ROS2 control + OpenPLC + dora-rs |
| Hardware abstraction layer HAL | ros2_control HardwareInterface | High: `read()/write()` pipeline + `on_init/on_configure/on_activate` lifecycle |
| Config Barrier | ros2_control's lifecycle management | Existing decision D17, Config Barrier + LockLevel |
| Controller interface | ControllerInterface + command interfaces | The `claim` exclusive mechanism of command interfaces is worth referencing |
| Different update rates | `rw_rate` parameter | Supports different rates for different hardware components, OpenDIADS can reference |

**Concrete portable designs**:
1. **State/command interface separation**: the separation design of `state_interfaces` (read-only) and `command_interfaces` (read-write)
2. **Real-time thread safety**: data transfer from non-RT threads (ROS communication) to the RT thread (control loop) via realtime buffer
3. **Hardware lifecycle**: `on_init → on_configure → on_activate → read/write → on_deactivate → on_cleanup`
4. **Error handling**: `return_type::ERROR` returned from `read()/write()` triggers controller stop, avoiding sending commands to failed hardware

### 7.4 Other Modules Worth Borrowing from ROS2

| Module | Reference value | Applicability |
|------|---------|-------|
| **tf2** (coordinate transformation) | Time-buffered coordinate transformation library | High: OpenDIADS's Simulator and Studio may need coordinate management |
| **rosbag2** (record/playback) | Message recording and playback | Medium: useful for debugging and test scenarios |
| **SROS2** (security) | DDS security authentication and encryption | Medium: reference for OpenDIADS's HalQoS security_domain |
| **pluginlib** (plugin mechanism) | Runtime dynamic plugin loading | High: reference for OpenDIADS's hardware component and controller loading mechanism |
| **Lifecycle nodes** | 4-state management | High: reference for OpenDIADS's Runtime node management |
| **Executor model** | Callback scheduling | Medium: D13 has determined a hybrid thread scheduling strategy |
| **Launch system** | Multi-node launch | Medium: possibly referenced by OpenDIADS Studio IDE |
| **colcon/ament** | Build system | Low: OpenDIADS targets a different language (Rust core) |

### 7.5 Known ROS2 Issues to Avoid

1. **DDS configuration complexity**: 10+ QoS parameters lead to the "incompatible QoS silently fails to communicate" problem → OpenDIADS keeps HalQoS at three dimensions
2. **Executor priority inversion**: problems with the default MultiThreadedExecutor → OpenDIADS designs explicit hybrid thread scheduling
3. **Discovery storm**: the performance bottleneck of DDS O(N²) discovery in large-scale node deployments → OpenDIADS's amw can design a more efficient discovery mechanism
4. **Python performance bottleneck**: rclpy's GIL limitation → OpenDIADS's Rust core + multi-language node design
5. **IDL code generation**: .msg/.srv files require compile-time code generation → OpenDIADS's FlatBuffers approach is more flexible

### 7.6 Lessons from the DDS Discovery Mechanism

ROS2's DDS discovery has exposed multiple problems in large-scale deployments:

| Problem | Manifestation | Root cause | OpenDIADS countermeasure |
|------|------|------|-------------|
| Discovery Storm | At 200+ nodes, 30% of nodes fail to come online | The O(N²) discovery protocol of DDS SPDP/SEDP | Design a more efficient HalDiscovery interface |
| Unreliable over WiFi/WAN | Frequent disconnects when robots connect over 4G | DDS multicast discovery is designed for LAN environments | Use the Zenoh routing protocol for cross-network communication |
| Complex configuration | 10+ QoS parameters are easy to misconfigure | The feature richness of the DDS specification | HalQoS keeps three minimal dimensions |
| Cross-vendor interoperability | Known interoperability issues between Fast DDS and Cyclone services | Implementation differences in the RPC portion of the DDS specification | Keep the RPC protocol implementation simple and explicit |

### 7.7 Lessons from the Executor and Thread Scheduling

ROS2's Executor model provides both reference and warnings for OpenDIADS's thread scheduling design:

**Lessons to borrow**:

1. **StaticSingleThreadedExecutor**: a single-threaded executor pattern suitable for deterministic control
2. **Callback Groups**: manage callbacks in groups, avoiding interference between tasks of different priorities
3. **realtime buffer**: a safe data transfer pattern from non-RT threads to the RT thread

**Problems to avoid**:

1. **Priority inversion**: under high load, the default MultiThreadedExecutor lets low-priority callbacks block high-priority callbacks
2. **Dynamic memory allocation**: ROS2 message serialization/deserialization allocates memory in the callback path, increasing non-deterministic latency
3. **GIL limitation**: rclpy's Python callbacks are limited by the GIL and cannot use multiple cores

OpenDIADS's D13 decision (four-system hybrid thread scheduling) already incorporates these lessons:
- RT thread = LinuxCNC explicit function list + ROS2 control's read→update→write pipeline
- I/O communication = OpenPLC scan barrier
- Streaming data = dora-rs event-driven I/O thread
- Does not use the DDS built-in thread model, avoiding O(N²) discovery overhead

### 7.8 Philosophical Comparison of Communication Model Design

ROS2 and OpenDIADS have fundamental differences in the design philosophy of communication primitives:

| Dimension | ROS2 | OpenDIADS |
|------|------|---------|
| Number of primitives | 4 (Topic/Service/Action/Parameter) | 3 (Signal/StreamChannel/RPC) |
| Action handling | Independent first-class primitive (goal/result/feedback/cancel) | Through RPC + StreamChannel combination |
| QoS dimensions | 10+ policy dimensions | 3 minimal dimensions (deadline/liveliness/security_domain) |
| Discovery mechanism | DDS SPDP/SEDP automatic discovery | HalDiscovery replaceable interface |
| Message types | .msg files + compile-time code generation | FlatBuffers runtime parsing |
| Transport layer | DDS abstracted as rmw (replaceable) | amw abstraction (inproc → zenoh) |
| Serialization | CDR (Common Data Representation) | Apache Arrow / FlatBuffers |
| Real-time guarantees | Depends on PREEMPT_RT + tuning | Rust core zero-copy path by default |

**Core difference**:

- ROS2 pursues **feature richness**: many QoS policies, many communication primitives, DDS standard internationalization
- OpenDIADS pursues **minimal orthogonality**: three primitives orthogonally cover all scenarios, three QoS dimensions are minimally sufficient
- Both aim to decouple the communication implementation from the upper-layer application, but the abstraction level and complexity differ

### 7.9 Summary: ROS2 Designs OpenDIADS Can Adopt

| Adoptable | Needs adaptation | Should avoid |
|---------|---------|---------|
| rmw abstraction layer pattern (reference prototype for amw) | rcl C core library (OpenDIADS implements in Rust) | DDS O(N²) discovery protocol |
| read→update→write control pipeline | Lifecycle node management (4 states vs Config Barrier) | The 10+ dimension complex configuration of DDS QoS |
| pluginlib plugin mechanism | State/command interface separation of hardware interfaces | The priority inversion problem of the Executor model |
| Thread-safety pattern of realtime buffer | Behavior trees (Nav2) for complex task orchestration | rclpy's GIL performance bottleneck |
| Layering of the topic→service→action communication model | Multi-language support (C++ + Python + Rust) | Compile-time IDL code generation |
| ros2_tracing observability | Containerized deployment patterns | Cross-vendor DDS interoperability dependency |

---

## Reference Resources

- [ROS2 Design documentation](https://design.ros2.org/)
- [ROS2 official documentation](https://docs.ros.org/)
- [ROS2 GitHub](https://github.com/ros2)
- [ros2_control documentation](https://control.ros.org/)
- [Nav2 documentation](https://docs.nav2.org/)
- [MoveIt2 documentation](https://moveit.picknik.ai/)
- [ROS 2 Architecture Patterns](https://thomasthelliez.com/blog/ros-2-architecture-patterns-that-scale/)
- [Robotics Architecture Authority](https://roboticsarchitectureauthority.com/)
- [TSC-RMW-Reports](https://osrf.github.io/TSC-RMW-Reports/)