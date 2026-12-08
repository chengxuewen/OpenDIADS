# CODESYS

## 1. Product Profile

### 1.1 Basic Information

- **Full name**: CODESYS (Controller Development System)
- **Developer**: CODESYS Group (formerly 3S-Smart Software Solutions GmbH)
- **Headquarters**: Kempten, Germany
- **Initial release**: 1994
- **Founders**: Dieter Hess and Manfred Werner
- **Company nature**: Private enterprise (unlisted, not affiliated with any device manufacturer)
- **Employee count**: About 230 people (global, including offices in China, Italy, and the USA)
- **Brand rename**: Renamed from 3S-Smart Software Solutions GmbH to CODESYS GmbH on June 19, 2020
- **Current version**: CODESYS V3.5 SP21 (released in 2025)
- **Official website**: https://www.codesys.com

### 1.2 Product Positioning and Core Value Proposition

CODESYS's core positioning is a **hardware-independent IEC 61131-3 industrial control development platform**. Its core value propositions include:

- **Manufacturer Independence**: One IDE can program PLC controllers from 400+ OEM manufacturers
- **SoftPLC concept**: Runs the control functions of traditional hardware PLCs in software form on general-purpose computing platforms (Windows/Linux/embedded RTOS)
- **Full-stack coverage**: From IEC 61131-3 programming, compiler, and runtime to visualization, motion control, safety, and fieldbus as an integrated whole
- **Open ecosystem**: The IDE is free to download, the runtime is licensed per device, and OEMs can customize their own branded versions

CODESYS is not a PLC hardware manufacturer, but a supplier that provides software stacks to OEMs. This business model makes it the "software middleware" of the industrial automation field -- analogous to the role Android plays in the mobile ecosystem.

### 1.3 Target User Groups

| User type | Description | Typical use case |
|---------|------|---------|
| OEM device manufacturer | Hardware vendors producing PLCs, PACs, and motion controllers | Integrate the CODESYS runtime into their own hardware and provide a branded programming environment |
| Machine builder | Vendors producing dedicated automation equipment | Use CODESYS to develop machine control programs, paired with hardware such as Wago and Beckhoff |
| System integrator | Engineering companies providing automation solutions to customers | Multi-brand PLC programming, project integration, commissioning |
| End user | Factory operations and maintenance engineers | Maintain existing CODESYS devices, develop small-scale applications |
| Education and research institutions | Universities, vocational and technical colleges | Teaching and training, introduction to PLC programming |

### 1.4 Commercial Licensing Model

CODESYS adopts a **Tiered Licensing** model:

| Component | Licensing method | Price range |
|------|---------|---------|
| CODESYS Development System (IDE) | **Free** | €0 |
| CODESYS Control Win SL (PC SoftPLC) | Per-device license | ~€100-500 |
| CODESYS Control for Raspberry Pi SL | Per-device license | ~€50-200 |
| CODESYS Control Runtime Toolkit (OEM SDK) | OEM annual fee + per-device royalty | To be confirmed |
| CODESYS SoftMotion | Additional license | ~€500-2,000/device |
| CODESYS SoftMotion CNC+Robotics | Additional license | ~€1,000-3,000/device |
| CODESYS Safety SIL2/SIL3 | Additional license | ~€1,000-3,000/device |
| CODESYS OPC UA Server | Additional license | To be confirmed |
| CODESYS Professional Developer Edition | Developer subscription | To be confirmed |
| CODESYS Automation Server | Cloud subscription | Billed by usage |

**Key characteristics**:
- The free IDE lowers the learning barrier and the prototyping cost
- Runtime licenses are bound to a specific device, not to the number of developers
- OEMs can customize the runtime through the CODESYS Runtime Toolkit; license fees are calculated by shipment volume
- Single-device licenses (SL = Single License) can be purchased directly from the CODESYS Store

---

## 2. Technical Characteristics

### 2.1 Core Architecture

CODESYS consists of three core components:

```
+--------------------------------------------------+
|  CODESYS Development System (IDE)                |
|  - Based on .NET Framework 4.8 (Windows)         |
|  - Plugin Architecture                           |
|  - Dependency Injection (DI) framework           |
|  - Supports WinForms / GDI+ canvas rendering     |
+--------------------------------------------------+
          |  CODESYS proprietary communication protocol (TCP/UDP)
          v
+--------------------------------------------------+
|  CODESYS Control (Runtime System)                |
|  - Implemented in C                              |
|  - Lightweight OS abstraction layer (OSAL)       |
|  - Event system / memory management / exception  |
|    handling / task scheduling                    |
|  - Supports multi-core allocation                |
|  - Runs on: Windows, Linux, VxWorks, QNX, RTOS   |
+--------------------------------------------------+
          |
          v
+--------------------------------------------------+
|  CODESYS Compiler Stack                          |
|  - Front end: IEC 61131-3 language parsing to    |
|    the language model                            |
|  - Back end: native machine code generation      |
|  - Target CPU: x86, ARM, ARM64, PowerPC,         |
|    TriCore, Blackfin, ColdFire, RX, SH, 28x,     |
|    Cortex M3, etc.                               |
+--------------------------------------------------+
```

