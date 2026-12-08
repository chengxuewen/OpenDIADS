# CanFestival

> **Open-source CANopen framework — ANSI C master/slave dual-mode implementation**
> Maintainers: Edouard TISSERANT, Francis DUPIN, Laurent BESSARD
> Current version: CanFestival-3 (continuously maintained)
> License: LGPL v2.1 (runtime) / GPL v2 (tools)
> Website: https://canfestival.org

---

## 1. Product Profile

### 1.1 Full Product Name and Developer

- **Full product name**: CanFestival
- **Developer/organization**: Edouard TISSERANT, Francis DUPIN, Laurent BESSARD (core developers), maintained by the open-source community
- **First release year**: 2001 (original release)
- **Current status**: Maintenance mode — the CanFestival-3 branch is active, with multiple community forks
- **Repository addresses**: https://dev.automforge.net/CanFestival-3, https://github.com/mhaberler/Canfestival-3, https://github.com/beremiz/canfestival
- **License**: LGPL v2.1 (runtime library) / GPL v2 (development tools)
- **Website**: https://canfestival.org

#### Project Background

CanFestival is one of the longest-standing CANopen implementations in the open-source community, founded in 2001. As one of the earliest open-source CANopen protocol stacks, CanFestival has played an important role in the development of embedded CANopen devices and has been widely used in industrial automation, robotics, embedded systems, and other fields.

CanFestival's design goal was clear from the start: **to provide a complete, portable CANopen framework supporting both master and slave modes**, covering platforms from MCU to PC.

Unlike CANopenNode (Apache 2.0, predominantly slave-only), CanFestival places more emphasis on master capability and cross-platform support, particularly through its **dual license model** (LGPL runtime + GPL tools), which lowers the barrier to commercial integration.

#### Comparison with CANopenNode

| Dimension | CanFestival | CANopenNode |
|------|------------|------------|
| First release | 2001 | circa 2010 |
| License | LGPL v2.1 + GPL v2 | Apache 2.0 |
| Master function | Complete | Limited |
| Slave function | Complete | Complete |
| Platform support | Linux/Win32/MCU | Any MCU (requires porting)|
| Object dictionary editor | Built-in (Objdictedit.py)| Standalone (CANopenEditor)|
| Code quality | Medium | High |
| Community activity | Maintenance mode | Active |

### 1.2 Product Positioning and Core Value Proposition

CanFestival is positioned as a **free, open-source, dual-mode (master/slave) CANopen framework**, with the following core value propositions:

1. **Master/slave dual mode**: the same protocol stack supports both master and slave functions
2. **LGPL runtime**: permits commercial closed-source linking, lowering the integration barrier
3. **Cross-platform**: native support for Linux, Win32, and multiple MCU architectures
4. **Built-in tools**: object dictionary editor (Objdictedit.py), network topology editor (Networkedit.py)
5. **Multiple CAN drivers**: support for SocketCAN, PEAK, Kvaser, and other CAN hardware interfaces
6. **Beremiz integration**: deep integration with Beremiz (an open-source IEC 61131-3 PLC programming environment)

### 1.3 Target User Groups

| User type | Typical scenario | Requirement characteristics |
|---------|---------|---------|
| PLC developers | Distributed I/O control | Master/slave dual mode, IEC 61131-3 integration |
| Embedded developers | Custom CANopen device development | Lightweight, portable, master function |
| Industrial automation | Servo drives, I/O modules | Master management capability |
| Education and research | CANopen protocol teaching | Fully open-source implementation |
| System integration | Multi-vendor device interconnection | Support for multiple CAN hardware drivers |

### 1.4 License Model

| Component | License | Description |
|------|--------|------|
| Runtime library (libcanfestival)| LGPL v2.1 | Commercial closed-source linking permitted |
| Development tools (Objdictedit)| GPL v2 | Tools must be open source |
| Generated code | Unrestricted | Generated C code does not inherit the license |
| Example code | LGPL v2.1 | Freely usable |

### 1.5 Project Maturity Assessment

| Assessment dimension | Status | Description |
|---------|------|------|
| Functional completeness | High | Supports the full CANopen protocol stack |
| Code quality | Medium | Legacy code; some drivers insufficiently maintained |
| Documentation completeness | Medium | LaTeX manual + example code |
| Test coverage | Low | Limited automated testing |
| Community contribution | Medium | Multiple forks, but limited core maintainers |
| Commercial support | None | Purely open-source community project |

