# 4DIAC

## 1. Product Profile

### 1.1 Full product name and vendor

- **Full product name**: Eclipse 4diac FORTE (4diac FORTE Runtime Environment)
- **Vendor / organization**: The 4diac project under the **Eclipse Foundation**, maintained jointly by several universities (TU Wien, RWTH Aachen, TU Braunschweig, etc.) and companies
- **First release year**: 2007 (initially a standalone open-source project); joined the Eclipse Foundation in 2014
- **Current version**: Continuously iterated; the core runtime is implemented in C++
- **Repository URLs**:
  - FORTE Runtime: https://github.com/eclipse-4diac/4diac-forte
  - 4diac IDE: https://github.com/eclipse-4diac/4diac-ide
  - 4diac FBE (build environment): https://github.com/eclipse-4diac/4diac-fbe
  - Official documentation: https://eclipse.dev/4diac/doc/
  - Project home page: https://eclipse.dev/4diac/4diac_forte/
- **GitHub Stars**: FORTE ~66, IDE ~60
- **Primary development languages**: C++ (FORTE Runtime), Java (IDE)

### 1.2 Product positioning and core value proposition

4diac FORTE is positioned as a **lightweight, portable IEC 61499 runtime environment**; its core value proposition is:

1. **An IEC 61499 standard implementation** — a complete implementation of the IEC 61499 distributed control system standard, supporting the event-driven execution model of Function Blocks (FBs)
2. **Extreme lightweighting** — designed for 16/32-bit embedded controllers, able to run on resource-constrained devices
3. **Distributed architecture** — supports distributed application deployment across devices, enabling genuinely distributed control
4. **Multi-protocol communication** — supports OPC UA, MQTT, Modbus TCP, openPOWERLINK and other industrial communication protocols
5. **Online reconfiguration** — supports online reconfiguration of applications at runtime without stopping the system

### 1.3 Target user groups

| User type | Typical scenario | Requirement profile |
|---------|---------|---------|
| Industrial automation engineer | Distributed control system development | IEC 61499 standard, distributed applications, event-driven control |
| Embedded system developer | Small PLC runtime implementation | Lightweight, portable, multi-platform support |
| Researcher | Validation of distributed control theory | Open architecture, extensible, active community |
| System integrator | Industrial system integration | Multi-protocol communication, standards compliance |
| Educator | Automation course teaching | Open source, standards-driven, teaching-friendly |

### 1.4 License model

- **License**: Eclipse Public License 2.0 (EPL 2.0)
- **Business model**: Fully open source, no commercial restrictions
- **Closed components**: None — FORTE, the IDE, the libraries and the example applications are all open source
- **OEM considerations**: EPL 2.0 is a business-friendly open-source license that permits proprietary derivative works

---

## 2. Technical Characteristics

### 2.1 Core architecture

4diac FORTE uses a **Function Block driven event execution model**, designed around the IEC 61499 standard.

```
+------------------------------------------------------------------------+
|                          Eclipse 4diac IDE                             |
|                     (Java / Eclipse framework)                         |
|  +--------------------+ +--------------------+ +--------------------+  |
|  |  Application Editor| | System Config Editor| |      FB Editor     |  |
|  +--------------------+ +--------------------+ +--------------------+  |
|                                Deploy                                  |
+------------------------------+-----------------------------------------+
|                        4diac FORTE Runtime                             |
|                   (C++ implementation, embedded)                       |
|  +--------------------+ +--------------------+ +--------------------+  |
|  |FB Execution Engine | |  Event Scheduler   | |    Comm Layer      |  |
|  +--------------------+ +--------------------+ +--------------------+  |
|  +--------------------+ +--------------------+ +--------------------+  |
|  |    Device Model    | |  Management Model  | |  Protocol Adapter  |  |
|  +--------------------+ +--------------------+ +--------------------+  |
|                        Hardware / OS interface                         |
+------------------------------------------------------------------------+
```

**Core components**:

- **CComLayer** — the communication layer class, implementing an abstraction of OSI network layers
- **CCommFB** — the communication Function Block, handling network I/O
- **External Event Handler** — external event handling, switching from a communication interrupt to the execution thread
- **Execution Engine** — the FB execution engine, handling the event-driven control flow

### 2.2 Communication architecture

