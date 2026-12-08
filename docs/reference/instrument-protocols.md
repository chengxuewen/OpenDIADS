# Industrial Instrumentation Communication Standards: HART / Foundation Fieldbus / PROFIBUS PA / PROFINET

> Document positioning: a reference baseline of industrial instrumentation communication protocols for the protocol adapter layer design of OpenDIADS HAL.

---

## Contents

1. [Product Profiles](#1-product-profiles)
   - [HART Protocol](#11-hart-protocol)
   - [Foundation Fieldbus (FF)](#12-foundation-fieldbus-ff)
   - [PROFIBUS PA](#13-profibus-pa)
   - [PROFINET](#14-profinet)
2. [Technical Characteristics](#2-technical-characteristics)
3. [Feature Overview](#3-feature-overview)
4. [Current Status and Ecosystem](#4-current-status-and-ecosystem)
5. [Market Positioning](#5-market-positioning)
6. [Product Highlights](#6-product-highlights)
7. [Reference Value for OpenDIADS](#7-reference-value-for-opendiads)

---

## 1. Product Profiles

### 1.1 HART Protocol

#### Basic Information

| Attribute | Content |
|------|------|
| **Full name** | HART (Highway Addressable Remote Transducer) protocol |
| **Standards body** | FieldComm Group (formerly HART Communication Foundation, merged with Fieldbus Foundation in 2015) |
| **First release** | 1986 (HART 5), developed by Rosemount Inc. (now Emerson) |
| **IEC standard** | IEC 62591 (WirelessHART, approved 2009); HART is also listed as IEC 61784-1 CPF 9 (Communication Profile Family 9) |
| **Current version** | HART 7.9 (updated 2024); the Specification Kit contains 17 documents |
| **Website** | https://www.fieldcommgroup.org |

#### Key Milestones

| Version | Year | Key Features |
|------|------|---------|
| HART 5 | 1986 | 4-20mA analog + FSK digital overlay, point-to-point and multidrop modes (max 15 devices), PV with status, device status |
| HART 6 | ~2000 | All variables with status, enhanced multivariable support, digital loop check, local interface lock, 32-character Tag, peer-to-peer messaging |
| HART 7 | ~2007 | WirelessHART (IEC 62591), HART-IP (HART over Ethernet), multidrop expanded to 63 devices, event reporting (Report by Exception), timestamps, PV trend, synchronized sampling |

#### Core Value Proposition

HART's design philosophy is "**stacking digital communication on top of the existing 4-20mA**", which lets a plant upgrade to smart-instrument functionality without replacing its wiring. This is the most successful **backward-compatibility** strategy in the history of industrial automation -- more than 40 million HART devices are deployed worldwide (according to FieldComm Group).

HART's core ideas:
- **Analog + digital dual channel**: the 4-20mA loop carries the primary process variable (PV), while the FSK digital signal carries device diagnostics, configuration, and multivariable data
- **Incremental upgrade**: conventional 4-20mA instruments gain digital functionality immediately through a HART hand-held terminal
- **Fieldbus transition**: WirelessHART and HART-IP offer wiring-free options for greenfield plants and retrofit projects

---

### 1.2 Foundation Fieldbus (FF)

#### Basic Information

| Attribute | Content |
|------|------|
| **Full name** | FOUNDATION Fieldbus |
| **Standards body** | FieldComm Group (formerly Fieldbus Foundation, merged with HART Communication Foundation in 2015) |
| **First release** | 1996 (H1), 2000 (HSE) |
| **IEC standard** | IEC 61158 Type 1 (H1 + HSE), IEC 61804 (Function Blocks), IEC 61784-1 CPF 1 |
| **Technical specification** | Complete specification package (H1 / HSE / Physical Layer / Application Guides), consisting of 20+ documents |
| **Website** | https://www.fieldcommgroup.org |

> **Key clarification**: Foundation Fieldbus and HART are **two different protocols**. Before 2015 they were managed by two independent standards bodies (HART Communication Foundation and Fieldbus Foundation); after the two merged into FieldComm Group in 2015 they are managed by the same organization, but the protocols themselves are entirely different.

#### Key Milestones

| Milestone | Year | Description |
|--------|------|------|
| ISA SP50 committee formed | 1985 | Starting point of fieldbus standardization |
| ISP + WorldFIP merger | 1994 | Fieldbus Foundation founded |
| H1 (31.25 kbps) released | 1996 | First version of the physical layer + data link layer |
| HSE (100 Mbps) released | 2000 | High-speed Ethernet backbone |
| FF-SIF released | ~2008 | Functional safety (Safety Instrumented Functions) |
| ITK 6.x released | 2010s | Enhanced interoperability testing |
| Merger with HART CF | 2015 | FieldComm Group founded |

#### Core Value Proposition

Foundation Fieldbus was designed to achieve "**control in the field**" -- moving control functions such as PID from the central controller of a traditional DCS down into the field instruments themselves. Its core selling points:
- **Fully digital communication**: everything from instrument to control room is digital, with no loss of precision
- **Distributed control**: function blocks such as AI/PID/AO execute in the field device, with no central controller required
- **Device interoperability**: any FF-registered device can be used interchangeably in any FF host system (guaranteed by ITK certification)
- **Two-wire bus power**: an H1 segment can supply power and carry communication at the same time, reducing wiring cost

---

### 1.3 PROFIBUS PA

#### Basic Information

| Attribute | Content |
|------|------|
| **Full name** | PROFIBUS PA (Process Automation) |
| **Standards body** | PROFIBUS & PROFINET International (PI), headquartered in Karlsruhe, Germany |
| **First release** | 1996 (PROFIBUS PA) |
| **IEC standard** | IEC 61158 Type 3 (PROFIBUS) + Type 10 (PROFINET), IEC 61784-1 CPF 3 |
| **Members** | More than 1,400 member companies worldwide |
| **Website** | https://www.profibus.com |

> Note: PROFIBUS PA uses the **same physical layer** as Foundation Fieldbus H1 (IEC 61158-2 MBP, Manchester Bus Powered, 31.25 kbps), but the application-layer protocols are completely different. The same cable can carry either protocol, but not both at the same time.

#### Key Milestones

| Milestone | Year | Description |
|--------|------|------|
| PROFIBUS DP released | 1993 | High-speed factory automation bus (RS-485, 12 Mbps) |
| PROFIBUS PA released | 1996 | Process automation version (MBP physical layer, intrinsically safe) |
| PROFINET released | 2000s | Ethernet successor |
| PROFIsafe released | ~2005 | Functional safety protocol layer (SIL3) |
| PROFIenergy released | ~2010 | Energy management protocol |
| PROFINET IRT | 2000s | Isochronous real-time communication |
| PROFINET over TSN | 2023+ | TSN integration (V2.4+) |

---

### 1.4 PROFINET

#### Basic Information

| Attribute | Content |
|------|------|
| **Full name** | PROFINET (Process Field Network) |
| **Standards body** | PROFIBUS & PROFINET International (PI) |
| **Positioning** | Industrial Ethernet successor to PROFIBUS DP/PA |
| **IEC standard** | IEC 61158 Type 10, IEC 61784-2 CPF 3 (real-time Ethernet) |
| **Latest specification** | V2.5 (released April 2026), adding comprehensive security integration + the SXP transport protocol |
| **Website** | https://www.profibus.com |

#### Core Value Proposition

PROFINET's core positioning is "**one network for all**" -- using standard Ethernet to carry all communication from non-real-time configuration to high-precision motion:
- **Non-real-time (NRT)**: TCP/IP, used for configuration and diagnostics (~100ms)
- **Real-time (RT)**: bypasses the TCP/IP stack, software real-time (1-10ms cycle)
- **Isochronous real-time (IRT)**: hardware time-slot slicing, 31.25µs cycle, <1µs jitter
- **TSN**: IEC/IEEE 60802 integration, supporting time-sensitive networking

---

## 2. Technical Characteristics

### 2.1 Physical Layer Comparison

| Dimension | HART (wired) | WirelessHART | FF H1 | PROFIBUS PA | PROFIBUS DP | PROFINET |
|------|-------------|-------------|-------|-------------|-------------|----------|
| **Transmission medium** | 4-20mA copper cable (shielded twisted pair) | 2.4 GHz radio | Shielded twisted pair (Type A) | Shielded twisted pair (Type A) | RS-485 twisted pair | Ethernet copper / fiber |
| **Transmission rate** | 1,200 bps (FSK) | 250 kbps (IEEE 802.15.4) | 31.25 kbps | 31.25 kbps | Up to 12 Mbps | 100 Mbps / 1 Gbps |
| **Modulation** | FSK (Bell 202): 1,200Hz="1", 2,200Hz="0" | O-QPSK + DSSS + FHSS | Manchester encoding | Manchester encoding | NRZ (RS-485) | Ethernet (100BASE-TX/1000BASE-T) |
| **Power supply** | 4-20mA loop powered | Battery / energy harvesting | Bus powered (9-32V DC) | Bus powered (MBP) | Separate supply | Separate supply / PoE |
| **Topology** | Point-to-point or multidrop (bus) | Mesh | Bus / daisy-chain / tree | Bus / daisy-chain / tree | Linear bus | Star / line / ring / tree |
| **Maximum distance** | ~3,000m (depends on cable) | 200m between nodes / 2,000m LOS (line of sight) | 1,900m (trunk + spur total) | 1,900m | 1,200m (depends on rate) | 100m (copper) / several kilometers (fiber) |
| **Maximum devices per segment** | 1 (point-to-point) or 15 (multidrop HART 5/6), 63 (HART 7 multidrop) | 250+ devices (per gateway) | Up to 32 devices/segment (typically 12-16) | Up to 32 devices/segment | Up to 32 stations/segment | Unlimited (switch cascading) |
| **Intrinsic safety** | Supported (IS barrier) | IS battery powered | FISCO model | FISCO model | Not applicable (usually safe area) | Not applicable |

### 2.2 Protocol Stack Architecture

#### 2.2.1 HART Protocol Stack (OSI Model Mapping)

```
┌─────────────────────────────────────────────────────────────┐
│HART Application Layer                                       │
│┌──────────────────────────────────────────────────────┐     │
││Command system (Universal / Common Practice /         │     │
││         Device Specific Commands)                    │     │
││Data type definitions (PV/SV/TV/QV, Dynamic Variables)│     │
││HART-IP mapping layer (HART-IP: UDP/TCP 5094)         │     │
│└──────────────────────────────────────────────────────┘     │
├─────────────────────────────────────────────────────────────┤
│HART Network Layer & Transport Layer                         │
│┌────────────────────────────────────────────────────┐       │
││Unified network layer (Token-Passing + TDMA + IP)   │       │
││End-to-end transmission reliability and flow control│       │
│└────────────────────────────────────────────────────┘       │
├─────────────────────────────────────────────────────────────┤
│HART Data Link Layer                                         │
│┌────────────────────────────┐ ┌────────────────────────────┐│
││Token-Passing               │ │TDMA (WirelessHART)         ││
││(wired HART)                │ │10ms time slot              ││
││Master-slave polling + burst│ │Superframe cyclic scheduling││
│└────────────────────────────┘ └────────────────────────────┘│
├─────────────────────────────────────────────────────────────┤
│HART Physical Layer                                          │
│┌─────────────────────┐ ┌──────────────────┐                 │
││FSK Bell 202         │ │IEEE 802.15.4-2006│                 │
││4-20mA analog overlay│ │2.4GHz DSSS O-QPSK│                 │
│└─────────────────────┘ └──────────────────┘                 │
└─────────────────────────────────────────────────────────────┘
```

**HART command structure layering**:

| Command category | Command number range | Description |
|---------|-----------|------|
| **Universal Commands** | 0-30 | Mandatory for all HART devices. E.g.: read PV (cmd 1), read PV current and percent of range (cmd 2), read dynamic variables (cmd 3), write PV units (cmd 44), and so on |
| **Common Practice Commands** | 32-126 | Recommended for implementation, covering the common functions of most instruments. E.g.: read additional variables (cmd 33), set range (cmd 35), loop test (cmd 40), burst mode configuration (cmd 103-109), and so on |
| **Device Specific Commands** | 128-253 | Vendor-defined, e.g. special sensor calibration, proprietary diagnostics, and so on |

**HART dynamic variables**:
- **PV** (Primary Variable): usually mapped to the 4-20mA analog signal
- **SV** (Secondary Variable)
- **TV** (Tertiary Variable)
- **QV** (Quaternary Variable)
- Each variable carries a status byte (Quality: Good/Uncertain/Bad, Limit Status, Device Family Status)

#### 2.2.2 Foundation Fieldbus H1 Protocol Stack

```
┌─────────────────────────────────────────────────────────┐
│FF Application Layer                                     │
│┌──────────────────────────────────────────────────────┐ │
││Function Block Application Process                    │ │
││┌──┐ ┌──┐ ┌───┐ ┌──┐ ┌──┐                             │ │
│││AI│ │AO│ │PID│ │DI│ │RA│                             │ │
││└──┘ └──┘ └───┘ └──┘ └──┘                             │ │
││Transducer Block (sensor/actuator specific parameters)│ │
││Resource Block (device identification + diagnostics)  │ │
│├──────────────────────────────────────────────────────┤ │
││Fieldbus Message Specification (FMS)                  │ │
││- VCR (Virtual Communication Relationship)            │ │
││- Publisher/Subscriber (cyclic data)                  │ │
││- Client/Server (acyclic)                             │ │
││- Report Distribution (alarms/events)                 │ │
│├──────────────────────────────────────────────────────┤ │
││Fieldbus Access Sublayer (FAS)                        │ │
│└──────────────────────────────────────────────────────┘ │
├─────────────────────────────────────────────────────────┤
│FF Data Link Layer (H1)                                  │
│┌───────────────────────────────────────────────────────┐│
││Link Active Scheduler (LAS)                            ││
││- Compel Data (CD): forces device cyclic data broadcast││
││- Pass Token (PT): grants acyclic communication        ││
││- Time Distribution (TD): network-wide clock sync      ││
││- Probe Node (PN): probes newly attached devices       ││
││- Live List maintenance                                ││
││Token-Passing logical ring + Schedule                  ││
││Device roles: Basic / Link Master / Bridge             ││
│└───────────────────────────────────────────────────────┘│
├─────────────────────────────────────────────────────────┤
│FF Physical Layer (H1, IEC 61158-2)                      │
│┌────────────────────────────────────────────────┐       │
││Manchester encoding, 31.25 kbps                 │       │
││Bus power (9-32V DC), intrinsically safe (FISCO)│       │
││MBP (Manchester Bus Powered)                    │       │
│└────────────────────────────────────────────────┘       │
└─────────────────────────────────────────────────────────┘
```

**FF device block model**:

| Block type | Function | Typical examples |
|--------|------|---------|
| **Resource Block** | Device hardware information, manufacturer ID, device status diagnostics | One per device |
| **Transducer Block** | Sensor/actuator-specific parameters (calibration, range, linearization, etc.) | Temperature RTD Transducer, Pressure Transducer |
| **Function Block** | Control functions | AI (analog input), AO (analog output), DI (digital input), DO (digital output), PID (proportional-integral-derivative control), RA (ratio), SPL (splitter), ISEL (input selector), CHAR (characterizer), and so on |

**Link Active Scheduler (LAS) -- the core scheduler of FF H1**:

The LAS is the device on an H1 segment that arbitrates communication (each segment has exactly one active LAS at a time, and may have several backup Link Masters). Its responsibilities:
1. **Compel Data (CD)**: forces a designated device to broadcast its Publisher data at a deterministic moment according to the schedule
2. **Pass Token (PT)**: hands tokens to devices in ascending address order within the acyclic time window, granting permission for acyclic communication
3. **Time Distribution (TD)**: periodically broadcasts network-wide clock synchronization frames
4. **Probe Node (PN)**: sends probe frames to unused addresses to discover newly attached devices
5. **Live List maintenance**: maintains the list of all active devices and periodically broadcasts it to backup LAS devices

**VCR (Virtual Communication Relationship) types**:

| VCR type | Communication mode | Trigger | Purpose |
|----------|---------|---------|------|
| **Publisher/Subscriber** | 1:N broadcast (unidirectional) | CD Token (cyclic) | Process variable transfer between function blocks |
| **Client/Server** | 1:1 request/response | PT Token (acyclic) | Configuration, diagnostics, parameter read/write |
| **Report Distribution** | 1:N broadcast (event driven) | PT Token (acyclic) | Alarm and event notification |

**HSE (High Speed Ethernet) architecture**:

HSE is the Ethernet backbone layer of FF, used to connect multiple H1 segments and host systems:
- Transmission rate: 100 Mbps
- Device roles: HSE Linking Device (connects H1 segments to HSE), HSE Field Device (FF device connected directly to Ethernet), HSE Host
- Data republishing between H1 and HSE is realized through Linking Devices (such as ABB LD 800HSE/810HSE)

#### 2.2.3 PROFIBUS PA / PROFINET Protocol Stack

```
┌────────────────────────────────────────────────────────────┐
│Application Process                                         │
│┌──────────────────────────────────────────────────────────┐│
││PA Profile / PROFIdrive / PROFIenergy / ...               ││
││Parameter model (Slot + Index addressing)                 ││
││Diagnostics model (modular diagnostics)                   ││
│├──────────────────────────────────────────────────────────┤│
││DPV0 (cyclic data exchange) / DPV1 (acyclic data exchange)││
││DPV2 (isochronous + clock sync)                           ││
│└──────────────────────────────────────────────────────────┘│
├────────────────────────────────────────────────────────────┤
│Data Link Layer                                             │
│┌───────────────────┐ ┌──────────────────────┐              │
││PROFIBUS DP/PA     │ │PROFINET RT/IRT/NRT   │              │
││Token-Passing      │ │RT: VLAN + priority   │              │
││(DP: RS-485)       │ │IRT: time-slot slicing│              │
││(PA: MBP + coupler)│ │NRT: TCP/UDP/IP       │              │
│└───────────────────┘ └──────────────────────┘              │
├────────────────────────────────────────────────────────────┤
│Physical Layer                                              │
│┌────────────────┐ ┌─────────────────────────┐              │
││RS-485 / MBP    │ │Ethernet (100M/1G)       │              │
││(PA via DP/PA   │ │PoE (Powered Device)     │              │
││coupler or Link)│ │APL (Advanced Phys.      │              │
│└────────────────┘ │Layer, Ethernet to field)│              │
│                   └─────────────────────────┘              │
└────────────────────────────────────────────────────────────┘
```

**PROFIBUS device types (DP side)**:

| Category | Function |
|------|------|
| **DP Master Class 1 (DPM1)** | Central controller (PLC), performs cyclic data exchange |
| **DP Master Class 2 (DPM2)** | Programming/diagnostic tool |
| **DP Slave** | Field I/O, drives, sensors/actuators |

**PROFIBUS PA proxy architecture**:

PA devices cannot connect directly to a PROFIBUS DP master; they need a proxy for conversion:
- **DP/PA Coupler**: transparent conversion; the PA segment rate is limited to 31.25 kbps, and PA devices are directly visible to the DP master
- **DP/PA Link**: intelligent gateway; the PA segment has its own bus cycle, and DP and PA are decoupled

```
┌──────────┐        ┌──────────────┐        ┌────────────────────┐
│DP Master │ ──DP── │DP/PA Coupler │ ──PA── │PA Devices          │
│(PLC)     │ 12Mbps │(transparent) │ 31.25k │(transmitter/valve) │
└──────────┘        └──────────────┘        └────────────────────┘
```

**PROFINET communication channels**:

| Channel | Technology | Cycle | Jitter | Applicable scenario |
|------|------|------|------|---------|
| **NRT (non-real-time)** | TCP/UDP/IP | ≥100ms | - | Parameter configuration, diagnostics, web server |
| **RT (real-time)** | Bypasses the TCP/IP stack, VLAN priority | 1-10ms | - | Regular I/O data exchange |
| **IRT (isochronous real-time)** | Hardware time-slot slicing (RED/GREEN phases), network-wide clock synchronization | 31.25µs-4ms | <1µs | High-precision motion control, multi-axis synchronization |
| **TSN (time-sensitive networking)** | IEEE 802.1Qbv time-aware shaping (V2.4+) | <1ms | - | Converged IT/OT networks |

**How PROFINET IRT works**:

IRT divides Ethernet bandwidth into two time slices (phases):
- **RED Phase**: only IRT data frames (RTC3) are allowed; the controller precomputes the schedule down to exactly when each frame leaves which port
- **GREEN Phase**: open to all non-IRT communication (standard TCP/IP and other PROFINET RT frames)

Through network-wide clock synchronization (accuracy <1µs) and time-slot slicing, IRT can guarantee one closed input -> process -> output loop within a 31.25µs cycle.

**PROFIsafe -- functional safety protocol**:

PROFIsafe is a safety layer stacked on top of PROFIBUS/PROFINET communication (the "black channel" principle):
- Safety level: supports SIL3 (IEC 61508) / PL e (ISO 13849)
- The protocol includes: consecutive numbering (Sign-of-Life), time expectation + acknowledgement (watchdog), F-address (sender/receiver identification), CRC check
- Minimum safety data: 1-13 bytes (factory automation), maximum supported 123 bytes
- Certification: certified by safety assessment bodies such as IFA and TÜV
- "Black channel" principle: PROFIsafe does not care about the underlying transmission medium and protocol; it only protects the integrity of the payload

**GSD (General Station Description)**:

PROFIBUS/PROFINET uses GSD files to describe device characteristics:
- **PB-GSD**: PROFIBUS devices, keyword text format (GSDL, GSD Language)
- **PN-GSD**: PROFINET devices, XML format (GSDML, GSD Markup Language)
- GSD contents: device identification (VendorID + DeviceID), module/submodule structure, communication parameters, diagnostic information, F-Parameter (PROFIsafe)
- Mandatory nature: every certified device must provide a GSD file, and certification testing checks GSD correctness

### 2.3 Device Description Technology Comparison

| Dimension | HART (DDL/EDDL) | FF (DD/CFF) | PROFIBUS/PROFINET (GSD) |
|------|----------------|-------------|------------------------|
| **Language** | EDDL (Electronic Device Description Language, IEC 61804-3) | DD (Device Description) + CFF (Capability File) | GSDL (text) / GSDML (XML) |
| **Standard** | IEC 61804-3 | IEC 61804 | IEC 61784 (profile definition) |
| **Next generation** | FDI (Field Device Integration, merging EDDL + FDT/DTM) | FDI | FDI + PA Profile |
| **Core function** | Describes device parameters, methods, menu structure | Describes block parameters, VCR definitions, function block capabilities | Describes module/submodule structure, IO data layout, parameters |
| **Certification** | FCG registration | ITK (Interoperability Test Kit) | PI certification testing |

---

## 3. Feature Overview

### 3.1 HART Feature List

| Feature category | Specific feature | Version requirement |
|---------|---------|---------|
| **Basic process data** | PV (4-20mA analog signal) + digital reads of SV/TV/QV | HART 5+ |
| **Multivariable reads** | Read all dynamic variables with a single command | HART 5+ |
| **Device diagnostics** | Device status (bit mask), extended device status (HART 6+, 14 bytes) | HART 5+ |
| **Status bytes** | Per-variable quality status (Good/Uncertain/Bad) | HART 6+ |
| **Burst mode** | Device autonomously publishes data periodically (no host polling required) | HART 5+ |
| **Event notification** | Report by Exception (sent when a process value exceeds limits or device status changes) | HART 7 |
| **Timestamps** | Sample timestamps on data (1ms accuracy) | HART 7 |
| **PV trend** | Device buffers historical data internally and uploads it to the host in batches | HART 7 |
| **Synchronized sampling** | Multiple devices sample synchronously | HART 7 |
| **Loop test** | Locks the 4-20mA output at a specified value to verify loop integrity | HART 5+ |
| **Multidrop mode** | Up to 15 (HART 5/6) or 63 (HART 7) devices sharing one loop | HART 5+ |
| **Wireless communication** | WirelessHART mesh network, 2.4GHz, TSMP (Time Synchronized Mesh Protocol) | HART 7 |
| **Ethernet communication** | HART-IP over UDP/TCP (port 5094), IPv4/IPv6 | HART 7 |
| **Security** | Wired: Token-Passing access control; Wireless: AES-128 encryption + hop-by-hop authentication + end-to-end encryption | HART 7 |
| **Battery operation** | Ultra-low-power communication mode + smart reporting (send only on value change or timeout) | HART 7/WirelessHART |

### 3.2 Foundation Fieldbus Feature List

| Feature category | Specific feature | Description |
|---------|---------|------|
| **Process data exchange** | Publisher/Subscriber 1:N cyclic broadcast | LAS schedules precisely with CD Token, typical 100ms-1s cycle |
| **Device parameterization** | Client/Server 1:1 acyclic services | Read/write function block parameters, calibration, configuration |
| **Alarms and events** | Report Distribution | Process alarms (Hi-Hi, Hi, Lo, Lo-Lo), device fault alarms |
| **Control functions** | Standard function blocks (AI/AO/DI/DO/PID/RA/SPL/...) | PID can execute in a field transmitter or valve positioner |
| **Link scheduling** | Link Active Scheduler (LAS) | Multiple devices on one H1 segment can be configured as Link Master (backup LAS) |
| **Clock synchronization** | Time Distribution (TD) | ±1ms network-wide synchronization accuracy |
| **Device attachment** | Probe Node (PN) + address assignment | New devices are detected automatically and join the Live List |
| **Redundancy** | Backup LAS + HSE redundant linking devices | LD 800HSE/810HSE support redundant pairs |
| **Intrinsic safety** | FISCO (Fieldbus Intrinsically Safe Concept) | A single segment can support 4-8 intrinsically safe devices |
| **Safety functions** | FF-SIF (Safety Instrumented Functions) | Safety level SIL2/SIL3 |
| **Interoperability** | ITK (Interoperability Test Kit) certification | Any ITK-certified device can be swapped in any FF host |
| **Function block scheduling** | Macrocycle concept | The LAS schedules the execution time of every VCR precisely within the macrocycle |

### 3.3 PROFIBUS PA Feature List

| Feature category | Specific feature | Description |
|---------|---------|------|
| **Cyclic data exchange** | DPV0: master polls slaves, slaves respond | Input/output data exchanged every DP cycle |
| **Acyclic parameter access** | DPV1: acyclic read/write | Device parameters addressed via Slot + Index |
| **Isochronous synchronization** | DPV2: isochronous mode | Master and slave synchronize clocks, used for high-speed motion control |
| **Process automation** | PA Profile | Standardized behavior parameters for transmitters, valves, binary devices |
| **Functional safety** | PROFIsafe | SIL3, black-channel overlay |
| **Device description** | GSD file | Describes device communication parameters and module characteristics |
| **Intrinsic safety** | FISCO (same physical layer as FF H1) | Intrinsically safe implementation on the MBP physical layer |
| **Proxy gateway** | DP/PA Coupler or DP/PA Link | Connects PA segments to the DP network |

### 3.4 PROFINET Feature List

| Feature category | Specific feature | Description |
|---------|---------|------|
| **Cyclic IO data** | RT communication channel | 1-10ms update cycle (CC-A/B/C) |
| **Isochronous synchronization** | IRT communication channel | 31.25µs-4ms cycle, <1µs jitter, ±1µs clock accuracy (CC-C) |
| **Acyclic services** | NRT / Record Data | Read/write parameters, diagnostics, topology discovery |
| **Device replacement** | Automatic device recovery (no engineering tool required) | Addressed by device name (not IP), simplifying replacement |
| **Network topology** | LLDP + SNMP | Automatic discovery of the physical network topology, used for IRT schedule optimization |
| **Functional safety** | PROFIsafe | SIL3, safety layer stacked on the standard communication channel |
| **Energy management** | PROFIenergy | Pauses devices during non-production periods to save energy |
| **Process automation** | PA Profile for PROFINET | The PROFIBUS PA device parameter model extends to PROFINET |
| **Drive control** | PROFIdrive | Standardized application profile for encoders, frequency converters, servo drives |
| **Diagnostics** | Channel-level diagnostics + module status | Modular device model (Slot + Subslot + Channel) |
| **Redundancy** | S2 (system redundancy) / R1 (ring redundancy) | PROFINET MRP (Media Redundancy Protocol) |
| **Security integration** | Secure SXP over TCP (V2.5+) | Secure configuration (IDevID certificates), secure communication |
| **TSN integration** | PROFINET over TSN (V2.4+) | Time-deterministic communication for converged OT/IT networks |

---

## 4. Current Status and Ecosystem

### 4.1 HART Ecosystem Status

| Dimension | Current status |
|------|------|
| **Global deployment** | More than 40 million HART devices in online operation (FieldComm Group data) |
| **Device manufacturers** | 200+ manufacturers worldwide produce HART-certified devices |
| **WirelessHART networks** | 50,000+ wireless networks deployed |
| **WirelessHART registered products** | Devices from 15 manufacturers are FCG-registered |
| **WirelessHART gateways** | Emerson 1410S/781S (200+ devices), INTREPID (250 devices/gateway), and so on |
| **Specification version** | HART 7.9 (latest specification); the WirelessHART specification is updated periodically (IEC 62591:2016 + 2021 Corrigendum) |
| **Host system support** | Almost all DCS (Emerson DeltaV, Honeywell Experion, ABB 800xA, Siemens PCS 7) support HART natively |
| **HART-IP progress** | Gradually gaining adoption, used to connect HART networks to the plant Ethernet (enhanced in HART 7.7) |
| **FDI progress** | FieldComm Group and PI jointly promote FDI (merging EDDL + FDT/DTM); FDI 1.0 has been released and is in the industry adoption phase |
| **Certification program** | FCG provides development and registration services, including: protocol stack testing, physical layer testing, EDD testing, interoperability testing |

### 4.2 Foundation Fieldbus Ecosystem Status

| Dimension | Current status |
|------|------|
| **Global deployment** | Millions of FF nodes in online operation (mainly in the process industries) |
| **Device manufacturers** | 50+ manufacturers worldwide (including Emerson, ABB, Yokogawa, Endress+Hauser, Siemens, Pepperl+Fuchs, and others) |
| **Registered devices** | All FF devices must pass ITK certification and FCG registration |
| **Host systems** | Emerson DeltaV, ABB 800xA, Yokogawa CENTUM VP, Honeywell Experion PKS and others support it natively |
| **Linking Device** | ABB LD 800HSE/810HSE (4 H1 channels, redundancy support), Pepperl+Fuchs, and others |
| **Intrinsic safety** | The FISCO model is widely used (maximum 1,000m trunk, 60m spur, 255m longest spur) |
| **HSE deployment** | Mainly concentrated on plant backbone connections; HSE field devices are rare (the market is squeezed by PROFINET/EtherNet/IP) |
| **Trend** | The share of new projects adopting Foundation Fieldbus is **declining** (more move to PROFINET PA or Ethernet-APL), but the installed base is enormous and long-term maintenance demand continues |

### 4.3 PROFIBUS PA / PROFINET Ecosystem Status

| Dimension | Current status |
|------|------|
| **PI members** | More than 1,400 member companies worldwide |
| **PROFIBUS nodes** | As of 2024, more than 64 million PROFIBUS nodes installed worldwide |
| **PROFINET nodes** | As of 2024, more than 60 million PROFINET nodes installed worldwide, with annual growth of 20%+ |
| **PROFINET certified devices** | Thousands of device types from 300+ manufacturers |
| **PROFIsafe** | Millions of safety nodes deployed cumulatively (SIL3 certified), recognized by IFA/TÜV |
| **PROFIenergy** | Widely used in industries such as automotive manufacturing |
| **APL (Advanced Physical Layer)** | An emerging technology since 2019 -- extends Ethernet to the field over 2-wire cable (10 Mbps, up to 1,000m), directly replacing 4-20mA connections. PI's PROFINET over APL is one of the most active proponents |
| **GSD tools** | PI provides the GSD checking tool (GSD Checker); all certified devices must pass GSD verification |
| **Test laboratories** | 10+ PI-certified test laboratories worldwide (including ITEI in China) |

---

## 5. Market Positioning

### 5.1 Protocol Positioning Matrix

| Dimension | HART | Foundation Fieldbus | PROFIBUS PA | PROFINET |
|------|------|---------------------|-------------|----------|
| **Primary market** | Process industries (chemical, petrochemical, pharmaceutical, power) | Process industries (refining, chemical, pharmaceutical) | Process industries + mixed factory automation | All industries (process + discrete manufacturing) |
| **Typical applications** | Instrument configuration, device diagnostics, asset management | Loop control (PID in the field), distributed control | Process variable monitoring + predictive maintenance | High-speed motion control, production line IO, process control |
| **Deployment type** | Mainly retrofit (brownfield), also used for new build (greenfield) | Mainly new build (greenfield), little retrofit | Mainly new build (traditional PA), gradually migrating to PROFINET PA | Mainly new build; the fastest-growing industrial Ethernet standard |
| **System complexity** | Low (stacked on 4-20mA) | High (requires FF engineering tools, ITK certification) | Medium (DP/PA bridging needs extra components) | Medium-high (line/ring topologies need planning) |
| **Cost** | Low (no wiring replacement) | Medium-high (needs FF-specific hardware + engineering training) | Medium (PA couplers/links add cost) | Medium (uses standard Ethernet components, but IRT needs dedicated switches) |
| **Technology maturity** | Extremely mature (40-year history) | Mature (25-year history), but in decline | Mature (25-year history), migrating to PROFINET | Mature + fast growing (20-year history) |
| **Future trend** | -> FDI + HART-IP + WirelessHART developing in parallel | -> Gradually replaced by PROFINET PA / Ethernet-APL | -> Migrating to PROFINET over APL | -> TSN integration, becoming the de facto standard for "one network for all" |

### 5.2 Key Differences Between HART and Other Protocols

The biggest difference between HART and the other protocols lies in its **transitional design**:
- **HART is not a "fully digital bus"** but an "analog + digital hybrid" -- which means it cannot execute control functions in the field device the way FF or PROFIBUS can
- **The value of WirelessHART**: once HART 7 introduced WirelessHART, HART gained **wireless mesh networking capability**, which is uniquely advantageous where wiring costs in explosion-hazard areas are extremely high
- **The value of HART-IP**: it brings Ethernet into the HART world, so HART data can enter the plant IT network directly without special HART multiplexers

### 5.3 Differentiation Between Foundation Fieldbus and PROFIBUS PA

These two protocols use the **same physical layer** (IEC 61158-2 MBP), but their application-layer design philosophies are completely different:

| Dimension | Foundation Fieldbus | PROFIBUS PA |
|------|---------------------|-------------|
| **Location of control** | Control in the field (executed in Function Blocks) | Control in the center (executed in the DP Master) |
| **Device intelligence** | High (devices can execute function blocks) | Low (devices are mainly I/O + parameterization) |
| **Communication authority** | LAS centralized arbitration | DP Master-driven polling |
| **Engineering complexity** | High (requires designing function block connections and macrocycle scheduling) | Medium (GSD import + parameterization) |
| **Flexibility** | Very high (function blocks can be freely distributed between devices and the host) | Moderate (cyclic data exchange is mainly controlled by the master) |

This difference has led to a natural market split:
- FF has an advantage in **large chemical/refining integrated projects** (distributed control avoids central marshalling cabinets + massive loop control demand)
- PROFIBUS PA is more advantageous in **medium-sized process plants and hybrid industries** (food and beverage, water treatment, pharmaceutical) (naturally tied to mainstream DCS such as Siemens PCS 7/PCS neo)

### 5.4 The Rise of PROFINET and Its Market Impact

PROFINET is currently one of the fastest-growing industrial Ethernet protocols (second only to EtherNet/IP); its success rests on several key factors:
1. **The openness of the PI organization**: 1,400 members provide a larger ecosystem than any single-vendor solution
2. **Siemens full-stack push**: from the TIA Portal engineering tool to SIMATIC controllers to ET 200 I/O, Siemens' complete product stack is PROFINET First
3. **TSN future compatibility**: V2.4 introduced TSN, making PROFINET the only industrial Ethernet protocol that supports RT, IRT, and TSN at the same time
4. **APL extends reach**: PROFINET over APL lets Ethernet extend to the installation locations of conventional 4-20mA devices

---

## 6. Product Highlights

### 6.1 Highlights of HART

1. **Unmatched backward compatibility**: 40-year history, with every new generation remaining compatible downward. HART 7 devices can operate in HART 5 mode on a HART 5 host
2. **Unique physical-layer "free ride" design**: the FSK signal is superimposed on the 4-20mA current loop, the two do not interfere, and frequency-division multiplexing is used
3. **WirelessHART mesh network**: self-organizing, self-healing mesh topology (TSMP -- Time Synchronized Mesh Protocol); every device can act as a router forwarding neighbor messages, with automatic redundant paths
4. **Ultra-low power**: WirelessHART devices typically run 5-10 years on a battery (the 2.4GHz radio is activated only briefly within its time slot)
5. **Seamless HART-IP bridging**: the same application-layer protocol runs over 4-20mA FSK, WirelessHART 2.4GHz, or HART-IP Ethernet, giving plant-level unified access
6. **FDI technology leadership**: merges the two competing standards EDDL and FDT/DTM into one unified device integration framework

### 6.2 Highlights of Foundation Fieldbus

1. **Control in the field**: the only protocol that executes control loops (PID and so on) directly in transmitters and valve positioners
2. **Deterministic scheduling (LAS + Macrocycle)**: the LAS and the macrocycle guarantee determinism and strict timing for control loops
3. **Publish/subscribe data model**: function blocks exchange data in Publisher/Subscriber fashion without passing through a central controller, reducing communication overhead
4. **ITK interoperability guarantee**: any ITK-certified device can be swapped in any FF host system (theoretical "plug and play")
5. **Two-wire bus power + communication**: reduces wiring cost and supports intrinsic safety (FISCO)
6. **Standardized function block library**: from basic AI/AO to advanced PID/RA/SPL, function blocks are defined by the standard rather than being vendor-proprietary

### 6.3 Highlights of PROFIBUS PA

1. **Seamless integration with the Siemens ecosystem**: PROFIBUS PA devices can be configured directly through Step 7 / TIA Portal, giving a uniform engineering experience
2. **PA Profile**: defines a standardized parameter model for process devices (transmitters, valves, binary devices)
3. **Flexible DP/PA bridging**: you can choose a transparent Coupler (low cost) or an intelligent Link (rate decoupling)
4. **PROFIsafe**: a functional safety overlay; safety signals and standard signals travel on the same cable
5. **Smooth evolution to PROFINET**: the PA Profile can migrate directly to PROFINET, protecting user investment

### 6.4 Highlights of PROFINET

1. **Three-channel communication (NRT/RT/IRT)**: one Ethernet cable carries all communication from non-real-time configuration to isochronous motion control
2. **IRT (isochronous real-time)**: 31.25µs cycle + <1µs jitter, meeting the most demanding motion control requirements (multi-axis printing presses, packaging machines)
3. **Plug-and-play device replacement**: addressed by device name (not IP address); after replacing a device of the same type, communication recovers automatically
4. **"Black channel" safety**: PROFIsafe safety signals and standard IO share the same cable, with no separate safety network required
5. **TSN future compatibility**: PROFINET over TSN enables genuine convergence of industrial control networks with IT networks
6. **APL extends to the field**: Ethernet APL realizes the "one network for all" vision -- everything from the cloud to the sensor runs IP

---

## 7. Reference Value for OpenDIADS

### 7.1 OpenDIADS HAL Protocol Adapter Architecture

OpenDIADS HAL defines three communication primitives (Signal / StreamChannel / RPC), and a protocol adapter layer must be designed to connect to the various industrial instrumentation protocols. The suggested architecture is as follows:

```
┌─────────────────────────────────────────────────┐
│OpenDIADS Protocol Adapter Layer                 │
│                                                 │
│┌───────────────┐ ┌─────────────┐ ┌─────────────┐│
││HART           │ │FF/Fieldbus  │ │PROFINET/PA  ││
││Adapter        │ │Adapter      │ │Adapter      ││
││               │ │             │ │             ││
││Command -> RPC │ │Publisher -> │ │Cyclic IO -> ││
││Burst -> Signal│ │Signal       │ │Signal       ││
││Events ->      │ │LAS CD ->    │ │IRT -> Signal││
││StreamCh.      │ │Signal(Sched)│ │RT -> Signal ││
│└───────────────┘ │PT -> RPC    │ │NRT -> RPC   ││
│                  └─────────────┘ └─────────────┘│
│                                                 │
│┌──────────────────────────────────────────────┐ │
││Device Description Registry (DDR)             │ │
││GSD Parser | EDDL Parser | DD/CFF Parser      │ │
││-> Cyclic Data Mapping -> HAL Signal Name/Type│ │
│└──────────────────────────────────────────────┘ │
├─────────────────────────────────────────────────┤
│┌──────────────────────────────┐                 │
││OpenDIADS HAL Core            │                 │
││┌──────┐ ┌─────────────┐ ┌───┐│                 │
│││Signal│ │StreamChannel│ │RPC││                 │
││└──────┘ └─────────────┘ └───┘│                 │
││                              │                 │
││amw (OpenDIADS Middleware)    │                 │
│└──────────────────────────────┘                 │
└─────────────────────────────────────────────────┘
```

### 7.2 Mapping of Each Protocol to HAL Primitives

#### 7.2.1 HART -> HAL Mapping

| HART communication mode | HAL mapping | Rationale |
|--------------|----------|------|
| **HART command request/response** (Universal / Common Practice / Device Specific) | **HAL RPC** | Naturally a request-reply pattern; HART Command Number -> RPC method ID; response status byte -> RPC status |
| **Burst mode** continuous data publication | **HAL Signal** | Single writer (device), multiple readers (host); new values overwrite old ones; PV/SV/TV/QV cyclic publication -> Signal push subscription |
| **Event/alarm notification** (Report by Exception) | **HAL StreamChannel** (event driven) | Events may queue up in multiple (alarm queue) and must not be overwritten; condition-triggered sending -> StreamChannel buffering |
| **WirelessHART mesh data flow** | **HAL StreamChannel** (high throughput + mesh routing) | In a mesh network each device may forward neighbor data; inter-node communication -> StreamChannel with a buffered queue |
| **HART-IP gateway communication** | **amw_zenoh** (Phase 2+) | HART-IP is based on TCP/UDP and is naturally carried by the amw_zenoh network layer |

**OpenDIADS-specific HART adapter design points**:
1. **Command mapping table**: the HART adapter must maintain a HART Command -> RPC method mapping table, ensuring that universal commands (0-30) have a uniform interface signature on the OpenDIADS side
2. **Variable mapping**: HART PV/SV/TV/QV -> HAL Signal(component.pv) / Signal(component.sv) and similar naming rules
3. **HART DD/EDDL parser**: reads EDDL files and generates type definitions for HAL Signals (14 type mappings)
4. **WirelessHART network management**: the network manager runs as an OpenDIADS component and uses RPC to configure devices and routes

#### 7.2.2 Foundation Fieldbus -> HAL Mapping

| FF communication mode | HAL mapping | Rationale |
|------------|----------|------|
| **Publisher/Subscriber (cyclic data)** | **HAL Signal** | Single writer (Publisher function block), multiple readers (Subscriber function blocks); cyclic data new value overwrites old; cyclic update triggered by the LAS with CD Token -> HAL Signal push |
| **Client/Server (acyclic parameters)** | **HAL RPC** | Request-reply semantics; read/write FF parameters -> RPC call |
| **Report Distribution (alarms/events)** | **HAL StreamChannel** | Alarms may need buffering (e.g. alarms the operator has not acknowledged); event-driven data flow |
| **LAS scheduling + Macrocycle** | HAL Signal updates driven by the **RT thread** | The LAS CD Token schedule maps to the publish timing of Signals in the RT thread |
| **HSE backbone data republishing** | amw_zenoh | Republishing between HSE Linking Devices is handled by the amw_zenoh network layer |
| **Device discovery and address assignment** | **HalDiscovery** | Address assignment and Tag lookup of FF System Management (SM) -> HalDiscovery service |

**OpenDIADS-specific FF adapter design points**:
1. **LAS emulation**: the OpenDIADS simulator must emulate LAS behavior -- sending CD Tokens to virtual FF devices at deterministic moments according to the Macrocycle schedule, triggering Signal publish
2. **Function block mapping**: FF function blocks are modeled as OpenDIADS components, with the input/output parameters of the function block expressed as HAL Signals
3. **DD/CFF parser**: parses FF Device Description and Capability File, generating HAL component and Signal definitions
4. **Macrocycle and RT thread alignment**: the FF Macrocycle (typically 100ms-1s) should keep an integer multiple relationship with the OpenDIADS RT thread cycle

#### 7.2.3 PROFIBUS PA -> HAL Mapping

| PA communication mode | HAL mapping | Rationale |
|------------|----------|------|
| **DPV0 cyclic data exchange** (master polls slave IO data) | **HAL Signal** | DP Master cyclically reads/writes slave data; typical single writer (slave), multiple readers (master + diagnostic tool); cyclic data -> periodic Signal update |
| **DPV1 acyclic parameter access** | **HAL RPC** | Slot+Index request -> HAL RPC method; parameter read/write -> RPC call |
| **PROFIsafe safety signals** | **HAL Signal** (separate Security Domain) | Safety signals are isolated by the HalQoS security_domain marker; they share the same Signal primitive with standard signals but carry different QoS constraints |
| **Alarms/diagnostics** | **HAL StreamChannel** | Diagnostic events may queue up in multiple; module diagnostic information of PA devices -> StreamChannel event stream |

#### 7.2.4 PROFINET -> HAL Mapping

| PROFINET communication mode | HAL mapping | Rationale |
|-------------------|----------|------|
| **RT cyclic IO data** | **HAL Signal** | The typical IO controller writes -> IO device reads pattern; cyclic data -> Signal (push mode, synchronous callback inside the RT thread) |
| **IRT isochronous data** | **HAL Signal** (high-priority RT thread) | High-speed, deterministic data exchange (31.25µs-4ms); strict timing requirements -> driven by the RT thread in the OpenDIADS D13 hybrid scheduling |
| **NRT non-real-time services** (configuration, diagnostics, topology discovery) | **HAL RPC** | Request-reply semantics; Record Data Read/Write -> RPC call |
| **PROFIsafe safety signals** | **HAL Signal** (separate Security Domain + HalQoS deadline) | Safety signals have timing constraints (watchdog timeout = safe stop), enforced by the HalQoS deadline |
| **Alarms** | **HAL StreamChannel** | PROFINET diagnostic alarms (channel level, module level) -> StreamChannel event buffering |
| **Device replacement/plug-and-play** | **HalDiscovery** | Device name matching + MAC address update -> HalDiscovery rebinding |
| **GSDML parsing** | Device Description Registry (DDR) | Generates the HAL component model and Signal table from GSDML XML |

### 7.3 Device Description Registry (DDR) Design

OpenDIADS needs a unified device description registry to handle the device description files of different protocols:

```
┌────────────────────────────────────────────┐
│Device Description Registry (DDR)           │
│                                            │
│┌────────────────┐ ┌───────────────────────┐│
││GSD/GSDML Parser│ │EDDL/DD/CFF Parser     ││
││(PROFIBUS/PN)   │ │(HART/FF)              ││
││                │ │                       ││
││XML -> Module   │ │DD Token -> Block Model││
││      Model     │ │CFF -> VCR Definitions ││
│└────────────────┘ └───────────────────────┘│
│                                            │
│        v                                   │
│┌────────────────────┐                      │
││Unified Device Model│                      │
││(Protocol-Neutral)  │                      │
│└────────────────────┘                      │
│        v                                   │
│┌─────────────────────────────────────────┐ │
││HAL Artifact Generator                   │ │
││- Signal definitions (name, type, writer)│ │
││- RPC method definitions                 │ │
││- StreamChannel definitions              │ │
││- Component manifests                    │ │
│└─────────────────────────────────────────┘ │
└────────────────────────────────────────────┘
```

**Key DDR design principles**:
1. **Protocol-neutral unified model**: the parsed device model does not depend on the original protocol (HART/FF/PROFIBUS); it is converted into the OpenDIADS Component + Signal + RPC model
2. **Static generation + dynamic query**: device description files are usually parsed during the engineering phase (compile time/configuration time) to generate HAL artifacts, but the DDR also retains runtime query capability (for online parameterization)
3. **14 type mappings**: the device parameter types of each protocol map to OpenDIADS' 14-type system (Bool/S8-S64/U8-U64/F32/F64/String/Blob/Array<T>)

### 7.4 Protocol Simulation Architecture in the Simulator

The OpenDIADS Simulator must be able to simulate the behavior of various instrumentation devices:

```
┌───────────────────────────────────────────────────┐
│Simulator                                          │
│                                                   │
│┌────────────┐ ┌───────────┐ ┌───────────┐         │
││Virtual HART│ │Virtual FF │ │Virtual    │         │
││Device      │ │Function   │ │PROFINET IO│         │
││(T, P, F, L)│ │Block      │ │Device     │         │
│└────────────┘ │(AI/AO/PID)│ │(Modules)  │         │
│               └───────────┘ └───────────┘         │
│                                                   │
│    v            v            v                    │
│┌─────────────────────────────────────────────────┐│
││Protocol Emulation Engine                        ││
││- HART Command Handler (Universal + Common Prac.)││
││- FF Function Block Execution Engine             ││
││- PROFINET DPV0/DPV1 State Machine               ││
││- Process Model (simulate PV from SP + noise)    ││
│└─────────────────────────────────────────────────┘│
│              v                                    │
│┌──────────────────────────────────────────┐       │
││OpenDIADS HAL                             │       │
││Signal <- Process Variables (PV/SV/TV/QV) │       │
││RPC <- Configuration Commands             │       │
││StreamChannel <- Alarms/Events/Diagnostics│       │
│└──────────────────────────────────────────┘       │
└───────────────────────────────────────────────────┘
```

### 7.5 Suggested Technology Roadmap

| Phase | Protocol support | Implementation approach |
|------|---------|---------|
| **Phase 1 (prototype)** | HART (limited set: Universal Commands 0,1,2,3 + simple multidrop) | Pure software simulation, HART commands -> RPC passthrough |
| **Phase 2 (HAL integration)** | Full HART + WirelessHART + basic FF H1 functionality | Protocol adapter layer + DDR + HAL Signal/RPC mapping |
| **Phase 3 (Ethernet)** | PROFINET RT + HART-IP + FF HSE | amw_zenoh transport layer integration |
| **Phase 4 (advanced)** | PROFINET IRT + PROFIsafe + FF-SIF | HAL RT thread scheduling + Security Domain isolation |

### 7.6 Key Design Insights

1. **Insight from HART's hybrid analog/digital design**: OpenDIADS HAL can likewise use a dual-channel design internally -- a "high-performance path" (Signal, similar to 4-20mA) and a "functional path" (RPC, similar to HART FSK) -- critical variables on Signal (low latency), non-critical parameters on RPC (flexibility)
2. **Deterministic scheduling of the FF LAS**: directly relevant to the Macrocycle scheduling design of the OpenDIADS RT thread -- allocate a deterministic time slot for every Signal push within one macrocycle
3. **Time slicing of PROFINET IRT**: the RED/GREEN Phase concept can be applied to the OpenDIADS hybrid scheduling (D13) -- RT thread = RED Phase (strict real-time), I/O thread = GREEN Phase (non-real-time but low latency required)
4. **HART's three-layer command hierarchy**: the OpenDIADS RPC interface design can refer to HART's command layering -- one universal interface layer (present on all components), one industry-common interface layer (similar to FF function blocks), one device-specific interface layer
5. **GSD/EDDL parsing and code generation**: the DDR can generate OpenDIADS component code and Signal definitions from device description files at compile time, guaranteeing runtime type safety and zero overhead

### 7.7 Positioning Relative to Existing Protocols

OpenDIADS HAL is not another fieldbus protocol -- it is an abstraction layer running on top (RTOS/general-purpose OS). Concrete fieldbus protocols (HART/FF/PROFIBUS/PROFINET) are connected to the HAL through the protocol adapter layer. This positioning is analogous to:
- **The Linux kernel's VFS (Virtual File System)**: ext4/NTFS/btrfs are different file system implementations, but upper-layer applications manipulate files through the uniform open/read/write system calls
- **OpenDIADS' amw**: HART/FF/PROFINET are different protocol implementations, but upper-layer components communicate through the uniform Signal/StreamChannel/RPC primitives

### 7.8 In-Depth Technical Discussion: Cycle Time and Determinism Analysis

Different protocols have different real-time requirements, and the OpenDIADS RT thread scheduling (D13) must reconcile these differences:

| Protocol | Minimum cycle | Typical cycle | Determinism guarantee mechanism | OpenDIADS counterpart |
|------|---------|---------|---------------|-------------|
| **HART wired** | 500ms (single-variable polling) | 1-2s (multidrop mode) | Master-slave polling, no collisions | I/O thread or a low-priority RT thread suffices |
| **WirelessHART** | 1s (fast mode) | 8-64s (battery-powered mode) | TDMA time slots + mesh self-healing | I/O thread or Supervisor thread suffices |
| **FF H1** | 100ms | 250ms-1s (Macrocycle) | LAS deterministic schedule | RT thread, aligned with the Macrocycle |
| **PROFIBUS DP** | 1ms | 5-20ms | Token-Passing determinism | I/O thread (non-strict RT) |
| **PROFIBUS PA** | 10ms (through Link) | 50-100ms | Limited by the PA segment at 31.25 kbps | I/O thread |
| **PROFINET RT** | 1ms | 2-10ms | VLAN priority + RT bypassing TCP/IP | I/O thread or low-priority RT |
| **PROFINET IRT** | 31.25us | 250us-4ms | Hardware time-slot slicing + network-wide clock synchronization (<1us accuracy) | High-priority RT thread (requires hardware support) |

**OpenDIADS scheduling strategy**:

```
┌──────────────────────────────────────────────────────────────┐
│RT Macrocycle (1ms-100ms)                                     │
│                                                              │
│[t0] Signal Input Refresh (all cyclic Signal snapshot)        │
│[t1] RT Logic Execution (ST program/PID control etc.)         │
│[t2] Signal Output Publish                                    │
│                                                              │
│---- RT Phase End ----                                        │
│                                                              │
│[t3] Protocol Adapter Polling (HART cmd, FF LAS CD, PN RT)    │
│[t4] StreamChannel Processing (alarm buffering/event dispatch)│
│[t5] RPC Request Handling (config cmd/HART cmd response)      │
│[t6] HalDiscovery Refresh (device join/leave detection)       │
│                                                              │
│---- I/O Phase End ----                                       │
│                                                              │
│[t7] Idle/Background (logging/statistics/adaptive scheduling) │
└──────────────────────────────────────────────────────────────┘
```

### 7.9 Unified Data Model for Multi-Protocol Coexistence

When OpenDIADS must manage HART, FF, and PROFINET devices at the same time, a unified internal data model is essential:

```yaml
# Unified device model example
devices:
  - id: "TT-101"
    protocol: HART7
    address: { poll_addr: 5, long_tag: "REACTOR_TEMP_01" }
    components:
      - name: reactor_temp_01
        signals:
          - name: reactor_temp_01.pv
            type: F32, unit: "degC"
            hal_primitive: Signal  # HART burst mode mapping
            update_period: 1000ms
          - name: reactor_temp_01.sv
            type: F32, unit: "degC"
            hal_primitive: Signal
        rpcs:
          - cmd: 1, name: "read_pv", returns: F32
          - cmd: 35, name: "set_range", params: [F32, F32]

  - id: "FIC-201"
    protocol: FF_H1
    address: { node_id: 0x14, pd_tag: "FLOW_CTRL_201" }
    components:
      - name: flow_ctrl_201
        function_blocks:
          - type: AI, block_tag: "FIC-201/AI-1"
            signals:
              - name: flow_ctrl_201.ai_out
                type: F32
                hal_primitive: Signal  # FF Publisher
          - type: PID, block_tag: "FIC-201/PID-1"
            signals:
              - name: flow_ctrl_201.pid_out
                type: F32
                hal_primitive: Signal
            rpcs:
              - name: "set_mode", params: [S8], returns: S8

  - id: "MTR-301"
    protocol: PROFINET
    address: { device_name: "motor-301", ip: "192.168.1.30" }
    components:
      - name: motor_301
        modules:
          - slot: 1, subslot: 1, type: "DAP"
          - slot: 2, subslot: 1, type: "DigitalIO"
            signals:
              - name: motor_301.run_cmd
                type: BOOL
                hal_primitive: Signal  # PROFINET RT cyclic IO
                cycle: 10ms
              - name: motor_301.run_fb
                type: BOOL
                hal_primitive: Signal
          - slot: 3, subslot: 1, type: "PROFIsafe", domain: safety
            signals:
              - name: motor_301.safe_stop
                type: BOOL
                hal_primitive: Signal
                qos: { deadline: 20ms, security_domain: "safety" }
```

### 7.10 Industry Trends and Strategic Recommendations for OpenDIADS

**Current trends**:
1. **Ethernet-APL (Advanced Physical Layer)**: extends Ethernet to the field over 2-wire cable (10 Mbps, 1,000m), directly replacing conventional 4-20mA. PROFINET over APL is the most active proponent
2. **OPC UA FX (Field eXchange)**: OPC UA is expanding toward the field layer (PubSub over TSN), competing with PROFINET/EtherNet/IP
3. **FDI unified device integration**: EDDL + FDT/DTM merged into FDI, with the goal of "one tool to configure any device of any protocol"
4. **NAMUR Open Architecture (NOA)**: second-channel data access for the process industries (reading instrument data directly by bypassing the DCS via OPC UA), used for monitoring and optimization without affecting the control loop
5. **TSN (Time-Sensitive Networking) integration**: PROFINET V2.4+ and OPC UA FX are both embracing TSN

**OpenDIADS response strategy**:
1. **Protocol adapter layer abstraction** ensures that any new protocol can be connected without changing the core HAL
2. **FDI-compatible DDR**: the device description registry should be able to parse FDI Device Packages, the future unified format for industrial instrument descriptions
3. **OPC UA PubSub integration**: the amw abstraction layer can consider an amw_opcua implementation, so that OpenDIADS can participate directly in OPC UA FX networks
4. **NAMUR NOA second channel**: the OpenDIADS StreamChannel is naturally suited to carrying "non-intrusive" second-channel data flows, reading instrument diagnostic data by bypassing the existing DCS
5. **TSN-ready RT scheduling**: the D13 scheduling model should reserve an interface for TSN time awareness, ensuring future compatibility with IEEE 802.1Qbv

### 7.11 HAL Modeling of Typical Device Categories

The following are HAL component modeling suggestions for common industrial instrument categories:

| Device category | Typical protocol | HAL Component | Key Signals | Key RPCs |
|---------|---------|---------------|------------|----------|
| **Pressure transmitter** | HART 7 | pressure_xmtr | pv (F32), sv_temp (F32), device_status (U8) | read_pv, set_range, loop_test, calibrate_zero |
| **Temperature transmitter** | FF H1 | temp_xmtr | ai_out (F32), sensor_value (F32), cjc_temp (F32) | set_mode, read_sensor_config, reset_minmax |
| **Coriolis mass flow meter** | HART 7 | coriolis_meter | mass_flow (F32), density (F32), temp (F32), totalizer (F64) | read_variables, reset_totalizer, zero_calibrate |
| **Valve positioner** | FF H1 | valve_positioner | feedback_pos (F32), setpoint (F32), ao_block_out (F32) | set_mode, calibrate_stroke, partial_stroke_test |
| **Conductivity analyzer** | PROFIBUS PA | conductivity_analyzer | conductivity (F32), temp_comp (F32), cell_constant (F32) | calibrate_cell, set_tc_mode |
| **Vibration monitor** | WirelessHART | vibration_monitor | overall_vib (F32), peak_vib (F32), alarm_status (U8) | set_alarm_thresholds, read_waveform |
| **Servo drive** | PROFINET IRT | servo_drive | pos_actual (S64), vel_actual (S32), torque_actual (S16), status_word (U16) | set_position_target, enable_drive, reset_fault |
| **Safety light curtain** | PROFINET + PROFIsafe | safety_light_curtain | osdd_status (BOOL), muted (BOOL), reset_req (BOOL) | -- (safety devices usually do not expose parameterization RPCs) |

### 7.12 Correspondence with Existing OpenDIADS Reference Documents

How this document relates to other OpenDIADS reference documents:

| This document (instrumentation protocols) | Other reference documents | Cross-reference point |
|----------------------|------------|-----------|
| HART protocol analysis | beckhoff.md (EtherCAT), siemens.md (PROFINET) | Compares the differences in real-time behavior/determinism between the slow HART instrument bus and the high-speed EtherCAT device bus |
| FF function block model | codesys.md (IEC 61131-3 programming), openplc.md | Semantic comparison of FF function blocks with IEC 61131-3 function blocks; the difference between PID control in the field vs. centrally |
| PROFINET IRT | beckhoff.md (EtherCAT 50us cycle) | The difference between the 50us-cycle EtherCAT and the 31.25us-cycle PROFINET IRT in motion control |
| WirelessHART Mesh | ros.md (ROS2 DDS communication) | Compares the differences in publish/subscribe reliability between WirelessHART TSMP and ROS2 DDS |
| PROFIsafe | siemens.md (Siemens safety PLC) | Comparison of the PROFIsafe black-channel principle with safe communication in the Siemens F-CPU |

---

> **Document version**: v1.0
> **Authoring date**: 2026-07-13
> **Sources**: FieldComm Group official website (fieldcommgroup.org), PROFIBUS & PROFINET International (profibus.com), IEC 61158/61784/62591 standards, ABB/Emerson/Pepperl+Fuchs technical documentation, PI white papers
> **Status**: Technical parameters have been cross-verified against public sources. Information marked "to be confirmed" requires further verification. Latency/physical parameters are quoted from standards and manufacturer data sheets; actual values depend on the specific deployment environment.

### 7.13 Protocol Adapter Integration Test Strategy

The OpenDIADS protocol adapter must be validated for multi-protocol interoperability through systematic integration testing:

| Test category | Test content | Verification method |
|---------|---------|---------|
| **Command/response correctness** | Full regression of HART universal commands 0-30 | Virtual HART device + golden trace (known-good output) |
| **Cyclic data determinism** | Timestamp variance of all Signals within an FF H1 Macrocycle < 1us | RDTSC timestamp measurement + statistical distribution analysis |
| **Multi-protocol coexistence** | Mixed HART/FF/PROFINET devices within the same RT Macrocycle | Signal isolation test: ensure no cross-protocol interference |
| **Exception recovery** | Device disconnect/recovery, WirelessHART node loss, LAS switchover | Automatic recovery time measurement + data integrity check |
| **Type safety** | Bidirectional verification of the 14 HAL types <-> protocol type mappings | Boundary value tests (NaN, Inf, maximum, minimum, zero) |
| **QoS enforcement** | HalQoS deadline + security_domain violation behavior | Inject latency faults, cross-domain access tests |

### 7.14 Key Performance Indicator (KPI) Targets

Performance targets for the protocol adapter layer (based on practical experience with existing reference systems):

| Indicator | Target value | Precondition | Verification tool |
|------|--------|---------|---------|
| **HART command response latency** | < 50ms (P2P mode) | Single device directly connected, no repeater | cycle-counter / linux-perf |
| **FF H1 Signal update latency** | < 5ms (InProc) | amw_inproc mode, emulated LAS | RDTSC measurement of publish->callback interval |
| **PROFINET RT cycle jitter** | < 100us | PREEMPT_RT, core isolation, UDS transport | cyclictest-equivalent measurement |
| **Multi-protocol memory overhead** | < 50MB (100+ virtual devices) | < 500KB per virtual device | /proc/pid/smaps analysis |
| **GSD/EDDL parsing time** | < 100ms (10KB file) | Typical device description file size | wall-clock timing |

> The values above are design targets (pending measurement), referencing actual deployment data from Beckhoff TwinCAT, ABB 800xA, and Emerson DeltaV.


### 7.15 Appendix: Index of Key Standards and Specifications

| Standard number | Name | Relation to this document |
|---------|------|-------------|
| **IEC 61158-2** | Industrial communication networks - Fieldbus specifications - Part 2: Physical layer specification and service definition | Basis of the MBP physical layer for FF H1 and PROFIBUS PA |
| **IEC 61158-3/4/5/6** | Fieldbus - data link layer / application layer services / protocol | HART (Type 20), FF (Type 1), PROFIBUS (Type 3), PROFINET (Type 10) |
| **IEC 61784-1** | Industrial communication networks - Profiles - Part 1: Fieldbus profiles | CPF 1 (FF), CPF 3 (PROFIBUS/PROFINET), CPF 9 (HART) |
| **IEC 61784-2** | Industrial communication networks - Profiles - Part 2: Real-time Ethernet profiles | Definition of PROFINET RT/IRT profiles |
| **IEC 61784-3-3** | Industrial communication networks - Profiles - Part 3-3: Functional safety fieldbuses - Additional specifications for CPF 3 | PROFIsafe safety protocol specification |
| **IEC 61804-3** | Function blocks (FB) for process control - Part 3: Electronic Device Description Language (EDDL) | Underlying standard for HART DDL/EDDL and FF DD |
| **IEC 62591** | Industrial networks - Wireless communication network and communication profiles - WirelessHART | Complete WirelessHART specification |
| **IEEE 802.15.4-2006** | Low-rate wireless personal area networks (LR-WPAN) | Physical layer basis of WirelessHART |
| **ISO/OSI 7498** | Basic Reference Model for Open Systems Interconnection | Architectural reference for all protocol stacks |
| **IEC 61508/IEC 61511** | Functional safety (SIL) standards | Basis of the safety levels of PROFIsafe and FF-SIF |
| **IEC 61987** | Industrial-process measurement and control - Data structures and elements in process equipment catalogues | CDD reference for PA Profile |

> The standards above are published by IEC (International Electrotechnical Commission) and can be purchased at www.iec.ch. Members of PI and FieldComm Group can access supplementary technical documentation.

### 7.16 Common Design Patterns of Industrial Instrumentation Protocols and the HAL Abstraction

Analyzing the three protocol families HART, Foundation Fieldbus, and PROFIBUS/PROFINET yields the common cross-protocol design patterns:

```
┌─────────────────────────────────────────────────────────┐
│Common Design Patterns (Cross-Protocol)                  │
│                                                         │
│1. Process Variable Publishing                           │
│   HART: Burst Mode         -> HAL Signal                │
│   FF:   Publisher/Subscriber -> HAL Signal              │
│   PN:   RT Cyclic IO       -> HAL Signal                │
│   ---------------------------------------               │
│   Common: cyclic publishing, new value overwrites, 1:N  │
│                                                         │
│2. Parameter Access                                      │
│   HART: Command/Response   -> HAL RPC                   │
│   FF:   Client/Server (FMS) -> HAL RPC                  │
│   PN:   Record Data Read/Write -> HAL RPC               │
│   ---------------------------------------               │
│   Common: request-reply, timeout, stateful              │
│                                                         │
│3. Event/Alarm (Event Notification)                      │
│   HART: Report by Exception -> HAL StreamCh.            │
│   FF:   Report Distribution -> HAL StreamCh.            │
│   PN:   Diagnostic Alarm    -> HAL StreamCh.            │
│   ---------------------------------------               │
│   Common: async trigger, buffered, non-overwritable     │
│                                                         │
│4. Device Description                                    │
│   HART: EDDL/FDI     +                                  │
│   FF:   DD/CFF/FDI   +-> unified DDR (Device Desc. Reg.)│
│   PN:   GSD/GSDML/PA Profile +                          │
│   ---------------------------------------               │
│   Common: offline parsing -> HAL metadata generation    │
│                                                         │
│5. Device Health                                         │
│   HART: Device Status Byte -> HAL Signal (U8)           │
│   FF:   Resource Block    -> HAL Signal (U8)            │
│   PN:   Module Diagnosis  -> HAL StreamCh. + Signal     │
│   ---------------------------------------               │
│   Common: cyclic polling + asynchronous events          │
└─────────────────────────────────────────────────────────┘
```

These five common patterns confirm the correctness of the OpenDIADS HAL three-primitive (Signal/StreamChannel/RPC) design decision -- the three orthogonal primitives are sufficient to cover all core communication modes of the three protocol families, with no need to introduce a fourth primitive (such as Action).