---

## 2. Technical Characteristics

### 2.1 Core Architecture

CanFestival adopts a **layered architecture**, separating the core protocol stack from platform drivers:

```
+------------------------------------------------------------+
|  CANopen application layer                                  |
|  +--------------------------------------------------------+|
|  | Object Dictionary                                       ||
|  |  - Communication parameter area (0x1000-0x1FFF)         ||
|  |  - Manufacturer-specific area (0x2000-0x5FFF)           ||
|  |  - Standard device profile area (0x6000-0x9FFF)         ||
|  +--------------------------------------------------------+|
|  +--------------------------------------------------------+|
|  | CANopen protocol stack core                             ||
|  |  - NMT (Network Management)                             ||
|  |  - SDO (Service Data Object)                            ||
|  |  - PDO (Process Data Object)                            ||
|  |  - EMCY (Emergency message)                             ||
|  |  - SYNC (Synchronization)                               ||
|  |  - LSS (Layer Setting Services)                         ||
|  +--------------------------------------------------------+|
|  +--------------------------------------------------------+|
|  | Platform abstraction layer                              ||
|  |  - Timer driver (timers_*)                              ||
|  |  - CAN driver (can_*)                                   ||
|  +--------------------------------------------------------+|
+------------------------------------------------------------+
```

### 2.2 Directory Structure

CanFestival's source code directory structure:

| Directory | Contents |
|------|------|
| src/ | CANopen protocol stack core (ANSI C)|
| include/ | Header files |
| drivers/ | Platform drivers, timer drivers, CAN drivers |
| drivers/unix/ | Linux/Unix platform interface |
| drivers/win32/ | Windows platform interface |
| drivers/timers_xeno/ | Xenomai real-time timer |
| drivers/timers_rtai/ | RTAI real-time timer |
| drivers/timers_unix/ | POSIX timer |
| drivers/can_socket/ | SocketCAN driver |
| drivers/can_peak_linux/ | PEAK CAN interface |
| drivers/can_peak_win32/ | Windows PEAK interface |
| drivers/can_serial/ | Serial CAN bridge |
| drivers/can_virtual/ | Virtual CAN (for testing)|
| objdictgen/ | Object dictionary editor (Python)|
| examples/ | Example code |
| doc/ | Documentation (LaTeX manual)|

### 2.3 Core Protocol Support

| Protocol | Function | Status |
|------|------|------|
| NMT slave | Start/stop/reset | Implemented |
| NMT master | Manage network nodes | Implemented |
| Heartbeat | Producer/consumer | Implemented |
| Node guarding | Legacy error control | Implemented |
| PDO | 4 TPDO + 4 RPDO | Implemented |
| SDO server | Expedited/segmented/block transfer | Implemented |
| SDO client | Master SDO access | Implemented |
| EMCY | Emergency message | Implemented |
| SYNC | Synchronization signal | Implemented |
| LSS slave | Node ID and baud rate | Implemented |
| LSS master | Network configuration service | Implemented |
| LSS FastScan | Automatic discovery | Implemented |

### 2.4 Object Dictionary Editor (Objdictedit.py)

CanFestival's Python object dictionary editor is one of its core tools:

| Function | Description |
|------|------|
| Graphical interface | wxPython-based GUI editor |
| Configuration file | Supports the .prf device configuration file format |
| Code generation | Generates C object dictionary source code |
| Device description | Supports CiA standard device descriptions |
| Network editing | Network topology editor (Networkedit.py)|
| Export formats | EDS, DCF, C source code |

### 2.5 CAN Driver Support

| Driver | Platform | Description |
|------|------|------|
| can_socket | Linux | SocketCAN interface |
| can_peak_linux | Linux | PEAK PCAN interface |
| can_peak_win32 | Windows | PEAK PCAN-Light |
| can_virtual | Linux/Windows | In-process virtual CAN |
| can_serial | Unix | Serial CAN bridge |
| can_uvccm_win32 | Windows | ACACETUS RS232 CAN-uVCCM |
| can_kvaser | Windows | Kvaser CANlib |
| can_anagate | Windows | AnaGate CAN |
| can_ixxat | Windows | IXXAT VCI |
| can_vscom | Windows | VSCom VSCAN |

---

## 3. Feature Overview

### 3.1 Core Features