#### 2.1.1 IDE Architecture (Programming System)

The architecture layers of the CODESYS Development System:

1. **User-Facing Layer**
   - IEC 61131-3 language editors (ST, LD, FBD, SFC, IL, CFC)
   - I/O configuration pages
   - Servo/drive configuration
   - Network communication configuration
   - Canvas rendering based on WinForms and GDI+

2. **CODESYS Language Model**
   - A data model that supports all IEC 61131-3 languages
   - Structured Text (ST) as the primary internal representation
   - Other language editors (such as LD) convert input into ST
   - Configuration settings generate the corresponding global variable types (DUT), global variables (GVL), and initialization code

3. **CODESYS Compiler**
   - Scans the language model to check for errors
   - Compiles programs (including installed libraries)
   - Generates auxiliary code: type conversion, task management, I/O synchronization, initialization
   - Input and output are both the CODESYS language model (enhanced output version)

4. **Code Generator**
   - Generates native machine code for the target CPU from the language model
   - Executes directly, no interpreter required
   - Optimized for different CPU architectures

5. **Auxiliary Modules**
   - Upload/download
   - Debugger (breakpoints, variable monitoring, single-step execution)
   - Library manager
   - Plugin system
   - Refactoring tools
   - Scripting API
   - Project comparison tool

#### 2.1.2 Runtime Architecture (Runtime System)

The core components of the CODESYS Control runtime system:

- **Proprietary communication protocol**: used for host communication with the IDE
- **Program management**: supports concurrent execution of multiple programs (whether strictly parallel is to be confirmed)
- **User program execution engine**: executes compiled native machine code
- **OPC UA protocol stack**: built-in OPC UA Server/Client
- **SQLite integration**: local data storage
- **Custom framework**: includes event system, memory management, exception handling, task scheduling
- **PLC Handler interface**: for secondary development (provided in SDK form)

The runtime supports the following deployment forms:
- **CODESYS Control Full**: Full runtime, supports a preemptive multitasking operating system
- **CODESYS Control Embedded**: Preconfigured runtime for embedded devices
- **CODESYS Control SL**: Ready-to-use SoftPLC for standard platforms (Windows/Linux)

### 2.2 Key Technical Capabilities

#### 2.2.1 Full Language Support for IEC 61131-3

CODESYS supports all 5 programming languages defined by the IEC 61131-3 standard, plus CFC:

| Language | Abbreviation | Description | CODESYS support status |
|------|------|------|-----------------|
| Structured Text | ST | Pascal-like high-level language | Fully supported, internal core representation |
| Ladder Diagram | LD/LAD | Graphical relay logic | Fully supported, multiple variants |
| Function Block Diagram | FBD | Graphical signal flow | Fully supported |
| Sequential Function Chart | SFC | State machine/process control | Fully supported |
| Instruction List | IL | Assembly-style low-level language | Deprecated (marked obsolete by PLCopen) |
| Continuous Function Chart | CFC | Free-layout function block diagram | Supported (as an additional component) |

**IEC 61131-3 3rd Edition (object-oriented extension)**:
- Supports METHOD, INTERFACE, EXTENDS, and IMPLEMENTS keywords
- Encapsulation, inheritance, polymorphism
- Object-oriented and process-oriented paradigms can be mixed
- Supports encapsulating OOP code as libraries with function call interfaces

#### 2.2.2 Compiler Technology

- **Native machine code generation**: does not execute by interpretation; directly generates machine code for the target CPU
- **Multi-CPU platform support**: x86, ARM, ARM64, PowerPC, TriCore, Blackfin, ColdFire, RX, SH, 28x, Cortex M3, etc.
- **Compiler version management**: a unified compiler version number existed before SP17; it was removed after SP18 and replaced by per-component versioning
- **Compilation flow**: language model -> semantic check -> code generation -> linking -> download to the target device

#### 2.2.3 Real-Time Performance

- Minimum cycle time: 50μs (depending on hardware performance)
- Supports multi-core allocation (task groups assigned to different CPU cores)
- Preemptive multitasking scheduling
- Supports three task types: Cyclic, Free-run, and Event

#### 2.2.5 Compiler Technology in Depth

CODESYS's compiler technology is one of the product's core competitive strengths:

**Compiler front end (Frontend)**:
- Lexical analysis (Lexer) -> token sequence
- Syntax analysis (Parser) -> abstract syntax tree (AST)
- Semantic analysis -> type checking, scope resolution
- Generates the CODESYS language model