The communication architecture of 4diac FORTE is a layered design; each layer implements one level in the OSI model.

**Network interface overview**:

```
CCommFB (Function Block Class)
    |
    |  openConnection / closeConnection / sendData / recvData
    v
CComLayer (Network Layer)
    |
    |  inter-layer communication
    v
CComLayer (lower layer)
    |
    v
Network Stack
    |
    v
Physical network
```

**Key class definitions (C++)**:

```cpp
// Base class for a network layer
class CComLayer {
public:
    EComResponse openConnection(char *paConnectionParams,
                                char *paRemainingConnectionID);
    EComResponse closeConnection(char *paConnectionID);
    EComResponse sendData(void *paData, unsigned int paSize);
    virtual EComResponse recvData(const void *paData,
                                  unsigned int paSize) = 0;
    virtual EComResponse processInterrupt() = 0;
};

// Communication Function Block
class CCommFB {
public:
    void interruptCommFB(CComLayer *paComLayer);
};
```

**Inter-layer communication mechanism**:

| Function | Caller | Purpose |
|------|--------|------|
| openConnection | CCommFB | Open a connection and configure the current layer |
| closeConnection | CCommFB | Close the connection |
| sendData | CCommFB | Send data; the lower layer handles it |
| recvData | Lower layer calls upper layer | Receive data, uploaded layer by layer |
| processInterrupt | CCommFB | Handle interrupts (connection errors, etc.) |

### 2.3 Network layer roles

Each layer can play one of three roles:

| Role | Description | Communication direction |
|------|------|---------|
| Top Layer | Interacts directly with CCommFB | Communicates only with the layer above |
| Middle Layer | Has both an upper and a lower layer | Bidirectional communication |
| Bottom Layer | Accesses the physical network directly | Communicates only with the layer above and is responsible for interrupts |

**Interrupt handling flow**:

1. The network raises an interrupt -> External Event Handler
2. External Event Handler -> notifies the bottom network layer
3. Bottom layer -> calls interruptCommFB() -> switches the thread to the FB execution thread
4. FB execution -> issues the processInterrupt() call
5. Bottom layer -> handles the interrupt -> recvData() uploads layer by layer
6. CCommFB -> receives the data and emits CNF+/IND+ signals

### 2.4 Device Model

The device model of 4diac FORTE defines the logical structure of a controller:

```
Device
  |
  |-- Resource
  |     |
  |     |-- ExecutionUnit
  |     |     |
  |     |     |-- Function Block
  |     |     |-- Function Block
  |     |
  |     |-- Resource
  |
  |-- Resource
```

**Key concepts**:
- **Device** — represents a physical controller or runtime environment
- **Resource** — a logical execution container holding a set of FBs and executors
- **Execution Unit** — the smallest execution unit, containing one or more FBs
- **Function Block** — the core execution element of IEC 61499

### 2.5 Supported hardware platforms

4diac FORTE supports a broad range of operating systems and hardware platforms:

| Platform type | Specific systems | Architecture |
|---------|---------|------|
| x86 family | Windows (i386/amd64), Linux (x86/amd64) | PC |
| ARM | Linux on ARM, BeagleBone, Raspberry Pi | Embedded |
| PowerPC | Linux on PPC, xScale | Embedded |
| Real-time OS | NetOS, eCos, rcX (Hilscher), vxWorks | RTOS |
| RTOS | FreeRTOS, Zephyr, ThreadX | RTOS |
| Industrial PLC | Bachmann M1 PLCs (via rcX) | Industrial |

**Cross-compilation support**:
- Cross-compilation is supported through CMake
- 4diac FBE (Build Environment) provides an automated cross-compilation environment
- Supports building multiple target platforms from a single host
- Built-in downloading and installation of cross-compilers

### 2.6 Communication protocol support

4diac FORTE supports several industrial communication protocols through its communication layers:

| Protocol | Implementation | Purpose |
|------|---------|------|
| Ethernet TCP/UDP | Native C++ implementation | Basic network communication |
| Modbus TCP | Uses libmodbus | Industrial sensor/actuator communication |
| OPC UA | Uses open62541 | Information model integration, cross-platform communication |
| MQTT | Uses Eclipse Paho | IoT messaging |
| openPOWERLINK | Native implementation (v1.8.0) | Real-time fieldbus |
| OPC DA | Uses the OPC Client library | Legacy OPC clients |
| RS232 | Native serial port implementation | Serial communication |
| FBDK ASN.1 | Encoding/decoding | Data serialization |