| Feature | Description | Status |
|------|------|------|
| NMT master | Network node management | Implemented |
| NMT slave | Device state machine | Implemented |
| SDO client | Remote parameter access | Implemented |
| SDO server | Local parameter service | Implemented |
| PDO | High-speed process data | Implemented |
| Heartbeat monitoring | Error control | Implemented |
| EMCY | Emergency message | Implemented |
| LSS | Layer Setting Services | Implemented |
| SYNC | Synchronization | Implemented |

### 3.2 Example Programs

| Example | Description |
|------|------|
| TestMasterSlave | Single-process master + slave, NMT/SYNC/SDO/PDO communication |
| TestMasterSlaveLSS | Master + 2 slaves example with LSS |
| DS401_Master | Master example for DS-401 digital I/O module |
| DS401_Slave_Gui | wxWidgets GUI slave example |
| CANOpenShell | Interactive CANopen shell |
| win32test | Windows platform master example |

### 3.3 Command Interface

CANOpenShell provides interactive CANopen commands:

| Command | Function |
|------|------|
| NMT operations | Start/stop/reset nodes |
| SDO read/write | Access object dictionary parameters |
| PDO configuration | Configure PDO mapping |
| LSS operations | Node ID and baud rate configuration |
| Heartbeat monitoring | Monitor node liveness |

---

## 4. Status and Ecosystem

### 4.1 Current Development Status

| Branch | Maintenance status | Description |
|------|---------|------|
| CanFestival-3 (original)| Maintained | dev.automforge.net main repository |
| mhaberler/Canfestival-3 | Maintained | GitHub mirror, with CMake build |
| ljessendk/CanFestival | Active | Optimized for small-memory MCU (AVR/PIC)|
| beremiz/canfestival | Active | CMake build, Beremiz integration |
| canfestival-rtt | Maintained | RT-Thread port |

### 4.2 Related Ecosystem

**Beremiz integration**: CanFestival is deeply integrated with Beremiz (an open-source IEC 61131-3 PLC programming environment), serving as Beremiz's CANopen communication layer.

**RT-Thread port**: the canfestival-rtt package ports CanFestival to the RT-Thread OS, supporting platforms such as STM32.

**LinuxCNC integration**: LinuxCNC supports CANopen devices through HAL components, and CanFestival can serve as the CANopen slave protocol stack.

### 4.3 Related Technology Stack

| Technology | Relationship | Description |
|------|------|------|
| Beremiz | IEC 61131-3 PLC IDE | CanFestival serves as Beremiz's CANopen layer |
| SocketCAN | Linux CAN interface | Primary CAN driver |
| RT-Thread | Embedded RTOS | canfestival-rtt port |
| Python | Tool language | Objdictedit.py editor |

---

## 5. Market Positioning

### 5.1 Position in the CANopen Ecosystem

| Solution | License | Master | Slave | Platform | Price |
|------|--------|------|------|------|------|
| CanFestival | LGPL | Complete | Complete | Multi-platform | Free |
| CANopenNode | Apache 2.0 | Limited | Complete | Multi-platform | Free |
| IXXAT | Commercial | Complete | Complete | Multi-platform | $3000+ |
| Port | Commercial | Complete | Complete | Multi-platform | $2000+ |
| MicroCANopen | Commercial | None | Complete | MCU | $1000+ |

### 5.2 Competitor Comparison

| Comparison item | CanFestival | CANopenNode |
|--------|------------|------------|
| Master capability | Complete NMT master | Limited |
| Code quality | Medium | High |
| Documentation | Medium | Good |
| Toolchain | Built-in Objdictedit | Standalone CANopenEditor |
| Community activity | Maintenance mode | Active |
| License friendliness | LGPL friendly | Apache 2.0 friendly |

---

## 6. Product Highlights

### 6.1 Core Differentiating Features

| Feature | CanFestival | Description |
|------|------------|------|
| Master/slave dual mode | Fully supported | Can act as both master and slave |
| LGPL runtime | Commercially friendly | Closed-source linking permitted |
| Built-in object dictionary editor | Objdictedit.py | Graphical configuration |
| Multiple CAN drivers | 10+ drivers | Broad hardware support |
| Beremiz integration | Deep integration | IEC 61131-3 ecosystem |
| Small-memory optimization | ljessendk fork | Suitable for AVR/PIC |

### 6.2 Dual-Mode Master/Slave

CanFestival's core differentiator is that it **supports both master and slave modes simultaneously**:

```
Master mode:
- Send NMT commands to manage network nodes
- Access remote parameters through the SDO client
- Configure PDO mapping
- Monitor heartbeat/node guarding
- LSS master configuration

Slave mode:
- Respond to NMT commands
- Provide the SDO server
- Send/receive PDO
- Send EMCY
- Heartbeat producer
```

### 6.3 Object Dictionary Generation

CanFestival's object dictionary generation flow:

```
.user.prf (user configuration file) --> Objdictedit.py --> OD.c + OD.h (C code)
```

The generated C code includes:
- Object dictionary index table
- Variable definitions and initial values
- Callback function registration
- Type definitions and access functions

---

## 7. Reference Value for OpenDIADS

### 7.1 CANopen Protocol Architecture vs OpenDIADS HAL Design

| CANopen concept | OpenDIADS equivalent | Reference value |
|-------------|-------------|---------|
| PDO process data | Signal | High-speed broadcast, no protocol overhead |
| SDO service data | RPC | Parameterized access |
| EMCY emergency message | Exceptional Signal | Priority event notification |
| Object dictionary | HalDiscovery | Runtime self-description |
| Heartbeat | HalQoS Liveliness | Node liveness monitoring |
| NMT state machine | Device lifecycle | State management model |

### 7.2 Implications of Master/Slave Mode for OpenDIADS

CanFestival's master/slave dual mode offers reference value for OpenDIADS's node role design:

| Role | CanFestival | OpenDIADS counterpart |
|------|------------|-------------|
| Master | Manage network, configure parameters | Runtime node |
| Slave | Execute real-time tasks | HAL device node |
| Hybrid | Take on both roles simultaneously | The same node can both publish and consume |

### 7.3 Object Dictionary Toolchain

CanFestival's Objdictedit.py toolchain offers reference value for OpenDIADS's configuration tool design:

| Tool | CanFestival | OpenDIADS counterpart |
|------|------------|-------------|
| Configuration editor | Objdictedit.py | Studio configuration editor |
| Code generation | Python → C | Studio → YAML/FlatBuffers |
| Device description | .prf configuration file | YAML device description file |
| Export format | EDS/DCF | FlatBuffers Schema |

### 7.4 Overall Assessment

| Dimension | Rating | Description |
|------|------|------|
| Maturity | High | In continuous use since 2001 |
| Master capability | High | Complete NMT master functionality |
| OpenDIADS reference | Medium | Object dictionary and master mode are worth referencing |
| Code quality | Medium | Legacy code; some drivers need updating |
| Learning value | Medium | Demonstrates CANopen protocol stack architecture |

CanFestival's master/slave dual-mode design, especially its object dictionary toolchain and Beremiz integration, offers reference value for OpenDIADS's Studio configuration tools and Runtime node management.

---

> **This document is based on public information as of July 2026. CanFestival involves multiple branches and forks; specific features and compatibility are subject to each project's official documentation.**


### 2.6 Object Dictionary Internal Mechanism

CanFestival's object dictionary (OD) is implemented using a static index table, where each entry contains:

| OD entry field | Type | Description |
|-----------|------|------|
| Index | uint16 | Object index (0x0000-0xFFFF)|
| SubIndex | uint8 | Sub-index |
| DataType | uint8 | Data type (integer, float, string, etc.)|
| AccessType | uint8 | Access permission (RO/RW/WO)|
| PDO Mapping | bool | Whether PDO-mappable |
| pFunct | Function pointer | Read/write callback function |

**SDO transfer flow**:

```
Client (master)                      Server (slave)
    |                               |
    |-- SDO request (CAN ID=0x600+ID)-->|
    |   [Index:0x1017, Sub:0]       |
    |                               |-- Look up OD entry
    |                               |-- Call read callback
    |<-- SDO response (CAN ID=0x580+ID)--|
    |   [Heartbeat time: 1000ms]    |
```

**PDO mapping mechanism**:

The PDO mapping table defines which object dictionary entries are sent via PDO:

```
TPDO1 communication parameter (0x1800):
  - COB-ID: 0x180+NodeID
  - Transmission type: 255 (event-triggered)
  - Inhibit time: 100us

TPDO1 mapping parameter (0x1A00):
  - Entry 1: 0x2000, Sub 0, 32-bit (digital I/O input)
  - Entry 2: 0x2001, Sub 0, 16-bit (analog input)
```

### 2.7 Detailed NMT State Machine Implementation

CanFestival's NMT state machine implementation uses a state transition table:

```
                          +-----------------+
  Power-on/reset--------->| Initialisation  |
                          +-----+----------+
                               |
                               Auto-enter (wait for SYNC)
                               |
                               v
                          +-----------------+
      NMT stop node<-------| Pre-operational |<------- Heartbeat start
    (receives 0x02)       +-----+----------+
                               |
                               NMT start node (0x01)
                               |
                               v
                          +-----------------+
      NMT stop node<-------| Operational     |<------- NMT start node
    (receives 0x02)       +-----+----------+
                               |
                               NMT enter pre-operational (0x80)
                               |
                               v
                          +-----------------+
                          | Stopped         |
                          +-----------------+
```

### 2.8 Timer Driver Architecture

CanFestival supports multiple timer drivers, used to handle CANopen timing events:

| Timer driver | Platform | Precision | Characteristics |
|-----------|------|------|------|
| timers_unix | POSIX | Millisecond | Based on timer_create/setitimer |
| timers_xeno | Xenomai | Microsecond | Real-time Linux extension |
| timers_rtai | RTAI | Microsecond | Hard real-time Linux |
| timers_kernel | Linux kernel | Microsecond | Kernel module mode |
| timers_win32 | Windows | Millisecond | Multimedia timer |

Timer driver interface (5 functions):

```c
void TimerInit(void);           // Initialize
void TimerCleanup(void);        // Cleanup
void SetAlarm(Alarm* alarm);    // Set timer
void RemoveAlarm(Alarm* alarm); // Remove timer
Time GetElapsedTime(void);      // Get elapsed time
```

### 2.9 CAN Driver Architecture

CanFestival's CAN drivers adopt a dynamic loading design (dlopen/LoadLibrary):

```c
// CAN driver interface
typedef struct {
    const char* Name;
    unsigned char (*canSend)(Message* m);
    int (*canReceive)(Message* m);
    int (*canOpen)(s_BOARD* board);
    int (*canClose)(void);
    int (*canChangeBaudRate)(char* baud);
} CANDriver;
```

**SocketCAN driver implementation details**:

```c
// SocketCAN driver core
int canOpen(s_BOARD* board) {
    struct sockaddr_can addr;
    struct ifreq ifr;

    s = socket(PF_CAN, SOCK_RAW, CAN_RAW);
    strcpy(ifr.ifr_name, board->busname);
    ioctl(s, SIOCGIFINDEX, &ifr);

    addr.can_family = AF_CAN;
    addr.can_ifindex = ifr.ifr_ifindex;
    bind(s, (struct sockaddr*)&addr, sizeof(addr));

    return s;  // Return socket handle
}

unsigned char canSend(Message* m) {
    struct can_frame frame;
    frame.can_id = m->cob_id;
    frame.can_dlc = m->len;
    memcpy(frame.data, m->data, m->len);
    return write(can_socket, &frame, sizeof(frame)) > 0;
}
```

---

## 3. Feature Overview (continued)

### 3.4 DS-401 Device Configuration File Support

| Object index | Function | Sub-index |
|---------|------|--------|
| 0x6000 | Digital input (Read Input 8-bit) | 0: all, 1-8: per channel |
| 0x6001 | Digital input (Read Input 16-bit)| 0: all, 1-16: per channel |
| 0x6200 | Digital output (Write Output 8-bit) | 0: all, 1-8: per channel |
| 0x6201 | Digital output (Write Output 16-bit)| 0: all, 1-16: per channel |
| 0x6401 | Analog input (16-bit) | 0: all, 1-8: per channel |
| 0x6411 | Analog output (16-bit) | 0: all, 1-8: per channel |

### 3.5 Master Management Functions

CanFestival's NMT master provides complete node management capability:

| Function | Command | Description |
|------|------|------|
| Start node | masterSendNMTstateChange(node, NMT_Start_Node) | Put the node into operational state |
| Stop node | masterSendNMTstateChange(node, NMT_Stop_Node) | Stop node communication |
| Pre-operational | masterSendNMTstateChange(node, NMT_Enter_PreOperational) | Enter configuration mode |
| Reset node | masterSendNMTstateChange(node, NMT_Reset_Node) | Full reset |
| Reset communication | masterSendNMTstateChange(node, NMT_Reset_Communication) | Reset communication module only |

### 3.6 SDO Client Operations

