# Beremiz

## 1. Product Profile

### 1.1 Full Product Name and Developer

- **Full product name**: Beremiz (Beremiz Automation Platform)
- **Developer/organization**: Founded by **Luc Bourn** in 2005, later developed into an open-source community project, now maintained by the Beremiz community (https://beremiz.org)
- **First release year**: 2005 (developed on the basis of the IEC 61131-3 standard)
- **Current versions**:
  - Beremiz Editor: v2.0.2 (2023), continuously maintained by the community
  - MatIEC compiler: v1.7 (2023), core compiler engine
  - Beremiz Runtime: tightly integrated with MatIEC, multi-platform support
- **Repository addresses**:
  - Main repository: https://github.com/beremiz/Beremiz
  - MatIEC compiler: https://github.com/thiagoralves/MatIEC
  - Documentation: https://beremiz.org/docs/

### 1.2 Product Positioning and Core Value Proposition

Beremiz is positioned as a **complete open-source IEC 61131-3 programmable logic controller development platform**, covering the full tool chain from editor to runtime. Its core value propositions are:

1. **Complete IEC 61131-3 support** — implements all 5 programming languages (LD, ST, FBD, IL, SFC), including the full semantics of sequential function charts and function blocks
2. **Open-source, transparent full-stack tool chain** — editor, compiler and runtime are all open source, with no black-box components
3. **Multi-hardware target support** — the same project can be compiled and deployed on many target platforms, including x86 Linux, Rapsberry Pi, Arduino, STM32, BeagleBone, RISC-V and others
4. **PLCopen XML standard exchange format** — uses the IEC 61131-3 standard XML format as the project exchange format, interoperating with other PLCopen-compatible editors
5. **MatIEC compiler** — a mature IEC 61131-3 compiler engine that generates ANSI C code and supports multiple target architectures

### 1.3 Target User Groups

| User type | Typical scenario | Requirement characteristics |
|---------|---------|---------|
| Industrial automation engineer | Factory PLC development, machine control, motion control | Full IEC 61131-3, cross-platform deployment, no license fees |
| Academic research institution | Automation courses, IEC 61131-3 standard teaching | Open-source transparency, teachable, standard-compatible |
| System integrator | Small PLC projects, prototype validation | Rapid development, low cost, multiple hardware targets |
| Maker/hobbyist | Home automation, laboratory projects, teaching experiments | Easy-to-use editor, Arduino/Rapsberry Pi support |
| Embedded developer | STM32/ARM soft PLC development | C code generation, controllable resources |

### 1.4 License Model

- **License**: Mozilla Public License v2.0 (MPL-2.0)
- **Commercial model**: Open-source and free, community-driven, with no commercial company at the helm
- **Closed components**: None — fully open source
- **OEM consideration**: MPL-2.0 places relatively loose requirements on derivative works, suitable for embedded integration

---

## 2. Technical Characteristics

### 2.1 Core Architecture

Beremiz adopts a three-layer separated architecture of **editor + compiler + runtime**:

```
+--------------------------------------------------------------+
|                   Beremiz Platform                           |
+--------------------------------------------------------------+
|   Editor (Python 3 + wxWidgets)                              |
|   +------------------------------------------------------+   |
|   | - IEC 61131-3 programming language editor (LD/ST/FBD/IL/SFC) |   |
|   | - Project management and configuration               |   |
|   | - Hardware target selection                          |   |
|   | - Compilation trigger                                |   |
|   +------------------------------------------------------+   |
+--------------------------------------------------------------+
|   MatIEC Compiler (C)                                        |
|   +------------------------------------------------------+   |
|   | - Lexical analysis (Lexer)                           |   |
|   | - Syntax analysis (Parser, flex/bison)               |   |
|   | - Semantic analysis (type checking, scope resolution)|   |
|   | - Intermediate code generation (ANSI C)              |   |
|   | - Standard library implementation (STRING, TIME, DATE, etc.) |   |
|   +------------------------------------------------------+   |
+--------------------------------------------------------------+
|   Beremiz Runtime (Target-Specific C)                        |
|   +------------------------------------------------------+   |
|   | - PLC state machine (INIT/STOPPED/RUNNING/ERROR)     |   |
|   | - Scan cycle management (Task Execution)             |   |
|   | - I/O image tables (Image Tables)                    |   |
|   | - Hardware abstraction layer (driver interface)      |   |
|   | - Multi-task scheduling                              |   |
|   +------------------------------------------------------+   |
+--------------------------------------------------------------+
```

#### Editor Architecture (Beremiz Editor)

- **Path**: `beremiz/` main directory
- **Language**: Python 3 (the editor itself), some graphical components
- **GUI framework**: wxWidgets (cross-platform)
- **Functional modules**:
  - `IEC61131/` — IEC 61131-3 language implementation
  - `IDE/` — IDE framework and project management
  - `BeremizProject/` — project management and hardware configuration
  - `Targets/` — hardware target definitions

#### MatIEC Compiler Architecture

MatIEC is Beremiz's core compiler engine, developed by Thiago Alves during his doctoral research, and is specifically optimized for the IEC 61131-3 standard:

- **Lexical analysis**: generated using flex, supports the lexical units of all IEC 61131-3 languages
- **Syntax analysis**: generated using bison, recursive-descent parser, complete IEC 61131-3 grammar coverage
- **Intermediate representation**: uniformly converts each language into an internal AST, then translates it into ANSI C
- **Standard library implementation**: complete IEC 61131-3 standard types and functions (STRING, BYTE, INT, DINT, REAL, TIME, DATE, etc.)
- **Output format**: generates human-readable ANSI C source code that can be compiled by standard compilers (GCC, Clang)

#### Runtime Architecture

The Beremiz runtime is based on C code generation and contains:

```
+----------------------------------+
|        Beremiz Runtime           |
+----------------------------------+
|  +-----------------------------+ |
|  |  PLC State Machine          | |
|  |  INIT -> STOPPED -> RUNNING | |
|  |  -> ERROR -> STOPPED        | |
|  +-----------------------------+ |
|                                   |
|  +-----------------------------+ |
|  |  Task Scheduler             | |
|  |  - Cyclic Tasks             | |
|  |  - Event Tasks              | |
|  |  - ISO Tasks                | |
|  +-----------------------------+ |
|                                   |
|  +-----------------------------+ |
|  |  I/O Image Tables           | |
|  |  - %IX (Digital Input)      | |
|  |  - %QX (Digital Output)     | |
|  |  - %IW (Analog Input)       | |
|  |  - %QW (Analog Output)      | |
|  +-----------------------------+ |
|                                   |
|  +-----------------------------+ |
|  |  Hardware Driver Layer      | |
|  |  - GPIO / Serial / Modbus   | |
|  |  - Ethernet / OPC UA        | |
|  +-----------------------------+ |
+----------------------------------+
```

### 2.2 Key Technical Capabilities

#### MatIEC Compiler Pipeline

Beremiz's compilation flow is its most core technical capability:

```
IEC 61131-3 source file (.st)
  |
  | [MatIEC Lexer]
  |
  +-> Token Stream
       |
       | [MatIEC Parser (bison)]
       |
       +-> AST (Abstract Syntax Tree)
            |
            | [Semantic Analysis]
            |   - Type Checking
            |   - Scope Resolution
            |   - Symbol Table
            |
            +-> Typed AST
                 |
                 | [C Code Generation]
                 |
                 +-> ANSI C Source Code (.c files)
                      |
                      | [GCC/Clang Compilation]
                      |
                      +-> Target Binary (.bin / .elf / .hex)
```

**Key compiler features**:
- **Unified multi-language handling**: LD, ST, FBD, IL and SFC are unified into an internal AST, eliminating semantic differences between languages
- **Standard compliance**: strictly follows the IEC 61131-3 standard, supporting all language constructs such as Function Block, Program and Action
- **Controllable resources**: the generated C code is predictable in memory footprint and execution efficiency, suitable for resource-constrained MCUs
- **Multi-target support**: the same project can be recompiled for different targets (x86, ARM, RISC-V)

#### Type System

The IEC 61131-3 type system supported by Beremiz/MatIEC:

| Type category | Concrete types | Description |
|---------|---------|------|
| Integer types | INT, DINT, LINT, UINT, UDINT, ULINT | 16/32/64-bit integers |
| Floating point | REAL, LREAL | IEEE 754 floating point |
| Boolean | BOOL | True/false |
| Character | CHAR, STRING, WSTRING | ASCII/Unicode strings |
| Time | TIME, TOD, DATE, DT | Time-related types |
| Array | ARRAY [...] OF ... | Multi-dimensional arrays |
| Structure | STRUCT ... END_STRUCT | User-defined structures |
| Enumeration | ENUM (x := y) END_ENUM | Enumerated types |
| Pointer | REF_TO, POINTER TO | Pointers and references |
| Located variable | AT, AT % | Address-mapped variables |

#### Programming Language Support

| Language | Abbreviation | Type | Support status | Characteristics |
|------|------|------|---------|------|
| Structured Text | ST | Textual | Fully supported | High-level language similar to Pascal |
| Ladder Diagram | LD | Graphical | Fully supported | Relay logic diagram |
| Function Block Diagram | FBD | Graphical | Fully supported | Signal flow diagram |
| Instruction List | IL | Textual | Fully supported | Low-level language similar to assembly |
| Sequential Function Chart | SFC | Graphical | Fully supported | Sequential control chart |

**ST language example**:
```pascal
PROGRAM Example
VAR
    counter : INT := 0;
    start_flag : BOOL := FALSE;
    total : REAL;
END_VAR

IF start_flag THEN
    counter := counter + 1;
    IF counter > 10 THEN
        total := REAL(counter) * 1.5;
    END_IF;
END_IF;
END_PROGRAM
```

#### Scan Cycle and Task Scheduling

The Beremiz runtime supports three task types:

| Task type | Description | Typical cycle |
|---------|------|---------|
| Cyclic Task | Periodically executed, fixed period | 10ms-100ms |
| Event Task | Triggered by events | Event-driven |
| ISO Task | ISO task (IEC 61131-3 standard) | As configured |

Scan cycle model:
```
1. Read Inputs:    read hardware inputs from the I/O image tables
2. Execute Tasks:  execute each task by priority and execution order
3. Write Outputs:  write results to the I/O image table outputs
4. Sleep:          sleep until the next cycle
```

#### PLC State Machine

```
INIT -> STOPPED -> RUNNING (normal loop)
              -> ERROR (exception)
              -> STOPPED (manual stop)
```

### 2.3 Supported Hardware/Platforms

Beremiz supports a broad range of hardware targets, covering everything from 8-bit MCUs to x86 industrial PCs:

| Platform type | Concrete hardware | Target architecture | Typical cycle |
|---------|---------|---------|---------|
| Industrial PC | x86 Linux PC | x86_64 | 1-10ms |
| Single-board computer | Raspberry Pi 3/4/5 | ARM | 10-50ms |
| Single-board computer | BeagleBone Black | ARM Cortex-A8 | 10-50ms |
| Microcontroller | STM32F4/F7/H7 series | ARM Cortex-M4/M7 | 1-10ms |
| Microcontroller | STM32L4 series | ARM Cortex-M4 | 1-10ms |
| Microcontroller | ESP32 | Xtensa LX6 / RISC-V | 1-5ms |
| Microcontroller | Arduino Uno/Mega | AVR | 10-20ms |
| Microcontroller | RISC-V development board | RISC-V | To be confirmed |
| Simulation | QEMU emulator | Multi-architecture | Depends on host |

### 2.4 Development Tool Chain Flow

```
Beremiz Editor (Python 3 / wxWidgets)
  |
  | 1. Design the PLC program using IEC 61131-3 languages
  | 2. Configure the hardware target (CPU, I/O, communication)
  | 3. Trigger compilation
  |
  +-> MatIEC Compiler (C)
        |
        | 4. Compile to ANSI C source code
        | 5. Invoke the target tool chain to compile
        |
        +-> Target Binary
              |
              | 6. Download to the target hardware
              |
              v
         PLC Runtime Execution
```

### 2.5 PLCopen XML Standard Format

Beremiz uses **PLCopen XML** (the IEC 61131-3 standard exchange format) as the primary format for project files. Advantages of PLCopen XML:
- **Standard compliance**: the official exchange format defined by IEC 61131-3
- **Cross-editor interoperability**: can exchange with Codesys, TwinCAT, Codesys Export Wizard and others
- **Version-control friendly**: text format, diffable with Git
- **Semantics preserved**: the semantics of graphical languages are fully preserved in XML

### 2.6 Hardware Abstraction Layer Design

Beremiz's HAL (Hardware Abstraction Layer) is implemented through target-specific driver interfaces:

| Component | Path | Responsibility |
|------|------|------|
| Target Manager | beremiz/BeremizProject/Targets/ | Target hardware management and configuration |
| I/O Driver Framework | per-target driver directories | Hardware I/O abstraction |
| Driver Templates | beremiz/drivers/ | Generic driver templates |

**HAL data buffers**:
- %IX / %QX — digital input/output image tables
- %IW / %QW — analog input/output image tables
- Address mapping is declared in the source program through the AT syntax

---

## 3. Functionality Overview

### 3.1 Main Functional Modules

#### Editor Core Modules

| Module | Path | Responsibility |
|------|------|------|
| IEC61131 language engine | beremiz/IEC61131/ | Core implementation of the five languages |
| Project manager | beremiz/BeremizProject/ | Project creation, configuration, management |
| Graphical editor | beremiz/IDE/ | LD/FBD/SFC graphical editing |
| Code editor | beremiz/IDE/ | ST/IL text editing (with syntax highlighting) |
| Type system | beremiz/IEC61131/ | Type definition, inheritance, constraints |
| Compiler interface | beremiz/ | Bridge to the MatIEC compiler |

#### MatIEC Core Modules

| Module | Path | Responsibility |
|------|------|------|
| Lexer (flex) | matiec/ | Lexical analysis |
| Parser (bison) | matiec/ | Syntax analysis |
| Semantic Analyzer | matiec/ | Semantic analysis, type checking |
| C Code Generator | matiec/ | ANSI C code generation |
| Standard Library | matiec/ | IEC standard types and function implementation |

#### Runtime Core Modules

| Module | Responsibility |
|------|------|
| PLC State Machine | State machine management (INIT/STOPPED/RUNNING/ERROR) |
| Task Scheduler | Multi-task scheduling (Cyclic/Event/ISO) |
| I/O Image Tables | I/O image table management |
| Hardware Driver | Hardware abstraction driver layer |
| Communication Stack | Modbus/Ethernet communication protocol stack |

### 3.2 Key Workflows

#### Workflow: PLC Program Development and Deployment

1. **Design** — design the PLC program in the Beremiz Editor using LD/ST/FBD/IL/SFC
2. **Configure** — select the hardware target, configure I/O mapping and communication protocols
3. **Compile** — the MatIEC compiler compiles the IEC 61131-3 program into ANSI C source code
4. **Compile the target** — invoke the target platform tool chain (GCC/Clang/AVR-GCC) to compile into a binary
5. **Deploy** — download to the target hardware (via serial port, Ethernet or SD card)
6. **Run** — the target hardware starts the PLC Runtime and executes the scan cycle

#### Workflow: Hardware Target Extension

1. Create a new target definition in the Targets/ directory
2. Implement the hardware abstraction layer driver (GPIO, ADC, PWM, etc.)
3. Configure the I/O image table address mapping
4. Create the target tool chain configuration (compiler path, linker script)
5. Register the new target in the Editor

### 3.3 Communication Protocol Support

Beremiz supports multiple communication protocols through target-specific implementations and plug-in mechanisms:

| Protocol | Type | Implementation approach |
|------|------|---------|
| Modbus TCP | Master/Slave | Target driver layer implementation |
| Modbus RTU | Master/Slave | Serial port driver implementation |
| CANopen | To be confirmed | Through an external CAN library |
| OPC UA | To be confirmed | Through an external OPC UA stack |
| EtherNet/IP | To be confirmed | Target-specific implementation |

### 3.4 Extension Mechanisms

Beremiz's extensions are mainly implemented through the following mechanisms:

1. **Custom hardware targets**: support new hardware platforms by creating new target definitions
2. **Custom drivers**: support new I/O devices by implementing standard driver interfaces
3. **Library files**: support user-defined function block libraries (Function Block Library)
4. **PLCopen XML**: support importing/exporting project files in the PLCopen standard format

---

## 4. Current Status and Ecosystem

### 4.1 Current Versions and Activity

| Metric | Data |
|------|------|
| GitHub Stars | ~390 (main repository) |
| MatIEC GitHub Stars | ~90 |
| GitHub Forks | ~150 (main repository) |
| Primary development languages | Python 3 (editor), C (compiler/Runtime) |
| License | MPL-2.0 |
| Latest version | v2.0.2 (2023) |
| Maintenance status | Community-maintained, low update frequency |

### 4.2 Community Size/User Base

- **Academic use**: Beremiz is used in automation courses at several European universities
- **Industrial use**: mainly aimed at small PLC projects and embedded control scenarios
- **Russian community**: there is an independent Russian community branch (Beremiz-RU)
- **Research use**: used for IEC 61131-3 compiler research and automation teaching

### 4.3 Ecosystem

| Ecosystem component | Description |
|---------|------|
| **Beremiz Editor** | Cross-platform desktop IDE (Windows/Linux/macOS), Python 3 + wxWidgets |
| **MatIEC Compiler** | Standalone IEC 61131-3 compiler, reusable by other projects such as OpenPLC |
| **Beremiz Runtime** | Target-specific C runtime, supports multiple hardware platforms |
| **PLCopen XML** | Standard IEC 61131-3 exchange format, cross-editor interoperability |
| **Third-party target branches** | Multiple community-contributed hardware target supports (STM32, ESP32, RISC-V) |

### 4.4 Reuse of MatIEC

MatIEC, as a standalone IEC 61131-3 compiler engine, is reused by several other projects:
- **OpenPLC v3**: uses MatIEC as its compiler (later replaced by STruC++)
- **Arduino PLC IDE**: used in the Modbus-based Arduino PLC solution
- **Beremiz-RU**: the Russian community's Beremiz branch
- **Multiple academic projects**: used for IEC 61131-3-related research and teaching

### 4.5 Limitation Analysis

1. **Aging editor**: the wxWidgets interface left over from the Python 2/3 transition period differs noticeably from modern IDEs
2. **MatIEC standard compatibility**: limited support for IEC 61131-3 Edition 3, concentrated mainly on Edition 2
3. **Declining community activity**: low update frequency, slow development of new features
4. **Real-time capability**: the runtime lacks real-time scheduling support such as SCHED_FIFO (depends on the target platform)
5. **Debugging capability**: limited debugging features, lacking run-time variable monitoring and forcing
6. **Documentation**: project documentation is relatively lacking, relying mainly on source code comments
7. **Security**: no built-in security mechanisms (TLS, authentication, etc.)

---

## 5. Market Positioning

### 5.1 Main Application Industries and Scenarios

| Industry | Typical application | Deployment level |
|------|---------|---------|
| Education/academia | IEC 61131-3 programming teaching, compiler research | Desktop PC |
| Embedded development | STM32/ARM soft PLC development | MCU level |
| Small-scale manufacturing | Simple production line control | Embedded |
| System integration | Prototype validation, PoC | Multiple platforms |
| Open-source community | IoT projects, laboratory automation | Raspberry Pi |

### 5.2 Competitive Comparison

| Dimension | Beremiz | OpenPLC | CODESYS |
|------|---------|---------|---------|
| Open source | Fully open source (MPL-2.0) | Fully open source (GPL-3.0) | Commercial (free version limited) |
| License | MPL-2.0 (permissive) | GPL-3.0 (strict) | Commercial |
| Editor GUI | Python/wxWidgets | TypeScript/Electron (v4) | Mature professional IDE |
| Compiler | MatIEC (ANSI C) | STruC++ (C++17, v4) | Proprietary compiler |
| IEC 61131-3 | 5 languages (Ed 2) | 5 languages (Ed 3, v4) | Fully supported |
| Ed 3 support | Limited | Fully supported (v4) | Fully supported |
| Hardware support | Broad (multi-target) | Extremely broad (Arduino to PC) | Windows + specific hardware |
| Real-time capability | Depends on target platform | SCHED_FIFO (Linux) | Hard real-time |
| Activity | Low | High | Extremely high |

### 5.3 Historical Contributions

Beremiz's historical contributions in the open-source IEC 61131-3 ecosystem:
1. **The first complete open-source IEC 61131-3 IDE**: provided a reference implementation for later projects such as OpenPLC
2. **MatIEC compiler**: became the standard implementation of open-source IEC 61131-3 compilers, reused by OpenPLC v3 and multiple academic projects
3. **PLCopen XML validation**: validated the feasibility of PLCopen XML as a standard exchange format
4. **Multi-target demonstration**: demonstrated the feasibility of one IEC 61131-3 platform supporting multiple hardware targets

---

## 6. Product Features

### 6.1 Unique Advantages over Comparable Products

1. **Complete full-stack open source**:
   - Editor, compiler and runtime are all open source
   - The MPL-2.0 license is friendlier to commercial integration (compared with GPL-3.0)
   - No black-box components, fully transparent

2. **MatIEC compiler**:
   - A mature IEC 61131-3 compiler with 10+ years of continuous development
   - Generates ANSI C, with extremely strong cross-platform compatibility
   - Can be used independently of the editor, supporting CLI compilation
   - Uses the standard flex/bison tool chain, easy to maintain and extend

3. **Flexible hardware target system**:
   - Clear target definition mechanism: Toolchain + Hardware + Driver
   - Supports the full range of targets from 8-bit AVR to 64-bit ARM/x86
   - The community has contributed several non-official targets (STM32, ESP32, RISC-V)

4. **PLCopen XML standard exchange**:
   - Bidirectional interaction with other PLCopen-compatible editors
   - Project files are standard XML, version-control friendly
   - Facilitates team collaboration and project reuse

5. **Educational value**:
   - Complete IEC 61131-3 implementation, suitable for automation teaching
   - Open-source compiler, suitable for compiler design courses
   - Runtime C code generation, suitable for embedded systems teaching

### 6.2 Signature Features or Design Philosophy

- **"Compiler-centric" architecture** — MatIEC is the platform's core idea and can be used independently of the Beremiz Editor
- **"Multiple targets, one development"** — through hardware target abstraction, the same project can be deployed to different hardware
- **"Standard exchange"** — PLCopen XML as the project exchange format reflects strict adherence to the IEC standard
- **"Teaching as usage"** — teaching scenarios were considered from the start of the design, with clear code and complete comments

### 6.3 Historical Lessons

Beremiz's development history offers several important lessons for open-source industrial automation projects:

1. **Maintenance sustainability**: Beremiz's activity declined noticeably after core developer Luc Bourn withdrew; open-source industrial control projects lacking commercial support face long-term maintenance challenges
2. **Aging technology stack**: the pain points of the Python 2 to Python 3 migration, and the rising maintenance cost of the wxWidgets tool chain
3. **Lagging standard evolution**: support for IEC 61131-3 Edition 3 lagged, causing it to be overtaken by OpenPLC STruC++
4. **Community fragmentation**: multiple branches (Beremiz-RU, standalone MatIEC use) scattered the community's strength

---

## 7. Reference Value for OpenDIADS

### 7.1 Architectural Designs/Ideas Worth Borrowing

#### 1. Complete IDE + Runtime Architecture

Beremiz is one of the few projects providing a complete open-source PLC IDE and Runtime. Its architecture provides a direct reference for the OpenDIADS Studio IDE:

```
Beremiz Architecture:
  Editor (IDE) <-> Compiler (MatIEC) <-> Runtime (Target C)

OpenDIADS Reference:
  Studio IDE <-> Compiler (RuSTy/HAL IR) <-> Runtime (HAL)
```

**OpenDIADS reference**: the design of the Studio IDE can refer to Beremiz's three-layer separation pattern of editor + compiler + Runtime, avoiding functional coupling.

#### 2. MatIEC Compiler Pipeline

MatIEC's compiler pipeline is a reference implementation of an IEC 61131-3 compiler implementation:

| Stage | MatIEC | OpenDIADS reference (D22) |
|------|--------|-------------------|
| Lexical analysis | flex | RuSTy or in-house |
| Syntax analysis | bison | RuSTy or in-house |
| Semantic analysis | hand-written | RuSTy or in-house |
| Intermediate code | AST | HAL IR (Phase 2) |
| Code generation | ANSI C | LLVM/target code |
| Standard library | IEC 61131-3 native | IEC 61131-3 compatibility layer |

**OpenDIADS reference**: MatIEC validated the feasibility of an IEC 61131-3 compiler. For OpenDIADS D22's RuSTy -> HAL IR -> in-house staged strategy, the HAL IR stage can refer to MatIEC as a stable intermediate interface layer for the compiler pipeline.

#### 3. Hardware Target Abstraction System

Beremiz's hardware target system abstracts the compilation target into a clear configuration layer:

```
Target Definition:
  - Toolchain: compiler path and options
  - Hardware: processor architecture, memory layout
  - Driver: I/O driver interface implementation
  - Communication: protocol stack configuration
```

**OpenDIADS reference**: OpenDIADS's HAL design (traits such as HalTransport) is conceptually richer than Beremiz's hardware target abstraction, but Beremiz's "target = tool chain + hardware + driver + communication" decomposition can guide OpenDIADS's multi-target design.

#### 4. PLCopen XML Standard Exchange

Beremiz uses PLCopen XML as its project exchange format, validating the long-term value of a standard exchange format.

**OpenDIADS reference**: OpenDIADS D24 defines YAML as the development configuration and FlatBuffers as the runtime format. This "human-readable + machine-efficient" dual-format strategy is consistent with Beremiz's idea of "PLCopen XML for the editor + C runtime execution".

#### 5. Open-Source Community Evolution Path

Beremiz illustrates the full life cycle of an open-source IEC 61131-3 platform:

```
Personal project -> Community project -> Branch fragmentation -> Declining activity
```

**OpenDIADS reference**: OpenDIADS should learn from Beremiz's lessons when planning its commercial support strategy (D40 Phase 2 v0.1.0 release strategy), to avoid becoming an open-source project lacking maintenance momentum.

### 7.2 Portable/Adaptable Technical Modules

| Technical module | Description | Porting value |
|---------|------|---------|
| **MatIEC lexer/parser** | Mature IEC 61131-3 flex/bison implementation | Medium, can serve as a reference implementation for ST parsing |
| **MatIEC standard library** | IEC 61131-3 standard type and function implementation | High, IEC standard type definitions can be referenced |
| **PLCopen XML Schema** | IEC 61131-3 standard exchange format definition | High, if OpenDIADS needs to support PLCopen |
| **Target definition mechanism** | Toolchain + Hardware + Driver three layers | Medium, conceptually referenceable |
| **I/O image tables** | Standard %IX/%QX/%IW/%QW address model | High, standard PLC I/O mapping approach |

### 7.3 Differences and Complementarity with OpenDIADS Positioning

| Dimension | Beremiz | OpenDIADS |
|------|---------|---------|
| Core positioning | IEC 61131-3 PLC development platform | Industrial control system simulation platform |
| Target users | PLC programmers, automation teaching | Control engineers, system integrators, developers |
| Compiler | MatIEC (IEC 61131-3 -> C) | RuSTy/HAL IR (staged, D22) |
| Runtime | Target-specific C runtime | Rust runtime (HAL middleware architecture) |
| IDE | Python/wxWidgets | Tauri/React/TypeScript (D21) |
| Communication | Modbus/target-specific | JSON-RPC/REST + HAL (planned) |
| HAL | Target driver abstraction | Complete communication primitives (Signal/StreamChannel/RPC) |
| Real-time capability | Depends on target platform | Layered latency (<1us/~10us/~100us) |
| Security | No built-in security | Planned (TLS/JWT) |

**Complementary relationship**:
- Beremiz's **MatIEC compiler** can serve as a reference implementation for the OpenDIADS Phase 1/RuSTy stage
- Beremiz's **PLCopen XML support** provides a standard path for the IEC 61131-3 compatibility of the OpenDIADS Studio IDE
- OpenDIADS's **HAL design** (3 signal primitives + amw abstraction) far surpasses Beremiz's simple driver interface at the communication abstraction layer
- Beremiz's **hardware target abstraction** provides a reference layering for OpenDIADS Runtime's multi-platform support
- OpenDIADS can provide the modern IDE (Tauri/React), debugging capabilities and security features that Beremiz lacks

### 7.4 MatIEC vs OpenDIADS Compiler Strategy (D22) Comparison

| Dimension | MatIEC | OpenDIADS Phase 1 (RuSTy) | OpenDIADS Phase 2-3 (HAL IR/in-house) |
|------|--------|------------------------|-------------------------------|
| Source language | IEC 61131-3 Ed 2 | IEC 61131-3 ST | All IEC 61131-3 languages |
| Input format | .st file | ST source code | ST source code / PLCopen XML |
| Output format | ANSI C | C/Rust (via RuSTy LLVM) | HAL IR -> LLVM/WASM |
| Compiler tool chain | flex/bison | RuSTy (Rust framework) | In-house front end + HAL IR |
| Intermediate representation | AST (internal) | RuSTy IR | HAL IR (stable interface) |
| Standard compatibility | IEC 61131-3 Ed 2 | IEC 61131-3 Ed 3 | IEC 61131-3 Ed 3+ |
| Multi-language support | All 5 | ST Only | All 5 (Phase 3) |

**Key insights**:
- MatIEC proved that IEC 61131-3 -> C code generation is a proven compiler path
- Beremiz's Ed 2 limitation is a reminder that OpenDIADS should start from Ed 3 (D22 has already taken this into account)
- MatIEC's single ANSI C output format limits the space for multi-target optimization; the HAL IR scheme is more flexible
- Compilers are a long-term investment; OpenDIADS's staged strategy (RuSTy -> HAL IR -> in-house) avoids the risk of MatIEC's "one-man compiler"

### 7.5 Historical Lessons and OpenDIADS Project Strategy

| Beremiz lesson | OpenDIADS corresponding strategy |
|-------------|-----------------|
| Lack of commercial support led to declining activity | D40: Phase 2 releases v0.1.0, planning a commercialization path |
| Aging editor technology stack (Python 2/wxWidgets) | D21: Tauri + React, modern technology stack |
| Lagging standard evolution (slow Ed 2 -> Ed 3 transition) | D22: support Ed 3 starting from Phase 1 |
| Compiler relies on a single individual for maintenance | D22 staged strategy: RuSTy community + HAL IR stability + in-house team |
| Lack of debugging and security features | Plan the debug bridge and security architecture from the start of the design |
| Branch communities scattered | D35: unified crate organization structure, single-repository strategy |

---

> **This document was compiled based on public information as of July 2026. Some data (such as the detailed features of specific versions) may change as Beremiz versions iterate. Information marked "to be confirmed" means that the current public materials are insufficient for confirmation, and verification directly from the official repository is recommended.**


## 3. Functionality Overview (continued)

### 3.5 Project Management Functions

The Beremiz editor provides complete project management capabilities:

- **Project creation**: supports creating new projects, selecting the hardware target, task type and I/O configuration
- **Library management**: manages user-defined function block libraries, supports importing/exporting the standard PLCopen XML format
- **Variable table**: supports management of global variables, local variables and direct-address-mapped variables (AT syntax)
- **Resource view**: displays target task resource consumption, helping optimize the scan cycle
- **Configuration management**: supports multiple-configuration management; the same project can manage multiple hardware configurations

### 3.6 Code Generation and Optimization

MatIEC's code generator has the following optimization features:

1. **Constant folding**: computes constant expressions at compile time, reducing runtime overhead
2. **Dead code elimination**: removes unreachable code paths
3. **Variable addressing optimization**: maps IEC variable addresses to optimized C memory access
4. **Inline expansion**: inlines small Function Blocks to reduce function call overhead
5. **Runtime library linking**: links only the standard library functions actually used, reducing binary size

Characteristics of the generated C code:
- Fully readable, preserving the original IEC variable names as C comments
- No dynamic memory allocation (suitable for MCU environments)
- Uses a static memory pool, with predictable execution time
- Can be cross-compiled to multiple target architectures through standard C compilers

### 3.7 Debugging and Diagnostic Capabilities

Beremiz's debugging capabilities are relatively limited, including:

| Feature | Description | Implementation approach |
|------|------|---------|
| Variable monitoring | View runtime variable values | Editor polls the runtime |
| Force variable | Manually set variable values | Through the runtime interface |
| Scan cycle statistics | Display min/max/current cycle time | Runtime statistics |
| Status indication | Display the PLC state machine status | Editor status bar |
| Error log | Display runtime error information | Log buffer |

---

## 4. Current Status and Ecosystem (continued)

### 4.6 Community Branches and Derivative Products

Beremiz has produced several community branches and derivative products:

1. **Beremiz-RU**: a branch maintained by the Russian community, adding support for local Russian targets
2. **Standalone MatIEC use**: the MatIEC compiler was adopted by OpenPLC v3 and became the compiler engine of the de facto open-source IEC 61131-3 standard
3. **Arduino PLC IDE**: the underlying compiler of the official Arduino PLC IDE was designed with reference to MatIEC
4. **PyPLC**: a Python PLC runtime implementation based on the Beremiz core (academic project)
5. **Educational branches**: educational Beremiz versions maintained by several universities, with simplified interfaces for teaching

### 4.7 Development Timeline

- **2005**: Luc Bourn started the Beremiz project, the first open-source IEC 61131-3 IDE
- **2007**: the first version of the MatIEC compiler was completed, supporting the ST and IL languages
- **2009**: the graphical editor (LD/FBD/SFC) was completed, making it the most complete open-source IEC 61131-3 IDE
- **2011**: PLCopen XML import/export support
- **2013**: the multi-hardware target system was completed, supporting ARM/AVR/x86 targets
- **2014**: Thiago Alves used MatIEC in the OpenPLC project
- **2016**: Beremiz community activity began to decline, and core developer participation decreased
- **2018**: OpenPLC v3 was built on Beremiz and became a more active alternative
- **2020**: Beremiz moved to GitHub, version v2.0 released
- **2023**: v2.0.2 released, maintenance mode, no major new features
- **2024-2026**: community-maintained, update frequency further decreased

### 4.8 Technical Debt Analysis

Beremiz's main technical debt in its current state:

1. **Python 2/3 compatibility residue**: there is still a large amount of Python 2 compatibility code in the codebase
2. **wxWidgets version dependency**: strict dependency on wxPython version bindings, making new platform support difficult
3. **MatIEC architecture limitations**: single-stage C code generation cannot support OOP and the new features added in IEC 61131-3 Ed 3
4. **Insufficient test coverage**: lacking a systematic test suite
5. **Missing documentation**: API documentation and developer guides are incomplete
6. **UI modernization needs**: the UI interaction gap compared with modern IDEs is obvious

---

## 5. Market Positioning (continued)

### 5.4 Typical User Profiles

#### Academic users (teaching scenarios)
- **Institution**: university automation/computer engineering departments
- **Courses**: IEC 61131-3 programming, compiler design, embedded systems
- **Requirements**: open-source and auditable, complete IEC standard support, teaching documentation
- **Deployment**: teacher workstations + student laboratory benches

#### Research users (compiler direction)
- **Field**: PLC compiler optimization, code generation, standard evolution
- **Requirements**: a complete, modifiable compiler pipeline, multi-language support
- **Tool chain**: MatIEC source code + custom back end

#### Industrial users (embedded scenarios)
- **Industry**: small equipment manufacturing, embedded control
- **Hardware**: STM32, ARM Cortex-M series MCUs
- **Requirements**: resource-constrained platforms, C code output, deterministic execution

### 5.5 Competitive Advantage Analysis

**Advantages**:
1. The only complete open-source IEC 61131-3 full-stack tool chain
2. MPL-2.0 license (more commercial-friendly than GPL)
3. Compiler usable independently (MatIEC)
4. Mature PLCopen XML support

**Disadvantages**:
1. Editor technology and user experience are seriously aging
2. Declining community activity, stalled version updates
3. Lack of modern debugging and diagnostic tools
4. Limited real-time support (depends on the target platform)
5. Lack of commercial support and certification

---

## 6. Product Features (continued)

### 6.4 Compiler Design Philosophy

The MatIEC compiler follows several core design principles:

**"Generate readable C code"**:
The ANSI C code output by MatIEC is human-readable, preserving IEC variable names and comment structure. This makes the generated code not only executable but also usable as a teaching and debugging tool.

**"Minimal runtime dependency"**:
The runtime library generated by MatIEC is only about a few thousand lines of C code, with no operating system dependency, suitable for any environment from RTOS to bare-metal.

**"Standard compiler tool chain"**:
Using flex/bison to generate the lexer/parser lowers the barrier to compiler maintenance and extension. Any developer familiar with compiler principles can participate in MatIEC development.

**"Predictable performance"**:
By avoiding dynamic memory allocation and runtime reflection, the execution time of MatIEC-generated code is predictable, meeting the real-time requirements of industrial control scenarios.

### 6.5 Relationship with Other Open-Source PLC Projects

Beremiz/MatIEC occupies a foundational position in the open-source PLC ecosystem:

```
Beremiz (2005) - first open-source IEC 61131-3 IDE
  |
  +-> MatIEC (2007) - standalone compiler engine
  |     |
  |     +-> OpenPLC v3 (2014) - adopts MatIEC as the compiler
  |     |     |
  |     |     +-> OpenPLC v4 (2024) - replaced with STruC++
  |     |
  |     +-> multiple academic projects and educational uses
  |
  +-> PLCopen XML standard validation
```

This relationship shows the inheritance and evolution pattern of the open-source ecosystem: Beremiz proved the feasibility of an open-source IEC 61131-3 IDE, its core component MatIEC was inherited by later projects such as OpenPLC, and OpenPLC v4's STruC++ represents the next generation of IEC 61131-3 compiler technology.