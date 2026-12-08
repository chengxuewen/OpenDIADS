# Beckhoff (TwinCAT)

## 1. Product Image

### 1.1 Basic Information

- **Full name**: Beckhoff Automation GmbH & Co. KG / TwinCAT (The Windows Control and Automation Technology)
- **Headquarters**: Verl, Germany
- **Founded**: 1980
- **Founder**: Hans Beckhoff
- **Ownership**: Private family business (fully held by the Beckhoff family)
- **2024 fiscal year revenue**: €1.17 billion (approx. $1.27 billion), down 33% year over year (2023: €1.75 billion, affected by the global manufacturing cyclical adjustment)
- **Employees**: approx. 5,500 (global)
- **TwinCAT first release**: 1996 (TwinCAT 1.0), TwinCAT 3 released 2011

### 1.2 Product Positioning and Core Value Proposition

Beckhoff is the inventor and core driver of **PC-based Control**. Its core value proposition is:

- **Replace dedicated PLC hardware with standard industrial PC**: TwinCAT software turns any industrial PC (IPC) into a real-time PLC + NC (Numerical Control) + CNC (Computerized Numerical Control) controller
- **"PC Controls" concept**: leverages the fast iteration advantage of PC hardware (CPU upgrades every 18-24 months), avoiding the upgrade bottleneck of traditional PLC hardware
- **Open platform strategy**: supports Windows, TwinCAT/BSD (FreeBSD derivative), and Beckhoff RT Linux, three operating systems, not bound to dedicated hardware ASIC (Application-Specific Integrated Circuit)
- **EtherCAT real-time Ethernet**: EtherCAT, invented by Beckhoff in 2003, has become IEC 61158 international standard, leading similar technologies with extremely low jitter and high performance

### 1.3 Target User Groups

| User Group | Typical Requirement | Beckhoff Advantage |
|---------|---------|-------------|
| High-speed machinery OEM | High-speed packaging, printing, sorting | EtherCAT 50μs cycle + TwinCAT MC multi-axis interpolation |
| Semiconductor equipment maker | Nanometer-level precision motion control | PC-based Control high computing power + NC/CNC integration |
| Automotive line integrator | Multi-robot coordination + vision inspection | TwinCAT Vision + Robotics + CNC on the same platform |
| Building automation system integration | BACnet/lighting control | TwinCAT BACnet/Building Automation function module |
| Wind power/energy monitoring | Condition monitoring + data analysis | TwinCAT Analytics + Condition Monitoring |
| Research and education institutions | Rapid prototyping | TwinCAT 3 Engineering free + MATLAB/Simulink integration |

### 1.4 Commercial License Model

Beckhoff adopts a **Platform Level** license model, tiered by hardware performance (CPU core count):

| Platform Level | Applicable Hardware | Typical Scenario |
|---------|---------|-------------|
| Level 10-20 (Economy) | Arm® embedded controller, CX series low end | Small standalone PLC |
| Level 30-40 (Performance) | x86 IPC, CX series mid range | Mainstream PLC + NC |
| Level 50-70 (High Performance) | Multi-core x86 IPC | CNC, Vision, Analytics |
| Level 80-84 (Very High) | High-performance multi-core IPC | Multi-runtime parallelism |
| Level 90-94 (Other) | 1-64 core specific configuration | Large-scale system |

License key features:
- **TwinCAT 3 Engineering (development environment)**: basic functions free (XAE, eXtended Automation Engineering), unlimited project count
- **TwinCAT Runtime**: 7-day renewable trial license provided; formal operation purchased by platform level
- **More than 100 Function (function modules)**: TFxxxx series, each function licensed separately by platform level
- **Global free technical support**: all customers receive Beckhoff original factory technical support
- **License form**: hardware dongle (USB Dongle) or TwinCAT software license (bound to hardware ID)

> Note: specific prices are not public; inquire with Beckhoff regional sales. Large-system total license cost may range from several thousand to several tens of thousands of euros.

---

## 2. Technical Characteristics

### 2.1 Core Architecture

TwinCAT 3 adopts a **two-layer architecture (XAE + XAR)**:

```
┌───────────────────────────────────────────┐
│  TwinCAT XAE (Engineering)                 │
│  ┌─────────────────────────────────────┐   │
│  │ Microsoft Visual Studio Shell       │   │
│  │  + TwinCAT XAE Extensions            │   │
│  ├─────────────────────────────────────┤   │
│  │ PLC Editor (IEC 61131-3)            │   │
│  │ C++ Module Editor                    │   │
│  │ NC/CNC Configuration                │   │
│  │ TwinCAT HMI Designer                 │   │
│  │ System Manager (I/O Config)          │   │
│  │ Safety Editor                        │   │
│  └─────────────────────────────────────┘   │
├───────────────────────────────────────────┤
│  ADS Protocol (communication)             │
├───────────────────────────────────────────┤
│  TwinCAT XAR (Runtime)                     │
│  ┌─────────────────────────────────────┐   │
│  │ Real-time Scheduler (3.x kernel)    │   │
│  ├─────────────────────────────────────┤   │
│  │ PLC Runtime      │ NC Runtime      │   │
│  │ CNC Runtime      │ Safety Runtime  │   │
│  │ Vision Runtime   │ Analytics RT    │   │
│  ├─────────────────────────────────────┤   │
│  │ TcCOM Module Interface              │   │
│  │ ADS Message Router                  │   │
│  │ EtherCAT Master                     │   │
│  └─────────────────────────────────────┘   │
├───────────────────────────────────────────┤
│  Operating System                          │
│  Windows / TwinCAT/BSD / Beckhoff RT Linux │
└───────────────────────────────────────────┘
```

#### TwinCAT XAE (eXtended Automation Engineering)

TwinCAT 3's engineering environment **is built on Microsoft Visual Studio**, integrating the IDE, configuration tools, debugger and version control into a single Shell. XAE contains:

- **PLC programming editor**: supports all IEC 61131-3 languages (ST, LD, FBD, SFC, CFC, IL), with syntax highlighting, breakpoint debugging, online monitoring
- **NC configuration tool**: axis parameter configuration, kinematics model building, cam curve editor
- **CNC programming environment**: G-code (DIN 66025) editing and path simulation
- **System Manager**: I/O mapping, EtherCAT bus configuration, Task scheduling configuration
- **TwinCAT HMI Designer**: HTML5-based HMI visual design
- **TwinSAFE Configurator**: safety function block parameterization and verification
- **Scope View**: real-time signal oscilloscope (logic analyzer function)

#### TwinCAT XAR (eXtended Automation Runtime)

XAR is the runtime environment that executes control code on the target IPC. Its key features:

- **Real-time kernel**: on Windows runs real-time priority scheduling via hypervisor technology; on TwinCAT/BSD runs as a native kernel
- **OS-independent real-time scheduling**: double Tick mechanism on Windows (double-tick method), one Tick enters real-time mode, one Tick exits
- **Multi-core support**: configurable dedicated core (isolated core) for TwinCAT exclusive use, or shared core (shared core) shared with the OS
- **TcCOM module architecture**: all runtime modules register into a Task through the standardized TcCOM interface

### 2.2 Key Technical Capabilities