```c
// Master reads slave object dictionary
UNS8 readNetworkDict(CO_Data* d, UNS8 nodeId,
                     UNS16 index, UNS8 subIndex,
                     UNS8 dataType, UNS8 useBlockMode);

// Master writes slave object dictionary
UNS8 writeNetworkDict(CO_Data* d, UNS8 nodeId,
                      UNS16 index, UNS8 subIndex,
                      UNS8 dataType, UNS32 data,
                      UNS8 useBlockMode);

// Get SDO transfer result
UNS8 getReadResultNetworkDict(CO_Data* d, void* data,
                              UNS32* size, UNS32* abortCode);
```

---

## 5. Market Positioning (continued)

### 5.3 Integration with IEC 61131-3 (Beremiz)

CanFestival serves as Beremiz's CANopen communication layer and plays an important role in the IEC 61131-3 ecosystem:

| Beremiz function | CanFestival role |
|-------------|----------------|
| PLC program editing | — |
| Compiling to C code | — |
| CANopen device configuration | Edit OD via Objdictedit.py |
| CANopen communication runtime | Link the CanFestival runtime library |
| Distributed I/O management | NMT master manages remote nodes |

### 5.4 Technology Route Maturity Analysis

| Assessment item | CanFestival | CANopenNode | Commercial stack |
|--------|------------|------------|--------|
| Protocol completeness | High | High | Very high |
| Real-time capability | Medium (requires Xenomai/RTAI) | Medium | High |
| Multi-platform | High (Linux/Win32/MCU) | Medium (MCU-focused) | Medium |
| Master capability | Complete | Limited | Complete |
| Tool ecosystem | Medium | Medium | High |
| Community size | Medium (multiple forks) | Medium | N/A |

### 5.5 Typical Application Scenarios

| Scenario | Configuration | Description |
|------|------|------|
| Distributed I/O | 1 master + 8 slaves (CiA 401) | Digital/analog I/O modules |
| Servo drives | 1 master + 4 servos (CiA 402) | DS-402 drive control |
| Sensor network | 1 master + 16 sensors | Temperature/pressure acquisition |
| PLC control system | Beremiz + CanFestival | Complete PLC solution |

---

## 7. Reference Value for OpenDIADS (continued)

### 7.2 Mapping Master/Slave Mode to the OpenDIADS Node Architecture

| CANopen node role | OpenDIADS equivalent | Communication mode |
|-----------------|-------------|---------|
| NMT master | Runtime control node | Issue management commands |
| NMT slave | HAL device node | Execute real-time tasks |
| SDO client | RPC caller | Request-response mode |
| SDO server | RPC callee | Handle parameter access |
| PDO producer | Signal publisher | Broadcast real-time data |
| PDO consumer | Signal subscriber | Consume real-time data |

### 7.3 Object Dictionary vs OpenDIADS HalDiscovery

CanFestival's object dictionary self-description mechanism provides concrete reference for OpenDIADS's HalDiscovery design:

| OD feature | Implementation | OpenDIADS counterpart |
|---------|---------|-------------|
| Index table | Static array + function pointers | HalDiscovery data structure |
| Data type | Predefined enum | 14 standard types |
| Access permission | RO/RW/WO | Signal publish/subscribe permission |
| PDO mapping | Runtime configuration | Signal binding |
| Callback function | Read/write trigger | RPC callback |
| Non-volatile storage | EEPROM save | Persisted configuration |

### 7.4 Implications of the Dual License Model

CanFestival's LGPL runtime + GPL tools dual license model offers reference value for OpenDIADS's licensing strategy:

| Component type | CanFestival | OpenDIADS recommendation |
|---------|------------|-------------|
| Runtime library | LGPL v2.1 | Permissive license (MIT/Apache) |
| Development tools | GPL v2 | Open-source tools |
| User code | Unrestricted | Unrestricted |
| Hardware design | N/A | CERN-OHL-S |

### 7.5 CAN Communication Layer vs OpenDIADS HalTransport

The CAN bus design principles at the physical and link layers offer reference value for OpenDIADS's real-time communication layer design:

| CAN feature | CANopen relevance | OpenDIADS HalTransport implication |
|---------|------------|------------------------|
| Arbitration mechanism | Lower COB-ID = higher priority | Signal priority encoding |
| Error detection | CRC + ACK + bit stuffing | Transport-layer error handling |
| Error recovery | Bus-off/automatic retransmission | Failover strategy |
| Bit timing | Sync segment/propagation segment/phase segment | Clock synchronization precision |

### 7.6 Overall Assessment