### 2.7 IEC 61499 Function Block types

4diac FORTE supports all FB types defined by IEC 61499:

| FB type | Abbreviation | Description | Implementation |
|---------|------|------|---------|
| Basic Function Block | BFB | Basic function block with user-defined logic | Exported as C code and compiled into FORTE |
| Composite Function Block | CFB | Composite function block composed of other FBs | Exported as C code and compiled into FORTE |
| Service Interface Function Block | SIFB | Service interface function block that defines an interface | Implemented by writing C code by hand |

**FB execution model**:

1. An external event reaches the FB (input event)
2. The FB executes its internal logic (the algorithm part)
3. The FB produces output events and data
4. The events propagate to the connected FBs
5. This repeats until all FBs have finished executing

### 2.8 Type system

On top of the IEC 61131-3 type system, FORTE adds the event types (Event Types) specific to IEC 61499:

| Event type | Description |
|---------|------|
| EVENT | Event signal with no data payload |
| CNF (Confirmed) | Confirmed event |
| IND (Indicate) | Indicate event |
| REQ (Request) | Request event |
| RSP (Response) | Response event |

**Event and data binding**:
Each Function Block can bind event ports and data ports. When an event fires, the values of the associated data ports are transferred with it.

### 2.9 Management Model

4diac FORTE supports all basic data types of IEC 61131-3 Edition 2:

| Data type | Description |
|---------|------|
| BOOL | Boolean value |
| BYTE | 8-bit unsigned integer |
| INT | 16-bit signed integer |
| DINT | 32-bit signed integer |
| LINT | 64-bit signed integer |
| WORD | 16-bit unsigned word |
| DWORD | 32-bit unsigned double word |
| REAL | 32-bit floating point number |
| LREAL | 64-bit floating point number |
| STRING | String |
| ARRAY | Array |
| STRUCT | Structure |

FORTE provides **automatic safe type conversion** during communication (e.g. INT -> REAL).

### 2.9 Management Model

The IEC 61499 standard defines a management model that lets tools (such as 4diac IDE) configure devices. 4diac FORTE implements the complete management interface:

**Management operations**:
- Deploy/undeploy applications
- Monitor FB status online
- Trigger external events
- Read/write FB data
- Device configuration management

**Local port concept**:
Each FORTE instance listens on one TCP port (default 61499); the IDE deploys and manages through that port.

---

## 3. Feature Overview

### 3.1 Main functional modules

**FB type registration mechanism**:
4diac FORTE uses a type registry (Type Registry) to manage all available Function Block types:

- Compile-time registration: BFB/CFB are exported as C code and then compiled into FORTE
- Runtime registration: SIFB are loaded through a dynamic library
- LuaJIT registration: the Dynamic Type Loader registers them dynamically at runtime

**Communication layer factory pattern**:
CComLayer instances are created through a factory method:

```cpp
// Factory method that creates a communication layer
static CComLayer* createCommunicationLayer(
    char paLayerIdentifier,
    CComLayer* paUpperLayer,
    CCommFB* paComFB
);
```

The factory method creates the layer stack recursively; the paLayerIdentifier parameter drives the selection and creation of layers.

**External Event Handler**:
The external event handler is a key component of FORTE, responsible for switching from a communication interrupt to the FB execution thread. It maintains an event queue and processes it by priority:

1. High priority: hardware interrupt events
2. Medium priority: timer events (cyclic execution)
3. Low priority: management command events

**Runtime core modules**:

| Module | Responsibility |
|------|------|
| FB execution engine | Executes the Function Block network and handles the event-driven control flow |
| Communication layer framework | CComLayer/CCommFB, handling network I/O |
| Device management | Device model management, resource configuration |
| Protocol adapters | Adaptation of OPC UA, Modbus, MQTT and other protocols |
| Network layer implementations | Communication implementations of the individual layers |

**IDE functional modules**:

| Module | Responsibility |
|------|------|
| Application editor | Create and edit IEC 61499 applications |
| System configuration editor | Configure devices and resources |
| FB editor | Create and edit Function Blocks |
| Deployment tool | Deploy applications to the FORTE runtime |