**Compiler back end (Backend)**:
- Language model optimization (constant folding, dead code elimination)
- Instruction selection (mapping to the target CPU instruction set)
- Register allocation
- Native machine code generation

**Supported CPU code generators**:
- ARM Code Generator, ARM64 Code Generator
- Cortex M3 Code Generator
- x86 Code Generator, x64 Code Generator
- PowerPC Code Generator, TriCore Code Generator
- Blackfin, ColdFire, RX, SH, 28x Code Generator

All code generators are integrated into the standard IDE installation package and are matched automatically when the user selects the target device.

#### 2.2.6 Task Scheduling System

CODESYS's task scheduling supports multiple modes:

**Cyclic (cyclic task)**: fixed-cycle execution (1ms/10ms/100ms, etc.)
**Free-run (free run)**: continuous execution
**Event (event-triggered)**: triggered by interrupts or variable changes

Multi-core support (SP17+): task groups can be assigned to different CPU cores.
Priority management: high-priority tasks can preempt low-priority tasks, with watchdog support.

**Typical cycle performance**:
- Beckhoff CX2040 x86: <50μs
- ARM Cortex-A high performance: ~100μs
- Wago PFC200 ARM: ~1-10ms
- Raspberry Pi 4: ~1-5ms
- SoftPLC Win SL: ~1-10ms

#### 2.2.7 Library System

CODESYS's library system is the core mechanism for code reuse:

- Libraries encapsulate IEC 61131-3 code (functions, function blocks, global variables)
- Signed Library -- ensures trustworthy origin based on certificates
- Versioned management (major version.minor version.revision)
- Library Dependency Inspection
- Online installation from the CODESYS Store
- Users can create private libraries
- Libraries can contain documentation and examples

#### 2.2.8 Scripting and Automation

The CODESYS Scripting API supports automated development workflows:

- A .NET-based scripting engine
- Project creation, modification, and compilation automation
- CI/CD integration
- Batch operations (such as batch import/export of variables)
- Supports Python scripts (through an additional component, to be confirmed)
- Real-time performance on the Windows platform is achieved through a CODESYS in-house kernel patch
- The Linux platform uses the standard Linux RT-PREEMPT patch

#### 2.2.4 Fieldbus Support

| Fieldbus protocol | Role | Support status |
|---------|------|---------|
| EtherCAT | Master | Fully supported |
| PROFINET | Controller/Device | Fully supported |
| EtherNet/IP | Scanner/Adapter | Fully supported |
| CANopen | Master/Slave | Fully supported |
| Modbus TCP/RTU | Client/Server | Fully supported |
| PROFIBUS | Master | Via an additional module |
| J1939 | Supported | Via the CAN stack |
| Sercos | Supported | To be confirmed |

### 2.3 Supported Hardware/Platforms

The CODESYS runtime has been adapted to more than 1,000 device types from over 400 OEM manufacturers, covering:

**Major OEM partners**:
- Wago -- PFC100, PFC200, TP600 series
- Beckhoff -- CX series industrial PC (TwinCAT is derived from CODESYS)
- Schneider Electric -- AC500 series (some models based on CODESYS V3)
- Bosch Rexroth -- IndraControl, ctrlX CORE
- ABB -- AC500 series
- Eaton -- XC series controllers
- Festo -- CPX-E, CECC motion controllers
- IFM -- ecomatController (mobile machinery)
- KUNBUS -- RevPi (based on Raspberry Pi)
- Berghof -- MPC, ECC controllers
- Lenze -- controller series
- Moeller -- PS4-341 series
- Multiple Chinese OEMs -- Lico, UniMAT, etc.

**Standard platform SoftPLC**:
- CODESYS Control Win SL -- Windows platform
- CODESYS Control for Linux SL -- Linux platform
- CODESYS Control for Raspberry Pi SL -- Raspberry Pi CM4/CM5
- CODESYS Control for PLCnext SL -- Phoenix Contact PLCnext

**CPU architectures**:
- x86 (Intel/AMD 32/64-bit)
- ARM (Cortex-A, Cortex-M3, Cortex-R)
- ARM64 (AArch64)
- PowerPC
- TriCore
- Blackfin
- ColdFire
- Renesas RX
- Texas Instruments C28x

### 2.4 Programming Languages and Development Toolchain

**IDE development features**:
- Multi-language editor (syntax highlighting, intelligent suggestions, input assistants)
- Library Manager
- Device Description File (DDF, Device Description File)
- Project comparison tool (supports comparison of graphical editors)
- Debugging features: breakpoints, variable monitoring, single-step, forced assignment
- Sequence Control
- Online Change
- Scripting API (Scripting Engine)
- Refactoring tools
- Project templates and wizards

**Version control integration**:
- CODESYS Git support (XML export supported since SP17)
- CODESYS SVN support
- Third-party tools: Copia
- Traditionally single-file project storage was used; newer versions support Git-friendly XML export

