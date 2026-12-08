# Emerson DeltaV — DCS Reference Document

> Last updated: 2026-07-13
> Applicable versions: DeltaV v14/v15/v16.LTS
> Information sources: Emerson official technical documents, ARC Advisory Group market research, industry engineer practice summaries

---

## Table of Contents

1. [Product Image](#1-product-image)
2. [Technical Characteristics](#2-technical-characteristics)
3. [Feature Overview](#3-feature-overview)
4. [Current Status and Ecosystem](#4-current-status-and-ecosystem)
5. [Market Positioning](#5-market-positioning)
6. [Product Highlights](#6-product-highlights)
7. [Reference Value for OpenDIADS](#7-reference-value-for-opendiads)

---

## 1. Product Image

### 1.1 Company Overview

Emerson Electric Co. is a US multinational industrial technology company founded in 1890, headquartered in St. Louis, Missouri. Its industrial automation solutions business, Emerson Automation Solutions, is one of the leaders in the global process automation field.

**Key business facts:**
- Emerson is one of the world's largest process automation suppliers
- In 2023 Emerson acquired National Instruments (NI), further strengthening its test and measurement capability
- In 2024 Emerson announced the acquisition of the remaining shares of AspenTech (Aspen Technology) for approximately USD 7.2 billion; AspenTech is a leader in process-industry simulation and optimization software
- Emerson Automation Solutions covers DeltaV DCS, DeltaV SIS, Rosemount measurement instruments, Micro Motion flow meters, Fisher control valves, AMS Device Manager, and more
- Business coverage: chemical, oil & gas, refining, pharmaceutical, life sciences, food & beverage, pulp & paper, power, water treatment

> **Corporate strategy:** In recent years Emerson has actively pushed the transition from a hardware manufacturer to an "industrial automation solutions + software" platform, expanding software and analytics capability through acquisitions of AspenTech, NI, OSI Inc. (2021), and others, forming a full-stack integrated solution of "DCS + instruments + valves + software".

### 1.2 Product Family

The Emerson DeltaV product family is centered on DeltaV DCS, offering complete solutions ranging from a single-controller skid-mounted system to large-scale full-plant integration:

| Product line | Positioning | Key characteristics |
|--------|------|----------|
| **DeltaV DCS** | Flagship full-function distributed control system | Multi-controller series, CHARMs electronic marshalling, native ISA-88 batch control |
| **DeltaV SIS** | Safety instrumented system | Independent SIL3 safety controller, electronic marshalling safety I/O |
| **DeltaV PK Controller** | Standalone/edge controller | Serverless architecture, standalone operation, 6 native Ethernet ports |
| **DeltaV Distributed CHARMs** | Distributed I/O | Deploys 12 CHARMs in a small enclosure close to field devices |
| **DeltaV Simulate** | Full-system simulation | Supports complete batch simulation, including Batch Executive |
| **DeltaV Mobile** | Mobile monitoring | Process data access and alarms on mobile devices |
| **AMS Device Manager** | Intelligent device management | Manages field instruments via HART/FF/WirelessHART |
| **DeltaV Continuous Historian** | Process historian | Two options: native + Elite edition based on AspenTech InfoPlus.21 |
| **DeltaV Batch** | Batch control | ISA-88 native implementation, Recipe Studio, Batch Historian |

### 1.3 Development History

| Era | Milestone | Technical significance |
|------|--------|----------|
| 1996 | DeltaV v1 released | Original DCS platform based on Windows NT and VxWorks |
| 2000s | DeltaV v5-v7 | Strengthened batch capability, established pharmaceutical/chemical market position |
| 2008 | DeltaV v10 | Introduced WirelessHART support, SIS integration |
| 2011 | DeltaV v11 | Revolutionary innovation: CHARMs electronic marshalling (Electronic Marshalling) |
| 2014 | DeltaV v13 | ISASecure certification, electronic marshalling extended to M-series |
| 2016 | DeltaV v14 | Distributed CHARM — I/O deployed directly to the field; PK Controller launched, native Ethernet controller |
| 2020s | DeltaV v15/v16.LTS | PK Flex controller, elastic architecture, IEC 62443 compliance, cloud integration |
| 2024 | Emerson acquires AspenTech | Deep integration of DeltaV with AspenTech process simulation |

---

## 2. Technical Characteristics

### 2.1 Control Architecture Overview

Emerson DeltaV adopts a four-layer architecture whose core architectural philosophy is **"software defines everything"** — I/O type, network routing, and control allocation are all flexibly configured through software:

```
┌──────────────────────────────────────────────────────┐
│  L4 Enterprise level                                 │
│  OPC UA/DA connects MES/ERP | AspenTech process sim   │
├──────────────────────────────────────────────────────┤
│  L3 Plant Supervisory                                │
│  Application Stations | Continuous Historian         │
│  Batch Executive | Advanced Control                  │
├──────────────────────────────────────────────────────┤
│  L2 Operator & Engineering                           │
│  Operator Workstation (OWS) | ProfessionalPlus (Pro+)│
│  Control Studio | Recipe Studio                      │
├──────────────────────────────────────────────────────┤
│  L1 Controllers & I/O                                │
│  M/S/P/PK Controllers | CHARMs electronic marshalling│
│  DeltaV Area Control Network (ACN)                   │
│  DeltaV Smart Switches | Firewall-IPD                 │
├──────────────────────────────────────────────────────┤
│  L0 Field Devices                                    │
│  4-20mA | HART | Foundation Fieldbus | WirelessHART   │
│  Rosemount instruments | Fisher valves | Micro Motion │
└──────────────────────────────────────────────────────┘
```

**Core design principles:**
- **Single-channel granularity:** each CHARM manages a single I/O channel, enabling independent signal type definition and fault isolation
- **Flexible controller choice:** multiple controller series coexist, from skid-mounted to large-scale full-plant unified database
- **Electronic marshalling decoupling:** completion time of I/O physical wiring is fully decoupled from control strategy development time
- **Integrated but separated safety:** SIS and BPCS share engineering tools, but execute at runtime on independent hardware

### 2.2 Controller Series

Emerson DeltaV provides several controller series targeting different scales and requirements:

#### 2.2.1 M-Series (traditional series)

| Characteristic | Description |
|------|------|
| Positioning | Original DeltaV controller series, deployed in large numbers in existing plants |
| Models | M, MD, MP, MX |
| Status | Still supported, but new installations recommend S-Series or PK Flex |
| Electronic marshalling support | From v14.3, supports CHARMs I/O Card (CIOC) allocation to M-Series |
| Limitation | M-Series controllers with PROVOX/RS3 interfaces do not support CHARMs allocation |

#### 2.2.2 S-Series (modern mainstay)

| Model | Positioning |
|------|------|
| **SX** | Standard controller, default choice for most new deployments |
| **SD Plus** | High-capacity variant, more memory, faster execution speed |
| **SQ Plus** | Safety-grade variant, used for DeltaV SIS safety instrumented system applications |

**S-Series characteristics:**
- Redundant pairing operation, hot standby switchover
- Deterministic function block execution
- Direct CHARMs integration
- Typical SX-Series handles 750-1,500 I/O points (depending on application complexity)
- Supports both traditional I/O and CHARMs I/O dual modes

#### 2.2.3 PK Controller (revolutionary architecture)

The PK Controller represents a fundamental shift in the Emerson controller architecture — from the traditional DCS "controller + server" model toward an "independent control node":

| Characteristic | Description |
|------|------|
| Standalone operation | Independent operation without dependence on servers, panel HMI, or other DCS elements |
| Native Ethernet | 6 built-in Ethernet ports, no dedicated I/O card or communication card needed |
| Redundancy | 1:1 redundancy, no increase in footprint, no extra configuration needed |
| Native protocols | Built-in TCP/IP and device protocols (Profinet, EtherNet/IP, Modbus TCP), direct connection to third-party devices such as drives and panel HMIs |
| Flexible I/O | Supports M-Series traditional I/O, S-Series traditional I/O, CHARMs I/O, and wireless I/O |
| Seamless incorporation | Can be deployed standalone, or incorporated into a larger DeltaV system at any time (same native database) |
| Fast logic | Faster logic execution speed |
| Capacity expansion | v15.FP3+ CIOC supports expansion from 4 controllers to 8; CIOC per controller from 16 to 32 |

**PK Controller applicable scenarios:**
- Skid Units: standalone operation, no control room required
- Wellpads: distributed remote deployment
- Packaged equipment integration: native communication with third-party devices
- Small life-science facilities: can later be seamlessly incorporated into a full-plant DeltaV system

#### 2.2.4 P-Series

Compact controller for OEM and skid-mounted applications (less information is publicly disclosed, so not detailed here).

### 2.3 CHARMs Electronic Marshalling — revolutionary I/O architecture

CHARMs (CHARacterization Modules) electronic marshalling is the most distinctive technical innovation of Emerson DeltaV. It pioneered the concept of **"software-defined I/O"** in the DCS industry, first introduced in DeltaV v11 (2011), years ahead of competitors Honeywell Universal I/O and Yokogawa N-IO.

#### 2.3.1 Traditional marshalling vs. electronic marshalling

```
Traditional marshalling architecture:
  field multi-core cable → Marshalling Cabinet
    → Cross-wiring → I/O module cabinet → controller

Electronic marshalling architecture (CHARMs):
  field multi-core cable → CHARM terminal block → CHARM characterization module
    → digital bus → CIOC (CHARMs I/O Card) → via Ethernet to any controller
```

**Elements eliminated:**
- ❌ Marshalling Cabinet
- ❌ Cross-wiring
- ❌ Signal type pre-allocation (fixed-function I/O modules)
- ❌ Physical rewiring caused by signal type changes

#### 2.3.2 How a CHARM works

Each CHARM is a small electronic module containing:
- **Passive A/D converter** (analog-to-digital converter)
- **Signal characterization circuit** (defines the channel type: AI, AO, DI, DO, RTD, TC, etc.)
- **Isolation circuit** (single-channel isolation, one channel fault does not affect adjacent channels)
- **Two independent communication transceivers** (connected to redundant communication buses respectively)
- **HART modem** (each analog CHARM is equipped with an independent HART modem, rather than the traditional I/O card sharing one modem across multiple channels)

**CHARMs workflow:**

```
1. Field cable landing → connected to the CHARM terminal block in any order
   Signal order: AI, AI, DI, DO, AO, DI, DO (any arrangement, no preset type needed)

2. Install CHARM → taken from the CHARM bag of the corresponding type, slotted into the terminal block
   First channel is AI → insert AI CHARM
   Second channel is AI → insert AI CHARM
   Third channel is DI → insert DI CHARM
   ...

3. After the CHARM is slotted in → that channel automatically completes circuit protection, signal isolation, HART communication preparation

4. The CHARM is allocated to any one controller via software (at most 4/8 controllers)
   No physical rewiring needed
```

#### 2.3.3 CIOC (CHARMs I/O Card)

The CIOC is the communication bridge between the CHARMs subsystem and the DeltaV controller:

| Parameter | Specification |
|------|------|
| Channels per CIOC | 96 channels (8 baseplates × 12 CHARM) |
| CIOCs per system | At most 300 |
| CIOCs per controller | At most 16 (v15.FP3+ PK Controller can expand to 32) |
| Controllers connected per CIOC | At most 4 (v15.FP3+ PK Controller can expand to 8) |
| I/O update rate | 50 ms, 100 ms, 250 ms, 500 ms |
| Redundancy | CIOCs run in pairs (redundant cards), can be upgraded online |
| Communication module | Dual redundant Ethernet communication module (copper RJ45 or fiber MTRJ) |
| Power supply | Redundant 24V DC input |
| Safety certification | CIOC2: Achilles Communications Certification Level 2 |
| Temperature monitoring | CIOC monitors its own temperature to ensure reliable operation in harsh environments |

#### 2.3.4 CHARM Baseplate

- Each baseplate holds 12 CHARM terminal blocks
- DIN rail mounting, baseplates connected to each other via interlocking power and communication buses
- Redundant 24V DC power distributed to each CHARM
- Redundant communication bus connected to the CIOC

#### 2.3.5 Distributed CHARMs

The Distributed CHARMs introduced in DeltaV v14 extend the advantages of electronic marshalling to the field side:

- 12 CHARMs can be installed in a small field enclosure (Junction Box), close to field devices
- CHARM I/O Gateway connects field CHARM I/O Blocks to the CIOC
- Replaces traditional junction boxes, further reducing multi-core cable length and cable tray cost
- Suitable for high-cost regions with I&C personnel shortages and hard-to-reach installation sites

#### 2.3.6 CHARMs availability design

Emerson calls the reliability of the CHARMs architecture "Availability by Design":

| Redundancy level | Implementation |
|----------|----------|
| Channel level | A single CHARM fault affects only that channel, not the other 95 channels |
| Bus level | Redundant communication bus, each CHARM has two independent communication transceivers |
| Card level | CIOC redundant pairing, online upgrade |
| Communication level | Redundant Ethernet communication module (two per CIOC) |
| Power level | Redundant 24V DC power input |
| System level | Each CIOC can allocate CHARMs to at most 4 different controllers |

**Single Channel Integrity:**
- Each CHARM acts as a circuit protection device and field wiring disconnector
- Inherent signal current limiting (prevents short circuit to ground)
- Surge protection compliant with EMC industrial standards
- Under extreme overvoltage conditions the CHARM acts as a fuse, protecting adjacent channels

### 2.4 Communication Network — DeltaV Area Control Network

DeltaV ACN (Area Control Network) is the unified communication backbone among all DeltaV nodes (controllers, workstations, servers, CIOCs).

**Network layering:**

```
┌──────────────────────────────┐
│   Workstation side (untrusted)│  ← OWS, ProPlus, Application Stations
├──────────────────────────────┤
│   DeltaV Firewall-IPD        │  ← physical firewall, segments two security zones
├──────────────────────────────┤
│   Embedded device side (trusted)│  ← controllers, CIOC, SIS Logic Solver
│   at most 8 pairs of redundant controllers + CIOC │
└──────────────────────────────┘
```

**Role of DeltaV Smart Switches:**
- DeltaV Smart Switches are a **mandatory condition** for electronic marshalling deployment (not optional)
- Provide plug-and-play network functionality
- Storm Protection and Loop Prevention enabled by default from the factory
- Supports Port Lockdown
- v9.0.12 firmware strengthened the automatic detection and locking of uplink ports

**Network topology options:**

| Topology | Applicable scenario |
|------|----------|
| All Smart Switches (ideal configuration) | All network layers use DeltaV Smart Switches |
| Smart Switches + Unmanaged Switches | Smart Switches on the backbone, unmanaged switches on the remote end |
| Smart Switches + Media Converters | Remote fiber connections, backbone still Smart Switches |
| Extend existing network | Connect controllers and CIOCs on a new Smart Switches segment |

**Key network rules:**
- CIOC and controller must be on the same side of the same Firewall-IPD
- Communication between controller and CIOC cannot cross the Firewall-IPD
- The LOCK command was introduced in v13.3.1: after locking, embedded devices refuse download, decommissioning, troubleshooting access, and firmware upgrade
- Unlock embedded devices via the Firewall-IPD bypass mode (physical pushbutton or discrete input)

### 2.5 Redundancy Model

| Redundancy dimension | Implementation |
|----------|----------|
| Controller redundancy | 1:1 automatic redundant pairing, hot standby switchover on VxWorks/Linux |
| CIOC redundancy | Installed in pairs, online upgrade |
| CHARM communication redundancy | Two independent communication transceivers per CHARM, connected to redundant buses |
| Network redundancy | DeltaV ACN dual network segments, DeltaV Smart Switches |
| Power redundancy | Redundant 24V DC input to CIOC and each CHARM baseplate |
| Channel redundancy | Optional CHARM redundant pairing (for critical applications) |

### 2.6 Programming Languages

| Language | IEC 61131-3 standard | DeltaV implementation |
|------|:---:|------|
| Function Block Diagram (FBD) | ✓ | Primary programming paradigm of Control Studio |
| Sequential Function Chart (SFC) | ✓ | Sequential Function Charts for phase logic |
| Structured Text (ST) | ✓ | Structured Text for complex computations |
| Ladder Diagram (LD) | ✓ | Supports ladder logic |
| Instruction List (IL) | △ | Limited support |

**DeltaV's IEC 61131-3 support is more complete than Honeywell Experion PKS**, thanks to DeltaV using a commercial IEC 61131-3 runtime rather than a self-developed closed programming language.

### 2.7 Cybersecurity (IEC 62443)

DeltaV v14.3 is the first DCS system to obtain ISASecure SSA (System Security Assurance) certification:

| Certification | Description |
|------|------|
| ISASecure SSA Level 1 | System security assurance certification, based on the ISA/IEC 62443 standard |
| ISASecure SDLA Level 1 | Secure development lifecycle assurance certification |
| Achilles Level 2 (CIOC2) | Communications robustness certification |

**Additional security mechanisms:**
- **LOCK command:** locks embedded devices, refusing unauthorized operations
- **Firewall-IPD:** physical firewall isolating the workstation zone and the embedded device zone
- **Port lockdown:** Smart Switches automatically lock non-uplink ports
- **Reference architecture certification:** ISASecure SSA certification covers specific reference architectures (including DeltaV and DeltaV SIS components)

### 2.8 System Scalability

| Scalability dimension | Specification |
|----------|------|
| CIOC per system | At most 300 |
| Channels per CIOC | 96 CHARMs channels |
| CIOC per controller | At most 16 (PK Controller: 32) |
| CIOC controller allocation | At most 4 (PK Controller: 8) |
| Theoretical maximum I/O per single system | 300 × 96 = 28,800 channels (traditional single system in practice about 5,000–15,000 I/O points) |
| CHARM I/O block | 12 CHARMs small field enclosure |
| System database | Single database, all controllers share the same engineering environment |

---

## 3. Feature Overview

### 3.1 Engineering Environment

**ProfessionalPlus (Pro+):**
- Workstation hosting the system master configuration database
- Control Studio — graphical control strategy development
- Full-system hardware configuration (controllers, I/O, network)
- Security policy and user privilege management

**Control Studio:**
- IEC 61131-3 multi-language editing (FBD, SFC, ST, LD)
- Function block library management
- Online monitoring and debugging
- Simulate/force I/O values for testing

**Recipe Studio:**
- Native ISA-88 batch development environment
- Recipe editing, version management, approval workflow
- Advanced Unit Management — class-based units, equipment modules, and unit phases

### 3.2 Runtime Control

| Function | Description |
|------|------|
| Continuous process control | PID, Ratio, Cascade, Feedforward, Split Range, Override |
| Sequential control | SFC implements phase logic and sequential operations |
| Batch control | ISA-88 native implementation, all 4 model layers: Procedure → Unit Procedure → Operation → Phase |
| Class-based batch | Class instantiation reduces testing workload |
| Advanced PID | Adaptive tuning, gain scheduling |
| Model predictive control | Via DeltaV Predict/DeltaV PredictPro on the Application Station |
| Custom algorithms | Structured Text (ST) implements complex computations |

**ISA-88 batch control is DeltaV's killer feature:**

From the very beginning of its design, DeltaV built the ISA-88 (now IEC 61512) batch standard into the system architecture:

- **Process unit model:** Process Cell → Unit → Equipment Module → Control Module
- **Process model:** Procedure → Unit Procedure → Operation → Phase
- **Recipe management:** General Recipe → Site Recipe → Master Recipe → Control Recipe
- **Batch execution engine:** Batch Executive coordinates execution between controllers and Application Stations
- **Batch history analysis:** Batch Historian records recipe execution data and process events for each batch

In highly regulated industries such as pharmaceuticals and specialty chemicals, ISA-88 compliance is not optional but a mandatory requirement. DeltaV provides the most complete ISA-88 native implementation among all mainstream DCSs, which is the fundamental reason for its dominant position in such industries.

### 3.3 HMI/SCADA

**Operator Workstation (OWS):**
- Standard control room operator interface
- Fully graphical process display (flow diagrams, trends, alarms, operator panels)
- Multi-monitor support

**ProPlus (Pro+):**
- Serves as both engineering station and operator station in small and medium plants
- Dual-role workstation, saving deployment cost

**DeltaV Operate:**
- Web browser access to process data and alarms
- Remote Operator Station — read-only or limited control

### 3.4 Historian — Continuous Historian

| Version | Description |
|------|------|
| DeltaV Continuous Historian | Native historian, integrated in the Application Station |
| DeltaV Continuous Historian Elite | Based on AspenTech InfoPlus.21 technology, highly scalable, designed specifically for large-scale continuous data storage |
| DeltaV Batch Historian | History records of batch recipe execution data and process event data |

**Web Historian Client:**
- Web-based history data client
- View DeltaV continuous history, event, and batch data from any computer

> **Strategic significance of Emerson's acquisition of AspenTech:** AspenTech InfoPlus.21 (IP.21) is one of the two major industrial historians in the process industry, on par with OSIsoft PI System (now AVEVA PI). Through the acquisition, Emerson integrated AspenTech IP.21 into DeltaV Continuous Historian Elite, giving users scalability and openness comparable to standalone PI systems.

### 3.5 Batch Management (ISA-88)

| Component | Function |
|------|------|
| Batch Executive | Batch execution engine, runs on the Application Station, coordinates multiple controllers |
| Recipe Studio | Recipe development and version management |
| Advanced Unit Management | Class-based units, equipment modules, and control modules |
| Batch Historian | Batch process data history records |
| DeltaV Simulate Batch | v14+ supports complete batch simulation (including Batch Executive simulation) |

**v14 batch improvements:**
- Batch list sorted by status or batch ID
- Batch list color coding (by batch status)
- Batch list filtering (including wildcards), filtering by batch ID, area, process unit, or unit
- Alternating light/dark row background colors, easing reading of wide lists

### 3.6 Alarm Management (ISA 18.2)

- Alarm management compliant with the ISA 18.2 standard
- Alarm shelving, suppression, and auditing
- Alarm rationalization workflow
- Alarm KPI statistics

### 3.7 SIS Integration — DeltaV SIS

| Feature | Description |
|------|------|
| Safety level | SIL 3 (IEC 61508/61511) |
| TÜV certification | ✓ |
| Controller | CSLS (CHARMs Smart Logic Solver) — safety logic solver; SQ Plus — safety-grade S-Series controller |
| I/O | CHARMs safety-grade variant |
| Engineering tools | Shares engineering tools with ProfessionalPlus, equipped with safety-specific extensions and access control |
| Integration philosophy | "Integrated but separated": shared tools + HMI, independent hardware at runtime |
| Configuration | Supports automatic generation of safety logic configuration via exida exSILentia software (v14+) |
| Simulation | SIS I/O simulation and SIS function block simulation |

**DeltaV SIS innovations in v14.3:**
- **exSILentia integration:** automatically configures safety logic directly from the exida Safety Requirements Specification (SRS) database, reducing configuration workload, errors, and rework, and tracing back to the SRS
- **SIS function block enhancements:** added various safety-grade function blocks
- **SIS I/O simulation:** supports decoupled development of physical I/O design and safety logic configuration

### 3.8 AMS Device Manager — intelligent device management

AMS (Asset Management System) Device Manager is an advantage feature unique to Emerson:

| Capability | Description |
|------|------|
| Device configuration | Remotely configure all Emerson and non-Emerson instruments via HART, FF, WirelessHART |
| Online diagnostics | Real-time monitoring of device health status |
| Predictive maintenance | Predictive maintenance alerts based on device diagnostic data |
| Calibration management | Instrument calibration record tracking and management |
| Valve diagnostics | Advanced diagnostics for Fisher FIELDVUE digital valve controllers |
| Audit trail | Complete audit trail of all device changes |

> **Emerson's ecosystem advantage:** Because Emerson simultaneously owns instrument brands such as Rosemount (pressure and temperature transmitters), Micro Motion (Coriolis mass flow meters), Fisher (control valves and actuators), and Rosemount Tank Gauging, AMS Device Manager can provide the deepest diagnostic integration across the entire Emerson instrument ecosystem — something other DCS vendors (Honeywell, Yokogawa, ABB) find hard to replicate.

### 3.9 OPC UA Support

- **OPC UA Server:** runs on ProfessionalPlus, Application Station, and PK Controller
- **OPC UA Client:** runs on ProfessionalPlus, Application Station, and EIOC card
- **OPC Classic:** simultaneously supports OPC DA, HDA, A&E
- **IIoT integration:** OPC UA serves as the seamless integration channel for IIoT device connectivity
- **No OPC Mirror needed:** v14+ native OPC UA Client can communicate directly with the OPC UA Server

### 3.10 Digital Twin

| Capability | Description |
|------|------|
| DeltaV Simulate | Full-system simulation (controller logic, I/O, batch) |
| Batch simulation | v14+ supports complete batch simulation (including Batch Executive and Scenario Management) |
| Smart Commissioning | Automated HART instrument commissioning, managing the commissioning workflow via DeltaV Device Commissioner |
| AspenTech integration | After Emerson's acquisition of AspenTech, DeltaV can deeply integrate with Aspen HYSYS/Aspen Plus process simulation models |

### 3.11 Advanced Control and Optimization

| Component | Description |
|------|------|
| DeltaV Predict | Model predictive control (MPC), runs on the Application Station |
| DeltaV PredictPro | More advanced MPC, supports larger-scale multivariable control |
| DeltaV InSight | Control loop performance monitoring |
| DeltaV Neural | Neural network soft sensor |
| AspenTech APC integration | After the AspenTech acquisition, DeltaV's integration with Aspen DMC3 (industry-leading MPC) was further strengthened |

---

## 4. Current Status and Ecosystem

### 4.1 Latest Versions

- **Latest long-term support version:** DeltaV v16.LTS (released between 2025–2026)
- **Current mainstay version:** v15 series (v15.FP3 extends PK Controller capacity on top of v14.3)
- **v14.3 milestone version:** the first DCS to obtain ISASecure SSA/SDLA certification (first and so far only)

### 4.2 Installed Base

- **World's largest installed base:** according to ARC Advisory Group multi-year DCS market research, Emerson DeltaV ranks first globally as a DCS platform by installed base
- **More than 15,000 systems** in operation across 130+ countries worldwide (data as of before 2020; should be higher now — to be confirmed)
- Installed base in pharmaceutical and specialty chemicals far exceeds competitors

### 4.3 Key Industries

| Industry | Emerson position |
|------|-------------|
| Chemical | ★★★★★ — absolute dominance |
| Pharmaceutical | ★★★★★ — industry gold standard |
| Life Sciences | ★★★★★ — including biotechnology |
| Specialty Chemical | ★★★★★ — ISA-88 batch control core advantage |
| Oil & Gas | ★★★★☆ — expanding share through acquisitions and organic growth |
| Refining | ★★★☆☆ — behind Honeywell |
| Food & Beverage | ★★★★☆ |
| Pulp & Paper | ★★★☆☆ |
| Power | ★★☆☆☆ — behind ABB and Siemens |
| Water/Wastewater | ★★☆☆☆ |

### 4.4 Key Customers

Emerson has a large number of top-tier customers in the chemical and pharmaceutical industries. Companies such as Pfizer, Merck, Dow, BASF, and DuPont are typical DeltaV users.

### 4.5 Partner Ecosystem

- **Global system integrators (SI):** Emerson-certified Impact Partner network
- **Emerson Exchange:** annual user and partner conference
- **MyEmerson:** digital customer service portal
- **Emerson Lifecycle Services:** system lifecycle management, upgrade, migration, cybersecurity assessment
- **AspenTech integration:** after the acquisition, the ecosystem in simulation and optimization expanded substantially

### 4.6 Support Model

- **Guardian Support:** tiered support plan (basic support → advanced proactive support)
- **Lifecycle Services:** modernization planning, system health checks, cybersecurity assessment
- **MyEmerson portal:** online knowledge base, software downloads, technical support tickets
- **Software upgrade:** v16.LTS long-term support version, committing to a longer support cycle

### 4.7 Pricing Model

| Pricing model | Description |
|----------|------|
| Controller license | Based on controller model and redundancy configuration |
| I/O point license | Based on CHARM channels or traditional I/O point count |
| Workstation license | By workstation type (OWS, ProPlus, Application Station) |
| Function module license | Batch, historian, advanced control and other function modules licensed independently |
| Annual maintenance agreement | Guardian Support annual fee |

> **Industry feedback:** DeltaV's licensing model offers many options, licensed separately by module and application, which — while highly flexible — also adds complexity to license management (processcontrolguide.com lists this as a common challenge).

---

## 5. Market Positioning

### 5.1 Global DCS Market Ranking

According to long-term ARC Advisory Group research, the top five in the DCS market and their positioning:

| Rank | Vendor | Core market |
|:----:|------|----------|
| 1 | **Emerson (DeltaV)** | World's largest installed base, chemical + pharmaceutical dominance |
| 2 | Honeywell (Experion PKS) | Refining + petrochemical dominance, UOP process knowledge |
| 3 | Yokogawa (CENTUM VP) | Strong in Asia-Pacific, reputation for long-term reliability |
| 4 | ABB (800xA) | Power + energy + mineral processing |
| 5 | Siemens (PCS 7 / PCS neo) | Totally Integrated Automation (TIA), factory automation ecosystem |

### 5.2 Emerson vs. Competitors

#### vs. Honeywell Experion PKS

| Dimension | Emerson DeltaV | Honeywell Experion PKS |
|------|---------------|------------------------|
| I/O architecture | CHARMs electronic marshalling (single-channel granularity, industry pioneer) | Universal I/O + I/O HIVE (software-defined) |
| Batch control | ★★★★★ industry gold standard, ISA-88 native | ★★★★☆ supports ISA-88 but executes locally in the controller |
| Continuous control | ★★★★☆ strong | ★★★★★ extremely strong, especially in refining |
| Pharmaceutical/biotech | ★★★★★ unbeatable position | ★★☆☆☆ weaker |
| Refining/petrochemical | ★★★☆☆ competes with Honeywell | ★★★★★ core advantage area |
| Instrument ecosystem | ★★★★★ Rosemount + Micro Motion + Fisher | ★★☆☆☆ weaker |
| Controller real-time behavior | Based on commercial RTOS (VxWorks/Linux) | CEE proprietary deterministic runtime |
| Engineering tool openness | More open (IEC 61131-3 standard) | More closed (self-developed programming paradigm) |
| Cybersecurity certification | ISASecure SSA/SDLA Level 1 (first DCS) | ISA Secure CSA Level 2 |

#### vs. Yokogawa CENTUM VP

- **Emerson advantage:** CHARMs electronic marshalling flexibility overwhelms traditional I/O, overwhelming advantage in the pharmaceutical industry
- **Yokogawa advantage:** CENTUM VP has an excellent record of long-term online operational reliability, and has price and service advantages in the Asia-Pacific refining/petrochemical market

#### vs. ABB 800xA

- **Emerson advantage:** undisputed leader in chemical/pharmaceutical, ISA-88 batch capability far exceeds 800xA
- **ABB advantage:** strong in the power industry, stronger in mineral processing and mining

#### vs. Siemens PCS 7

- **Emerson advantage:** DCS native lineage rather than PLC evolution, batch control is a weak link of PCS 7
- **Siemens advantage:** SIMATIC PLC foundation lowers cost, TIA Portal is unmatched in the factory automation ecosystem

#### vs. Chinese DCS vendors

- **Emerson advantage:** global service network, ISA-88 batch maturity, FDA/GMP compliance experience (critical in the pharmaceutical industry)
- **Chinese vendor advantage:** highly competitive pricing, local response speed, government project policy

### 5.3 Geographically Strong Regions

- **North America:** strongest region, Emerson headquarters and market foundation
- **Europe:** advantage in the chemical and pharmaceutical industries
- **Middle East:** competes with Honeywell in oil & gas
- **Asia-Pacific:** has share in pharmaceutical and chemical, but behind Yokogawa in refining
- **China market:** present in multinational corporation (MNC) pharmaceutical and specialty chemical facilities, but domestic project market share is squeezed by domestic brands

---

## 6. Product Highlights

### 6.1 Core Differentiating Capabilities

**1. CHARMs electronic marshalling — a revolutionary paradigm shift in DCS I/O**

CHARMs is not only Emerson's core differentiating capability, but has redefined how the entire DCS industry thinks about I/O architecture. Before CHARMs, every DCS supplier followed the same paradigm: I/O modules were fixed-function, and field signals had to pass through a marshalling cabinet before being cross-wired to a specific module. CHARMs eliminated the marshalling cabinet, cross-wiring, and signal type pre-allocation in one stroke — these were once the most labor-intensive, error-prone, and inflexible steps in DCS projects.

**CHARMs disruptive value:**

| Traditional pain point | CHARMs solution |
|----------|----------------|
| Marshalling engineering could only start after the I/O list was finalized | Field wiring can start earlier, changes do not touch wiring |
| Signal type change = physical rewiring | Replace the CHARM (plug-in, no tools needed) + software re-allocation |
| I/O module fault affects all card channels | Single-channel CHARM fault affects only that channel |
| HART modem shared across multiple channels | Independent HART modem per analog CHARM |
| Late-project I/O changes cause high change costs | Completed by software re-allocation |

> **Industry impact:** CHARMs led the DCS I/O architecture industry standard almost single-handedly between 2011 and 2020. Honeywell and Yokogawa later launched similar schemes (Universal I/O, N-IO); Emerson's first-mover advantage in electronic marshalling won it a large number of new customers, especially in greenfield projects.

**2. ISA-88 batch control, the industry gold standard**

DeltaV's ISA-88 implementation is not a module bolted on later; it has been a first-class citizen built into the system architecture since v1 (1996). This is reflected in:

- Native batch state engine in the controller
- Recipe Studio as a professional batch development environment
- Deep batch integration with the safety system (SIS)
- Advanced Unit Management supporting class-based units and equipment modules

In FDA-regulated pharmaceutical environments, ISA-88 compliance and electronic batch records (EBR) are mandatory requirements. DeltaV has over 25 years of optimization experience in this field, which other DCSs find hard to match in short-term catch-up.

**3. End-to-end instrument-to-control-system integration**

Emerson is the only industrial automation giant that simultaneously owns the following full-stack product portfolio:

- **Measurement instruments:** Rosemount transmitters, Micro Motion flow meters, Rosemount tank gauging
- **Final control elements:** Fisher control valves, actuators, regulators
- **Device management software:** AMS Device Manager
- **DCS/SIS:** DeltaV DCS, DeltaV SIS
- **Software/analytics:** AspenTech process simulation and optimization (after acquisition)

This "one Emerson" full-stack portfolio gives users:
- A **single-vendor full-chain closed loop** from process simulation (Aspen HYSYS) → control strategy design (Control Studio) → instrument selection (Rosemount/Micro Motion) → valve control (Fisher) → device management (AMS)
- Instrument diagnostic data flowing seamlessly from AMS to DeltaV's predictive maintenance display
- A single support responsibility interface

**4. Flexible controller combination and the "small-to-large evolution" path**

DeltaV's M/S/P/PK controller combination lets users start with a small-scale configuration (for example, a skid unit running a PK Controller standalone), then seamlessly expand the same system into a full-plant DCS when needed:

```
Skid unit: PK Controller (standalone)
    ↓ expand
Small plant: a few S-Series + PK Controller
    ↓ expand
Full-plant DCS: large-scale S-Series cluster + centralized Engineering Station
```

All controllers share the same database, the same engineering tools, and the same HMI environment. This contrasts with Honeywell's architecture (although Honeywell has product lines at different scales, migration from a small system to a large system requires certain work).

**5. ISASecure security certification pioneer status**

DeltaV v14.3 is the **first and so far only** DCS platform to obtain ISASecure SSA (System Security Assurance) certification. This certification covers a specific DeltaV reference architecture, providing users with a certifiable cybersecurity baseline platform — of strategic value in an increasingly strict industrial cybersecurity regulatory environment such as NIS2 and TSA pipeline security directives.

### 6.2 Architectural Philosophy

**"Software defines everything"**

DeltaV's architectural philosophy contrasts sharply with Honeywell's "deterministic hardware-driven":

| | Emerson DeltaV | Honeywell Experion PKS |
|---|---|---|
| Architectural philosophy | Software defines everything | Deterministic hardware-driven |
| I/O paradigm | Software-defined I/O (CHARMs) | Physical hardware + software assistance (I/O HIVE) |
| Execution environment | Commercial RTOS (VxWorks/Linux) | Proprietary CEE deterministic runtime |
| Programming standard | Full IEC 61131-3 support | Self-developed programming paradigm (soft wiring + VB-style CAB) |
| Openness | Higher (OPC UA, Ethernet/IP native) | More closed (FTE + CDA proprietary protocols) |

This philosophical difference reflects the two companies' different DNA: Emerson is closer to the IT industry's "software eats the world" paradigm, while Honeywell inherited the "hardware reliability above all" tradition carried over from the TDC 2000 era.

**"Small-to-large scalability"**

From the very beginning of its design, DeltaV considered a complete spectrum supported by one and the same platform: "skid-mounted → small → medium → large → ultra-large". The PK Controller's standalone operation mode makes this scalability unique among all DCS vendors.

### 6.3 Business Model Advantages

- **Full-stack bundled sales:** DCS + instruments + valves + software → a single procurement contract, reducing the user's procurement complexity
- **Home-ground advantage in pharmaceutical/life sciences:** overwhelming market share in the pharmaceutical industry creates high customer stickiness and repeat orders
- **Process simulation closed loop after AspenTech integration:** end-to-end from DeltaV + Aspen HYSYS/Aspen Plus process simulation to control implementation

---

## 7. Reference Value for OpenDIADS

### 7.1 Key Lessons at the Architecture Level

#### 7.1.1 CHARMs electronic marshalling vs. OpenDIADS HAL Signal dynamic binding

The core insight of CHARMs electronic marshalling is: **"physical wiring = physical landing point + software-allocated channel type + software-allocated controller ownership"**. Re-understood in OpenDIADS HAL terms:

```
CHARMs three-layer abstraction    OpenDIADS HAL counterpart
─────────────────────────────    ──────────────────────────
Physical landing point            (barely applicable — HAL is a pure software abstraction layer)
  ↓
CHARMs channel type               HAL type system (14 types)
(AI, AO, DI, DO, RTD, TC)         (Bool, S8-S64, U8-U64, F32, F64, String, Blob, Array)
  ↓
Software allocation to controller  amw HalDiscovery dynamic binding
(at most 4/8 controllers)          (Signal component.interface.name → bind by resolving the name)
```

**Key insight:** OpenDIADS HAL's Signal naming scheme (component.interface.name) already provides the same level of flexibility as CHARMs software allocation — the name, not a physical address, identifies the signal. But HAL can borrow one key design from CHARMs:

**"Late Type Characterization"**
CHARMs allow a signal type to be determined only after physical wiring is complete (just replace the CHARM module). In the context of HAL simulation, this means:
- The Simulator module should support runtime redefinition of simulated I/O channel types (without restarting the simulation)
- The user value for the simulation platform: you can test replacement options for different sensor types without restarting the simulation

#### 7.1.2 CIOC controller allocation vs. OpenDIADS amw HalDiscovery

A CIOC can allocate CHARMs to at most 4 different controllers (8 under a PK Controller). This means one physical I/O module is **multi-homed** — not bound to a single controller.

OpenDIADS HAL's amw HalDiscovery also supports a similar decoupled design:
- Signal namespace-based naming (component.interface.name) allows one signal to be discovered and subscribed by multiple consumers
- StreamChannel's multi-write multi-read design implements a similar multi-homing pattern

**But HAL lacks a feature the CIOC provides:** an I/O allocation tool on the management plane (not the data plane). Via DeltaV ProfessionalPlus, the CIOC provides a centralized panel to manage "which CHARM is allocated to which controller". HAL currently has no equivalent management-plane tool — Signal/StreamChannel binding is at code level (API calls) rather than configuration level (declarative allocation).

**Recommendation:** design a "signal allocation panel" for the OpenDIADS Studio IDE — similar to the CHARM allocation interface in DeltaV ProfessionalPlus — allowing users to drag-and-drop simulated I/O channels onto Runtime controller simulation nodes in a graphical interface.

#### 7.1.3 DeltaV ACN network architecture vs. OpenDIADS HAL amw transport layer

DeltaV ACN's network architecture (Smart Switches + Firewall-IPD + LOCK mechanism) provides a mature set of DCS network design patterns:

| DeltaV ACN characteristic | OpenDIADS HAL counterpart |
|----------------|-----------------|
| Dual-network redundancy + Smart Switches | StreamChannel future DualLink redundancy mode |
| Firewall-IPD security segmentation | HalQoS security_domain tagging |
| LOCK command locks the controller | LockLevel configuration privilege grading (Run level rejects all RPC) |
| Smart Switches plug-and-play | amw_zenoh auto-discovery mode |

**Lessons from the Firewall-IPD physical firewall:**
DeltaV Firewall-IPD is a physical device that segments the "embedded device zone" and the "workstation zone". OpenDIADS HAL's HalQoS security_domain can do something similar — but limited to the logical tagging level. If in the future OpenDIADS Runtime needs to protect the security of physical I/O access, a two-layer structure of "logical tagging + network firewall" is worth referencing.

#### 7.1.4 DeltaV small-to-large scalability vs. OpenDIADS system architecture

DeltaV's PK Controller standalone operation + seamless incorporation into large systems is a classic case of handling "small-to-large evolution" in DCS architecture design.

**Lessons for OpenDIADS:**
- OpenDIADS Runtime's modular design has already laid the foundation for scalability (6 module kits)
- The PK Controller's "standalone mode" concept can be borrowed: Runtime's smallest deployment unit can be a single node that does not depend on a complete Studio/Server (for device-level simulation)
- The Simulator module can be designed to support seamless expansion from single-device simulation to full-plant simulation

### 7.2 Communication Pattern Comparison

#### 7.2.1 DeltaV inter-controller communication vs. OpenDIADS Signal

DeltaV's Inter-Controller References allow one controller to access another controller's I/O and parameters. In the OpenDIADS HAL framework, this maps to:

| DeltaV | OpenDIADS HAL |
|--------|------------|
| Inter-Controller Reference | Signal pull/push across the amw transport layer |
| Data access on the same ACN | amw_zenoh keyexpr expression cross-node routing |
| Read/write remote controller parameters | RPC (configuration parameters) + Signal (real-time data) |

DeltaV's Inter-Controller Reference is essentially a kind of "reference binding" — dependency relationships are declared at the engineering stage, and at runtime controllers exchange data over the network. This is highly consistent with HAL's Signal push pattern (subscribe → publish callback).

**One difference worth noting:** DeltaV's inter-controller references are resolved at compile time, whereas OpenDIADS HAL's Signal binding is dynamically resolved at runtime through HalDiscovery. Runtime dynamic resolution provides greater flexibility but also introduces uncertainty — on a simulation platform, this may make simulation behavior inconsistent with real DCS behavior. Recommendation: provide a "strict mode" in the Studio IDE — statically verify before the simulation starts whether all Signal bindings can be resolved.

#### 7.2.2 DeltaV CHARMs bus communication vs. OpenDIADS StreamChannel

The digital communication bus between the CIOC and the CHARMs is a proprietary redundant serial bus (not standard Ethernet), polling 96 CHARM channels at a rate of 50–500 ms.

| CHARMs bus characteristic | OpenDIADS HAL counterpart |
|----------------|-----------------|
| Redundant dual bus | StreamChannel has no link-level redundancy yet (recommended for Phase 2+) |
| Fixed polling period (50-500 ms) | Signal push/pull (in pull mode the consumer sets its own frequency) |
| 96-channel single-card polling | Can be simulated via multiple Signal + pull_batch batch snapshots |

Although the CHARMs bus is encapsulated in proprietary hardware, its "redundant dual bus + periodic polling" model is essentially a simplified real-time data acquisition bus. OpenDIADS HAL can simulate the periodic scanning of all 96 points by one I/O card by combining Signal pull_batch (batch snapshots), which is of practical value for simulating the I/O scanning behavior of traditional DCSs.

### 7.3 Batch Control Lessons

DeltaV's ISA-88 batch implementation is the most mature in the industry. Although OpenDIADS does not directly support batch control at present, as a simulation platform it needs to be able to simulate batch behavior:

**Recommended design direction:**
- HAL's RPC primitives can already carry batch control state machine transition commands (e.g. Start Phase → Running → Complete)
- Signal can be used to monitor the real-time status of batch execution (Phase State, Step progress)
- StreamChannel can be used for the real-time log stream of batch events
- The Studio IDE can design an ISA-88 compatible recipe editing view, mapping recipe steps to RPC call sequences and Signal state transitions

### 7.4 Lessons for Simulation and Debugging Tools

DeltaV Simulate (full-system simulation, including Batch Executive) and Smart Commissioning (intelligent commissioning) provide valuable references for OpenDIADS Simulator design:

| DeltaV tool | OpenDIADS borrowable feature |
|------------|-------------------|
| DeltaV Simulate | Complete simulation closed loop of controller logic + I/O + batch |
| Smart Commissioning | Automated commissioning workflow — scan HART devices, auto-allocation, one-click loop verification |
| DeltaV Device Commissioner | Commissioning workflow management — pre-configuration templates, batch operations |
| Scenario Management | Save/restore simulation scenario state (initial conditions → specific scenario) |

**Concrete recommendations:**
- The Simulator should support "Snapshot & Restore" — save the entire simulation state (all Signal values, StreamChannel queues, RPC states) and support restoration from any saved point (similar to DeltaV Simulate Scenario Management)
- The Studio IDE should provide a "one-click verification" feature — automatically check whether the entire signal chain of simulated I/O is complete (from field device simulation to controller simulation to HMI simulation)

### 7.5 Security Architecture Reference

DeltaV's ISASecure SSA certification provides a complete set of system security architecture references. The most valuable lessons for OpenDIADS are:

**1. LOCK command mechanism (DeltaV v13.3.1):**
After LOCK, embedded devices refuse download, decommissioning, troubleshooting access, and firmware upgrade. This is fully consistent with OpenDIADS's LockLevel logic (Run level rejects all RPC), but adds a valuable supplement:
- **Physical-presence forced unlock:** DeltaV requires physical presence to unlock via the Firewall-IPD bypass mode. OpenDIADS could consider a similar mechanism — changing a high-security LockLevel requires confirmation of physical presence (e.g. requiring the Studio IDE operator to enter a hardware token)

**2. Reference architecture certification:**
DeltaV's ISASecure SSA certification covers a specific reference architecture (including DeltaV + DeltaV SIS components). If OpenDIADS needs to obtain security certification in the future (e.g. for critical infrastructure simulation), pre-defining a "certification reference architecture" — specifying which modules, configurations, and deployment topologies are included in the certification scope — is a wise strategy.

### 7.6 Lessons for Engineering Tools

DeltaV ProfessionalPlus + Control Studio's engineering environment is the benchmark for engineering efficiency in the DCS industry:

**Concrete recommendations for the OpenDIADS Studio IDE:**

| DeltaV tool | OpenDIADS Studio IDE borrowing |
|------------|------------------------|
| Control Studio FBD editor | Drag-and-drop function block connection diagram, online display of real-time values |
| Recipe Studio ISA-88 view | If batch simulation is supported, ISA-88 hierarchical view (Procedure → Phase) |
| Explorer tree browser | Hierarchical navigation by Area → Controller → I/O Card → Channel |
| Online debugging mode | Runtime display of function block execution order, CPU usage, cycle overrun alarms |
| Intelligent alarm filtering | Avoid flooding the operator with a large number of expected alarms during debugging/simulation |

### 7.7 Key Lessons Summary

| Emerson DeltaV characteristic | Lesson for OpenDIADS | Priority |
|---------------------|-------------------|:---:|
| CHARMs electronic marshalling — software-defined I/O + late type binding | Simulator supports runtime redefinition of simulated I/O channel types | Medium |
| CIOC controller allocation — centralized I/O management | Studio IDE designs a "signal allocation panel" (drag-and-drop allocation of simulated I/O to controllers) | High |
| PK Controller standalone operation + seamless incorporation | Runtime supports a single-node standalone mode for the smallest deployment unit | Medium |
| DeltaV ACN Firewall-IPD + LOCK | LockLevel adds a physical-presence forced unlock mechanism | Low |
| ISA-88 batch integration — Recipe Studio | If batch simulation is supported, ISA-88 recipe editing view | Low (long-term) |
| DeltaV Simulate — full-system simulation + scenario management | Simulator supports Snapshot & Restore + scenario management | High |
| Smart Commissioning — one-click loop verification | Studio IDE one-click verification of simulated I/O signal chain integrity | Medium |
| AMS Device Manager — deep instrument integration | HAL Signal supports device diagnostic metadata (health status alongside real-time value) | Low |
| DeltaV Continuous Historian Elite (AspenTech IP.21) | Runtime time-series data recording API (aligned with StreamChannel persistence) | Medium |
| ISASecure SSA reference architecture certification | Pre-define an OpenDIADS certification reference architecture (if security certification is needed in the future) | Low |

---

> **Reference sources:**
> - Emerson DeltaV Electronic Marshalling Product Data Sheet (2025-03)
> - Emerson DeltaV Electronic Marshalling Overview White Paper
> - Emerson DeltaV PK Controller Product Page (emerson.com)
> - Emerson DeltaV Architecture Guide (processcontrolguide.com, Daniel Reed, 2026-06)
> - Network Considerations for M-series with Electronic Marshalling White Paper
> - What's New in DeltaV v14 White Paper
> - Emerson DeltaV Distributed CHARMs Product Page
> - ARC Advisory Group DCS Market Analysis