### 3.2 Key workflows

**Workflow: IEC 61499 application development and deployment**:

1. Create a Function Block (FB) in 4diac IDE
2. Connect FBs in the application editor to form an application network
3. Configure devices and resources in the system configuration editor
4. Export the FBs as C code (the export operation)
5. Add the exported C code to the FORTE source tree
6. Compile FORTE with CMake
7. Deploy the application to the running FORTE runtime
8. Monitor and debug application execution online

**Workflow: Distributed application deployment**:

1. Add multiple devices in the system configuration editor (one FORTE instance per device)
2. Assign a different local port to each device
3. Connect FBs across devices with dashed lines in the application editor
4. Add communication FBs (PUBLISH_X / SUBSCRIBE_X)
5. Configure the communication ID (e.g. 239.0.0.1:61000)
6. Start the FORTE instance of each device separately
7. Deploy the application from the IDE to all devices

### 3.3 Using communication FBs

**PUBLISH/SUBSCRIBE communication pattern**:

Device A (publisher) sends via PUBLISH_1 FB (ID: 239.0.0.1:61000)
Device B (subscriber) receives via SUBSCRIBE_1 FB (ID: 239.0.0.1:61000)

| Parameter | Value | Description |
|------|-----|------|
| QI | 1 | Quality of Information |
| ID | 239.0.0.1:61000 | Network protocol address (UDP multicast) |

### 3.4 Online reconfiguration

4diac FORTE supports online reconfiguration at runtime.

**Dynamic Type Loader**:
- Uses LuaJIT to load and interpret new FBs at runtime
- No need to recompile FORTE
- Set the resource configuration file to DynamicTypeLoad in the IDE
- Suitable for rapid prototyping

### 3.5 OPC UA deployment

1. Start FORTE with the -d OPCUA_DEV flag
2. Set the device ID to opc.tcp://localhost:4840 in the IDE
3. Configure the device as an OPC UA profile
4. Map Function Blocks to the device
5. Deploy the application to FORTE

### 3.6 Remote deployment

1. Compile FORTE on the target hardware
2. Deploy the executable to the PLC
3. Change the device address in the IDE to the IP address of the PLC
4. Start FORTE on the PLC
5. Deploy the application from the IDE to the PLC

### 3.7 Build environment (4diac FBE)

4diac FBE provides a complete cross-compilation infrastructure:

**Supported architectures**:
- x86_64 Linux
- ARM Linux (Raspberry Pi, BeagleBone)
- ARM RTOS (FreeRTOS, Zephyr)
- PowerPC
- x86 Windows

**FBE workflow**:

1. `git clone --recursive https://github.com/eclipse-4diac/4diac-fbe`
2. Configure the target platform (edit the configuration file)
3. Run `./compile.cmd` (one-click build)
4. Build artifacts are placed in `build/<arch>/output/bin/`
5. Deploy the FORTE binary to the target device

**FBE releases**:
- Latest stable release: 3.1.0 (March 2026)
- Last push: 2026-03-10
- 5 contributors
- 5 official releases

4diac FBE provides:
- Automated toolchain download and installation
- Cross-compilation for multiple target platforms
- A one-click build script (./compile.cmd)
- Support for OPC UA, MQTT, Modbus, openPOWERLINK
- Version 3.1.0 (released March 2026)

---

## 4. Current State and Ecosystem

### 4.1 Current version and activity

| Metric | Data |
|------|------|
| FORTE GitHub Stars | ~66 |
| IDE GitHub Stars | ~60 |
| FORTE GitHub Forks | ~61 |
| Project founded | 2007 |
| Joined the Eclipse Foundation | 2014 |
| Primary development languages | C++ (FORTE), Java (IDE)
| License | EPL 2.0 |
| FBE latest version | 3.1.0 (2026-03) |
| FBE Contributors | 5 |

### 4.2 Community size

- Academic research: a widely cited reference implementation in the IEC 61499 field
- Core contributors: Alois Zoitl (project leader), the TU Wien team
- Industrial use: distributed control systems, automated manufacturing projects
- Eclipse Foundation incubation status: an IoT sub-project

### 4.3 Ecosystem

