# Qtouch (GE/Emerson Proficy / iFIX)

## 1. Product Profile

### 1.1 Basic Information

- **Product Name**: Proficy HMI/SCADA (including two flagship products iFIX and CIMPLICITY)
- **Former Names / Brands**:
  - FIX / FIX DMACS / FIX32 / iFIX (Intellution era)
  - Proficy HMI/SCADA (GE Digital / GE Fanuc era)
  - GE Vernova Proficy (2024-2026)
  - Velotic Proficy (after March 2026, latest brand)
- **Developer History**:
  - Intellution, Inc. (founded 1981 by Steve Rubin)
  - Emerson Electric (acquired Intellution in 1995, ~$100M)
  - GE Fanuc / GE Digital (swapped to GE in 2001)
  - GE Vernova (2024 GE split, software business merged in)
  - Velotic (March 2026, new independent company formed after TPG acquisition)
- **First Release**: 1983-1984 (FIX — Fully Integrated Control System, based on MS-DOS)
- **Current Version**: iFIX 2023 / CIMPLICITY 2023
- **Official Website**: https://www.gevernova.com/software/products/hmi-scada (now redirects to Velotic)

### 1.2 Product Positioning and Core Value Proposition

Proficy HMI/SCADA is positioned as an **industrial-grade HMI and SCADA software platform**, whose core value propositions include:

- **High Performance HMI**: modern operating interface designed on the ISA 101 standard, reducing operator cognitive load
- **Open Architecture**: based on OPC, ActiveX, COM, VBA and other standard technologies, easy to integrate
- **Distributed networking capability**: supports multi-site, multi-node SCADA network architecture
- **Industrial-grade reliability**: redundant servers, hot standby switching, failover
- **Historical data management**: deep integration with Proficy Historian

iFIX and CIMPLICITY are two flagship products in the Proficy HMI/SCADA family, targeting different scenarios:

| Dimension | iFIX | CIMPLICITY |
|------|------|-----------|
| Positioning | High-performance HMI + SCADA | Enterprise-grade distributed SCADA |
| Architecture | Single-site / centralized | Multi-site / distributed |
| Visualization | Strong (High Performance HMI) | Strong (enterprise-grade template) |
| Upgrade | Standard upgrade | Active Update (zero downtime) |
| Applicable scenarios | Single plant, process control | Multi-plant, wide-area distribution |

### 1.3 Target User Groups

| User Type | Typical Scenario |
|---------|---------|
| Pharmaceutical industry | Batch control, compliance records (FDA 21 CFR Part 11) |
| Water treatment / wastewater treatment | Remote monitoring, SCADA centralized management |
| Power / energy | Power plant monitoring, grid dispatch |
| Oil and natural gas | Pipeline monitoring, offshore platforms |
| Food and beverage | Production line monitoring, recipe management |
| Automotive manufacturing | Production line monitoring, quality traceability |
| Infrastructure | Metro, traffic monitoring |
| System integrators | Custom SCADA solutions for customers |

### 1.4 Commercial Licensing Model

Proficy HMI/SCADA adopts a **Tag Count** + **Node Count** licensing model:

- **iFIX licensing levels**:
  - iFIX Standard: limited tag count
  - iFIX Plus: more tags + advanced features
  - iFIX Developer: development environment license
  - Runtime License: charged per deployment node

- **CIMPLICITY licensing levels**:
  - Node-based Licensing
  - Client/server split licensing
  - Optional add-on modules: Webspace, Historian, Report Writer

- **Free trial**: provides a 2-hour runtime full-feature trial version

- **Changes after 2026 Velotic acquisition**: to be confirmed (licensing model may be adjusted)

---

## 2. Technical Features

### 2.1 Core Architecture

#### 2.1.1 iFIX Architecture

iFIX is based on a **Client/Server architecture**, with the following core components:

```
+------------------------------------------------------+
|  iFIX WorkSpace (IDE)                                |
|  - Integrated Development Environment (IDE)          |
|  - Configuration tools + runtime environment         |
|  - Based on Ribbon Bar UI (Microsoft Fluent UI)      |
|  - Built-in VBA script editor (Visual Basic Editor)  |
|  - Supports ActiveX document embedding               |
+------------------------------------------------------+
          |
          v
+------------------------------------------------------+
|  SCADA Server (SCADA Node)                           |
|  - SAC (Scan, Alarm, and Control) program            |
|  - Database Chains                                   |
|  - Alarm Management                                  |
|  - Data Acquisition                                  |
|  - Distributed network communication                 |
+------------------------------------------------------+
          |
          v
+------------------------------------------------------+
|  Connectivity Layer                                  |
|  - KEPServerEX / Industrial Gateway Server (IGS)     |
|  - OPC UA / OPC DA                                   |
|  - Native I/O driver (multiple PLC protocols)        |
+------------------------------------------------------+
          |
          v
+------------------------------------------------------+
|  Proficy Historian (data history recording)          |
|  - High-performance time-series data archiving      |
|  - Efficient storage and retrieval                  |
|  - Synchronized configuration with iFIX database    |
+------------------------------------------------------+
```

**iFIX Key Component Details**:

1. **iFIX WorkSpace**: unified development environment, integrating configuration, design and runtime functions
   - Provides project navigation (tree view)
   - Picture Editor
   - Database Manager
   - Scheduler
   - Script editor (VBA)
   - Run-time Environment

2. **SAC (Scan, Alarm, and Control)**: core system program of the SCADA node
   - Executes the logic of the database chains
   - Scans I/O points
   - Alarm detection and routing
   - Control output

3. **Database Chains**: data processing core of iFIX
   - Analog Input Chain
   - Analog Output Chain
   - Digital Input Chain
   - Digital Output Chain
   - Contains function blocks such as alarm detection, range conversion, filtering, PID control

4. **Alarm Management**:
   - Alarm Areas
   - Alarm routing (Operator/Application Message Routing)
   - Alarm Escalation
   - Alarm Shelving
   - ISA 18.2 standard compliance

#### 2.1.2 CIMPLICITY Architecture

CIMPLICITY adopts a **node-based distributed architecture**:

- **CIMPLICITY Server**: central SCADA server
- **CIMPLICITY Client**: remote client, accessed via Web or dedicated client
- **CIMPLICITY WebServer**: Web-based remote access
- **Active Update**: zero-downtime upgrade mechanism

#### 2.1.3 Integrated Components

The Proficy HMI/SCADA product line contains multiple integrated components:

| Component | Function | Notes |
|------|------|------|
| Proficy Historian | Time-series data archiving | Efficient collection, storage, retrieval of industrial time-series data |
| Proficy Operations Hub | Modern Web dashboard | Low-code/no-code Web application development |
| Proficy Webspace | HTML5 mobile client | Zero-deployment Web access (iOS/Android/Windows) |
| KEPServerEX (IGS) | OPC server | 200+ device drivers, unified connectivity layer |
| CSense | Analytics engine | Embedded analytics and root-cause detection |
| Proficy Authentication | Unified authentication | UAA (User Authentication and Authorization) |
| Configuration Hub | Web centralized configuration | Browser-side project configuration management |

### 2.2 Key Technical Capabilities

#### 2.2.1 High Performance HMI

The core differentiating capability of iFIX, based on the ISA 101 standard:

- **Abnormal Situation Display**: normal state not displayed, highlighted when abnormal
- **Reduce visual noise**: uses grayscale/low-saturation design, colors only important information
- **Hierarchical navigation**: Drill-down navigation from overview to detail
- **Predefined Dynamo objects**: 500+ ISA symbols and preset graphic objects
- **Model-based visualization**: visualization structure based on Plant Model

#### 2.2.2 Alarm Management

Alarm management capabilities of iFIX:

- ISA 18.2 standard-compliant alarm management
- Alarm priority and severity grading
- Alarm areas and routing
- Alarm Escalation
- Alarm Shelving
- Alarm Suppression
- Alarm history recording and auditing
- Operator confirmation and annotation
- Alarm queue management (default queue size 10,000)

#### 2.2.3 Redundancy and High Availability

- **Failover**: primary/standby server architecture
- **Database synchronization compression**: 65,000-tag database sync time reduced from 90 seconds to 3 seconds (2023 version)
- **UDP/TCP protocol selection**: UDP faster, TCP more reliable
- **Network isolation**: real-time SCADA network separated from data synchronization network
- **Hot standby switching**: active/passive mode, seamless switching

#### 2.2.4 Open Integration