#### 2.2.1 EtherCAT (Ethernet for Control Automation Technology)

| Feature | Description |
|------|------|
| Invention time | 2003, Beckhoff |
| Standardization | IEC 61158 / IEC 61784 |
| Protocol type | Real-time Ethernet (modified slave MAC-layer processing) |
| Topology | Line, star, ring (hot connect, diagnostics capability) |
| Typical cycle | 250μs - 1ms, theoretically as low as 50μs |
| Jitter | < 1μs (typical) |
| Organization | EtherCAT Technology Group (ETG), 7,000+ member companies |
| Data frame | "Processing on the Fly" technology: when a data frame passes each slave, the slave directly reads/writes data while data is running |
| Safety protocol | FSoE (FailSafe over EtherCAT), safety integrity level SIL 3 / PLe |
| Supported drives | Almost all mainstream servo/stepper drive brands |

EtherCAT's core technical advantage lies in the **"On-the-fly processing"** technology: the frame is issued from the master, and as it passes each slave, the slave reads or writes the corresponding data bits in the frame within a few nanoseconds, then forwards the frame on to the next slave. This eliminates the latency of traditional Ethernet frames at each node: receive, unpack, process, pack, forward.

**EtherCAT data frame structure details**:

```
Frame: [EtherType 0x88A0 | SyncManager | Data Area | CoE/SoE | CRC]
        14B          2-6B         Variable   Variable   4B
```

- **EtherType 0x88A0**: EtherCAT-dedicated EtherType, distinguished from standard IPv4 (0x0800) or ARP (0x0806)
- **SyncManager**: contains SM0-SM2 configuration; SM0 contains the status word (SII data start position, master-slave state)
- **Data Area**: the IO data area of each slave; the master directly reads/writes according to slave address and offset
- **CoE (CANopen over EtherCAT)**: implements CANopen object dictionary access via EtherCAT, used for configuration and diagnostics
- **SoE (Servo over EtherCAT)**: communication protocol designed specifically for servo drives

**On-the-fly processing principle** (key algorithm):

1. The master issues the EtherCAT frame and simultaneously starts the frame counter
2. When the frame enters the first slave, the slave reads the corresponding bit field in the frame (completes in a few nanoseconds)
3. The slave writes local data into the corresponding position in the frame (replace or append)
4. The slave forwards the frame to the next slave (no delay, no buffering)
5. After the frame reaches the last slave it returns along the original path; the master receives the complete frame
6. The whole process completes one master cycle; time depends on the maximum number of slaves × processing time

> The above frame structure and processing flow description are based on the EtherCAT Technology Group official specification (ethercat.org) and the Beckhoff InfoSys TE1000 document.

#### 2.2.2 ADS (Automation Device Specification) Communication Protocol

ADS is the **unified communication protocol** of the TwinCAT system, similar to the OpenDIADS HAL communication primitive. ADS architectural features are:

**Message Router**: each TwinCAT device runs an ADS Message Router, which is responsible for managing the routing and distribution of all messages. An ADS device is identified within the message router by a unique **AMS Port (AMS port number)**:

| ADS Port | Device |
|---------|------|
| 100 | TwinCAT Router |
| 350 | PLC Runtime |
| 400 | PLC Runtime (legacy) |
| 500 | NC (Numerical Control) |
| 501 | NC SEC (Safety Extension) |
| 520 | NC Instance |
| 600 | CNC |
| 800 | User-defined |
| 11000 | NC Control System |

### 2.2.3.1 In-depth Analysis of Real-time Scheduling

Besides the RMS strategy, TwinCAT 3's real-time scheduling has the following design details worth OpenDIADS reference:

| Scheduling Feature | Description | OpenDIADS Reference Point |
|---------|------|---------------|
| Cycle jitter control | TwinCAT 3 controls cycle jitter at microsecond level via core isolation and the double Tick mechanism | OpenDIADS RT thread cycle jitter control |
| Task dependency management | TwinCAT 3 supports dependency relations between Tasks (e.g., B can execute only after A completes) | OpenDIADS four-system mixed-scheduling dependency management |
| Runtime priority | TwinCAT 3 supports runtime priority (RT > non-RT), dynamically adjustable at runtime | OpenDIADS runtime priority management |
| Safety runtime isolation | TwinSAFE as an independent runtime executes in safety Tasks, isolated from normal Tasks | OpenDIADS Safety module isolation design |

> TwinCAT 3's scheduling design shows how to achieve deterministic execution of multiple real-time runtimes on shared hardware. This is an important reference for the OpenDIADS runtime architecture design.
| 11500 | NC Interpreter |

Core concepts of ADS communication:
- **Index Group (16-bit) + Index Offset (32-bit)**: ADS addresses any data object via the (IndexGroup, IndexOffset) binary pair
- **Service types**: Read, Write, ReadWrite, Notification (subscribe/push)
- **Transport layer**: can be carried over TCP/IP, UDP, USB, or process data mapping
- **Security**: since TwinCAT 3.1 Build 4026, Secure ADS (encrypted signing) and ADS-over-MQTT are supported

#### 2.2.3 Real-time Scheduling Model

TwinCAT real-time scheduling adopts the **Rate-Monotonic Scheduling (RMS)** strategy:

1. **Task**: the basic unit of scheduling; each Task has a fixed cycle (Cycle Time) and priority
2. **Automated priority management**: by default the system automatically assigns priorities on the principle that shorter cycle = higher priority, but it can be adjusted manually
3. **Double Tick mechanism** (Windows platform):
   - Tick 1: switch to real-time mode, execute scheduling
   - Tick 2: at the 90% point of the cycle, switch back to non-real-time mode
   - Isolated Core can skip the switching, obtaining better real-time quality and lower jitter
4. **Difference between PLC Runtime and TcCOM modules**:
   - **Standard TcCOM module**: unified input update -> module execution (sorted) -> output update
   - **PLC Runtime module**: for TwinCAT 2 compatibility, executes input and output updates independently. When multiple PLC Runtime modules communicate, the later-executing module directly uses the current value of the previous module, without cycle offset

#### 2.2.4 Multi-runtime Integration

TwinCAT 3 supports **running multiple runtime systems simultaneously on the same IPC**, and they can be scheduled in the same Task:

| Runtime Type | Function | License Identifier |
|-----------|------|-------------|
| TwinCAT PLC | IEC 61131-3 logic control | TC1200 / TC1300 |
| TwinCAT NC PTP | Point-to-Point axis control (single-axis positioning) | TF5000 |
| TwinCAT NC I | Interpolation path control (3D + auxiliary axes) | TF5100 |
| TwinCAT CNC | G-code CNC system (multi-channel) | TF5200 |
| TwinCAT Robotics | Robotics kinematics transformation | TF5420 / TF5430 |
| TwinSAFE | SIL 3 / PLe safety logic | TF1900 |
| TwinCAT Vision | Real-time vision processing | TF7100 - TF7810 |
| TwinCAT Analytics | Process data analysis/machine learning | TF3500 - TF3830 |
| TwinCAT IoT | MQTT/OPC UA/HTTPS cloud connection | TF6100 - TF6771 |

### 2.3 Supported Hardware Platforms

