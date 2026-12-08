# CANopenNode

> **Open-source CANopen protocol stack — ANSI C embedded slave/master implementation**
> Maintainer: Janez Paternoster (CANopenNode organization)
> Current version: v4.0 (continuously updated 2024-2025)
> License: Apache 2.0
> Website: https://canopennode.github.io

---

## 1. Product profile

### 1.1 Full product name and developer

- **Full product name**: CANopenNode
- **Developer/organization**: created by Janez Paternoster, maintained by the CANopenNode GitHub organization
- **First release year**: around 2010
- **Current status**: actively maintained, continuously updated
- **Repository**: https://github.com/CANopenNode/CANopenNode
- **License**: Apache 2.0
- **Community**: CANopenNode GitHub organization (includes subprojects such as CANopenLinux, CANopenDemo, CANopenEditor)

#### Project background

CANopenNode is the most mature and most complete CANopen protocol stack implementation in the open-source community. CANopen is a higher-layer protocol based on the CAN (Controller Area Network) bus, standardized by CiA (CAN in Automation) (EN 50325-4 / CiA 301). CANopen is widely used in industrial automation, medical equipment, construction vehicles, robotics and other fields, and is one of the most mainstream industrial fieldbus protocols in Europe.

The background against which the CANopenNode project was born:

1. **Commercial licensing costs for CANopen protocol stacks are high**: mainstream CANopen implementations (such as IXXAT, Port's CANopen) require license fees of thousands of dollars
2. **Growing embedded-system demand for CANopen**: in the 2010s, embedded systems built on ARM MCUs such as STM32 saw a surge in demand for CANopen support
3. **Maturity of open-source CAN infrastructure**: the spread of Linux SocketCAN (merged into the mainline kernel in 2008) gave CANopen stacks a stable CAN hardware abstraction layer
4. **Standardization of CiA protocols**: the refinement of standards such as CiA 301 v4.2, CiA 302, CiA 304 and CiA 305 gave open-source implementations a clear technical specification

From the outset CANopenNode adopted a modular design: the core protocol stack (CANopenNode) is separated from the hardware drivers, so a user only needs to supply a CAN driver and a timer driver to run on any MCU.

#### Comparison with commercial CANopen protocol stacks

| Dimension | CANopenNode | IXXAT CANopen | Port CANopen | MicroCANopen |
|------|------------|--------------|-------------|-------------|
| License | Apache 2.0 | Commercial | Commercial | Commercial |
| License fee | Free | $3000-10000 | $2000-5000 | $1000-3000 |
| Master functionality | Limited | Complete | Complete | None |
| Slave functionality | Complete | Complete | Complete | Complete |
| Protocol compliance | Passes CiA CTT | Certified | Certified | Certified |
| Technical support | Community | Vendor | Vendor | Vendor |
| Target platform | Any MCU | Commercial | Commercial | Small MCU |

### 1.2 Product positioning and core value proposition

CANopenNode is positioned as a **free, open-source, cross-platform, compliance-tested CANopen embedded protocol stack**. Core value propositions:

1. **Completely free**: Apache 2.0 license, unrestricted commercial use
2. **ANSI C implementation**: highly portable, supports any MCU architecture
3. **Modular architecture**: enable/disable protocol components as needed, minimizing ROM/RAM footprint
4. **CiA compliant**: tested with the CANopen Conformance Test Tool
5. **Complete feature set**: supports all standard protocols such as NMT, PDO, SDO, EMCY, SYNC, TIME, LSS, SRDO
6. **Non-blocking design**: all code is non-blocking, suitable for real-time system integration

### 1.3 Target user groups

| User type | Typical scenario | Requirement characteristics |
|---------|---------|---------|
| Embedded developer | CANopen slave development for industrial equipment | Low cost, compliant, portable |
| Industrial automation vendor | Servo drives, I/O modules, sensors | Commercially friendly Apache 2.0 license |
| Robotics developer | Joint servos, sensor networks | Real-time behavior, determinism |
| Automotive electronics | Electric-vehicle CAN communication | Proven protocol implementation |
| Construction machinery | Distributed I/O control | Many nodes, long distance |

### 1.4 License model

| Component | License | Notes |
|------|--------|------|
| CANopenNode core | Apache 2.0 | Commercially friendly, free to use |
| CANopenLinux | Apache 2.0 | Linux platform implementation |
| CANopenEditor | Apache 2.0 | Object dictionary editor |
| CANopenDemo | Apache 2.0 | Examples and tutorials |

### 1.5 Project maturity assessment

| Assessment dimension | Status | Notes |
|---------|------|------|
| Functional completeness | High | Supports CiA 301/302/304/305/309 |
| Code quality | High | Modular ANSI C, Doxygen documentation |
| Documentation completeness | High | Doxygen-generated HTML documentation + README + tutorials |
| Test coverage | Medium | Passes CiA CTT tests, but community testing is limited |
| Community contribution | Medium | About 20 active contributors |
| Commercial support | None | Community-driven |

---

## 2. Technical characteristics

### 2.1 Core architecture

CANopenNode uses an **object dictionary (OD) driven** architecture:

```
+------------------------------------------------------------+
|  CANopen device                                            |
|                                                            |
|  +------------------+  +--------------------------------+  |
|  | CANopenNode core |  | Object Dictionary              |  |
|  |                  |  |                                |  |
|  | - NMT slave      |  | 0x1000-0x1FFF: comm. params    |  |
|  | - PDO management |  | 0x2000-0x5FFF: manufacturer    |  |
|  | - SDO server     |  | 0x6000-0x9FFF: standard device |  |
|  | - EMCY handling  |  |                profile         |  |
|  | - SYNC sync      |  +--------------------------------+  |
|  | - TIME timestamp |                                      |
|  | - LSS layer setup|  +--------------------------------+  |
|  | - SRDO safety    |  | CAN HW abstraction (CO_driver) |  |
|  +------------------+  | CAN controller driver          |  |
|                        +--------------------------------+  |
+------------------------------------------------------------+
```

**Key design principles**:
- All code is non-blocking: no busy-wait, no blocking I/O
- The object dictionary is the center of all data: PDO mapping, SDO access and application data all go through the OD interface
- The hardware abstraction layer (CO_driver) is fully separated: porting to a new platform only requires implementing 5-10 functions

### 2.2 Protocol stack file structure

CANopenNode organizes its source subdirectories by CiA standard number:

| Directory | Corresponding CiA standard | Protocol |
|------|---------------|------|
| 301/ | CiA 301 | Application layer and communication profile (NMT, PDO, SDO, EMCY, SYNC, TIME)|
| 303/ | CiA 303-3 | LED indicators |
| 304/ | CiA 304 | Safety-related data objects (SRDO, GFC)|
| 305/ | CiA 305 | Layer setting services (LSS)|
| 309/ | CiA 309-3 | ASCII command interface (CANopen gateway)|

### 2.3 NMT (network management)

NMT (Network Management) is the core of CANopen device state machine management:

```
                    +-----------+
                    | Init      |
                    +-----+-----+
                          |
                          v
                    +-----------+
       +----------> | Pre-op    | <----------+
       |            +-----+-----+            |
       |                  |                  |
       |                  v                  |
       |            +-----------+            |
       +----------- | Op        | -----------+
                    +-----+-----+
                          |
                          v
                    +-----------+
                    | Stopped   |
                    +-----------+
```

**NMT state transitions**:
- **Initialisation**: entered automatically after the device powers up; initializes the object dictionary
- **Pre-operational**: SDO communication allowed, PDO communication forbidden
- **Operational**: all communication allowed (PDO active)
- **Stopped**: NMT communication only

### 2.4 PDO (process data object)

PDO is used for high-speed broadcast of real-time data, with no protocol overhead:

| PDO type | Communication method | Typical use |
|---------|---------|---------|
| TPDO1-4 | Event/timer/SYNC triggered | Send real-time process data |
| RPDO1-4 | Receive CAN messages | Receive real-time process data |
| Dynamic mapping | Configure PDO mapping at runtime | Flexible data organization |

**PDO communication rules**:
- Highest priority: COB-ID 0x180-0x1FF (TPDO)
- No protocol overhead: data is mapped directly from the object dictionary into CAN frames
- Supports event-triggered, timer-triggered, SYNC-triggered and remote-frame-triggered transmission
- Bitwise mapping supported

### 2.5 SDO (service data object)

SDO is used to access all parameters in the object dictionary and supports three transfer modes:

| Mode | Amount of data transferred | Applicable scenario |
|------|-----------|---------|
| Expedited transfer | 1-4 bytes | Fast access to small data |
| Segmented transfer | Unlimited | Large data transfer |
| Block transfer | Unlimited | Bulk data transfer |

SDO uses a client/server model:
- SDO server: the slave device, responds to SDO requests
- SDO client: the master device, initiates SDO requests

### 2.6 EMCY (emergency message)

Emergency messages are used to report internal device errors:

| Error code | Meaning | Example |
|--------|------|------|
| 0x0000 | No error | Error recovery |
| 0x10xx | Generic error | Memory error |
| 0x20xx | Current/voltage | Overcurrent |
| 0x30xx | Temperature | Overtemperature |
| 0x40xx | Communication | CAN bus off |
| 0x50xx | Device configuration | Parameter error |
| 0x60xx | Device specific | Manufacturer defined |

### 2.7 SYNC and TIME synchronization

| Synchronization mechanism | Accuracy | Notes |
|---------|------|------|
| SYNC | Millisecond level | Synchronizes PDO transmission, broadcast message |
| TIME | Millisecond level | Timestamp synchronization, conforms to CiA 301 |
| No synchronization | Event-driven | Suitable for non-real-time I/O |

### 2.8 LSS (layer setting services)

LSS provides online configuration of node ID and baud rate:

| LSS service | Notes |
|---------|------|
| LSS slave | Responds to configuration requests from the LSS master |
| LSS master | Changes the ID and baud rate of network nodes |
| LSS FastScan | Automatic discovery of network nodes |
| Baud rate configuration | Change the CAN baud rate online |

### 2.9 SRDO (safety-related data object)

SRDO provides safety-related communication:

| Feature | Notes |
|------|------|
| Standard | EN 50325-5, CiA 304 |
| CRC | 16-bit CRC check |
| Redundancy | Dual-channel redundant communication |
| Timeout | Monitors receive timeout |
| GFC | Global fail-safe command |

---

## 3. Feature overview

### 3.1 Core protocol support

| Protocol | Function | Status |
|------|------|------|
| NMT slave | Start/stop/reset the device | Implemented |
| NMT master | Simple NMT master | Implemented |
| Heartbeat | Producer/consumer error control | Implemented |
| Node Guarding | Legacy error control | Implemented |
| PDO | 4 TPDOs + 4 RPDOs, dynamic mapping | Implemented |
| SDO server | Expedited/segmented/block transfer | Implemented |
| SDO client | Access the object dictionary of remote devices | Implemented |
| EMCY producer/consumer | Emergency messages | Implemented |
| SYNC producer/consumer | Synchronization signal | Implemented |
| TIME producer/consumer | Timestamp synchronization | Implemented |
| LSS slave | Node ID and baud rate setting | Implemented |
| LSS master | Configure other nodes on the network | Implemented |
| LSS FastScan | Automatic discovery | Implemented |
| CANopen gateway | CiA 309-3 ASCII command interface | Implemented |
| SRDO | Safety data object | Implemented |
| GFC | Global fail-safe command | Implemented |
| Non-volatile storage | Persistence of object dictionary data | Implemented |

### 3.2 Toolchain

| Tool | Function | License |
|------|------|--------|
| CANopenEditor | Object dictionary editor (GUI)| Apache 2.0 |
| cocomm | CANopen command-line tool | Apache 2.0 |
| canopend | CANopen Linux daemon | Apache 2.0 |
| Doxygen documentation | Automatically generated API documentation | — |

---

## 4. Current state and ecosystem

### 4.1 Current development status

| Component | Maintenance status | Notes |
|------|---------|------|
| CANopenNode | Active | Core protocol stack continuously updated |
| CANopenLinux | Active | Linux platform implementation |
| CANopenDemo | Moderate | Examples and tutorials |
| CANopenEditor | Active | Object dictionary editor |
| CANopenPIC | Maintained | PIC microcontroller port |

### 4.2 Related ecosystem

**CANopen organization**: https://www.can-cia.org provides the complete CANopen standard documents and technical specifications.

**Linux CAN ecosystem**:
- SocketCAN (Linux kernel CAN subsystem)
- can-utils (CAN debugging toolset)
- CANopenNode is deeply integrated with SocketCAN

**RTOS ports**:
- FreeRTOS: supported through CANopenDemo
- RT-Thread: canfestival-rtt package (based on CanFestival)
- Zephyr: Zephyr built-in CAN driver support

**Hardware platform support**:
- STM32 F0/F1/F2/F3/F4/F7/H7
- PIC 24/32
- dsPIC 33
- AVR
- MCF5282 (Freescale ColdFire)
- Linux x86_64 / ARM (Raspberry Pi)

### 4.3 Related technology stack

| Technology | Relationship | Notes |
|------|------|------|
| SocketCAN | Linux CAN interface | CANopenNode accesses CAN hardware through SocketCAN |
| CANopenEditor | Object dictionary editing | Graphical configuration tool |
| can-utils | CAN debugging | candump, cansend, cangen, etc. |
| CANopen safety | EN 50325-5 | SRDO and GFC protocols |

---

## 5. Market positioning

### 5.1 Position in the CANopen ecosystem

| Solution | License | Master | Slave | Price | Compliance |
|------|--------|------|------|------|------|
| CANopenNode | Apache 2.0 | Limited | Complete | Free | Passes CTT |
| CanFestival | LGPL | Complete | Complete | Free | Partial |
| IXXAT CANopen | Commercial | Complete | Complete | $3000+ | Certified |
| Port CANopen | Commercial | Complete | Complete | $2000+ | Certified |
| EmSA CANopen | Commercial | Complete | Complete | $1000+ | Certified |

### 5.2 Competitor comparison

| Comparison item | CANopenNode | CanFestival | Commercial stack |
|--------|------------|------------|--------|
| License | Apache 2.0 | LGPL/GPL | Commercial |
| Code quality | High | Medium | High |
| Documentation | Good | Fair | Good |
| Compliance | Passes CTT | Partial | Certified |
| Community | Active | Maintained | N/A |
| Portability | High | Medium | Low |

---

## 6. Product highlights

### 6.1 Core differentiating features

| Feature | CANopenNode | Notes |
|------|------------|------|
| Non-blocking design | All code non-blocking | Suitable for real-time system integration |
| Modularity | Enable/disable as needed | Minimizes resource footprint |
| Portability | Pure ANSI C | Any MCU architecture |
| Compliance | Passes CiA CTT | Industrial-grade reliability |
| Commercially friendly | Apache 2.0 | Unrestricted commercial use |
| Complete protocol | CiA 301/304/305/309 | One-stop solution |

### 6.2 Object dictionary architecture

CANopenNode's object dictionary uses a layered design:

```
Object Dictionary (OD)
├── Communication parameter area (0x1000-0x1FFF)
│   ├── 0x1000 Device type
│   ├── 0x1001 Error register
│   ├── 0x1005 COB-ID SYNC message
│   ├── 0x1008 Manufacturer device name
│   ├── 0x1009 Hardware version
│   ├── 0x100A Software version
│   ├── 0x1018 Identity object
│   ├── 0x1017 Heartbeat producer time
│   ├── 0x1400-0x1BFF PDO communication parameters
│   └── 0x1600-0x1BFF PDO mapping parameters
├── Manufacturer-specific area (0x2000-0x5FFF)
│   └── Application-defined parameters
└── Standard device profile area (0x6000-0x9FFF)
    ├── CiA 401 digital I/O module
    ├── CiA 402 drive/motion control
    └── CiA 406 encoder
```

---

## 7. Reference value for OpenDIADS

### 7.1 CANopen protocol architecture vs OpenDIADS HAL design

The CANopen protocol architecture has much in common with the OpenDIADS HAL communication primitives:

| CANopen concept | OpenDIADS equivalent | Reference value |
|-------------|-------------|---------|
| PDO (process data object)| Signal | High-speed broadcast of real-time data, no protocol overhead |
| SDO (service data object)| RPC | Parameterized access, on-demand transfer |
| EMCY (emergency message)| Exception Signal | Prioritized event notification |
| SYNC | StreamChannel synchronization | Network-level synchronization mechanism |
| Object dictionary | HalDiscovery | Runtime self-describing data structure |
| Heartbeat | HalQoS Liveliness | Node liveness monitoring |

### 7.2 What PDO mapping teaches Signal

CANopen's dynamic PDO mapping mechanism has direct reference value for the OpenDIADS Signal design:

| PDO feature | Corresponding OpenDIADS Signal design |
|---------|----------------------|
| Runtime PDO mapping configuration | Signal should support runtime publish/subscribe binding |
| Event-triggered transmission | StreamChannel supports watermark triggering |
| SYNC-synchronized transmission | StreamChannel supports periodic synchronization |
| Bitwise mapping | Signal supports bit-level packing |

### 7.3 Object dictionary vs HalDiscovery

CANopen's object dictionary provides a complete self-description of device capabilities; OpenDIADS HalDiscovery can reference:

| Object dictionary feature | Corresponding OpenDIADS HalDiscovery |
|------------|-------------------------|
| 0x1000 Device type | HalDiscovery device type identifier |
| 0x1008 Device name | String identifier |
| 0x1018 Identity object | Vendor/product/serial number |
| 0x1400 PDO communication parameters | Signal communication parameters |
| 0x1600 PDO mapping parameters | Signal-to-physical-pin mapping |

### 7.4 NMT state machine vs OpenDIADS device states

CANopen's NMT state machine (Init → Pre-operational → Operational → Stopped) provides a reference model for OpenDIADS device lifecycle management:

| NMT state | OpenDIADS equivalent | Notes |
|---------|-------------|------|
| Init | Device power-up/loading | Load configuration, initialize HAL |
| Pre-operational | Configuring | RPC configuration allowed, real-time data forbidden |
| Operational | Running | All communication allowed |
| Stopped | Stopped | Management communication only |

### 7.5 Overall assessment

| Dimension | Rating | Notes |
|------|------|------|
| Maturity | High | 10+ years of development, passes CiA CTT tests |
| Code quality | High | Modular ANSI C, Doxygen documentation |
| OpenDIADS reference | High | Object dictionary, PDO/Signal mapping, NMT state machine |
| Learning value | High | Complete CANopen protocol stack implementation |
| Production readiness | High | Apache 2.0 license, commercially friendly |

CANopenNode is one of the most important reference implementations for OpenDIADS when designing the HAL communication layer, in particular its object-dictionary-driven architecture, PDO mapping mechanism and NMT state machine model.

---

> **This document was compiled from public information as of July 2026. CANopenNode versions and features are subject to the GitHub repository.**


### 2.10 Object dictionary interface in detail

CANopenNode's object dictionary interface (CO_ODinterface.h/.c) provides flexible data access:

```c
// Object dictionary access functions
OD_getU8(OD_entry* entry, OD_subIndex_t subIndex);
OD_setU8(OD_entry* entry, OD_subIndex_t subIndex, U8 value);
OD_getU16(OD_entry* entry, OD_subIndex_t subIndex);
OD_setU16(OD_entry* entry, OD_subIndex_t subIndex, U16 value);
OD_getU32(OD_entry* entry, OD_subIndex_t subIndex);
OD_setU32(OD_entry* entry, OD_subIndex_t subIndex, U32 value);

// Callback registration
OD_setWriteCallback(OD_entry* entry, OD_writeCallback_t cb);
OD_setReadCallback(OD_entry* entry, OD_readCallback_t cb);
```

| Access method | Notes | Performance |
|---------|------|------|
| Direct access | Manipulate memory through pointers | Fastest |
| Function access | Through get/set functions | Fast |
| Callback access | Triggers read/write callbacks | Medium |
| SDO access | Over the network protocol | Slow |

### 2.11 NMT slave state machine implementation

CANopenNode's NMT slave state machine is implemented in CO_NMT_Heartbeat.c:

```c
// NMT state transition handling (simplified)
void CO_NMT_process(CO_NMT_t* nmt, CO_CANrxMsg_t* msg) {
    CO_NMT_internalState_t newState;

    switch (msg->data[0]) {
        case NMT_CMD_START:
            newState = CO_NMT_OPERATIONAL;
            break;
        case NMT_CMD_STOP:
            newState = CO_NMT_STOPPED;
            break;
        case NMT_CMD_ENTER_PREOP:
            newState = CO_NMT_PRE_OPERATIONAL;
            break;
        case NMT_CMD_RESET_NODE:
            newState = CO_NMT_INITIALISATION;
            break;
        case NMT_CMD_RESET_COMM:
            newState = CO_NMT_INITIALISATION;
            break;
    }

    // Perform the state transition
    CO_NMT_setState(nmt, newState);
}
```

**Heartbeat producer implementation**:

```c
void CO_NMT_heartbeatTimer_cb(CO_NMT_t* nmt) {
    // Send the heartbeat message
    CO_CANtxBuf_t* buffer = CO_CANtxBufferInit(
        nmt->CANptr,          // CAN channel
        0,                    // RTR = no
        1,                    // DLC = 1 byte
        CO_EM_NON,            // not urgent
        nmt->nodeId + 0x700,  // COB-ID = 0x700 + NodeID
        0                     // sync flag
    );

    // Set the heartbeat data (NMT state)
    buffer->data[0] = nmt->state;

    // Send the CAN message
    CO_CANsend(nmt->CANptr, buffer);
}
```

### 2.12 PDO dynamic mapping implementation

CANopenNode supports modifying PDO mapping parameters at runtime, implemented through object dictionary callbacks:

```c
// PDO mapping entry
typedef struct {
    U16 index;      // object dictionary index
    U8 subIndex;    // sub-index
    U8 length;      // data bit length
} CO_PDO_mapping_t;

// TPDO configuration
typedef struct {
    U32 cobID;              // COB-ID
    U8 transmissionType;    // transmission type
    U16 inhibitTime;        // inhibit time (100us units)
    U16 eventTimer;         // event timer (ms)
    CO_PDO_mapping_t mapping[8]; // mapping table
} CO_TPDO_config_t;
```

**PDO transmission types**:

| Type | Value | Trigger condition |
|------|---|---------|
| Synchronous acyclic | 0 | Sent after SYNC only when data changes |
| Synchronous cyclic | 1-240 | Sent once every N SYNCs |
| Event-driven | 255 | Sent immediately on data change |
| RTR-triggered | 252-254 | Triggered by a remote frame request |
| Acyclic synchronous | 253 | Synchronous but not cyclic |

### 2.13 SDO block transfer

CANopenNode supports SDO block transfer, improving the efficiency of large data transfers:

```
SDO block transfer flow:

Client (master)                  Server (slave)
    |                               |
    |-- block download initiate ---->|
    |<-- block confirm (CRC) --------|
    |-- data sequence (block) ------>|
    |   [data frames 1-127]          |
    |<-- block response (ACK/NACK) --|
    |-- data sequence (block) ------>|
    |   [data frames 1-127]          |
    |   ...                          |
    |<-- block end ------------------|
    |-- SDO result ----------------->|
```

### 2.14 CiA 309-3 ASCII command interface

CANopenNode's ASCII command interface (CO_gateway_ascii.h/.c) implements the CiA 309-3 standard:

| Command | Function | Example |
|------|------|------|
| SDO read | [1] SDO read operation | SDO read 0x02 0x1017 0x00 i16 |
| SDO write | [1] SDO write operation | SDO write 0x02 0x1017 0x00 i16 1000 |
| NMT operation | [2] NMT command | NMT start 0x02 |
| LSS operation | [3] LSS command | LSS configure 0x02 125K |
| Heartbeat monitoring | [4] Heartbeat query | Heartbeat 0x02 |

---

## 4. Current state and ecosystem (continued)

### 4.4 Supported hardware platforms

| Architecture | Platform | Port status |
|------|------|---------|
| ARM Cortex-M3 | STM32F1 | Supported through CANopenDemo |
| ARM Cortex-M4 | STM32F4 | Supported through CANopenDemo |
| ARM Cortex-M7 | STM32H7 | Supported through CANopenDemo |
| PIC24/32 | Microchip | Standalone port |
| dsPIC33 | Microchip | Standalone port |
| AVR | Atmel | Standalone port |
| ColdFire | MCF5282 | Standalone port |
| Linux x86_64 | PC platform | Supported through CANopenLinux |
| Linux ARM | Raspberry Pi | Supported through CANopenLinux |

### 4.5 CANopenDemo example structure

CANopenDemo is the best starting point for learning CANopenNode:

| Example | Function | Prerequisites |
|------|------|---------|
| Basic example | Minimal CANopen device | Only a C compiler |
| STM32 + FreeRTOS | RTOS integration example | STM32 development board |
| Linux example | SocketCAN integration | Linux + CAN hardware |
| CiA 401 I/O | Digital/analog I/O device | CANopen network |

---

## 5. Market positioning (continued)

### 5.3 Compatibility with CiA device profiles

| Device profile | CANopenNode support | Notes |
|------------|----------------|------|
| CiA 401 (I/O) | Complete | Digital/analog I/O module reference |
| CiA 402 (drive) | Limited | Motion control requires additional implementation |
| CiA 406 (encoder) | Limited | Encoder profile reference |
| CiA 404 (measurement) | Limited | Measurement device interface |

### 5.4 Compliance in detail

| CiA standard | Scope | Test method |
|---------|---------|---------|
| CiA 301 v4.2 | Application layer and communication profile | CTT v3.0 |
| CiA 302 | Additional functionality | CTT optional tests |
| CiA 304 | Safety-related data | SRDO tests |
| CiA 305 | LSS layer setting | LSS test suite |
| CiA 309-3 | ASCII gateway | Functional verification |

---

## 7. Reference value for OpenDIADS (continued)

### 7.2 SYNC synchronization mechanism vs OpenDIADS StreamChannel

CANopenNode's SYNC synchronization mechanism has direct reference value for the OpenDIADS StreamChannel synchronization design:

| SYNC feature | Implementation | OpenDIADS equivalent |
|-----------|------|-------------|
| Broadcast SYNC message | Producer sends COB-ID 0x080 | StreamChannel synchronization signal |
| Synchronized PDO transmission | Send together after receiving SYNC | Batched data frames |
| Acyclic synchronization | Updated only when data changes | Event-driven StreamChannel |
| Cyclic synchronization | Sent at a fixed interval | Timer-driven StreamChannel |

### 7.3 What the non-blocking architecture teaches the OpenDIADS RT thread

All CANopenNode protocol components use a non-blocking design; each component provides a `process()` function:

```c
// CANopenNode's polled non-blocking processing
while (1) {
    CO_NMT_process(nmt, rxMsg);
    CO_PDO_process(pdo, rxMsg);
    CO_SDOserver_process(sdo, rxMsg);
    CO_EM_process(em, rxMsg);
    CO_HBconsumer_process(hbc, rxMsg);
    // ... more protocol components
    sleep_ms(1);
}
```

The OpenDIADS RT thread can reference this pattern: poll all Signal/StreamChannel/RPC processing functions every RT cycle to ensure deterministic execution time.

### 7.4 Object dictionary vs OpenDIADS HalDiscovery

| OD area | Purpose | Corresponding OpenDIADS HalDiscovery |
|---------|------|------------------------|
| 0x1000-0x1FFF | Communication parameters | Signal/StreamChannel configuration |
| 0x2000-0x5FFF | Manufacturer specific | Device-specific HAL parameters |
| 0x6000-0x9FFF | Standard device | Standard I/O device profiles |
| 0x5000-0x5FFF | Network parameters | Network configuration |

### 7.5 Overall assessment

| Dimension | Rating | Notes |
|------|------|------|
| Maturity | High | 10+ years, CiA CTT certified |
| Code quality | High | ANSI C, Doxygen, modular |
| OpenDIADS reference | High | Object dictionary, PDO/Signal, non-blocking architecture |
| Learning value | High | Complete CANopen protocol stack blueprint |
| Production readiness | High | Apache 2.0, commercially friendly |

CANopenNode's object-dictionary-driven architecture and non-blocking protocol processing model are among the most important reference implementations for OpenDIADS when designing HalDiscovery and the RT thread model. In particular, its PDO mapping mechanism is highly consistent with the runtime binding design philosophy of the OpenDIADS Signal.

---

> **This document was compiled from public information as of July 2026. CANopenNode versions and features are subject to the GitHub repository (https://github.com/CANopenNode/CANopenNode).**


### 2.15 Storage management

CANopenNode's storage subsystem (CO_storage.h/.c) provides non-volatile saving of object dictionary data:

| Storage type | Implementation | Notes |
|---------|------|------|
| CO_storageEeprom | EEPROM block device | Accessed through the eeprom.h interface |
| CO_storageRam | RAM storage | Lost on power failure |
| Automatic loading | Restore from EEPROM at power-up | Maintains configuration persistence |

### 2.16 Error handling

CANopenNode's error handling is implemented through CO_Emergency.h/.c and CO_Error.h/.c:

```c
// Emergency message object
typedef struct {
    U16 errorCode;        // error code (defined by CiA 301)
    U8 errorRegister;     // error register (0x1001)
    U32 infoCode;         // additional information code
    CO_CANtxBuf_t* txBuff; // CAN transmit buffer
} CO_Emergency_t;

// Error history
typedef struct {
    U16 errors;           // error count
    time_t lastOccurred;  // most recent error time
    U16 lastErrorCode;    // most recent error code
} CO_ErrorHistory_t;
```

### 2.17 LED indicators (CiA 303-3)

CANopenNode's LED indicator module (CO_LEDs.h/.c) conforms to the CiA 303-3 standard:

| LED state | Meaning | Corresponding NMT state |
|---------|------|-------------|
| Off | Device not powered | — |
| Single flash | Pre-operational state | Pre-operational |
| Double flash | Initialisation complete | Initialisation |
| Green steady | Operational state | Operational |
| Red steady | Emergency state | — |
| Alternating red/green | Booting | Boot-up |

### 2.18 Call relationships among CANopenNode component files

```
CANopen.h/.c (main entry)
├── CO_config.h (configuration)
├── CO_driver.h (CAN hardware abstraction)
├── CO_NMT_Heartbeat.h/.c (NMT + heartbeat)
├── CO_PDO.h/.c (PDO management)
│   └── CO_fifo.h/.c (FIFO buffer)
├── CO_SDOserver.h/.c (SDO server)
├── CO_SDOclient.h/.c (SDO client)
├── CO_Emergency.h/.c (emergency messages)
├── CO_HBconsumer.h/.c (heartbeat consumer)
├── CO_SYNC.h/.c (synchronization)
├── CO_TIME.h/.c (timestamp)
├── CO_LSS.h + CO_LSSmaster.h/.c + CO_LSSslave.h/.c (LSS)
├── CO_SRDO.h/.c + CO_GFC.h/.c (safety)
├── CO_gateway_ascii.h/.c (gateway)
├── CO_storage.h/.c (storage)
├── CO_trace.h/.c (tracing)
└── CO_LEDs.h/.c (indicators)
```

---

## 6. Product highlights (continued)

### 6.3 Configurability

CANopenNode's configuration is controlled by the `CO_config_t` structure in CO_config.h:

```c
// Configuration structure
typedef struct {
    U32 configFlags;           // enable/disable protocol components
    U8 NMT_startupState;       // NMT state after start-up
    U16 heartbeatProducerTime; // heartbeat time (ms)
    U8 SYNC_producer;          // whether to act as SYNC producer
    U16 SYNC_time;             // SYNC period (us)
    // more configuration items...
} CO_config_t;
```

**Configuration flags**:

| Flag | Function | Default |
|------|------|------|
| CO_CONFIG_NMT | NMT slave | Enabled |
| CO_CONFIG_PDO | PDO communication | Enabled |
| CO_CONFIG_SDO_SRV | SDO server | Enabled |
| CO_CONFIG_SDO_CLI | SDO client | Disabled |
| CO_CONFIG_EM | Emergency messages | Enabled |
| CO_CONFIG_HB_CONS | Heartbeat consumer | Disabled |
| CO_CONFIG_SYNC | SYNC handling | Disabled |
| CO_CONFIG_LSS | LSS services | Disabled |
| CO_CONFIG_SRDO | Safety data object | Disabled |
| CO_CONFIG_GATEWAY | ASCII gateway | Disabled |

### 6.4 CANopenLinux deployment

CANopenLinux is the Linux platform implementation based on CANopenNode:

```bash
# Install dependencies
sudo apt-get install build-essential git cmake libsocketcan-dev

# Build
git clone https://github.com/CANopenNode/CANopenLinux
cd CANopenLinux
git submodule update --init
mkdir build && cd build
cmake ..
make

# Start the CANopen daemon
sudo ./canopend --can="can0" --nodeid=1

# Use the cocomm command-line tool
cocomm "SDO read 0x02 0x1017 0x00 i16"
cocomm "NMT start 0x02"
```

---

## 7. Reference value for OpenDIADS (continued)

### 7.6 COB-ID priority encoding vs OpenDIADS HalQoS

CANopen's COB-ID encoding rules have reference value for the OpenDIADS HalQoS priority label design:

| CANopen COB-ID range | Function | Priority | Corresponding OpenDIADS HalQoS |
|-------------------|------|--------|-------------------|
| 0x000-0x07F | NMT/sync | Highest | Management Signal |
| 0x080-0x0FF | Emergency messages | High | Exception Signal |
| 0x100-0x1FF | PDO (real-time data) | Medium-high | Real-time StreamChannel |
| 0x200-0x5FF | SDO (configuration) | Medium | RPC calls |
| 0x600-0x7FF | Network management | Low | Management messages |

### 7.7 EMCY messages vs OpenDIADS exception Signal

CANopenNode's emergency message mechanism is a reference for the OpenDIADS exception Signal design:

| EMCY feature | Implementation | OpenDIADS equivalent |
|-----------|------|-------------|
| Error code | 16-bit standard error code | Error type enumeration |
| Error register | 8-bit error register | Error status bitmap |
| Automatic sending | Sent automatically when an error occurs | Exception Signal triggered automatically |
| Configurable | Enable/disable | HalQoS configuration |

### 7.8 Overall assessment

| Dimension | Rating | Notes |
|------|------|------|
| Maturity | High | 10+ years, CiA CTT certification tests |
| Code quality | High | Modular ANSI C, complete Doxygen documentation |
| OpenDIADS HAL reference | High | Object dictionary, PDO/Signal mapping, non-blocking architecture |
| Learning value | High | Complete CANopen protocol stack implementation blueprint |
| Production readiness | High | Apache 2.0 license, commercially friendly |
| Online documentation | High | Doxygen HTML documentation + online manual |

CANopenNode's object-dictionary-driven architecture and non-blocking protocol processing model are among the most important reference implementations for OpenDIADS when designing HalDiscovery and the RT thread model. Its PDO mapping mechanism is highly consistent with the runtime binding design philosophy of the OpenDIADS Signal.

---

> **This document was compiled from public information as of July 2026. CANopenNode versions and features are subject to the GitHub repository (https://github.com/CANopenNode/CANopenNode).**