Open architecture capabilities of iFIX:

- **OPC UA/DA**: client and server support
- **ActiveX/COM**: embed third-party controls
- **VBA scripts**: automation tasks and custom logic
- **REST API**: integration with enterprise systems
- **SQL database**: direct read/write of relational databases
- **ODBC**: connect to other data sources
- **MQTT client**: IoT and sensor data access (new in 2023 version)
- **Integration Toolkit**: toolkit for ERP, MES integration

#### 2.2.5 Security Features

- Role-based Security
- User authentication and authorization
- Secure remote access (UAA authentication)
- Audit log (Operator Action Logging)
- Safe Mode — only allow opening screens from trusted locations
- Read-Only Mode
- Cross-platform encrypted communication

### 2.3 Supported Hardware / Platforms

**Operating systems**:
- Windows 10/11 (64-bit)
- Windows Server (version to be confirmed)

**Communication protocol support** (via KEPServerEX/IGS):
- Allen-Bradley (Rockwell) full range
- Siemens S7 full range
- Modbus TCP/RTU
- OPC UA/DA
- BACnet
- MQTT
- DNP3
- 200+ device drivers

**Deployment methods**:
- Local deployment (On-Premise)
- Virtualized deployment (VMware, Hyper-V)
- Cloud deployment (Azure, exact support level to be confirmed)

### 2.4 Programming Languages and Development Toolchain

**Configuration-based development**:
- Picture editor: drag-and-drop graphical design
- Database manager: tabular configuration of I/O points
- Scheduler: scheduled task configuration
- Alarm configuration: policy-based alarm rules

**Script-based extension**:
- **VBA (Visual Basic for Applications)**: main scripting language, integrated in WorkSpace
- Supports event-driven scripts (screen open, data change, alarm trigger, etc.)
- Supports custom function blocks (Custom Function Block)

**Integrated development environment**:
- iFIX WorkSpace (single IDE, configuration + runtime)
- Configuration Hub (Web-side centralized configuration, new in 2023 version)
- Proficy Operations Hub (Web-side low-code development)

---

## 3. Functionality Overview

### 3.1 Main Function Modules

#### 3.1.1 Screen Development and Visualization

**Picture editor**:
- Vector-based graphics engine
- Supports 500+ Dynamo preset objects
- ISA 101 standard symbol library
- Dynamic linking (Dynamo main object changes automatically update all instances)
- Modern Ribbon Bar UI

**Visualization types**:
- Real-time Charts
- Historical Charts (integrated with Historian)
- Bar charts, area charts, spline charts, best-fit curves
- X-Bar, R-Bar, S-Bar, histogram, logarithmic chart (iFIX 5.0+)
- Data table (VisiconX data grid)
- 3D visualization (via third-party components)

#### 3.1.2 SCADA Monitoring and Control

**Data acquisition**:
- Multi-protocol parallel acquisition
- Tag database management
- Real-time data quality monitoring
- I/O timeout and error handling

**Control functions**:
- Setpoint Write
- Remote Control
- Batch Execution (via GE Batch Execution)
- Sequential Control
- Interlock Logic

#### 3.1.3 Alarm Management

**Alarm processing flow**:
1. Alarm detection (SAC program scan)
2. Alarm priority assignment
3. Alarm routing (by area/type/level)
4. Operator confirmation
5. Alarm Logging
6. Alarm archiving (Historian integration)

**Alarm types**:
- Process Alarm
- System Alarm
- Operator Message
- Application Message

#### 3.1.4 Historical Data Management

**Proficy Historian key capabilities**:
- High-performance time-series data acquisition
- Efficient compressed storage
- Fast retrieval and query
- Web-based viewing
- Database synchronization with iFIX (one-time configuration, automatic sync)
- Cloud-native / on-premise deployment options

**Free archiving**: iFIX license includes free Historian Essentials archiving of 1,000 I/O points

#### 3.1.5 Reports and Analysis

- Preconfigured report templates
- Custom report design
- Trend analysis
- Statistical Process Control (SPC) charts
- Production efficiency analysis (OEE)
- CSense embedded analytics engine

#### 3.1.6 User Management

- Role definition (Operator, Engineer, Administrator, Manager)
- Permission grading (screen access, operation permission, configuration permission)
- LDAP/Active Directory integration
- Two-factor authentication (to be confirmed)
- Operation audit log