| Product Series | Hardware Type | CPU Architecture | Operating System |
|---------|---------|---------|---------|
| CX series (CX7000-CX5600) | Embedded PC | Arm / x86 | Windows 10 IoT / TwinCAT/BSD / RT Linux |
| C series (C6015-C7000) | Industrial PC | x86 / x64 | Windows 10/11 / TwinCAT/BSD / RT Linux |
| CP series | Control Panel | - | As HMI or front end |
| CB series | Motherboard | x86 / x64 | Embedded in OEM devices |
| MX-System | Cabinet-free plug-in system | - | Industrialized solution integrating EtherCAT + IPC |

> Note: all the above latency/jitter data depend on the following conditions: Beckhoff EL90xx EtherCAT Master board, Windows 10 Pro real-time kernel active, core isolation mode, single EtherCAT master, and number of slaves 1-64. When the number of slaves > 100 or EtherCAT backbone bandwidth utilization > 70%, cycle and jitter increase significantly. See the Beckhoff InfoSys TE1000 TwinCAT 3 Basics document.

#### Beckhoff Product Series Development History

| Time | Milestone | Description |
|------|--------|------|
| 1980 | Company founded | Hans Beckhoff founded Beckhoff Automation in Verl, Germany |
| 1986 | PC-based Control proposed | First proposed the idea of using PCs instead of dedicated PLC hardware |
| 1992 | Bus Terminal invented | Developed the world's first bus terminal block (EL series) |
| 2003 | EtherCAT invented | Real-time Ethernet protocol based on IEEE 802.3 |
| 2007 | EtherCAT standardized | IEC 61158 standard, EtherCAT Technology Group (ETG) founded |
| 2011 | TwinCAT 3 released | New-generation engineering platform based on Visual Studio |
| 2017 | TwinSAFE integrated into TwinCAT 3 | Safety functions as a function module of TwinCAT |
| 2020 | TwinCAT/BSD released | FreeBSD-based dedicated real-time operating system |
| 2023 | MX-System released | Cabinet-free plug-in industrial control solution |
| 2024 | TwinCAT PLC++ | New-generation PLC runtime, architectural refactoring |

> Beckhoff's product strategy has always been **"software-defined automation"** -- hardware only provides computing power and interfaces, all functions are defined by software (TwinCAT). This forms a sharp contrast with Siemens' "hardware + software" binding strategy.
### 2.4 Programming Languages

| Language | Type | Description |
|------|------|------|
| IEC 61131-3 ST (Structured Text) | Text | Mainstream programming language |
| IEC 61131-3 LD (Ladder Diagram) | Graphical | Ladder diagram, commonly used by electrical engineers |
| IEC 61131-3 FBD (Function Block Diagram) | Graphical | Function block diagram |
| IEC 61131-3 SFC (Sequential Function Chart) | Graphical | Sequential function chart |
| IEC 61131-3 CFC (Continuous Function Chart) | Graphical | Continuous function chart |
| IEC 61131-3 IL (Instruction List) | Text | Instruction list (progressively deprecated) |
| C++ | Text | TwinCAT 3 C++ Modules |
| MATLAB / Simulink | Graphical | Integrated via TE1400 |
| TwinCAT HMI (JavaScript/HTML5) | Web | HMI front-end development |

#### TwinCAT 3 C++ Modules System Details

TwinCAT 3 C++ Modules is one of the core capabilities that distinguishes TwinCAT 3 from traditional PLC programming:

- **C++ as a first-class programming language**: TwinCAT 3 supports writing runtime modules in C++, scheduled in the same Task as IEC 61131-3 code
- **Native project system**: C++ modules use Visual Studio's .vcxproj project files, supporting CMake
- **Data exchange with PLC**: data exchange between C++ modules and the PLC via ADS or direct symbol mapping
- **Compilation options**: supports x86/x64 architecture, Release/Debug build configurations
- **Performance advantage**: C++ modules execute in real-time Tasks, achieving near bare-metal C++ performance

**C++ Module lifecycle**:

1. Create a C++ project (.vcxproj) in Visual Studio, include the TwinCAT header files
2. Implement the entry function (e.g. `tmcTcMain`), register the module to the TwinCAT Task
3. Compile to generate the DLL file
4. Add the module to the Task via System Manager in the TwinCAT project
5. At download, the DLL is deployed together with the TwinCAT project to the target IPC

> C++ Module development requires TwinCAT 3.1 Build 4026+ and Visual Studio 2019+. See the Beckhoff InfoSys TE1000 TwinCAT 3 Basics document.
---

## 3. Function Overview

### 3.1 Main Function Module List

TwinCAT 3 functions are classified by TFxxxx numbers, covering the following domains (more than 100 function modules):

**Basic system (TC1xxx)**

| No. | Name | Description |
|------|------|------|
| TC1000 | TwinCAT 3 Base | Basic runtime, dependency of all functions |
| TC1200 | TwinCAT 3 PLC | PLC runtime single-core |
| TC1300 | TwinCAT 3 PLC Multi-Core | PLC runtime multi-core support |

**Safety (TF1xxx)**

| No. | Name | Description |
|------|------|------|
| TF1900 | TwinCAT 3 TwinSAFE | SIL 3 / PLe safety logic integration |

**HMI (TF2xxx)**

| No. | Name | Description |
|------|------|------|
| TF2000 | TwinCAT 3 HMI Server | HTML5 Web HMI server |
| TF20x0 | TwinCAT 3 HMI Clients | Client count license package |

**Measurement and analysis (TF3xxx)**

| No. | Name | Description |
|------|------|------|
| TF3300 | TwinCAT 3 Scope Server | Real-time oscilloscope/signal recording |
| TF3500 | TwinCAT 3 Analytics Logger | Data log recording |
| TF3510 | TwinCAT 3 Analytics Library | Data analysis PLC library |
| TF3550 | TwinCAT 3 Analytics Runtime | Analytics runtime |
| TF3600 | TwinCAT 3 Condition Monitoring | Condition monitoring (vibration analysis, etc.) |
| TF3650 | TwinCAT 3 Power Monitoring | Power monitoring |
| TF3680 | TwinCAT 3 Filter | Digital filter library |
| TF3800 | TwinCAT 3 Machine Learning Inference Engine | Machine learning inference engine |
| TF3810 | TwinCAT 3 Neural Network Inference Engine | Neural network inference engine |

**Motion control (TF5xxx)**

| No. | Name | Description |
|------|------|------|
| TF5000 | TwinCAT 3 NC PTP | Point-to-point axis control |
| TF5010 | TwinCAT 3 NC Camming | Cam disk/electronic gear |
| TF5050 | TwinCAT 3 NC Flying Saw | Flying saw/flying shear |
| TF5100 | TwinCAT 3 NC I | 3D interpolation path control |
| TF5200 | TwinCAT 3 CNC | Full-function CNC (G-code) |
| TF5420 | TwinCAT 3 Robotics | Robotics kinematics (SCARA, Delta, 6-axis, etc.) |
| TF58xx | TwinCAT 3 MC3 | New-generation motion control platform (with TwinCAT PLC++) |

**Connectivity (TF6xxx)**