| Ecosystem component | Description |
|---------|------|
| 4diac FORTE | IEC 61499 runtime environment (C++) |
| 4diac IDE | Eclipse-based integrated development environment (Java) |
| 4diac FBE | Build and cross-compilation environment |
| 4diac LIB | Library of commonly used Function Blocks |
| 4diac Systems | Example application projects |

### 4.4 Latest development trends

1. **Dynamic Type Loader** — LuaJIT loads FBs at runtime without recompiling
2. **OPC UA deployment integration** — deploy IEC 61499 applications over the OPC UA protocol
3. **FBE cross-compilation enhancements** — automated toolchain management
4. **FreeRTOS/Zephyr support** — expansion to more RTOS platforms
5. **MQTT protocol enhancements** — communication optimization for IoT scenarios
6. **Multi-platform CI/CD** — automated builds with GitHub Actions

### 4.5 Security assessment

| Dimension | Assessment |
|------|------|
| Authentication | No built-in authentication (relies on network-layer security) |
| Encryption | Relies on the underlying protocol (TLS for OPC UA/MQTT) |
| Access control | The management model provides basic access control |
| Security certification | No SIL certification |
| Operating system dependency | Security depends on hardening of the underlying OS |
| Communication security | OPC UA supports encryption; Modbus TCP is plaintext |

---

## 5. Market Positioning

### 5.1 Main application industries and scenarios

| Industry | Typical application | Deployment level |
|------|---------|---------|
| Manufacturing automation | Distributed production line control | Multi-device coordination |
| Building automation | Distributed HVAC control | Edge nodes |
| Energy | Substation monitoring, distributed energy | Multi-node systems |
| Education | Teaching the IEC 61499 standard | Single device |
| Research | Validation of distributed control algorithms | Simulation environment |
| Embedded | Small PLC runtime | Single device |

### 5.2 Competitor comparison

| Dimension | 4diac FORTE | CODESYS | nxtStudio | FBDK |
|------|------------|---------|----------|------|
| Standard | IEC 61499 | IEC 61131-3 | IEC 61499 | IEC 61499 |
| Open source | Fully open source (EPL 2.0) | Commercial | Commercial | Partially open source |
| Architecture | Event-driven FB | Cyclic scan | Event-driven FB | Event-driven FB |
| Distributed | Native support | Limited | Supported | Limited |
| Lightweight | Very high (16/32-bit devices) | Medium | Medium | Low |
| Protocol support | Multiple (OPC UA/MQTT/Modbus) | Extensive | Multiple | Limited |
| Community | Small (Eclipse project) | Large | Small | Small |
| Commercial support | None | Comprehensive | Available | None |

### 5.3 Industry adoption cases

- **TU Wien**: the main platform for IEC 61499 distributed control research
- **Bachmann Industries**: M1 PLCs integrate the FORTE runtime
- **Hilscher**: the rcX real-time operating system integrates FORTE
- **Academic research**: many IEC 61499 papers use FORTE as their experimental platform
- **Education**: used as an IEC 61499 teaching tool in European university automation courses

---

## 6. Product Highlights

### 6.1 Unique advantages over comparable products

1. **The only complete open-source IEC 61499 implementation**:
   - Provides a complete runtime (FORTE) plus an IDE toolchain
   - No black-box components; all code is fully transparent
   - De facto standard as the IEC 61499 reference implementation

2. **Extreme lightweighting**:
   - Designed for 16/32-bit embedded devices
   - Low memory footprint, multi-threaded event-driven execution
   - Supports hardware ranging from PCs to PLCs

3. **Native support for a distributed architecture**:
   - Natural support for coordinated control across multiple devices
   - PUBLISH/SUBSCRIBE communication pattern
   - Supports remote deployment and management

4. **Multi-protocol communication stack**:
   - Layered communication architecture (ComLayer)
   - Supports 8+ industrial communication protocols
   - Extensible protocol adapters

5. **Online reconfiguration capability**:
   - Dynamic Type Loader (LuaJIT)
   - Load new FBs at runtime without recompiling
   - Supports application updates without downtime

### 6.2 Signature features and design philosophy