---

## 3. Feature Overview

### 3.1 Main Function Modules

#### 3.1.1 CODESYS Control (Runtime System)

The core runtime that turns general-purpose computing devices into IEC 61131-3 controllers. Provides:
- User program execution
- I/O management
- Task scheduling
- Communication protocol stack
- OPC UA server
- Safety functions

#### 3.1.2 CODESYS Visualization

CODESYS provides a multi-level visualization solution:

| Product | Description | Deployment method |
|------|------|---------|
| TargetVisu | Local HMI, runs on the display connected to the controller | Controller-local |
| WebVisu | Web-based HMI, accessed through a browser | Web server |
| CODESYS HMI | Standalone HMI project, supports WinCC-style configuration | Windows/Linux |

Visualization characteristics:
- Shares the variable space with IEC 61131-3 applications
- Supports graphical templates and dynamic objects
- Built-in trend charts, alarms, and data logging
- Responsive design (WebVisu supports mobile devices)

#### 3.1.3 CODESYS SoftMotion (Motion Control)

The motion control extension that turns a logic controller into a motion controller:

| Level | Function | Applicable scenarios |
|------|------|---------|
| SoftMotion Light | Single-axis positioning, CIA 402 compatible drives | Simple single-axis motion |
| SoftMotion | Single-axis and multi-axis synchronized motion (electronic cam, electronic gear) | Multi-axis coordinated motion |
| SoftMotion CNC+Robotics | Full CNC and robot control | CNC machine tools, industrial robots |

**Key SoftMotion capabilities**:
- PLCopen MotionControl Part 1/2/4 certified function blocks
- Electronic cam editor (CAM Editor)
- Electronic gear
- Emergency stop, homing, and probe functions
- Position/velocity/torque control modes
- Supports virtual axes and logical axes

**Key CNC+Robotics capabilities**:
- DIN 66025 (G-Code) 3D CNC editor
- Supports line/circular arc/spline/parabola/ellipse interpolation
- Tool Radius Compensation
- Supports multiple kinematics models: gantry, SCARA, parallel robot, 6-axis articulated arm
- PLCopen Motion Part 4 certified function blocks
- 3D visualization (CODESYS Depictor)
- DXF import
- Supports 9-dimensional paths (3 primary interpolation axes + 5 linear additional axes + 3 spline orientation axes)

#### 3.1.4 CODESYS Safety

The safety control system extension, pre-certified by TÜV:

| Level | Standard | Applicable scenarios |
|------|------|---------|
| Safety SIL2 | EN ISO 13849 PL d / IEC 61508 SIL2 | Mobile machinery |
| Safety SIL3 | IEC 61508 SIL3 | Industrial machinery |

- Safety FBD/ST/LD/CFC/UML editor
- Safety runtime isolated from the standard runtime
- Safety data exchange protocol
- TÜV pre-certification test framework
- Optional TI RM48 MCU platform adaptation

#### 3.1.5 CODESYS Fieldbus

Fieldbus configuration and communication support:
- Integrated fieldbus configurator
- Protocol stack library (portable)
- Supports EtherCAT, PROFINET, EtherNet/IP, CANopen, Modbus, etc.
- Driver abstraction layer; changing drivers requires no changes to application code

#### 3.1.6 CODESYS OPC UA

OPC UA communication extension:
- OPC UA Server (built-in)
- OPC UA Client (in the form of an IEC library)
- OPC UA method calls
- OPC UA alarms and conditions (Alarms & Conditions)
- OPC UA PubSub (publish/subscribe)
- Custom information model (Companion Specifications)
- Security policy: Aes128Sha256RsaOaep, Aes256Sha256RsaPSS
- Certified through OPC UA 1.04 (latest certification status to be confirmed)

#### 3.1.7 CODESYS Redundancy

Redundancy control extension:
- Dual-machine hot standby (Hot-Standby)
- Active/passive switching
- Application synchronization
- Status monitoring

#### 3.1.8 CODESYS Automation Server

Cloud platform services:
- Remote device management
- Remote application control (start/stop/reset)
- Certificate management
- File management
- Encrypted communication
- Edge gateway alternative

#### 3.1.9 CODESYS Professional Developer Edition

Professional developer tool set:
- UML modeling (state diagrams, class diagrams)
- Application Composer
- Code analysis tools
- Advanced library management
- Test Manager

### 3.2 Key Workflows/Usage Scenarios

#### Scenario 1: OEM Device Integration
1. The OEM purchases the CODESYS Runtime Toolkit (SDK)
2. Adapt the runtime on the hardware (requires providing the Firmware Platform SDK)
3. The CODESYS team assists with compilation and linking
4. The OEM obtains controller firmware with CODESYS capabilities
5. Optional: customize the IDE brand (CODESYS Application Platform)