| No. | Name | Description |
|------|------|------|
| TF6010 | TwinCAT 3 ADS Monitor | ADS communication diagnostics |
| TF6020 | TwinCAT 3 JSON Data Interface | JSON data interface |
| TF6100 | TwinCAT 3 OPC UA | OPC UA server/client/gateway |
| TF6105 | TwinCAT 3 OPC UA Pub/Sub | OPC UA publish/subscribe |
| TF6701 | TwinCAT 3 IoT Communication (MQTT) | MQTT communication |
| TF6710 | TwinCAT 3 IoT Functions | IoT cloud connection functions |
| TF6730 | TwinCAT 3 IoT Communicator | Push notification (mobile) |
| TF6760 | TwinCAT 3 IoT HTTPS/REST | HTTPS/REST client |
| TF6770 | TwinCAT 3 IoT WebSockets | WebSocket communication |

**Vision (TF7xxx)**

| No. | Name | Description |
|------|------|------|
| TF7100 | TwinCAT 3 Vision Base | Vision base library (image filtering, Blob analysis, OCR, etc.) |
| TF7200 | TwinCAT 3 Vision Matching 2D | 2D image matching |
| TF7250 | TwinCAT 3 Vision Code Reading | Barcode/QR code reading |
| TF7260 | TwinCAT 3 Vision OCR | Optical character recognition |
| TF7300 | TwinCAT 3 Vision Metrology 2D | 2D metrology |
| TF7800 | TwinCAT 3 Vision Machine Learning | Vision machine learning |
| TF7810 | TwinCAT 3 Vision Neural Network | Vision neural network |

**Industry-specific (TF8xxx)**

| No. | Name | Description |
|------|------|------|
| TF8020 | TwinCAT 3 BACnet | Building automation BACnet protocol |
| TF8040 | TwinCAT 3 Building Automation | Building automation function library |
| TF8050 | TwinCAT 3 Lighting Solutions | Lighting control solution |

More TF8xxx industry modules include: TF8060 (industrial energy management), TF8070 (renewable energy control), TF8080 (water treatment control), TF8090 (food processing), TF8100 (pharmaceutical GMP compliance). These modules are packaged according to industry vertical needs; users can enable them as needed without full installation.
### 3.2 Key Workflows / Usage Scenarios

#### Scenario 1: High-speed packaging machinery

1. EtherCAT bus configuration of 12 servo axes + 200+ digital I/O
2. TwinCAT NC PTP configures travel/velocity/acceleration-deceleration for each axis
3. TwinCAM cam curve editor generates flying shear/chase shear curves
4. PLC program (ST) handles packaging logic (material feed, sealing, cutter)
5. TwinCAT Vision synchronously inspects packaging quality
6. TwinCAT HMI displays real-time production data

#### Scenario 2: CNC machine tool

1. TwinCAT NC I configures 3 axes + 2 auxiliary axis path interpolation
2. G-code programming (DIN 66025) defines the machining path
3. TwinCAT Kinematic Transformation handles 5-axis coordinated kinematics
4. TwinSAFE safety door monitoring + emergency stop chain
5. TwinCAT Analytics records spindle load/vibration data for predictive maintenance

#### Scenario 3: Building automation

1. TwinCAT BACnet connects building HVAC/lighting/shading systems
2. TwinCAT Building Automation library provides HVAC control function blocks
3. TwinCAT IoT MQTT uploads energy consumption data to the cloud
4. TwinCAT HMI deployed to tablet/phone display control panels

More typical scenarios: Scenario 4 robot production line -- TwinCAT Robotics (6-axis robot kinematics) + NC I (3D interpolation) + Vision (vision-guided picking), completed simultaneously on one IPC. Scenario 5 wind power condition monitoring -- TwinCAT Analytics (vibration spectrum analysis) + Condition Monitoring (predictive maintenance) + IoT MQTT (data reporting to cloud), for remote monitoring of wind turbine blades and gearboxes. Scenario 6 semiconductor wafer handling -- TwinCAT NC PTP (high-speed single-axis positioning) + NC I (multi-axis coordination), with EtherCAT 50μs cycle achieving sub-micron precision.
### 3.3 Extension Mechanisms

TwinCAT 3 provides multi-layer extensions:

1. **TFxxxx function modules**: installed via the Beckhoff official website or TwinCAT Package Manager, plug-and-play
2. **TcCOM modules**: custom runtime modules written in C++, schedulable by TwinCAT Tasks after implementing specific interfaces
3. **ADS .NET library**: users can write ADS clients in the .NET environment and interact with the TwinCAT system
4. **TwinCAT HMI Server Extensions**: develop HMI server extensions with the .NET SDK (alarms, recipes, etc.)
5. **TwinCAT 3 Package Manager**: since TwinCAT 3.1 Build 4026, manages function installation and updates via Package Manager
6. **Third-party integration**: MATLAB/Simulink (TE1400), LabVIEW (TF3710), Python (indirectly via ADS REST)

TwinCAT Package Manager (since Build 4026) is TwinCAT 3's package management system; core features: automatic dependency resolution (resolving dependency relations between function modules), offline package download (usable in network-free environments), version locking (ensuring reproducible project builds), function enable/disable (no need to recompile the project), TwinCAT 3 version compatibility check (ensuring packages are compatible with the runtime version). Package Manager is the key infrastructure for TwinCAT 3's evolution toward "software-defined automation".
---

## 4. Current Status and Ecosystem

### 4.1 Current Version and Activity

| Item | Status |
|------|------|
| Latest version | TwinCAT 3.1 Build 4026 series (continuously updated) |
| Update frequency | 1-2 major versions per year, with several Build updates in between |
| TwinCAT PLC++ | New-generation PLC runtime released in 2024, with the MC3 motion control architecture |
| Engineering free | XAE basic functions permanently free |
| 7-day trial | Runtime provides a 7-day cyclic trial license |
| GitHub activity | Beckhoff official GitHub has 50+ open-source repositories (ADS library, TF examples, TcOpen community projects) |
| Community activity | Very active. TwinCAT user forum, Stack Overflow TcAdsTc tags, Reddit r/PLC extensive discussion |

### 4.2 User Base

- **Global installations**: according to Beckhoff official data, more than 1 million TwinCAT-based control systems are in operation

#### TwinCAT 3 Version Evolution History

| Version | Release Time | Key Features |
|------|---------|---------|
| TwinCAT 3.0 | 2011 | First version based on Visual Studio |
| TwinCAT 3.1 | 2013 | Multi-runtime support, first TwinCAT/BSD support |
| TwinCAT 3.1 Build 3020 | 2015 | TwinSAFE integration, OPC UA support |
| TwinCAT 3.1 Build 3026 | 2017 | Package Manager introduced |
| TwinCAT 3.1 Build 4026 | 2019 | TwinCAT/BSD full support |
| TwinCAT 3.1 Build 4026+ | 2020-2024 | Continuous updates, TwinCAT PLC++ (2024) |
| TwinCAT 4.0 (planned) | To be confirmed | Architectural refactoring, new-generation runtime |

> TwinCAT's version evolution shows Beckhoff's continuous investment in software-defined automation. Each version's update revolves around "modularization" and "openness".
- **EtherCAT node count**: ETG reports more than 50 million EtherCAT slave devices worldwide (as of 2024)
- **Market share** (PC-based Automation market): about 14%, ranking third (after Siemens and Rockwell)
- **Growth rate**: 2019-2024 five-year CAGR (compound annual growth rate) 9.1%, above the industry average
- **Regional distribution**: Europe 31%, North America 34%, Asia-Pacific 35% (estimates)