#### 3.1.7 Web and Mobile

**Proficy Webspace**:
- HTML5 zero-deployment client
- Supports Windows/Mac/Linux/iOS/Android
- Full-feature SCADA access (same as thick client)
- Responsive design
- Secure remote access

**Proficy Operations Hub**:
- Low-code/no-code Web application development
- Modern dashboard design
- Data integration with iFIX/CIMPLICITY
- Mobile support

### 3.2 Key Workflows / Usage Scenarios

#### Scenario 1: Factory SCADA Deployment
1. Install KEPServerEX/IGS and configure PLC connections
2. Install iFIX development environment (WorkSpace)
3. Create tag database (Tag Database)
4. Design HMI screens (using Dynamo and High Performance HMI principles)
5. Configure alarms and events
6. Configure Historian data archiving
7. Deploy to SCADA server
8. Configure Webspace remote access
9. Debug and go into production

#### Scenario 2: Multi-site Centralized Monitoring
1. Deploy CIMPLICITY Server at each site
2. Deploy CIMPLICITY Client in the central control room
3. Configure cross-site data synchronization
4. Unified alarm management
5. Centralized reports and historical data

#### Scenario 3: System Upgrade
1. Create project backup
2. Use Active Update (CIMPLICITY) or standard upgrade procedure (iFIX)
3. Verify compatibility
4. Switch over gradually

### 3.3 Extension Mechanisms

**Configuration tools**:
- Configuration Hub (Web centralized configuration)
- Project templates and standardization
- Batch configuration tools
- Backup/restore tools

**Script extension**:
- VBA scripts (main extension method)
- Python scripts (via third-party integration, to be confirmed)
- REST API calls

**Integration tools**:
- Integration Toolkit (ERP/MES integration)
- OPC toolkit (custom I/O driver development)
- SQL data access
- Web API

---

## 4. Current Status and Ecosystem

### 4.1 Current Version and Activity

- **Latest version**: iFIX 2023 / CIMPLICITY 2023
- **Update frequency**: about one major version per year
- **Main updates in 2023 version**:
  - Integrated installer (15-minute install, previously 1-3 hours)
  - MQTT client support
  - Configuration Hub Web configuration
  - Operations Hub enhanced integration
  - Enhanced redundancy (database compression, UDP/TCP selection)
  - Safe Mode
  - Backup restore tools
  - Alarm queue expanded from 200 to 10,000
- **2025**: iFIX and CIMPLICITY continuously updated, deep integration with Operations Hub, embedded CSense analytics

### 4.2 User Base

- **Global customers**: 20,000+ organizations (GE Vernova official data)
- **Industry coverage**: pharma, water treatment, power, oil and gas, food and beverage, automotive, infrastructure
- **Geographic distribution**: North America (core market), Europe, Asia-Pacific, Middle East
- **Installation scale**: from single-site to multi-site large deployments with thousands of tags

### 4.3 Ecosystem

**OEM partners**:
- KEPServerEX supports 200+ device drivers
- Compatible with PLC brands such as Rockwell, Siemens, Schneider, Emerson
- Third-party software integration via OPC

**System integrators**:
- Globally certified system integrator network
- Regional distributors (e.g. Allied Solutions Global in Southeast Asia)
- Professional service teams

**Training and support**:
- Official training courses
- Online documentation and help system
- Professional service teams
- Certified partner training

### 4.4 Latest Development Trends

#### 4.4.1 GE → Emerson → GE Vernova → Velotic Ownership Changes

This is the most important event in the history of the Proficy HMI/SCADA product:

| Time | Event | Impact |
|------|------|------|
| 1981 | Intellution founded | FIX product born |
| 1995 | Emerson acquires Intellution ($100M) | Product enters Emerson automation portfolio |
| 2001 | GE obtains the business from Emerson | Becomes part of GE Fanuc |
| 2008 | iFIX 5.0 released | Major architecture update |
| 2010s | GE Digital period | Industrial Internet strategy |
| 2024 | GE splits, GE Vernova formed | Software business merged into GE Vernova |
| 2024-2026 | GE Vernova Proficy | Brand transition period |
| **2026.03** | **TPG acquisition, Velotic formed** | **Biggest change — independence from GE** |