#### Scenario 2: Machine Development
1. Download the free CODESYS Development System
2. Select the target hardware (Wago/Beckhoff/third party)
3. Write the control logic using IEC 61131-3 languages
4. Configure I/O and fieldbus
5. Debug (breakpoints/variable monitoring)
6. Deploy to the device

#### Scenario 3: Motion Control Development
1. Configure axes and drives in the device tree
2. Write motion logic using SoftMotion function blocks
3. Optional: write G-Code programs using the CNC editor
4. Debug using visualization templates
5. Commission drives in Online Config Mode

### 3.3 Extension Mechanisms

CODESYS provides multi-level extension capabilities:

1. **Plugin System**
   - Based on the DI (dependency injection) framework
   - Plugin development requires a paid license
   - Can be distributed through the CODESYS Store
   - Revenue sharing model

2. **Library System**
   - Supports encapsulating OOP code as libraries
   - Signed Libraries -- certificate-based
   - Versioned management
   - Online library search and installation

3. **Scripting API**
   - Supports automation tasks
   - Project generation/modification
   - Batch operations

4. **C Code Integration**
   - Integrate C code in IEC 61131-3 applications
   - Through the CODESYS C Code Integration plugin

5. **Device Description File (DDF)**
   - XML format describing device parameters
   - Import into the IDE to use a new device

---

## 4. Current Status and Ecosystem

### 4.1 Current Version and Activity

- **Latest stable version**: CODESYS V3.5 SP21 (released in 2025)
- **Version strategy**: One Service Pack major version per year, with per-component versioning (after SP17)
- **Update cycle**: Since SP17, the core components (CODESYS Essentials) are fixed, and function modules can be updated independently
- **CODESYS go!**: Released in April 2026, a new-generation IDE based on Web technology (Beta stage), will charge after 2028
- **R&D investment**: Continues to grow; the 2025 roadmap shows OPC UA, safety, modularization, and cloud platform as the main directions

### 4.2 User Base

- **IDE registered users**: More than 300,000 worldwide (CODESYS Store registrations)
- **Device manufacturers**: 500+ OEMs provide CODESYS-compatible devices
- **Device types**: 1,000+ different device models
- **Number of devices**: Tens of millions of CODESYS-compatible devices in operation
- **Geographic distribution**: Europe (Germany as the core), China, Asia-Pacific, North America, Middle East

### 4.3 Ecosystem

#### 4.3.1 Hardware Ecosystem

The most distinctive aspect of the CODESYS ecosystem is its **hardware vendor neutrality**:

- 400+ OEM manufacturers license the CODESYS runtime
- 90+ automation companies deeply integrate the CODESYS development environment
- Major brands: Beckhoff (TwinCAT), Wago, Schneider Electric, ABB, Bosch Rexroth, Eaton, Festo, IFM
- Standard platforms: Windows, Linux, Raspberry Pi, PLCnext

#### 4.3.2 Software Ecosystem

- **CODESYS Store**: Official app store, providing libraries, plugins, templates, and SoftPLC
- **OSCAT**: Open Source Community for Automation Technology
- **CODESYS Forge**: Developer community and example code
- **Third-party libraries**: A large number of vendor-provided dedicated libraries (drivers, communication, algorithms)

#### 4.3.3 Training and Certification