Beckhoff's growth history: founded in 1980 with only 3 people, broke €100 million revenue in the 1990s, broke €1 billion in 2000, broke €2 billion in 2010, broke €3 billion in 2020 (approx. €3.07 billion). Although 2024 revenue fell 33% to €1.17 billion due to the global manufacturing cyclical adjustment, the company still maintains positive cash flow and continuous R&D investment. TwinCAT's global installations grew from about 100,000 in 2010 to more than 1 million in 2024.
### 4.3 Ecosystem

#### EtherCAT Device Ecosystem

EtherCAT Technology Group (ETG) is one of the largest independent user organizations in the industrial Ethernet field:

- **7,000+ member companies**: including drive, I/O, sensor, encoder, valve island and other equipment suppliers
- **Device count**: more than 5,000 certified EtherCAT products
- **Global test centers**: ETG has several EtherCAT conformance test centers worldwide
- **FSoE (FailSafe over EtherCAT)**: already widely used in safety control

#### Third-party Integration

| Third Party | Integration Method | Purpose |
|-------|---------|------|
| MATLAB / Simulink | TE1400 interface | Model-driven development and code generation |
| LabVIEW | TF3710 interface | Test and measurement systems |
| OPC UA client | TF6100 | Enterprise/ERP system data exchange |
| MQTT broker | TF6701 | AWS/Azure/Alibaba Cloud IoT integration |
| Node-RED | ADS REST interface | Low-code IoT integration |
| GitHub / Git | Visual Studio integration | Version control and CI/CD |
| TwinCAT community projects (TcOpen) | Open-source library | Standardized machine function blocks |

Beckhoff's product ecosystem evolution: in the 1990s the EL series terminal blocks pioneered industrial bus terminal blocks; in the 2000s the EtherCAT protocol standardized real-time Ethernet; in the 2010s TwinCAT 3 merged automation software with the IT world; in the 2020s TwinCAT/BSD and MX-System opened the era of cabinet-free mechatronic integration. The core of this ecosystem strategy is "hardware provides computing power, software defines functions" -- a fundamental difference from Siemens' "hardware + software" binding strategy.
### 4.4 Latest Development Trends

#### TwinCAT 3 Evolving toward the Fourth Generation

- **TwinCAT PLC++**: new-generation PLC runtime released in 2024, with fundamental improvements in engineering and runtime architecture
- **TwinCAT MC3**: new-generation motion control architecture, used together with PLC++
- **Linux real-time system support**: Beckhoff RT Linux as a new option besides Windows (pending confirmation of official release status)

#### TwinCAT/BSD

TwinCAT/BSD is a **dedicated real-time operating system** customized by Beckhoff based on FreeBSD:

- Eliminates Windows license costs
- Native real-time kernel (no hypervisor double Tick switching)
- Supports the complete TwinCAT 3 function stack
- Shorter boot time, more streamlined system
- Suitable for embedded control scenarios requiring high reliability

#### TwinCAT HMI

- **Fully based on HTML5**: any modern browser can serve as an HMI client
- **Responsive design**: supports PC, tablet, phone multi-device adaptation
- **Multi-client architecture**: one HMI Server can serve multiple clients
- **Secure communication**: HTTPS encrypted transmission + user permission management
- **Server Extensions**: supports .NET SDK to develop custom extensions

#### MX-System (cabinet-free system)

An innovative solution launched in 2023, integrating IPC, EtherCAT coupler, I/O, and servo drives into an IP67-protected **plug-in system**, completely eliminating the traditional control cabinet. Represents Beckhoff's progress in the mechatronic integration direction.

#### Beckhoff RT Linux -- the third real-time solution

Beckhoff RT Linux is the third real-time operating system option Beckhoff provides for the future (alongside Windows and TwinCAT/BSD):

| Feature | Beckhoff RT Linux |
|------|-----------------|
| Base | Based on a customized Linux kernel |
| Real-time extension | PREEMPT_RT (Linux real-time kernel patch) |
| Maturity | Development stage (official release time to be confirmed) |
| Positioning | For users requiring Linux ecosystem compatibility |
| Relationship with TwinCAT/BSD | TwinCAT/BSD is the current main recommended alternative; RT Linux is a future complementary option |
| Openness | Based on the Linux kernel, part of the source code open source |

> The release status of Beckhoff RT Linux is to be confirmed. Once officially launched, it will provide Beckhoff with a third operating system option, further reducing dependence on Windows.
TwinCAT/BSD vs Windows performance comparison (core isolation mode): TwinCAT/BSD jitter can be as low as 500ns (Windows mode approx. 2μs), cycle can be as low as 100μs (Windows mode approx. 250μs). TwinCAT/BSD also supports the Arm® architecture, whereas TwinCAT 3 Windows currently supports only x86/x64. In terms of functional support, TwinCAT/BSD already supports TwinCAT PLC, NC, CNC, Safety, Analytics, IoT and other core functions, but TwinCAT Vision and some third-party integrations still require a Windows environment.
---

## 5. Market Positioning

### 5.1 Main Application Industries

| Industry | Typical Application | Beckhoff Advantage |
|------|---------|-------------|
| Packaging machinery | High-speed sorting, cartoning, sealing machines | EtherCAT low latency + high-speed counting/coding |
| Printing/paper processing | Print registration, die cutting, trimming | TwinCAT Camming / Flying Saw |
| Semiconductor | Wafer handling, packaging test | High-speed high-precision motion control |
| Automotive and parts | Welding assembly line, powertrain testing | Multi-robot coordination + TwinCAT Vision |
| Wood/stone processing | CNC engraving, cutting | TwinCAT CNC + kinematics transformation |
| Food and beverage | Filling, labeling, packaging | Hygiene-grade I/O, IP67 modules |
| Building automation | HVAC, lighting, shading | TwinCAT BACnet + Building |
| Energy/wind power | Blade monitoring, power generation control | Condition Monitoring + Analytics |

### 5.2 Comparison with Main Competitors

| Dimension | Beckhoff | Siemens | Rockwell | B&R (ABB) |
|------|---------|---------|---------|-----------|
| Control concept | PC-based Control | Traditional hardware PLC + TIA | Traditional hardware PLC + Studio 5000 | PC-based Control (same concept as Beckhoff) |
| Real-time Ethernet | EtherCAT (proprietary) | PROFINET (open) | EtherNet/IP (CIP) | POWERLINK (open) |
| IDE base | Visual Studio | In-house TIA Portal | Studio 5000 | Automation Studio |
| Programming languages | IEC 61131-3 + C++ | IEC 61131-3 + SCL/Graph | IEC 61131-3 + J1939 | IEC 61131-3 + C + C++ |
| Openness | Extremely open (general-purpose IPC) | Closed (SIMATIC hardware binding) | Relatively closed (ControlLogix hardware) | Open (PC-based) |
| Global share (PC-based) | ~14% (3rd) | ~45% (1st) | ~19% (2nd) | ~7% (to be confirmed) |
| Core strength | Technology leadership/extreme performance | Full integration/large installed base | North American dominance/solid ecosystem | Software flexibility |
| Core weakness | Small scale/high price | Closed/innovation speed | Regional limitation/high price | Independence reduced after acquisition |