**Key events in March 2026**:
- Private equity firm TPG acquires the Proficy software business from GE Vernova
- Simultaneously acquires PTC's Kepware and ThingWorx businesses
- Merged to form a new company **Velotic** (independent industrial software company)
- Proficy product branding unchanged (still Proficy iFIX / Proficy CIMPLICITY)
- Product development and customer support continue

**Impact on users**:
- Existing licenses and skills remain valid
- Product development roadmap to be confirmed (strategy after Velotic's independent operation)
- Tighter integration with KEPServerEX (both under Velotic)

#### 4.4.2 Webization and Cloudification

- Proficy Operations Hub as modern Web frontend
- Configuration Hub enables browser-side configuration
- Cloud-native Historian (Cloud-native OT Historian)
- Integration with Azure cloud (to be confirmed)
- Supports containerized deployment (to be confirmed)

#### 4.4.3 IIoT and Edge Computing

- MQTT client support (2023 version)
- Edge device connectivity
- Integration potential with ThingWorx (both under Velotic)
- Embedded analytics (CSense)

#### 4.4.4 Security Compliance

- Continuously enhancing OT security features
- Supports FDA 21 CFR Part 11 (pharma compliance)
- Supports CFR21 compliance (2024 version enhanced)
- IEC 62443 cybersecurity standard support (specific certification level to be confirmed)

---

## 5. Market Positioning

### 5.1 Main Application Industries

| Industry | Market Position | Competing Products |
|------|---------|---------|
| Pharma | **Strong** (FDA compliance, batch control) | WinCC, FactoryTalk |
| Water treatment / wastewater treatment | **Strong** (SCADA distributed architecture) | WinCC, ClearSCADA |
| Power / energy | Relatively strong | WinCC OA, ClearSCADA |
| Oil and natural gas | Medium | WinCC OA, Citect |
| Food and beverage | Medium | FactoryTalk, WinCC |
| Automotive manufacturing | Medium | FactoryTalk, WinCC |
| Infrastructure | Relatively strong | WinCC OA, ClearSCADA |

### 5.2 Competitive Landscape Comparison

#### 5.2.1 vs Wonderware InTouch (Aveva)

| Dimension | Proficy iFIX | Wonderware InTouch |
|------|-------------|-------------------|
| Developer | GE → Velotic | Aveva (Schneider) |
| Architecture | Client/Server | Client/Server |
| Visualization | High Performance HMI (ISA 101) | Galaxy Repository |
| Scripting | VBA | .NET / QuickScript |
| Historical data | Proficy Historian | Wonderware Historian |
| Mobile | Webspace HTML5 | InTouch Access Anywhere |
| Pharma compliance | Strong | Strong |
| Market position | North America lead | Global distribution |

#### 5.2.2 vs Siemens WinCC

| Dimension | Proficy iFIX | Siemens WinCC |
|------|-------------|---------------|
| Developer | GE → Velotic | Siemens |
| Architecture | Client/Server | Client/Server |
| Integration | Independent SCADA | Deep integration with TIA Portal |
| Visualization | High Performance HMI | WinCC Unified |
| Scripting | VBA | VBS / C# |
| Mobile | Webspace HTML5 | WinCC Unified Web |
| Hardware binding | None | Optimized for Siemens PLC |
| Market position | North America | Europe/Global |

#### 5.2.3 vs Rockwell FactoryTalk

| Dimension | Proficy iFIX | FactoryTalk |
|------|-------------|-------------|
| Developer | GE → Velotic | Rockwell Automation |
| Architecture | Client/Server | Site Edition / SE |
| Integration | General | Deep integration with Logix |
| Visualization | High Performance HMI | FactoryTalk View |
| Scripting | VBA | VBA |
| Historical data | Proficy Historian | FactoryTalk Historian |
| Hardware binding | None | Optimized for Allen-Bradley |
| Market position | North America | North America |

#### 5.2.4 vs Emerson Movicon

| Dimension | Proficy iFIX | Emerson Movicon.NExT |
|------|-------------|---------------------|
| Developer | GE → Velotic | Emerson |
| Architecture | Client/Server | Modular / extensible |
| Core technology | .NET, COM, OPC | .NET 8, Python, OPC UA |
| Cross-platform | Windows | Windows + Linux |
| Scripting | VBA | Python |
| Web support | Webspace | WebHMI |
| Ownership | Velotic (independent) | Emerson (internal) |

**Interesting relationship**: Emerson is both the former holder of Proficy iFIX (1995-2001) and owns the competing product Movicon. After Emerson swapped the Intellution business to GE in 2001, it later acquired the Movicon product line through the acquisition of the Italian company Progea.

### 5.3 Market Position Summary

- **Global SCADA market**: Proficy HMI/SCADA belongs to the first tier, alongside Wonderware, WinCC, FactoryTalk
- **North America market**: significant advantage in pharma and water treatment
- **Europe market**: share lower than Siemens WinCC and Aveva products
- **Asia-Pacific market**: covered via distributors, deployments in specific industries
- **Impact after Velotic independence in 2026**: to be observed — independence may bring more flexible product strategy, or may face resource reduction

---

## 6. Product Features

### 6.1 High Performance HMI

The most iconic feature of iFIX is High Performance HMI:

- **Based on ISA 101 standard**: the industry's most complete implementation of HMI design standards
- **Abnormal situation display**: normal state not displayed (grayscale/low saturation), highlighted when abnormal
- **Reduce cognitive load**: operators can quickly identify abnormalities, reducing information overload
- **Preset Dynamo objects**: 500+ ISA standard symbols, drag-and-drop ready
- **Model-based navigation**: hierarchical navigation based on Plant Model (overview → area → detail)

### 6.2 Open Architecture

Since its birth, iFIX has emphasized openness:

- **Based on standard technologies**: OPC, ActiveX, COM, VBA, ODBC
- **Integration with Office**: can be embedded directly into Word/Excel documents
- **Third-party controls**: supports ActiveX control embedding
- **Custom drivers**: OPC Toolkit can develop proprietary I/O drivers
- **Big data integration**: REST API, SQL database access

### 6.3 Distributed Networking Capability

- **On-demand data access**: transmits only requested data, reducing network traffic
- **Decentralized processing**: SCADA nodes run independently, not relying on a central server
- **Alarm distribution**: alarm events can be routed across nodes
- **Network isolation**: real-time data network separated from synchronization network

### 6.4 Industrial-grade Reliability

- **Failover**: automatic switching of primary/standby servers
- **Database synchronization compression**: fast synchronization of large tag libraries
- **Hot standby**: standby machine real-time synchronization, seamless switching
- **Safe Mode**: restricts screens to load only from trusted locations

### 6.5 Vendor Independence

- Supports 200+ PLC and driver protocols
- Not bound to any hardware vendor
- Suitable for mixed-vendor environments
- Meets the need to replace equipment during long-term plant operation

### 6.6 Long-term Product Continuity

- First released in 1983, over 40 years to date
- Backward compatibility (new versions can open old projects)
- Large installed base
- Rich accumulation of industry knowledge and experience

---

## 7. Reference Value to OpenDIADS

### 7.1 HMI/SCADA Runtime Architecture Reference

The runtime architecture of Proficy HMI/SCADA provides important reference for OpenDIADS Studio IDE:

| Architecture Feature | Proficy Implementation | Reference for OpenDIADS |
|---------|-------------|------------------|
| Client/Server architecture | SCADA node + client | Reference for OpenDIADS Runtime distributed architecture |
| SAC scan engine | Database chain execution mechanism | Real-time data scan engine design |
| On-demand data access | Transmits only requested data | Network bandwidth optimization strategy |
| Alarm management | Areas/routing/escalation | Industrial alarm system design |
| Visualization engine | Vector-based graphics engine | Studio IDE screen engine design |

### 7.2 IDE Design Reference

The design philosophy of iFIX WorkSpace has reference value for OpenDIADS Studio IDE:

**Advantages**:
- Configuration and runtime in the same environment (WorkSpace is both IDE and runtime)
- Drag-and-drop development, lowering the programming threshold
- Rich preset objects (Dynamo)
- Script extension (VBA) provides flexibility

**Designs OpenDIADS can learn from**:
- Adopt a "configuration-first + script extension" development mode
- Built-in rich industrial symbol library
- Unified project browser (tree structure)
- Online debugging and variable monitoring

**Flaws to avoid**:
- Limitations of VBA scripts (performance, security)
- Fragmented configuration tools (multiple independent tools vs unified IDE)
- Complex version compatibility management

### 7.3 Communication Protocol Abstraction Layer

Proficy uses KEPServerEX/IGS as a unified communication layer, a design philosophy worth referencing for OpenDIADS:

- **Unified OPC layer**: unifies all device protocols into OPC UA/DA interfaces
- **Driver plug-in**: new device drivers added as plug-ins
- **Protocol conversion**: protocol conversion done at the server layer, upper-layer applications need not care about device details

**Reference for OpenDIADS HAL**:
- OpenDIADS's HAL abstraction layer can adopt a similar design — unified communication interface, driver plug-in
- The transport abstraction layer with amw (OpenDIADS Middleware) can be analogized to the role of KEPServerEX
- Supports unified access for multiple protocols (OPC UA, Modbus, MQTT)

### 7.4 Visualization and HMI Design

The High Performance HMI philosophy of iFIX has a direct impact on the visualization design of OpenDIADS Studio:

**Design principles**:
- Abnormal Situation Display
- Reduce visual noise
- Color semantics (grayscale normal, colored abnormal)
- Hierarchical navigation structure

**Reference for OpenDIADS Studio**:
- Should Studio IDE have a built-in HMI designer?
- Should it adopt High Performance HMI design principles?
- How should the visualization template library be designed?

### 7.5 Alarm and Event System

The alarm system of iFIX is a benchmark for industrial SCADA alarm design:

- ISA 18.2 standard compliance
- Alarm areas and routing
- Priority and escalation mechanisms
- Operator confirmation flow
- Auditing and recording

**Reference for OpenDIADS**:
- Does OpenDIADS Runtime need a built-in alarm system?
- How should the alarm model integrate with HAL's Signal/StreamChannel primitives?
- Alarm storage and query strategy

### 7.6 Lessons from Ownership Changes

Proficy HMI/SCADA has undergone multiple ownership changes (Intellution → Emerson → GE → GE Vernova → Velotic), which has reference value for OpenDIADS's long-term strategy:

**Lessons**:
1. **Frequent brand changes**: FIX → FIX32 → iFIX → Proficy HMI/SCADA → GE Vernova Proficy → Velotic Proficy
2. **User concerns**: each ownership change brings user concerns about long-term product support
3. **Technical debt**: VBA and COM technology stacks are showing age, but backward compatibility requirements limit modernization
4. **Independence vs dependence**: Velotic may be more flexible after independence, but loses GE brand endorsement

**Reference for OpenDIADS**:
- Maintain brand consistency
- Core technology stack selection must consider long-term evolution
- Business model design for independent operation
- Balance between technical modernization and backward compatibility

### 7.7 Complementary Reference with CODESYS

CODESYS and Proficy HMI/SCADA represent different layers in the industrial control domain:

| Dimension | CODESYS | Proficy iFIX |
|------|---------|-------------|
| Layer | Controller layer (PLC) | Monitoring layer (SCADA/HMI) |
| Core capability | Logic control, motion control | Data acquisition, visualization, alarms |
| Users | PLC programmers | Operators, engineers |
| Development mode | Programming language (IEC 61131-3) | Configuration + scripts (VBA) |
| Relationship with OpenDIADS | Reference Runtime design | Reference Studio IDE design |

OpenDIADS draws design inspiration from both — CODESYS provides low-level runtime reference, Proficy provides upper-layer IDE and visualization reference.

### 7.8 Specific Suggestions for OpenDIADS Studio IDE

Based on the analysis of Proficy HMI/SCADA and CODESYS, suggestions for OpenDIADS Studio IDE:

1. **Unified IDE design**: emulate iFIX WorkSpace's "configuration is runtime" philosophy, but adopt a modern technology stack
2. **Plug-in architecture**: reference CODESYS's plug-in system and iFIX's ActiveX integration
3. **Script engine**: choose a modern scripting language (e.g. Python/Lua) to replace VBA
4. **Built-in visualization**: built-in HMI designer, supporting High Performance HMI principles
5. **Communication abstraction layer**: unified OPC UA connection, supporting multiple industrial protocols
6. **Web support**: native Web deployment support, learning from Operations Hub and WebVisu
7. **Open standards**: based on open standards such as OPC UA, MQTT, REST API

---

*Document generation date: 2026-07-13*
*Information sources: GE Vernova product pages, iFIX technical documentation, industry analysis reports, third-party comparison articles*
*Information marked "to be confirmed" requires further verification*

**Note**: This document mainly covers the GE Vernova Proficy HMI/SCADA product line (iFIX + CIMPLICITY). The "Qtouch" name may refer to one of the following products:
1. GE Proficy HMI/SCADA family (main coverage of this document)
2. Wuhan Shuntong Intelligent's QTouch cross-platform configuration SCADA software (based on the Qt technology stack, targeting the domestic-substitution market)
3. May be confused with Emerson's Movicon product line

If a detailed analysis of Wuhan Shuntong QTouch or Emerson Movicon is needed, please instruct separately.

### 7.9 Supplementary Reference: Wuhan Shuntong QTouch Cross-platform Configuration Software

As a supplementary reference, the QTouch configuration software of Wuhan Shuntong Intelligent Technology Co., Ltd. is worth noting for its relevance to OpenDIADS:

**Product positioning**:
- Industrial SCADA software targeting cross-platform, autonomous-controllable, cloud-network-edge, artificial intelligence
- Supports domestic chips (Loongson/Phytium/Zhaoxin/Kunpeng/Shenwei) and domestic operating systems
- Adopts Qt cross-platform technology stack, achieving one-code multi-platform adaptation

**Technical features**:
- IEC 61131-3 standard-based SoftPLC (ladder diagram programming)
- C language edit-compile system (embedded logic processing)
- Four-dimensional integrated architecture: cloud, network, endpoint, edge
- Rich protocol library and edge computing capability
- Supports embedded device deployment
- Supports JS script development environment

**Reference value for OpenDIADS**:
- Domestic-substitution strategy: QTouch's domestic chip adaptation route can be referenced
- Cross-platform technology selection: feasibility verification of Qt as cross-platform UI framework
- Cloud-edge integrated design: architecture design approach of cloud-network-edge-endpoint
- Application experience in military, State Grid, research institutes and other industries
- The pattern of mixing IEC 61131-3 with C language programming

---

## Appendix

### A. Version History Summary

| Version | Time | Main Changes |
|------|------|---------|
| FIX (The FIX) | 1983-84 | First PC-based HMI/SCADA, MS-DOS
| FIX DMACS | 1989 | Renamed Distributed Manufacturing ACS
| FIX Hawaii | 1995 | Brand new GUI, Windows native
| FIX32 | 1996+ | 32-bit Windows version
| iFIX | 2000+ | Renamed iFIX, .NET integration
| iFIX 5.0 | 2008 | Ribbon Bar UI, Historian integration
| iFIX 2023 | 2023 | MQTT, Configuration Hub, integrated installer
| CIMPLICITY 2023 | 2023 | Active Update, performance enhancement
| Velotic era | 2026.03 | TPG acquisition, independent operation

### B. Terminology

| Term | English | Notes |
|------|------|------|
| SCADA | Supervisory Control and Data Acquisition | Supervisory control and data acquisition system
| HMI | Human-Machine Interface | Human-machine interface
| SAC | Scan, Alarm, and Control | iFIX core scan program
| IGS | Industrial Gateway Server | Industrial gateway server
| OPC UA | Open Platform Communications Unified Architecture | Industrial communication standard
| Dynamo | — | iFIX preset graphic object
| Historian | — | Time-series data history recording system
| Failover | — | Failover/redundancy switching
| ISA 101 | — | HMI design standard
| ISA 18.2 | — | Alarm management standard
| Webspace | — | HTML5 remote client
| Operations Hub | — | Web low-code application platform
| VBA | Visual Basic for Applications | Scripting language
| Velotic | — | Independent industrial software company formed in 2026

### C. Reference Links

- GE Vernova Proficy: https://www.gevernova.com/software/products/proficy
- iFIX documentation: https://www.gevernova.com/software/documentation/ifix
- Velotic introduction: https://www.velotic.com (to be confirmed)
- Emerson Movicon: https://www.emerson.com/movicon
- Wuhan Shuntong QTouch: http://qtouchtech.com

### D. Document Version Information

- Document version: 1.0
- Generation date: 2026-07-13
- Author: researcher-ide (OpenDIADS Team)
- Review status: Draft