- CODESYS official training courses
- Developer workshops (Runtime Toolkit Workshop)
- Online documentation and help system
- Community forums
- Technical blogs (such as Stefan Henneken's blog)

### 4.4 Latest Development Trends

#### 4.4.1 Modular Restructuring (SP17+)

Since SP17, CODESYS has carried out a major architectural refactoring:
- The core was streamlined into "CODESYS Essentials"
- The language editors, fieldbus configurators, and code generators were separated from the core into independent plugins
- Each plugin has an independent version number (4.x.x.x)
- Can be updated independently, without waiting for the annual Service Pack
- Introduced the CODESYS Installer to manage multi-version installations

#### 4.4.2 CODESYS go! (Web-ification)

A new-generation IDE based on Web technology, released in April 2026:
- The back end can run on desktops, servers, the cloud, or even PLCs
- The front end supports any browser (Windows/Linux/Mac)
- Textual project storage (Git-friendly)
- Reuses the CODESYS V3 compiler
- Compatible with CODESYS Control V3
- Initial features are limited and will be expanded step by step

#### 4.4.3 Industry 4.0 / IIoT

- OPC UA continuously enhanced (PubSub, Alarms & Conditions, custom information models)
- MQTT support
- Cloud connectivity (CODESYS Automation Server)
- Google Cloud IoT Core integration
- Edge computing capabilities

#### 4.4.4 Virtualization and Containerization

- Promotion of the virtual PLC (vPLC) concept
- Docker support (Wago PFC200)
- Cloud-native deployment
- Control software running on general-purpose IT hardware

#### 4.4.5 Security Enhancement

- Mandatory user management enablement
- Encrypted communication
- Certificate management
- Signed libraries
- CodeMeter license protection

---

## 5. Market Positioning

### 5.1 Main Application Industries

| Industry | Application scenarios | Market share estimate |
|------|---------|------------|
| Machinery manufacturing (OEM) | Packaging machines, textile machines, printing presses, woodworking machinery | Core market, ~30% |
| Mobile machinery | Agricultural machinery, construction vehicles, material handling | Strong item (IFM, etc.) |
| Building automation | HVAC, lighting, energy management | Important market |
| Process industry | Chemical, pharmaceutical, food and beverage | Medium-to-low share |
| Automotive manufacturing | Production lines, assembly lines | Low share (dominated by TIA Portal) |
| Infrastructure | Water treatment, power | Medium-to-low share |
| Education | Training, teaching, laboratories | Strong item (free IDE) |

### 5.2 Comparison with Competitors

#### 5.2.1 vs Siemens TIA Portal

| Dimension | CODESYS | TIA Portal |
|------|---------|-----------|
| Developer | CODESYS Group (independent) | Siemens (hardware vendor) |
| IDE price | Free | €700-15,000+ |
| Hardware support | 400+ brands | Siemens only |
| Market share | ~15% (400+ brands combined) | ~35-40% (Siemens only) |
| Programming languages | All 5+CFC | All 5 |
| Simulation | Built-in SoftPLC | PLCSIM (separate license required) |
| Motion control | SoftMotion (additional) | SIMOTION (integrated) |
| Safety | SIL2/SIL3 certified | Safety Integrated |
| Version control | Git-friendly XML | Limited (TIA Openness API) |
| Learning curve | Medium | Steeper |
| Main market | OEM/machine manufacturing | Factory automation/process control |
| Global job demand | ~2,500 (USA) | ~10,000 (USA) |

**Relationship**: CODESYS and TIA Portal are in a direct competitive relationship, but each occupies a different market segment. TIA Portal dominates large-scale factory automation and process control, while CODESYS dominates OEM machine manufacturing and mobile machinery.

#### 5.2.2 vs Beckhoff TwinCAT

| Dimension | CODESYS | TwinCAT |
|------|---------|---------|
| Relationship | Upstream platform | Derived from CODESYS + in-house extensions |
| IDE | CODESYS Development System | TwinCAT XAE (Visual Studio Shell) |
| Runtime | CODESYS Control | TwinCAT Runtime (in-house real-time kernel) |
| Hardware | 400+ brands | Beckhoff hardware only |
| Motion control | SoftMotion (additional license) | Built-in NC/CNC |
| Minimum cycle | 50μs (hardware dependent) | <50μs (Beckhoff hardware optimized) |
| Fieldbus | Multiple | Native EtherCAT support |
| HMI | Built-in visualization | No native HMI (third party required) |

**Relationship**: TwinCAT was originally based on CODESYS V2; TwinCAT 3 uses the Visual Studio Shell but retains IEC 61131 compatibility. The two both compete and share a technical lineage. TwinCAT has advantages in high-end motion control scenarios, while CODESYS wins out on hardware flexibility.

#### 5.2.3 vs Rockwell Studio 5000

| Dimension | CODESYS | Studio 5000 |
|------|---------|------------|
| Developer | CODESYS Group | Rockwell Automation |
| Hardware | 400+ brands | Rockwell/Allen-Bradley only |
| IDE price | Free | ~$2,000+ |
| Main market | Europe/Asia | North America |
| Programming languages | Full IEC 61131 | Ladder/ST/FBD/SFC |
| Integrated HMI | Yes | Requires FactoryTalk View |

#### 5.2.4 vs Schneider EcoStruxure Machine Expert

**Relationship**: Schneider Electric's EcoStruxure Machine Expert is itself a branded version based on CODESYS V3. The two have an "upstream" and "branded version" relationship rather than a competitive one.

### 5.3 Summary of Competitive/Complementary Relationships

- **Upstream (SCADA/HMI)**: CODESYS provides built-in visualization, but usually complements SCADA systems (WinCC, Ignition, iFIX)
- **Downstream (fieldbus)**: Supports mainstream fieldbuses and is an important member of the EtherCAT technical group
- **Lateral (cloud/IT)**: Integrates with IT systems through OPC UA and MQTT; the Automation Server provides cloud capabilities

---

## 6. Product Features

### 6.1 Hardware-Independent SoftPLC Concept

CODESYS's most core feature is **decoupling control software from hardware**:

- One IDE can program compatible controllers of any brand
- The runtime can run on Windows PCs, Linux industrial PCs, embedded devices, and Raspberry Pi
- The same project can be deployed to different hardware platforms (recompilation required)
- OEMs can focus on hardware differentiation without repeatedly developing programming environments

The direct analogy for this concept is the Android operating system -- Google provides the Android platform, and Samsung, Xiaomi, and Huawei each manufacture hardware and customize the UI.

### 6.2 Industrial-Standard Status of the IEC 61131-3 Compiler/Runtime

CODESYS's compiler technology is its main technical barrier:

- **Native machine code generation**: Unlike interpreted implementations, the CODESYS compiler generates optimized machine code for each target CPU
- **Multi-platform coverage**: Supports 15+ CPU architectures, making it one of the industry's broadest-coverage IEC 61131-3 compilers
- **Language model centralization**: All editors (LD, FBD, SFC, CFC) convert their input into the ST language model, and the compiler handles it uniformly
- **Compiler version management**: Component-level versioning is used after SP18, providing greater flexibility

### 6.3 Development Experience of Integrated Visualization

CODESYS integrates visualization (HMI) directly into the development environment:

- **TargetVisu**: Runs on the controller's local display, with no additional hardware cost
- **WebVisu**: Accessed through a web browser, with no client installation required
- **Shared variable space**: The HMI directly accesses PLC variables without additional OPC communication configuration
- **Visualization templates**: SoftMotion function blocks come with visualization templates for more intuitive debugging
- **3D visualization**: CODESYS Depictor supports 3D display of CNC/robot motion

### 6.4 Integrated Motion Control and Logic Control

CODESYS integrates logic control and motion control in a single development environment:

- No additional hardware dedicated to motion control is required
- Logic programs and motion programs cooperate within the same task
- Standard PLCopen function blocks reduce the learning cost
- The CNC editor and kinematics transformation libraries cover common robot types

### 6.5 Modularity and Extensibility

- **Plugin architecture**: Almost all functions (editors, compiler back ends, fieldbus configurators) are replaceable plugins
- **Library system**: Encapsulate and reuse IEC 61131-3 code
- **Scripting engine**: Automate development workflows through APIs
- **C code integration**: Use C code in IEC applications

### 6.6 Safety Certification

- TÜV pre-certified safety runtime (SIL2/SIL3)
- Reduces the effort and cost of OEM safety certification
- Safety applications are isolated from standard applications

---

## 7. Reference Value for OpenDIADS

### 7.1 IEC 61131-3 Compiler Architecture and Runtime Design

CODESYS's compiler architecture provides an important reference for the HAL (hardware abstraction layer) runtime design of OpenDIADS:

| CODESYS feature | Reference value for OpenDIADS |
|-------------|---------------------|
| Language Model as the central representation | OpenDIADS may consider a similar design -- unify all editor inputs into an intermediate representation |
| Native machine code generation vs. interpreted execution | OpenDIADS HAL needs to decide whether the runtime uses JIT/interpretation/machine code |
| Compiler front-end/back-end separation | Applicable to OpenDIADS's multi-language strategy (Rust Core + C++ + other languages) |
| Runtime and operating system abstraction layer (OSAL) | Directly corresponds to the OpenDIADS HAL hardware abstraction layer design |

**Key question**: Does OpenDIADS also need programming language support similar to IEC 61131-3? Or should it focus on configuration-based development of the Studio IDE? CODESYS's experience shows that an IEC 61131-3 compiler is a huge engineering investment (decades of accumulation), and OpenDIADS needs to carefully evaluate whether to build it in-house or adopt an existing solution.

### 7.2 Design Patterns of a SoftPLC Development IDE

The design patterns of the CODESYS IDE are worth referencing for the OpenDIADS Studio IDE:

| Design pattern | CODESYS implementation | Reference for OpenDIADS |
|---------|-------------|------------------|
| Plugin architecture | Full plugin-ization based on the DI framework | OpenDIADS Studio may adopt a similar extensible architecture |
| Language model | Editor input is uniformly converted into ST | OpenDIADS may define a unified "device configuration model" |
| Project tree | Device Tree + POU view | Provides reference value for the Studio IDE's project browsing structure |
| Online change | Modify programs at runtime without stopping the machine | A key requirement of industrial control |
| Device description file | DDF format describes device capabilities | Reference significance for OpenDIADS's hardware description file |

### 7.3 Hardware-Independent Runtime Abstraction Layer Design

CODESYS's runtime abstraction layer design is an important reference for OpenDIADS HAL:

- **CODESYS Control Runtime Toolkit** provides an SDK that OEMs use to adapt their own hardware
- The runtime includes: OS abstraction layer, event system, memory management, task scheduling, I/O management
- Supports multiple OSes and CPU architectures through layered abstraction

**Reference for OpenDIADS HAL**:
- The amw (OpenDIADS Middleware) abstraction layer of OpenDIADS HAL can refer to CODESYS's "pluggable communication stack" design
- Communication protocol design between the runtime and the IDE (CODESYS uses its own protocol)
- Device description mechanism (analogous to DDF) -- device capabilities are exposed to the IDE through a description file

### 7.4 Integration of Visualization and Motion Control

CODESYS's approach of integrating visualization directly into the development environment is worth noting:

- **TargetVisu/WebVisu** share the variable space with PLC projects, without additional configuration
- **SoftMotion visualization templates** provide ready-to-use debugging interfaces for motion control function blocks
- **3D visualization** (Depictor) is used for CNC/robot path verification

**Reference for OpenDIADS Studio**:
- Should the IDE have a built-in lightweight HMI designer?
- How should the degree of integration between visualization and runtime debugging be designed?
- Design of the online debugging interface for motion control parameters

### 7.5 OPC UA Integration Strategy

CODESYS's OPC UA implementation strategy provides a reference:

- Built-in OPC UA Server (no additional hardware required)
- OPC UA Client provided in the form of an IEC library
- Supports Alarms & Conditions, Methods, PubSub
- Custom information model (Companion Specifications)

**Reference for OpenDIADS**:
- Should the OpenDIADS Runtime have a built-in OPC UA Server?
- Relationship with the amw abstraction layer -- is OPC UA one of the communication protocols, or a built-in protocol?

### 7.6 Business Model Implications

CODESYS's business model has direct reference value for OpenDIADS:

| Aspect | CODESYS model | Reference for OpenDIADS |
|------|-------------|------------------|
| Free IDE | Lower the barrier, expand the ecosystem | OpenDIADS Studio may consider a free strategy |
| Charged runtime | Per-device licensing, stable revenue | Business model design of the OpenDIADS Runtime |
| OEM customization | Branded versions, royalty model | Does OpenDIADS provide an SDK to device vendors? |
| App store | CODESYS Store revenue sharing | Plugin/library ecosystem planning for OpenDIADS |

### 7.7 Risks to Watch

The development history of CODESYS has also exposed some risks that OpenDIADS should note:

1. **Compiler version fragmentation**: During the transition from SP17 to SP18, compiler version management became complicated, and it was ultimately forced to abandon the unified version number
2. **Runtime compatibility**: A new IDE may not support an old runtime, and an old IDE may be unable to connect to a new runtime
3. **Plugin dependency management**: After modularization, compatibility management between plugins becomes a challenge
4. **Web-ification migration**: The long-term coexistence strategy of CODESYS go! and V3 needs to be observed

---

*Document generation date: 2026-07-13*
*Information sources: CODESYS official website, product data sheets, SP17-SP21 release notes, technical blogs, third-party comparison analyses*
*Information marked "to be confirmed" requires further verification*

## Appendix

### A. Version History

| Version | Release date | Major changes |
|------|---------|---------|
| V2.3 | ~2005 | Previous major version, still has some legacy installations
| V3.0 | ~2010 | Brand-new architecture, introduced the language model and plugin system
| V3.5 SP16 | 2024 | Last non-modularized version
| V3.5 SP17 | 2024 | Major modularization refactoring, introduced the CODESYS Installer
| V3.5 SP18 | 2024 | Removed the compiler version concept, per-component versioning
| V3.5 SP19 | 2024 | Base libraries converted to independent plugin format
| V3.5 SP20 | 2025 | Continuous improvements and optimizations
| V3.5 SP21 | 2025 | Latest version, retains the 4th Edition keywords
| CODESYS go! | 2026-04 | New-generation Web-based IDE (Beta)

### B. Terminology Table

| Term | English | Description |
|------|------|------|
| Runtime system | Runtime System | The software layer that executes PLC programs on the target device
| SoftPLC | SoftPLC | A software-implemented PLC running on general-purpose computing hardware
| Language model | Language Model | The internal data representation of the CODESYS programming language
| Code generator | Code Generator | The component that generates target CPU machine code from the language model
| Device description file | DDF | An XML file describing device capabilities
| Online change | Online Change | Modifying programs without stopping the machine
| Task scheduling | Task Scheduling | Managing the PLC program execution cycle
| Fieldbus | Fieldbus | Sensor/actuator communication network
| OPC UA | Open Platform Communications Unified Architecture | Industrial communication standard
| IEC 61131-3 | -- | International standard for PLC programming languages
| SIL | Safety Integrity Level | Safety integrity level
| TÜV | Technischer Überwachungsverein | German technical inspection association

### C. Reference Links

- CODESYS official website: https://www.codesys.com
- CODESYS Store: https://store.codesys.com
- CODESYS documentation: https://content.helpme-codesys.com
- CODESYS roadmap: https://us.codesys.com/ecosystem/up-to-date/roadmap
- PLCopen: https://plcopen.org

### D. Document Version Information

- Document version: 1.0
- Generation date: 2026-07-13
- Author: researcher-ide (OpenDIADS Team)
- Review status: Draft