### 5.3 Summary of Competitive Advantages

Beckhoff's competitive advantage lies not in market share, but in **technology leadership**:
- Pioneer and benchmark of PC-based Control
- EtherCAT is the de facto real-time Ethernet performance champion
- The capability of integrating PLC / NC / CNC / Safety / Vision / Analytics on a single platform
- Deep integration with the IT world (Visual Studio, Git, MATLAB)

Beckhoff's competitive strategy: at the technology level, continuous leadership (EtherCAT 50μs cycle, TwinCAT multi-runtime integration); at the cost level, in mid-range and above systems, Beckhoff's total cost of ownership (TCO) is lower than traditional PLC (because general-purpose IPC hardware costs less than dedicated PLC hardware); at the ecosystem level, the open strategy attracts a large number of third-party integrators (7,000+ ETG members). Beckhoff's pricing strategy is "tiered by hardware performance" (Platform Level), rather than by function count, which enables users to upgrade hardware without increasing software license cost.
---

### 5.4 Regional Market Deep Analysis

| Region | Market Share | Core Advantage | Core Challenge |
|------|---------|---------|---------|
| Europe | ~35% | EtherCAT already standardized among European OEMs; local language support | Local competition (B&R, Phoenix Contact) |
| North America | ~30% | High adoption in the automotive industry (Tesla, Ford); technology leadership advantage | Rockwell Allen-Bradley's dominant position in North America |
| Asia-Pacific | ~35% | Strong demand in China (new energy, semiconductors), Japan (high-speed machinery) | Local low-price competition (Delta, Inovance); language and technical support |
| Latin America | ~5% | European technology export (Spanish/Brazilian German-funded enterprises) | Overall small market size, high after-sales service cost |
| Middle East/Africa | ~5% | Large petrochemical and infrastructure projects | High political risk, logistics and after-sales difficulties |

Beckhoff's rapid growth in the Asia-Pacific region is its biggest growth engine. The explosive growth of China's new energy vehicle and semiconductor industries, plus Beckhoff's EtherCAT high-performance advantage, makes Beckhoff's growth rate in the Chinese market higher than the global average.

## 6. Product Features

### 6.1 Industrial Practice of the PC-based Control Concept

Beckhoff's core innovation is applying **standard IT hardware to real-time industrial control**. Unlike the traditional PLC hardware architecture:

**Traditional PLC hardware limitations**:
- Dedicated CPU (usually 2-3 generations behind PC CPUs)
- Closed operating system / firmware
- Limited expansion capability (memory, storage, I/O)
- Vendor lock-in (only the original manufacturer can upgrade)

**PC-based Control advantages**:
- Uses the latest Intel Core / AMD Ryzen CPU
- Memory up to 64GB+ (far exceeding traditional PLC)
- SSD storage (for data recording and analysis)
- Multi-core parallelism: one core runs PLC, the other cores run WinCC / HMI / third-party software
- Upgrade only requires replacing the IPC (not the software), "software determines functions, hardware determines performance"

### 6.2 Core Competitiveness of EtherCAT Technology

EtherCAT performance benchmarks in the real-time Ethernet field (based on standard test conditions):

| Metric | EtherCAT | PROFINET IRT | EtherNet/IP | POWERLINK |
|------|---------|-------------|-------------|-----------|
| Minimum cycle | 50μs - 100μs | 250μs - 500μs | 1ms - 10ms | 200μs - 1ms |
| Jitter | < 1μs | < 1μs (IRT) | 5-10μs | < 1μs |
| Topology flexibility | Line/star/ring/tree | Line/star/ring | Star/tree | Line/star |
| Max nodes/frame | 65,535 | approx. 256 (limited) | Unlimited | 240 |
| Standardization | IEC 61158 | IEC 61158 | IEC 61158 | IEC 61158 |

EtherCAT's "Processing on the Fly" technology is the root cause of its performance advantage.

### 6.3 Multi-runtime Integration (PLC + NC + CNC + Safety on the same platform)

TwinCAT 3's **biggest differentiator** is: on the same IPC, using the same real-time Task scheduling engine, running multiple different types of runtimes simultaneously:

- **Data synchronization**: all runtimes share the same process image (Process Image), no cumbersome data exchange instructions
- **Cycle synchronization**: multiple runtimes can be mounted on the same Task, guaranteeing deterministic execution order
- **Unified debugging**: use the Visual Studio debugger to debug PLC code and C++ modules simultaneously
- **Version consistency**: all runtime versions are managed uniformly via TwinCAT Package Manager

For example, one machine tool can simultaneously run:
- TwinCAT PLC handles logic control (start/stop/interlock)
- TwinCAT NC I executes the 5-axis interpolation path
- TwinSAFE monitors emergency stop and safety doors
- TwinCAT Vision synchronously inspects machining quality
- TwinCAT Analytics records spindle vibration data

**All of the above run on one IPC, managed in one project file.**

### 6.5 TwinCAT/BSD -- Strategic Significance of Breaking away from Windows

TwinCAT/BSD is Beckhoff's strategic product for breaking away from Microsoft Windows dependence; its significance goes far beyond technical substitution:

| Comparison Dimension | Windows + TwinCAT 3 | TwinCAT/BSD |
|---------|---------------------|-------------|
| Operating system | Windows 10 Pro / Windows 11 | Customized based on FreeBSD 13.x |
| Real-time scheduling | Hypervisor + double Tick | Native kernel, no switching |
| License cost | Windows commercial license + TwinCAT license | TwinCAT license only |
| Minimum cycle | ~250μs | ~100μs |
| Jitter | ~2μs | ~500ns |
| Architecture support | x86/x64 | x86/x64 + Arm® |
| Security | Windows security model | Kernel-level safety isolation |
| Long-term support | Windows version lifecycle (approx. 5 years) | FreeBSD long-term support (approx. 10 years) |
| Third-party compatibility | Excellent | Limited (lacking some Windows-only drivers) |

**TwinCAT/BSD installation and configuration flow**:

1. Download the TwinCAT/BSD image (ISO file, approx. 1GB)
2. Install TwinCAT/BSD on the target hardware (similar to a standard Linux installation)
3. Configure EtherCAT master and I/O modules via System Manager
4. Download the TwinCAT project to TwinCAT/BSD via TcXaeShell
5. Runtime starts automatically (no Windows user login required)

> TwinCAT/BSD is suitable for application scenarios with extremely high real-time requirements, no need for third-party Windows software, and the wish to reduce license cost. See the Beckhoff InfoSys TE1000 TwinCAT 3 Basics document.
### 6.4 Deep Integration with Visual Studio

TwinCAT 3 chooses Microsoft Visual Studio as the IDE Shell, bringing in the mature toolchain of the IT world:

| Feature | TwinCAT 3 XAE | Traditional PLC IDE (e.g. TIA Portal) |
|------|-------------|---------------------------|
| Editor | VS editor + extensions | In-house editor |
| Debugging | VS breakpoints/watch/call stack | In-house debugger |
| Version control | Git / TFS / SVN native support | Usually only SVN / proprietary systems |
| Code analysis | Static analysis / Resharper etc. | Limited vendor tools |
| Multi-language | C++ PLC mixed programming | Only IEC 61131-3 |
| Extension | VS extension marketplace + TcCOM | Vendor-defined API (e.g. Openness) |
| Team collaboration | Standard VS workflow | Vendor-defined Multiuser |

TwinCAT/BSD IDE support: TwinCAT 3 XAE (based on Visual Studio) can perform offline programming and online debugging on TwinCAT/BSD target systems. The debugger communicates via the ADS protocol with the runtime running on TwinCAT/BSD, with a debugging experience fully identical to that on Windows. TwinCAT/BSD also supports remote command-line management via SSH, file transfer via FTP, and hardware configuration via System Manager. This ensures that engineers do not need to learn two sets of toolchains.
---

## 7. Reference Value for OpenDIADS

### 7.1 Modular Design of the Multi-runtime Architecture (PLC/NC/CNC/Safety)

Beckhoff TwinCAT's **multi-runtime architecture** has direct reference value for OpenDIADS's Runtime modularization design:

| Design Feature | TwinCAT Implementation | OpenDIADS Reference Point |
|---------|-------------|---------------|
| Runtime types | PLC Runtime / NC Runtime / CNC Runtime / Safety Runtime etc. | OpenDIADS Runtime modular separation (PLC / NC / CNC / Safety) |
| Unified scheduling | All runtimes mounted on the same Task scheduler | Practical verification of the OpenDIADS four-system mixed-thread scheduling (D13) |
| Data channel | Shared process image / unified input-output update within Task | Cycle refresh mechanism of the OpenDIADS HAL Signal primitive |
| Safety integration | TwinSAFE as an independent runtime, communicating with the PLC runtime via safety protocol (FSoE) | Isolation design idea of the OpenDIADS Safety module |
| Module registration | TcCOM module registration to Task via "log on" mechanism | Can be referenced when designing the OpenDIADS runtime module registration/discovery mechanism |

**Key takeaway**: TwinCAT demonstrates a multi-runtime integration approach that **does not sacrifice determinism**. All runtimes share the same Task scheduling; through a fixed execution order and process image synchronization, race conditions among multiple runtimes are avoided.

### 7.2 ADS Communication Protocol vs OpenDIADS HAL Communication Primitive Comparison

ADS and OpenDIADS HAL have many interesting correspondences in communication design:

| Dimension | ADS (Beckhoff) | OpenDIADS HAL |
|------|---------------|-------------|
| Core primitive | Message routing + Read/Write/Notification | Signal / StreamChannel / RPC trichotomy |
| Addressing | (AMS Port, IndexGroup, IndexOffset) triple | (component.interface.name) Signal naming |
| Transport reliability | Configurable (TCP/UDP/USB) | HalQoS (deadline / liveliness / security_domain) |
| Real-time property | Low latency via Task shared memory | amw_inproc (Phase 1) -> amw_zenoh (Phase 2) |

### 6.6 TwinCAT's Open-source Strategy and Ecosystem Openness

Beckhoff has a unique strategy in open source and ecosystem openness:

| Dimension | Strategy |
|------|------|
| EtherCAT protocol | Fully open source, standard maintained by the ETG organization |
| TwinCAT runtime | Closed source (core), but function modules may be partially open source |
| TwinCAT/BSD | Based on FreeBSD (open source), TwinCAT runtime closed source |
| Beckhoff RT Linux | Based on Linux (open source), TwinCAT runtime closed source |
| Development tools | TwinCAT XAE free (basic functions), some functions paid |
| Third-party integration | Supports third parties via the ADS protocol and TcCOM interface |
| Community projects | TwinCAT community (TcOpen) provides a large number of open-source libraries |
| GitHub open source | Beckhoff official GitHub has 50+ open-source repositories |

**Core value of ecosystem openness**: Beckhoff's open strategy is the key to its competitiveness. The open-source EtherCAT protocol enables any vendor to develop EtherCAT devices, and TwinCAT's open interfaces (ADS, TcCOM) enable third parties to develop integration solutions. This "closed core + open interface" model is a successful paradigm in the industrial software field.
| Discoverability | AMS Router routing table (static configuration + dynamic registration) | HalDiscovery (currently designated as amw built-in) |
| Security | Secure ADS (Build 4026+), ADS-over-MQTT | HalQoS Security Domain isolation |
| Protocol openness | Fully public (Beckhoff provides the complete specification PDF) | HAL detailed design in progress (docs/modules/hal/) |

**OpenDIADS takeaways**:
1. ADS's **Index Group / Index Offset addressing** demonstrates the performance advantage of using numeric pairs instead of string names. OpenDIADS's Signal naming (component.interface.name) can consider compiling into numeric pairs in the internal representation, to improve runtime efficiency
2. ADS **Notification (subscribe/push)** provides a mode in which the server actively pushes data, similar to OpenDIADS Signal's latest-value override + subscription notification mechanism, but ADS supports registering periodic or edge-triggered notifications
3. **ADS Message Router** is responsible for same-machine/cross-machine message routing, consistent with the positioning of the OpenDIADS amw abstraction layer

### 7.3 Reference of TwinCAT's Real-time Scheduling Model

TwinCAT's **double Tick + rate-monotonic scheduling** model provides an engineering practice reference for OpenDIADS's RT (Real-Time) thread design:

- **Importance of restrictive conditions**: the TwinCAT documentation explicitly states that latency claims require conditions (core isolation, hardware performance, message size), which is exactly the issue found and corrected in the OpenDIADS audit (the "latency claims not verifiable" problem in pitfalls.md)
- **Core isolation**: TwinCAT's isolated core concept shows how to guarantee real-time quality in an RTOS that does not depend on a hypervisor
- **Task cycle and priority automated management**: OpenDIADS can reference TwinCAT's Rate-Monotonic Scheduling strategy to assign fixed priorities to different runtimes
- **Input/output update difference of the PLC Runtime**: TwinCAT 2 compatibility causes the PLC Runtime behavior to differ from standard TcCOM modules, which reminds OpenDIADS to pay attention to such architectural inconsistencies when designing backward compatibility

### 7.6 Other References of TwinCAT's Modular Architecture to the OpenDIADS Architecture Design

Besides the previously discussed multi-runtime, ADS communication and real-time scheduling, TwinCAT has the following architectural designs of reference value for OpenDIADS:

1. **TcCOM module architecture**: all runtime modules (PLC, NC, CNC, Safety, Vision) implement the standardized TcCOM interface, similar to OpenDIADS's amw (OpenDIADS Middleware) abstraction layer. TcCOM defines the module lifecycle (initialize/start/stop/destroy), configuration interface (parameter setting), and event notification mechanism (Task register/unregister). OpenDIADS can reference TcCOM's interface design pattern to define its own runtime module abstraction layer.
2. **Function module licensing of TwinCAT 3**: TwinCAT 3's TFxxxx function modules are sold under independent licenses, which shows how software licensing is combined with a modular architecture. OpenDIADS can reference this pattern to design its own Runtime licensing system -- licensing by function module, rather than by total functions.
3. **Multi-user engineering (Multiuser Engineering) of TwinCAT 3**: TwinCAT 3 supports multiple engineers editing the same project simultaneously (versions managed via the TIA Project Server). OpenDIADS Studio can reference this pattern to design its own multi-user collaboration mechanism.
4. **Remote deployment of TwinCAT 3**: TwinCAT 3 supports deploying projects over the network to remote target systems (no physical connection required). OpenDIADS Studio can reference this pattern to design its own remote deployment function.
5. **Diagnostic system of TwinCAT 3**: TwinCAT 3 provides a complete diagnostic chain from hardware (EtherCAT bus diagnostics) to software (PLC program diagnostics). OpenDIADS can reference this pattern to design its own diagnostic infrastructure.

> The above reference points are based on the actual architecture and design philosophy of Beckhoff TwinCAT 3. See the Beckhoff InfoSys TE1000 TwinCAT 3 Basics document.
### 7.4 IDE Design Philosophy of Visual Studio Integration

TwinCAT's decision to choose Visual Studio as the IDE Shell has important implications for the design of the OpenDIADS Studio IDE:

| TwinCAT XAE Design | OpenDIADS Studio Reference Value |

### 7.7 Reference of TwinCAT's License Model to the OpenDIADS Business Model

Beckhoff's license model has direct reference value for OpenDIADS's business model design:

1. **Tiered by hardware performance** (Platform Level): the license price is tied to the number of hardware CPU cores, not the function count. This means users can upgrade hardware without increasing software license cost, incentivizing users to invest in more powerful hardware. OpenDIADS can reference this pattern to design its own license tiers.
2. **Free development environment + paid runtime**: TwinCAT XAE (development environment) basic functions are free, the runtime is charged by platform level. This lowers the user threshold while guaranteeing commercial sustainability. OpenDIADS Studio can reference this pattern.
3. **Independent function module licensing**: more than 100 TFxxxx function modules are sold under independent licenses, users purchase as needed. OpenDIADS Runtime can reference this pattern to design its own function module licensing system.
4. **Trial license**: the 7-day renewable trial license lowers the user's evaluation cost. OpenDIADS can consider providing a similar trial scheme.
|-----------------|----------------------|
| Not an in-house IDE, but embedding a mature Shell | Should OpenDIADS Studio use existing IDE Shells such as VS Code / Theia? |
| Leverage the already existing editor, debugger, version control functions | OpenDIADS Studio should concentrate resources on developing the PLC editor (IEC 61131-3) and the visual configurator |
| C++ modules use the native VS project system | OpenDIADS Studio should consider how to support multi-language mixed projects |
| Engineering file format compatible with VS projects | OpenDIADS Studio should define a clear project format (Xml / JSON / database) |
| TcCOM modules visually configured in System Manager | OpenDIADS Studio's hardware configurator references System Manager's UX {
| Git integration for team collaboration | OpenDIADS Studio should natively support Git workflows |

**Core insight**: TwinCAT proves that **not building an in-house IDE is an effective engineering decision** -- concentrating resources on the editor and runtime debugging functions unique to the automation domain, with basic IDE functions provided by mature tools.

### 7.5 Other Reference Points

1. **Platform-level license model**: OpenDIADS can reference Beckhoff's Platform Level license mode to design Runtime license tiers (by CPU core count or function set)
2. **Package Manager**: the package manager introduced by TwinCAT 3.1 Build 4026 is a reference model for the extension ecosystem of OpenDIADS Studio
3. **TwinCAT PLC++**: the architectural changes of the new-generation PLC runtime (2024) show how to innovate the runtime engine while maintaining API compatibility
4. **TwinCAT/BSD**: demonstrates the migration path from Windows dependence to a dedicated RTOS; OpenDIADS can consider whether to support a similar solution in future phases
5. **Function module layering**: the TFxxxx numbering system shows a clear function classification (basic -> measurement -> motion -> connectivity -> vision -> industry); OpenDIADS can reference this to design its own function module system

6. **Openness of the ADS protocol**: the full publicity of the ADS protocol enables any third party to implement an ADS client, which provides OpenDIADS with a reference value of "open protocol". OpenDIADS's HAL communication primitives should also consider public protocol specifications.
7. **Debugging capability of TwinCAT 3**: TwinCAT 3 provides a complete debugging chain from hardware (oscilloscope) to software (PLC code debugging), including breakpoints, watch windows, call stack, value monitoring, etc. The debugger of OpenDIADS Studio can reference this pattern.
8. **Project management of TwinCAT 3**: TwinCAT 3's project management is based on the Visual Studio project system (.sln/.vcxproj), supporting multi-project solutions. OpenDIADS Studio can reference this pattern to design its own project management system.
9. **EtherCAT master-slave architecture**: EtherCAT's master-slave architecture (one master, multiple slaves) has similarities with OpenDIADS's distributed Runtime architecture. OpenDIADS can reference EtherCAT's master-slave communication pattern when designing distributed operation.
10. **Version control integration of TwinCAT 3**: TwinCAT 3's native Git integration with Visual Studio makes it convenient for teams to manage project versions. OpenDIADS Studio should provide similar version control support.
6. **Dependency conditions of EtherCAT performance claims**: EtherCAT's 50μs cycle and < 1μs jitter are industry consensus, but in actual applications factors such as the number of slaves, EtherCAT backbone bandwidth and core isolation must be considered. OpenDIADS should reference this design idea when designing real-time communication -- clearly annotating the dependency conditions (hardware platform, core count, message size, topology) in performance claims, which is exactly the solution to the "latency claims not verifiable" problem found and corrected in the OpenDIADS audit.
---

### 7.8 Overall Implications of Beckhoff TwinCAT for OpenDIADS

Combining all the above analysis, Beckhoff TwinCAT's overall implications for OpenDIADS can be summarized in the following three points:

1. **Modular architecture is the core competitiveness of industrial software**: TwinCAT's multi-runtime architecture (PLC/NC/CNC/Safety/Vision/Analytics) shows how to integrate multiple control paradigms on the same platform while maintaining determinism and scalability. OpenDIADS's Runtime modularization design should take this as a benchmark.
2. **Open interfaces drive ecosystem prosperity**: TwinCAT's ADS protocol and TcCOM interface are open, which enables third parties to develop integration solutions, forming a huge ecosystem. OpenDIADS's HAL communication primitives and amw abstraction layer should also adopt an open interface strategy.
3. **Not building an in-house IDE is an effective engineering decision**: TwinCAT chooses to embed Visual Studio instead of building an in-house IDE, concentrating resources on the functions unique to the automation domain. OpenDIADS Studio can reference this strategy, using mature IDE Shells such as VS Code or Theia.

> The above analysis synthesizes Beckhoff TwinCAT's product architecture, technical characteristics and market strategy. Document sources include the Beckhoff official website, InfoSys technical documentation, CTB Engineering technical analysis and market research reports.

> **Document version**: v1.0  
> **Date written**: 2026-07-13  
> **Source**: Beckhoff official website (beckhoff.com), Beckhoff InfoSys (infosys.beckhoff.com), CTB Engineering technical analysis, market research reports, EtherCAT Technology Group (ethercat.org)