- **Event-driven FB execution**: unlike the cyclic scan model of IEC 61131-3, IEC 61499 uses an event-driven model
- **Layered communication architecture**: a protocol-independent communication stack built with the CComLayer factory pattern
- **Device-Resource-ExecutionUnit**: a three-tier device model providing flexible logical partitioning
- **Management model**: a standard management interface between tools and the runtime
- **Online reconfiguration**: change the application configuration without downtime

### 6.3 Innovative design philosophy

**Evolution path from standard to implementation**:
4diac starts from the IEC 61499 standard and provides a complete reference implementation through FORTE and the IDE. Its development path is:

1. 2007: launched as a standalone open-source project
2. 2014: joined the Eclipse Foundation and became Eclipse 4diac
3. Continuous evolution: added protocol support, platform expansion, Dynamic Type Loader

**Decoupling application development from runtime execution**:
The design philosophy of IEC 61499 is to decouple application development from runtime execution. 4diac IDE is used for development, FORTE for execution, and the two communicate through a standard management model.

**Factory-pattern communication stack**:
The communication layers of FORTE use the factory pattern, building the communication stack dynamically at runtime. This design makes it possible to:
- Combine communication protocols freely (e.g. OPC UA over Ethernet)
- Implement new protocols by adding new layers
- Run without knowing all protocols in advance

---

## 7. Reference Value for OpenDIADS

### 7.1 Architectural designs and ideas worth borrowing

#### 1. Event-driven distributed execution model

The IEC 61499 event-driven model of 4diac FORTE is highly relevant to the Runtime design of OpenDIADS. Key points to borrow:

- **FB network (Function Block Network)**: an application consists of interconnected FBs
- **Event propagation**: events propagate between FBs and trigger execution chains
- **Data flow**: data flows with events, ensuring data consistency

**OpenDIADS reference**: the event-driven execution model of OpenDIADS Runtime can borrow the IEC 61499 FB network concept, representing control logic as a network of interconnected components.

#### 2. Layered communication architecture

The CComLayer layered architecture of FORTE provides a flexible communication protocol stack:

- **Factory pattern**: build the communication stack dynamically at runtime
- **Standardized inter-layer interface**: openConnection/closeConnection/sendData/recvData
- **Pluggable protocols**: adding a protocol only requires implementing a new layer

**OpenDIADS reference**: the HalTransport trait design of OpenDIADS HAL can refer to the layered communication architecture of FORTE to make the transport layer replaceable.

#### 3. Device model

The Device-Resource-ExecutionUnit-FB four-tier model of FORTE provides a clear logical partitioning:

- **Device**: physical controller
- **Resource**: logical execution container
- **ExecutionUnit**: smallest execution unit
- **FB**: functional unit

**OpenDIADS reference**: the modular architecture of OpenDIADS can borrow this layered device model and divide a Runtime instance into multiple logical resources.

#### 4. Standardized management model

FORTE implements a standardized management interface that lets the IDE configure devices remotely:

- **Deploy/undeploy**: full lifecycle management of applications
- **Monitoring**: online status monitoring
- **Debugging**: trigger events, read and write data

**OpenDIADS reference**: the management interface between OpenDIADS Studio IDE and the Runtime can refer to this standardized management model.

### 7.2 Transferable/adaptable technical modules

| Technical module | Description | Transfer value |
|---------|------|---------|
| Layered communication layer architecture | CComLayer factory pattern | High, reference for the OpenDIADS HAL transport layer design |
| FB execution engine | Event-driven FB execution | High, reference for the OpenDIADS Runtime event-driven model |
| Device model | Device-Resource-FB hierarchy | Medium, reference for modular architecture design |
| Management model | Standardized management interface | High, reference for the Studio-Runtime management protocol |
| Protocol adapters | OPC UA/Modbus/MQTT adaptation | High, reference for OpenDIADS protocol integration |
| Dynamic Type Loader | LuaJIT runtime loading | Medium, reference for the OpenDIADS plugin system |

### 7.3 Differences and complementarity with the positioning of OpenDIADS

| Dimension | 4diac FORTE | OpenDIADS |
|------|------------|---------|
| Core positioning | IEC 61499 runtime environment | Industrial control system simulation platform |
| Standard | IEC 61499 | Multi-standard compatible (planned) |
| Architecture | Event-driven FB network | Modular multi-engine (planned) |
| Target devices | Embedded 16/32-bit controllers | General-purpose computing platform + simulation |
| Programming method | Function Block graphical | Multiple languages + visual (planned) |
| Communication | Layered communication stack | HAL primitives (Signal/StreamChannel/RPC) |
| Distributed | Native support | Planned |
| Management | Standardized management model | Studio-Runtime management protocol (planned) |
| Lightweight | Very high | Medium (GUI environment) |