| Dimension | Rating | Description |
|------|------|------|
| Maturity | High | Protocol stack in continuous use for 25 years |
| Master function | High | Complete NMT master capability |
| OpenDIADS HAL reference | Medium | Object dictionary and master mode are highly valuable references |
| Cross-platform | High | Three platforms: Linux/Win32/MCU |
| Code quality | Medium | Legacy code requiring selective reference |

CanFestival's **master/slave dual-mode architecture** is an important reference for OpenDIADS when designing its distributed node management system. In particular, its object dictionary toolchain and NMT state machine model map directly to OpenDIADS's HalDiscovery and device lifecycle management.

---

> **This document is based on public information as of July 2026. CanFestival involves multiple branches and forks; specific features and compatibility are subject to each project's official documentation. Information marked "to be confirmed" means current public material is insufficient to determine it, and verification directly from the official repository is recommended.**


### 2.10 Object Dictionary Generation Toolchain (Objdictedit.py)

Core functional architecture of the object dictionary editor:

```
Objdictedit.py workflow:
                    +---------------------------+
                    | .prf configuration file   |  CiA standard device description file
                    +-------------+-------------+
                                  |
                                  v
                    +---------------------------+
                    | Objdictedit.py            |  wxPython GUI editor
                    +-------------+-------------+
                                  |
                    +-------------+-------------+
                    | Generates C code          |
                    +-------------+-------------+
                                  |
        +---------+------------------------------------+------------+
                  |                                    |
                  v                                    v
        +-------------------+             +-------------------------+
        | OD.c              |             | OD.h                    |
        | object dictionary |             | header file             |
        | data definitions  |             | function declarations   |
        | initialisation    |             | and macros              |
        +-------------------+             +-------------------------+
```

**Object dictionary code structure generated by Objdictedit.py**:

```c
// OD.c — auto-generated object dictionary definitions

// Index table entries
const indextable OD_Entries[] = {
    // Communication parameter area (0x1000-0x1FFF)
    { 0x1000, 0x00, { &od_1000_0, sizeof(UNS32) }, RW },
    { 0x1001, 0x00, { &od_1001_0, sizeof(UNS8)  }, RO },
    { 0x1017, 0x00, { &od_1017_0, sizeof(UNS16) }, RW },
    // Manufacturer-specific area (0x2000-0x5FFF)
    { 0x2000, 0x08, { &od_2000_0, sizeof(UNS8)  }, RW },
    // ...
};

// Sub-index definitions
subindex OD_1017_Sub[] = {
    { 0x00, SDO_ACC_RO, NULL, "Number of entries" },
    { 0x01, SDO_ACC_RW, &od_1017_0, "Producer Heartbeat Time" },
};
```

### 2.11 Master/Slave Communication Example

The **TestMasterSlave example** demonstrates CanFestival's core workflow:

```c
int main() {
    // 1. Initialize two nodes (master and slave)
    canOpen(&MasterBoard, &TestMaster_Data);
    canOpen(&SlaveBoard, &TestSlave_Data);

    // 2. Set node IDs
    setNodeId(&TestMaster_Data, 0x01);
    setNodeId(&TestSlave_Data, 0x02);

    // 3. Initialize the state machine
    setState(&TestMaster_Data, Initialisation);
    setState(&TestSlave_Data, Initialisation);
    setState(&TestMaster_Data, Operational);
    setState(&TestSlave_Data, Operational);

    // 4. Master sends NMT start command
    masterSendNMTstateChange(&TestMaster_Data, 0x02, NMT_Start_Node);

    // 5. Master sends SYNC signal
    masterSendSYNC(&TestMaster_Data);

    // 6. Master reads slave object dictionary
    UNS32 data;
    UNS32 size = sizeof(UNS32);
    readNetworkDict(&TestMaster_Data, 0x02, 0x1000, 0, uint32, 0);
    getReadResultNetworkDict(&TestMaster_Data, &data, &size, NULL);

    // 7. Master writes slave parameter
    UNS32 heartbeat = 1000;  // 1000ms
    writeNetworkDict(&TestMaster_Data, 0x02, 0x1017, 0, uint16, heartbeat, 0);

    return 0;
}
```

---

## 4. Status and Ecosystem (continued)

### 4.4 CMake Build System (beremiz fork)

The beremiz/canfestival branch uses the CMake build system, providing configurable compilation options:

| CMake option | Default value | Description |
|-----------|--------|------|
| CF_TARGET | unix | Target platform (unix/windows) |
| CF_CAN_DRIVER | virtual | CAN driver (socket/peak/virtual) |
| CF_TIMERS_DRIVER | unix | Timer driver (unix/windows/xeno) |
| CF_ENABLE_LSS | OFF | Enable LSS service |
| CF_ENABLE_LSS_FS | OFF | Enable LSS FastScan |
| CF_ENABLE_DLL_DRIVERS | ON | Build dynamic CAN drivers |
| CF_BUILD_EXAMPLES | OFF | Build example programs |

**Build output**:

| Library file | Description |
|--------|------|
| libcanfestival.a | Core CANopen protocol stack |
| libcanfestival_<timers>.a | Platform driver (including timers)|
| libcanfestival_can_<driver>.so | CAN driver (dynamically loaded)|

---

## 6. Product Highlights (continued)

### 6.4 Dynamic CAN Driver Loading

CanFestival's dynamic CAN driver loading mechanism reduces the effort of cross-platform adaptation:

```c
// Dynamically load the CAN driver
if (!LoadCanDriver("libcanfestival_can_socket.so")) {
    printf("ERROR: could not load CAN driver\n");
    return -1;
}

// Switch CAN driver at runtime
// Switch from SocketCAN to PEAK
if (!LoadCanDriver("libcanfestival_can_peak_linux.so")) {
    printf("ERROR: could not load CAN driver\n");
}
```

### 6.5 Serial CAN Bridge

CanFestival's serial CAN driver (can_serial) provides a unique way of remote CAN communication:

| Characteristic | Description |
|------|------|
| Physical layer | RS-232 / RS-485 |
| Protocol | Custom serial CAN frame encapsulation |
| Distance | RS-232: 15m, RS-485: 1200m |
| Baud rate | 115200-921600 bps |
| Topology | Point-to-point / PTY hub |
| Application | Remote CAN debugging, distributed systems |

### 6.6 Virtual CAN Network

The can_virtual driver uses Unix pipes to implement in-process CAN communication, for development and testing:

```c
// Virtual CAN network topology
// Process 1 (master)                      Process 2 (slave)
// +---------------+                      +---------------+
// | TestMaster    | <------pipe--------> | TestSlave     |
// | libcanfestival|                      | libcanfestival|
// | can_virtual.so|                      | can_virtual.so|
// +---------------+                      +---------------+
```

---

## 7. Reference Value for OpenDIADS (continued)

### 7.7 Dynamic Driver Loading Pattern

CanFestival's CAN driver dynamic loading pattern offers reference value for OpenDIADS's HalTransport implementation:

| CanFestival feature | OpenDIADS corresponding design |
|-----------------|----------------|
| dlopen dynamic loading | HalTransport pluggable backend |
| Runtime driver switching | amw_inproc ↔ amw_zenoh switching |
| Virtual CAN driver | Simulated HAL testing |
| Multiple drivers in parallel | Simultaneous support for multiple communication modes |

### 7.8 Timer Driver Abstraction

CanFestival's timer driver abstraction layer (5 standard functions) is a reference for OpenDIADS's design of the RT timer interface:

```c
// CanFestival timer API
void TimerInit(void);        // Initialize the timer subsystem
void TimerCleanup(void);     // Clean up timer resources
void SetAlarm(Alarm* a);     // Set a timer
void RemoveAlarm(Alarm* a);  // Remove a timer
Time GetElapsedTime(void);   // Get elapsed time

// OpenDIADS corresponding interface (design suggestion)
trait HalTimer {
    fn init() -> Result<()>;
    fn cleanup();
    fn set_alarm(duration: Duration, callback: fn()) -> AlarmId;
    fn remove_alarm(id: AlarmId);
    fn elapsed() -> Duration;
}
```

### 7.9 Multi-Platform Porting Strategy

CanFestival's cross-platform porting strategy offers reference value for OpenDIADS's multi-platform support:

| Layer | CanFestival | OpenDIADS |
|----|------------|---------|
| Protocol core | ANSI C (portable)| Rust (cross-platform)|
| Operating system | 3 timer drivers | std/os abstraction |
| CAN hardware | 10+ CAN drivers | HalTransport backend |
| Tools | Python cross-platform | Rust/WASM cross-platform |

---

> **This document is based on public information as of July 2026. CanFestival involves multiple branches and forks; specific features and compatibility are subject to each project's official documentation.**