**Complementary relationship**:
- The IEC 61499 event-driven model of 4diac FORTE can serve as a reference architecture for OpenDIADS Runtime
- The HAL design of OpenDIADS (3 signal primitives + amw abstraction) is richer than the ComLayer of FORTE in terms of communication abstraction
- The management model of 4diac provides a reference for the OpenDIADS Studio-Runtime management protocol
- OpenDIADS can use 4diac FORTE as a simulation target

### 7.4 Detailed comparison: OpenDIADS HAL versus the 4diac FORTE communication layer

| Dimension | 4diac FORTE ComLayer | OpenDIADS HAL (design) |
|------|---------------------|-------------------|
| Design goal | Protocol-independent communication stack | Complete real-time communication middleware |
| Primitives | openConnection/sendData/recvData | Signal + StreamChannel + RPC |
| Implementation | C++ class hierarchy + factory pattern | Rust traits + dynamic dispatch |
| Type system | IEC 61131-3 basic types | 14 types (11 scalars + String + Blob + Array) |
| Discovery mechanism | Static configuration (ID string) | HalDiscovery (anycast/group/unicast) |
| QoS | None (relies on the underlying protocol) | HalQoS (deadline/liveliness/security_domain) |
| Serialization | FBDK ASN.1 encoding | FlatBuffers (multi-language interoperability) |
| Multi-language | Mainly C++ | Rust + C++ + 15 languages (layered) |
| Extension mechanism | Add a new ComLayer class | Implement the HalTransport trait |
| Configuration management | Static compile-time configuration | Config Barrier + LockLevel |

The ComLayer of 4diac FORTE is a typical protocol abstraction layer (it solves how to dynamically select a communication protocol at runtime), whereas the HAL of OpenDIADS is communication middleware (it solves how to exchange data reliably and in real time between distributed heterogeneous nodes). The two overlap in abstraction level, but the QoS and type system of OpenDIADS HAL are richer.

### 7.5 Open-source ecosystem comparison

| Dimension | 4diac ecosystem | OpenDIADS (current/planned) |
|------|----------|-------------------|
| Project founded | 2007 | 2026 |
| Organization | Eclipse Foundation | Independent project |
| Contributors | Few (driven by a core team) | 0 |
| Academic citations | Many (IEC 61499 field) | 0 |
| Commercial support | None (Eclipse project) | None |
| Industrial deployments | Limited (embedded devices) | 0 |
| Protocol integration | 8+ protocols | JSON-RPC/REST (planned) |
| Hardware support | Multiple RTOSes and platforms | Primarily simulation |

4diac provides a reference path for an open-source implementation of the IEC 61499 standard; the way its developer community and academic influence were built has reference value for OpenDIADS.

### 7.6 Key IEC 61499 concepts in detail

**Core differences between EC 61499 and IEC 61131-3**:

| Dimension | IEC 61131-3 | IEC 61499 |
|------|------------|-----------|
| Execution model | Cyclic scan | Event-driven |
| Program organization | Program/Function/Function Block | Function Block Network |
| Deployment model | Single-device centralized | Multi-device distributed |
| Data flow | Global variables + direct I/O mapping | Event + data bound ports |
| Time model | Fixed-period scan | Event-triggered, aperiodic |
| State management | Global state machine | Independent state machine per FB |
| Communication mechanism | Bus/network protocol | PUBLISH/SUBSCRIBE model |
| Configuration management | Download the complete program | Online deployment/unloading |

### 7.7 What the IEC 61499 standard suggests for OpenDIADS

The core design ideas of the IEC 61499 standard — event-driven execution, distributed execution and componentization — fit closely with the modular architecture design of OpenDIADS:

1. **Event-driven beats cyclic scan**: in simulation scenarios, the event-driven model is more flexible than a fixed-period cyclic scan
2. **Distributed execution**: support for coordinated control across multiple devices is the direction industrial control systems will take
3. **Componentization**: FBs are reusable functional units, consistent with the modular design philosophy of OpenDIADS
4. **Standardized management interface**: standardized communication between tools and the runtime is key to IDE integration

### 7.8 Bridging path from 4diac to OpenDIADS

Although 4diac FORTE is an embedded IEC 61499 runtime and OpenDIADS is a simulation platform, the two can be bridged in the following ways:

1. **FORTE adapter** — implement a FORTE compatibility layer in OpenDIADS to run IEC 61499 applications directly
2. **FB-to-HAL mapping** — map the data/events of IEC 61499 FBs onto the Signal/StreamChannel of OpenDIADS
3. **Simulation mode** — the OpenDIADS Simulator can simulate FORTE behavior for testing IEC 61499 applications
4. **Management protocol bridging** — reuse the FORTE management model design to build the OpenDIADS Studio-Runtime communication protocol

---

### 7.9 Summary: the core reference value of 4diac for OpenDIADS

As an open-source reference implementation of the IEC 61499 standard, 4diac FORTE offers the following core reference value for OpenDIADS:

1. **Event-driven architecture**: the event-driven execution model of the FB network is an important reference for the OpenDIADS Runtime design
2. **Layered communication stack**: the CComLayer factory pattern provides a reference implementation for the transport layer abstraction of OpenDIADS HAL
3. **Standardized management model**: the standardized management interface between tools and the runtime provides a reference for the Studio-Runtime management protocol
4. **Lightweight design**: implementing a complete IEC 61499 runtime on 16/32-bit embedded devices demonstrates the possibilities of extreme lightweighting
5. **Distributed deployment**: the PUBLISH/SUBSCRIBE pattern for multi-device coordination is a reference architecture for distributed industrial control

**Awareness of core differences**:
- 4diac FORTE is an embedded IEC 61499 runtime; OpenDIADS is a general-purpose industrial control simulation platform
- The HALs (communication abstraction layers) of the two overlap in abstraction level but are fundamentally different
- The academic positioning of 4diac versus the industrial positioning of OpenDIADS leads to different community and feature strategies
- The Eclipse Foundation governance model of 4diac versus the independent-project model of OpenDIADS


### 2.10 Execution model in detail

The IEC 61499 execution model is fundamentally different from the cyclic scan model of IEC 61131-3:

**EC 61499 event-driven execution**:
- A Function Block executes only when it receives an input event
- The execution order is determined by the event connections, not by a fixed scan period
- Supports parallel execution across multiple devices and multiple resources

**FB state machine (Execution Control Chart, ECC)**:
Each Basic Function Block contains an ECC that defines its event response logic:



**Event connection types**:
| Connection type | Symbol | Description |
|---------|------|------|
| Event connection | -> | Propagation of events from output to input |
| Data connection | -- | Transfer of data from output to input |
| Adapter connection | <> | Interface matching connection |

### 2.11 Thread model

The thread model of 4diac FORTE supports multi-threaded concurrent execution:

| Thread type | Count | Responsibility |
|---------|------|------|
| Main thread | 1 | Device management, resource initialization |
| FB execution thread | One per Resource | Executes the event-triggered FB chain |
| Communication thread | One per protocol | Network I/O handling |
| External event thread | 1 | Interrupt handling, event scheduling |

**Thread synchronization mechanisms**:
- Event queue: the FB execution thread receives external events through the event queue
- Mutex: protects shared data (I/O buffers, device state)
- Semaphore: controls concurrent FB execution

**Real-time guarantees**:
- Event response time depends on the length of the event handling chain
- High-priority events can preempt low-priority event handling
- Timer events support periodic and one-shot triggering

### 3.8 Debugging and monitoring

4diac IDE provides debugging support for a running FORTE:

**Debugging features**:
- Read FB input/output data values online
- Manually trigger FB events
- Monitor the event execution sequence
- Set breakpoints (pause when a specific event fires)
- Modify FB parameter values online

**Monitoring tools**:
- The System Configuration view in the IDE
- FB status indicators in the Resource editor
- Real-time logs in the Deployment Console
- External monitoring over communication protocols (OPC UA, etc.)

---

---

> **This document was compiled from public information available as of July 2026. The 4diac project is still under active development; consult the official Eclipse repository (https://eclipse.dev/4diac/) directly for the latest information to verify the technical details in this document.**