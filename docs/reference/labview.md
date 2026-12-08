# NI LabVIEW — Pioneer of Graphical Programming and Virtual Instrumentation

> **Pioneer of G Language (Graphical Language) graphical programming and de-facto standard in the industrial test/measurement domain**
> Developer: National Instruments (NI, now part of Emerson, acquired 2023)
> First release: 1986 (Macintosh platform) | Current version: LabVIEW 2025 Q1
> License: commercial license (including Community Edition free non-commercial version)
> Website: ni.com/labview

---

**📜 Historical reference** — The NXG version was discontinued in 2021, and NI returned to classic LabVIEW. This analysis covers the classic version and the architectural legacy of NXG.
## 1. Product profile

### 1.1 Company background and historical evolution

NI (National Instruments) was founded by James Truchard (Jeff Kodosky and Bill Nowlin in 1976 in Austin, Texas, USA. All three had worked at the Applied Research Laboratories of the University of Texas at Austin. The company initially focused on GPIB (General Purpose Interface Bus, IEEE 488) interface board development, providing standardized hardware connection solutions for instrument control.

LabVIEW (Laboratory Virtual Instrument Engineering Workbench) was born from a key insight by Jeff Kodosky in 1983: traditional text programming languages had too high a barrier for test and measurement engineers, and a more intuitive programming paradigm was needed. He proposed the concept of "Dataflow Programming" — the execution order of a program is determined by the flow of data between nodes, rather than by sequential execution of text. This approach naturally fits the workflow of signal processing and data acquisition.

**Version evolution history**:

| Version | Year | Key changes and significance |
|---------|------|------------------------------|
| LabVIEW 1.0 | 1986 | First release on Macintosh, introduced graphical programming concepts and the VI (Virtual Instrument) architecture. Mac platform only |
| LabVIEW 2.0 | 1990 | Added compile-execute capability, significantly improving execution performance (from interpreted execution to compiled execution) |
| LabVIEW 2.5 | 1992 | First Windows release (Windows 3.1), cross-platform expansion began |
| LabVIEW 3.0 | 1993 | Introduced Application Builder (can be independently packaged as executable files) and VI Server |
| LabVIEW 4.0 | 1996 | Introduced multithreaded execution, ActiveX support, professional edition development system |
| LabVIEW 5.0 | 1998 | Introduced VI Analyzer, Event Structure (event structure, greatly improving UI programming experience), DataSocket |
| LabVIEW 6i | 2000 | First Linux support, introduced 3D graphical controls, references mechanism |
| LabVIEW 7 Express | 2003 | Introduced Express VI (fast VI), supporting FPGA targets, PDA targets, Real-Time targets |
| LabVIEW 8.0 | 2005 | Introduced Project management tools, Shared Variables, MathScript (textual math programming integration) |
| LabVIEW 8.6 | 2008 | Introduced object-oriented programming (LVOOP, LabVIEW Object-Oriented Programming), Cleanup Diagram |
| LabVIEW 2009 (version numbering reform)| 2009 | Changed from version numbers to year naming. Introduced MathScript RT, Parallel For Loops, Streaming Data |
| LabVIEW 2010 | 2010 | NI Vision Builder AI integration, Actor Framework introduced (message-driven concurrency architecture) |
| LabVIEW 2014 | 2014 | Introduced DQMH (Delacor Queued Message Handler), enhanced asynchronous calls |
| LabVIEW 2016 | 2016 | Introduced Channel Wires (simplified dataflow wiring), Python Integration Node |
| LabVIEW 2017 | 2017 | Introduced VIM (VI Macros, compile-time polymorphic VI), Malleable VIs |
| LabVIEW NXG 1.0 | 2017 | NXG (Next Generation) released — brand-new IDE, .NET interop support, WebVI |
| LabVIEW NXG 5.0 | 2021 | Final NXG version, NI announced the end of the NXG roadmap, returning to classic LabVIEW |
| LabVIEW 2021 | 2021 | Classic LabVIEW roadmap continued, NXG features gradually migrated back (Interface support, Web Module) |
| LabVIEW 2022 Q3 | 2022 | Quarterly release model started, enhanced Python interoperability, gRPC support |
| LabVIEW 2023 Q1 | 2023 | Emerson completed acquisition of NI ($8.2 billion all-cash transaction), NI became Emerson's Test & Measurement business segment |
| LabVIEW 2024 Q3 | 2024 | New .NET-based front panel technology, enhanced Python integration, Interface classes mature |
| LabVIEW 2025 Q1 | 2025 | Latest version, continued quarterly release cadence, emphasis on integration with the Emerson automation ecosystem |

**Interpretation of key historical nodes**:

LabVIEW 1.0 supported only the Macintosh platform, which was revolutionary in 1986 — the Mac's graphical interface provided natural soil for LabVIEW's dataflow programming. It was not until 1992 (v2.5) that it expanded to Windows, by which time Windows 3.1's graphical capability was sufficient to support LabVIEW's front panel rendering.

The LVOOP of 2008 was LabVIEW's most important programming model upgrade. Before object-oriented programming was introduced, LabVIEW code reuse relied mainly on sub-VIs and functional templates. LVOOP, through classes, inheritance, and dynamic dispatch, gave graphical programming a modular structure of modern software for the first time.

NXG in 2017 was NI's biggest strategic bet ever — an attempt to replace the classic LabVIEW with 30 years of history with a brand-new IDE. However, NXG caused huge controversy in the community: although the new IDE was more beautiful and modern, it lacked a large number of classic LabVIEW features (poor toolchain package compatibility, slow migration of third-party drivers, community accustomed to the classic IDE). In 2021, under strong feedback from customers and the community, NI announced the termination of the NXG development roadmap and returned to classic LabVIEW. This event is a classic "Second System Effect" case in the industrial software field.

In 2023 Emerson acquired NI for $8.2 billion, marking one of the largest consolidation events in the test and measurement industry. NI transformed from an independent public company into part of Emerson's Test & Measurement business. The industry's general focus on this acquisition is whether open-source alternatives (such as Python + PyVISA) will gain more room for development as a result.

### 1.2 Core concept: Virtual Instrumentation

LabVIEW's core philosophy is "Virtual Instrumentation" — replacing traditional physical instruments with software, thereby achieving flexible definition of functions, automated control, and unlimited possibilities of data processing.

A typical LabVIEW application is called a VI (Virtual Instrument), and each VI consists of three core components:

1. **Front Panel**: the user interface, containing controls (Controls = inputs, such as knobs, buttons, numeric boxes) and indicators (Indicators = outputs, such as graphs, numeric displays, LED lamps). The front panel simulates the operation panel of a physical instrument.

2. **Block Diagram**: the source code (graphical code), containing function nodes, wires, structures (loops, conditions), and the terminals of controls/indicators. The block diagram is the core of dataflow programming — the wires between nodes define the direction of data flow and the execution order of the program.

3. **Connector Pane**: defines the input/output interface of the VI. When the VI is used as a sub-VI (SubVI), the connector pane is similar to a function signature — specifying which front panel controls are used as input parameters and which indicators as output parameters.

This three-layer separation design is the most fundamental architectural difference between LabVIEW and text programming languages: in text languages, GUI code and logic code are created in the same file through API calls, whereas LabVIEW builds UI, logic, and interface definition into the programming paradigm itself.

### 1.3 Dataflow Programming model

LabVIEW's execution model is based on dataflow rather than control flow. Core principles:

- **Data availability drives execution**: each node (function, sub-VI, structure) on the block diagram executes only when the data on all its input terminals is available. This naturally implements implicit parallelism — multiple nodes without data dependencies can execute simultaneously.
- **Wires are dependencies**: wires are not only data transmission channels but also definers of execution order. Data flows from source nodes to target nodes, forming an implicit dependency graph.
- **Parallelism supported naturally**: unlike traditional text languages which require explicit thread creation, the LabVIEW compiler automatically identifies parallelizable nodes in the block diagram and assigns them to execution threads of multi-core CPUs.

**Key comparison with text programming languages**:

| Feature | LabVIEW (dataflow) | Text language (control flow) |
|---------|--------------------|------------------------------|
| Execution order definition | Wires define data dependencies | Statement order defines control flow |
| Parallelism implementation | Implicit (compiler automatically identifies parallelizable nodes) | Explicit (async/await, pthread, Task Parallel Library) |
| Loop implementation | While Loop / For Loop structure frames (code inside the frame repeated) | while / for statements |
| Conditional branching | Case Structure (structure frame, selects which sub-frame to execute based on input) | if-else / switch statements |
| State management | Shift Register (register node on the edge of the loop structure frame, storing values passed between loop iterations) | local variables, member variables |
| Code reuse | Sub-VI (SubVI, equivalent to a function call) | function/method calls |

The dataflow model is particularly suitable for the following scenarios:
- Data acquisition and signal processing (signal flow naturally maps to dataflow)
- Test sequence automation (state machine architecture)
- Real-time control (deterministic loop execution)
- Parallel measurement (multiple channels acquired simultaneously)

### 1.4 Product line panorama

NI built a complete product ecosystem around LabVIEW:

| Product/module | Positioning | Key features |
|----------------|-------------|--------------|
| **LabVIEW Base** | Basic development system | Core G language programming, data acquisition, basic analysis |
| **LabVIEW Full** | Full-function development system | Adds object-oriented programming, DLL calls, mathematical analysis |
| **LabVIEW Professional** | Professional development system | Adds Application Builder (exe generation), source code control, advanced debugging |
| **LabVIEW Real-Time Module** | Real-time module | Runs on NI RT controllers (PXI, CompactRIO), providing deterministic real-time execution |
| **LabVIEW FPGA Module** | FPGA module | Compiles LabVIEW graphical code into FPGA bitstreams, hardware parallel execution |
| **LabVIEW NXG** | Next-generation IDE (discontinued) | Brand-new IDE architecture, WebVI, .NET interop |
| **G Web Development Software** | Web-based development tool | Based on LabVIEW NXG Web technology, building Web-based HMI and test interfaces |
| **TestStand** | Test management software | Test sequence orchestration, result management, multi-language calls (LabVIEW/C#/Python) |
| **VeriStand** | Real-time testing and simulation | Hardware-in-the-Loop (HIL) simulation configuration environment |
| **FlexLogger** | Programming-free data logging | Configuration-based data acquisition and logging without writing code |
| **InstrumentStudio** | Interactive instrument control | Multi-instrument parallel control, debugging and measurement panels |
| **DIAdem** | Data processing and analysis | Post-processing, analysis and report generation of large-scale measurement data |
| **SystemLink** | System management platform | Device management, software deployment and data management of distributed test systems |

### 1.5 Hardware ecosystem

One of LabVIEW's greatest advantages is deep integration with the NI hardware platform:

| Hardware platform | Positioning | Typical scenarios |
|-------------------|-------------|-------------------|
| **PXI/PXIe** | Modular instrument platform | High-channel-count automated testing, semiconductor testing, aerospace verification |
| **CompactRIO (cRIO)** | Embedded real-time/FPGA controller | Machine control, state monitoring, industrial edge computing |
| **CompactDAQ (cDAQ)** | USB/Ethernet data acquisition | General data acquisition, laboratory measurement, portable testing |
| **USB DAQ** | Plug-and-play data acquisition | Low-channel-count fast measurement, educational experiments |
| **GPIB/USB/PCI instrument control** | Traditional instrument connection | Connecting standalone benchtop instruments (spectrum analyzers, oscilloscopes, source meters) |
| **PXI FPGA (FlexRIO)** | Customized hardware processing | High-speed ADC/DAC, custom protocol implementation, radar/communication SDR |
| **VXI/VME** | Military/aerospace chassis system | Defense electronics testing, space system verification (traditional platform, gradually replaced by PXI) |

### 1.6 Current status and community

As of 2026:

- **License model**: commercial license (charged by development system tier + toolchain package add-on modules). Since 2020, Community Edition (free non-commercial use) is provided, greatly lowering the learning barrier
- **Community size**: about several million LabVIEW users worldwide. The NI official forum is active, and LAVA (LabVIEW Advanced Virtual Architects) is the most active third-party community
- **Certification system**: CLAD (Certified LabVIEW Associate Developer), CLD (Certified LabVIEW Developer), CLA (Certified LabVIEW Architect), CTD (Certified TestStand Developer)
- **LabVIEW Tools Network**: over 2,000 third-party toolchain packages and plugins, covering professional fields (automotive diagnostics, audio testing, RF testing, etc.)
- **NIWeek / NI Connect**: annual developer conference (renamed Emerson Exchange Test & Measurement after acquisition by Emerson)

### 1.7 Relationship positioning with OpenDIADS

LabVIEW's reference value for OpenDIADS lies mainly in:
- **Graphical programming paradigm**: LabVIEW's dataflow programming is the most successful industrial graphical programming implementation. OpenDIADS Studio IDE needs to consider whether to support similar visual control logic orchestration — this has reference value compared with the FBD/LD/SFC graphical languages of IEC 61131-3
- **Hardware abstraction pattern**: LabVIEW's DAQmx driver layer provides abstraction from physical hardware to programming interface — the "configure channel → read/write VI" pattern is consistent with OpenDIADS HAL's "Signal read/write direction" concept
- **Real-time and FPGA**: LabVIEW RT/FPGA modules verified the feasibility of the "unified programming language + different execution targets" pattern (this pattern is also a reference for OpenDIADS D19 multi-language strategy — Rust core unifies different layers)
- **Second system lesson**: the failure of LabVIEW NXG provided a key warning for OpenDIADS — the risk and cost of rewriting a large industrial software platform

Reference value score: ⭐⭐⭐⭐ (4/5)

---

## 2. Technical characteristics

### 2.1 G language programming model

LabVIEW's programming language is called G (Graphical Language). Unlike text languages, the syntactic elements of the G language are not keywords and punctuation but icons, wires, and structure frames.

**Core syntactic elements**:

1. **Nodes**: function VIs, sub-VIs, Express VIs. Each node has input terminals and output terminals. Nodes are consumers of dataflow (read inputs) and producers (generate outputs).

2. **Wires**: colored lines connecting the input/output terminals of each node. The color of a line represents the data type (blue = integer, orange = floating point, green = Boolean, pink = string, purple = path, etc.). The thickness of a line represents the data dimension (thin line = scalar, thick line = array).

3. **Terminals**: the representation of front panel controls and indicators on the block diagram. The terminals of controls (inputs) appear on the block diagram as icons "with a border", and indicators (outputs) appear as icons "without a border".

4. **Structures**: frame structures that control the execution flow, including:
   - While Loop (loop frame, similar to a while loop)
   - For Loop (loop frame, similar to a for loop, automatically iterating by the number of array elements or a fixed number of times)
   - Case Structure (conditional structure frame, similar to switch/case)
   - Event Structure (event structure frame, similar to the event handling loop in event-driven GUI programming)
   - Sequence Structure (sequence structure frame, forcing serial execution — Flat Sequence represents flat sequential frames, Stacked Sequence stacks each frame in the same area)
   - Formula Node (formula node, writing mathematical expressions in a C-like language inside the frame)
   - MathScript Node (textual math node, using .m file scripts for mathematical computation)
   - Timed Loop (timed loop, supporting precise cycle time control and multiple execution modes)
   - Diagram Disable Structure (conditional disable structure, compile-time conditional code exclusion)

5. **Shift Register**: a small node on the boundary of the loop structure. The left side outputs the value of the previous iteration, and the right side inputs the value of the current iteration. This is the core mechanism for maintaining state between loop iterations in LabVIEW.

6. **Feedback Node**: a simplified representation of the Shift Register — a single node forming a feedback loop on the wire. Used to implement single-wire feedback for iterative algorithms (such as IIR filters).

7. **Property Node / Invoke Node**: programmatically access the properties and methods of controls/VIs, equivalent to property access and method calls in text languages.

### 2.2 Core programming patterns

The LabVIEW community, after 30+ years of development, has formed a variety of mature architecture patterns:

**1. State Machine pattern**:
The most basic and most commonly used architecture. A While Loop contains a Case Structure, and the Shift Register passes the current state enumeration. Each case executes the operation of a specific state and returns the next state. Suitable for test sequences, simple device control, and process orchestration.

```
State machine pseudocode (block diagram logic):
While Loop (condition stop = stop when stop event received is True)
  → Case Structure (input = current state passed in by Shift Register)
    → "Initialization state" case: initialize hardware → next state = "Run state"
    → "Run state" case: acquire data → next state = "Data processing state"
    → "Data processing state" case: analyze data → next state = "Run state" (loop)
    → "Stop state" case: close hardware → condition stop set to True
```

**2. Producer-Consumer pattern**:
Two parallel loops communicate through a queue. The producer loop is responsible for event handling and data acquisition (high priority, non-blocking), and the consumer loop is responsible for data processing and display (low priority, can be queued). This is the most standard solution in LabVIEW for handling the "fast acquisition/slow processing" scenario.

**3. Queued Message Handler (QMH, Queued Message Handler)**:
A specialization of the producer-consumer pattern. Each loop receives messages (strings or enums) through a queue and executes the corresponding operation according to the message type. QMH is the most versatile architecture pattern in LabVIEW — almost all medium-to-large projects requiring extensibility and modularity are based on it.

**4. Delacor Queued Message Handler (DQMH, Delacor QMH)**:
The QMH framework officially recommended by NI (developed by Delacor and later adopted by NI). Based on LVOOP and the Actor pattern, each DQMH module is an independent asynchronous module with its own message processing loop and external event broadcasting. It is the mainstream architecture choice for current large LabVIEW projects.

**5. Actor Framework (AF)**:
NI's official message-driven concurrency architecture. Each Actor is an independently running VI (with its own message queue and state), and Actors communicate by sending/receiving messages. AF is suitable for extremely complex applications (such as satellite ground station test systems), but the learning curve is extremely steep. The community debate about AF versus DQMH continues to this day — it is generally considered that DQMH is more suitable for most practical projects.

### 2.3 LabVIEW compiler and execution engine

LabVIEW's compilation and execution process is fundamentally different from text languages:

**Compilation process**:
1. The user clicks the "Run" button (▶) in the IDE
2. The LabVIEW compiler converts all block diagram VIs into an intermediate representation (DFIR, DataFlow Intermediate Representation)
3. DFIR, after optimization (dead code elimination, common subexpression elimination, loop optimization), generates machine code
4. The generated machine code executes in the LabVIEW Runtime Engine

**Key features**:
- **Just-in-time compilation (JIT-like)**: every time Run is clicked after a modification, it recompiles (not AOT and not typical JIT). Frequent compilation in development mode, but AOT compilation for the final EXE build
- **Automatic multithreading assignment**: the execution engine automatically assigns independent parallel nodes to different threads. The LabVIEW Execution System maintains a thread pool
- **Deterministic execution**: on Real-Time systems, LabVIEW compiles into deterministic code (no dynamic memory allocation, no garbage collection, pre-allocated loop structures)
- **Cross-platform opacity**: LabVIEW compiled code is binary VI (.vi files and .rtexe real-time executable files), not generating human-readable intermediate code
- **Type propagation**: terminal types propagate forward through wires. The LabVIEW compiler performs strict type checking — data type mismatch causes a compilation error (Broken Wire), and it cannot run

### 2.4 LabVIEW Real-Time (RT) module

LabVIEW Real-Time enables LabVIEW programs to run on RT operating systems (Phar Lap ETS or NI Linux Real-Time) and dedicated hardware (PXI controllers, CompactRIO), providing deterministic real-time execution.

**Architecture features**:
- **RT operating system**: NI Linux Real-Time (based on PREEMPT_RT Linux + customized kernel), Phar Lap ETS (x86 third-party RTOS, about to be replaced by NI Linux RT)
- **Dual-mode execution**: host VI (running on the Windows development PC, responsible for UI) + RT target VI (running on the RT controller, responsible for deterministic control logic)
- **Deterministic loop**: Timed Loop provides loop cycles with microsecond-level precision (minimum 1μs, limited by hardware). The RT controller guarantees that the loop iteration completes within the specified time, otherwise a watchdog error is triggered
- **CPU dedicated cores**: NI Linux RT supports CPU core isolation — binding real-time tasks to dedicated cores, while other cores handle non-real-time tasks (such as network communication, logging)
- **Network communication**: host PC and RT target communicate via TCP/IP network (NI-PSP protocol), supporting Shared Variables and Network Streams

**Real-time scheduling features**:
- Timed Loop supports 6 processor allocation modes (automatic allocation, specified core, multi-core round-robin, etc.)
- Loop cycle jitter typical value: < 1μs (PXI controller, simple loop) to < 10μs (CompactRIO, including I/O communication)
- Watchdog Timer: monitors loop execution timeout, preventing system deadlock
- Priority mode: Timed Loop can set priority (1-65535), and high-priority loops preempt low-priority loops
- Multi-rate architecture: different Timed Loops can be set to different cycles, realizing multi-rate control and signal processing

### 2.5 LabVIEW FPGA module

LabVIEW FPGA is the most unique component of the LabVIEW technology stack — compiling graphical programming directly into FPGA hardware logic:

**Working principle**:
1. LabVIEW block diagram code is synthesized into a hardware description by FPGA compilation tools (Xilinx Vivado / Intel Quartus, depending on the FPGA chip)
2. The generated bitstream file (Bitfile) is downloaded to the FPGA chip, and the control code becomes a hardware circuit
3. The code inside the Single-Cycle Timed Loop (SCTL) completes execution within a single FPGA clock cycle (40MHz = 25ns / 80MHz = 12.5ns / higher frequencies depending on the chip)
4. The natural parallelism of FPGA — independent code paths without dependencies in the block diagram truly run in parallel on the FPGA (hardware parallelism, not software simulation)

**Key capabilities**:
- Single-cycle execution: completes a complete loop containing arithmetic, comparison, and logic operations within 25ns/12.5ns
- True parallelism: multiple independent loops execute simultaneously, with no interaction latency when they do not share FPGA logic resources
- Direct I/O access: FPGA I/O pins connect directly to external signals (ADC/DAC/digital I/O), with latency < 1 clock cycle
- Custom hardware protocols: can implement custom digital protocols that standard instruments cannot support (such as dedicated synchronization protocols, high-speed SPI Custom mode)
- DSP integration: Xilinx DSP48 on-chip multiply-accumulate, suitable for signal processing such as FIR filtering and FFT

**Application scenarios**:
- Hardware-in-the-Loop (HIL) simulation: FPGA implements simulation models with nanosecond-level precision (motors, batteries, power electronics)
- High-speed signal processing: real-time FFT (1024 points < 10μs)
- Protocol simulation: bit-level implementation of LIN/CAN/FlexRay/custom protocols
- Hardware triggering and synchronization: multi-module nanosecond-level synchronous triggering

### 2.6 G Web Development Software

G Web is NI's solution to the Web trend — based on LabVIEW NXG's Web technology, extending LabVIEW programming thinking to the Web front end:

- **WebVI**: a VI running in the browser (running in the WebAssembly + JavaScript environment). Uses graphical programming similar to classic LabVIEW, but the target runtime environment is the browser
- **Web-based HMI**: a test/control system interface accessed through a browser, without installing the LabVIEW runtime
- **NI Web Server**: a web server hosting WebVIs and REST APIs
- **Limitations**: WebVI features are far less rich than classic LabVIEW (lacking most toolchain packages and hardware drivers), and currently mainly used for Web-izing HMI/SCADA interfaces, not suitable for core control logic

### 2.7 TestStand integration

TestStand is NI's test execution management software, deeply integrated with LabVIEW:

- **Test sequence orchestration**: visual test sequences (similar to flowcharts), defining test steps, branches, loops and data processing
- **Multi-language calls**: TestStand steps can call LabVIEW, C#, Python, C/C++ DLL, .NET assembly, ActiveX/COM, etc.
- **Result management**: automatically collects test data, generates reports (XML/HTML/ATML/TXT/database), supports batch processing statistics
- **User management**: operator permission control, electronic signature, audit trail
- **Parallel testing**: batch processing mode for testing multiple UUTs (Units Under Test) simultaneously
- **Database integration**: integrates with SQL Server/Oracle, supporting test data tracking and SPC (Statistical Process Control)

### 2.8 Data acquisition hardware (DAQmx)

DAQmx is NI's hardware driver and programming API, defining a complete data acquisition abstraction from sensor to software:

**Channel model**:
```
Physical Channel
  → Virtual Channel
    → DAQmx Task (task = virtual channel + timing + trigger configuration)
      → Read/Write VI (DAQmx Read/Write VI = actual I/O operation)
```

- **Physical channel**: the actual I/O terminal on the device (such as "Dev1/ai0" = analog input channel 0 of device 1)
- **Virtual channel**: the software representation of the physical channel, which can attach custom names, scaling, and engineering unit mapping
- **Task**: the complete configuration of the acquisition/output operation (channel selection, sample rate, sampling mode, trigger conditions, clock source)
- **DAQmx Read/Write VI**: performs the actual data acquisition or signal output. Supports N-sample, single-point, continuous acquisition modes

**Comparison of this abstraction model with OpenDIADS HAL**:
- Task → corresponds to Signal (configured I/O access abstraction)
- Virtual channel → corresponds to component.interface.name (named channel)
- Scaling/engineering units → corresponds to the type conversion layer of the HAL type system
- Trigger configuration → corresponds to the configuration surface management of the Config Barrier

---

## 3. Function overview

### 3.1 Core capability matrix

| Capability category | Specific functions | Maturity | Description |
|---------------------|--------------------|----------|-------------|
| **Programming language** | G language graphical programming | Mature | 30+ years of development, syntax and IDE highly mature |
| | Object-oriented programming (LVOOP) | Mature | Classes, inheritance, interfaces, dynamic dispatch, generic VI (Malleable VI) |
| | Python integration | Available | Python Node (calls Python scripts), bidirectional data transfer |
| | .NET interop | Mature | Constructor Node, Property Node, Invoke Node call .NET objects |
| **Data acquisition** | DAQmx driver | Mature | Unified API covering the entire USB/cDAQ/PXI/slot0 series |
| | Instrument control (GPIB/USB/LAN/VISA) | Mature | VISA standard driver covers the vast majority of instrument vendors |
| | Third-party hardware support | Available | Through DLL/C interfaces or instrument vendors' LabVIEW drivers |
| **Signal processing** | Time-domain/frequency-domain analysis | Mature | FFT, power spectrum, filter design, wavelet analysis |
| | Advanced signal processing toolchain packages | Mature | Joint time-frequency analysis, order analysis, rotating machinery analysis |
| **Control and simulation** | PID toolchain package | Mature | PID, fuzzy logic, model predictive control |
| | Control design and simulation module | Mature | Transfer function modeling and simulation, supporting export to RT targets |
| | LabVIEW Real-Time | Mature | Deterministic real-time execution (PXI/CompactRIO) |
| | LabVIEW FPGA | Mature | Hardware-level parallelism, single-cycle timed loop |
| **Vision** | NI Vision Development Module | Mature | Pattern matching, OCR, color analysis, edge detection, deep learning |
| **Test management** | TestStand | Mature | Test sequences, reports, user management, parallel testing |
| **Data management** | DIAdem | Mature | Large-volume post-processing, data mining, automatic reporting |
| **Networking and communication** | Network protocols | Mature | TCP/UDP/serial/WebSocket/OPC UA/MQTT/HTTP Client |
| | Shared variables | Mature | Network publish/subscribe (DDS-like model, simplified version) |
| **HMI/SCADA** | WebVI (G Web) | Available | Browser-accessed measurement interface |
| | Front Panel | Mature | Rich industrial controls (charts, gauges, containers, lists) |
| **Deployment** | Application Builder (EXE) | Mature | Compiles to standalone executable file (with runtime installer) |
| | Installer generation | Mature | MSI installer creation (Windows) |
| | NI Package Manager | Available | Software package management (replacing the traditional installer) |

### 3.2 Typical application scenarios

**Automated testing (ATE, Automated Test Equipment)**:
LabVIEW + TestStand is the de-facto standard for automated test systems in consumer electronics, automotive electronics, semiconductor packaging testing, and other fields. A single ATE system can contain thousands of test channels, completing a complete test sequence of one DUT (Device Under Test) within seconds.

**Industrial control and monitoring**:
The CompactRIO + LabVIEW RT/FPGA architecture is used for machine control, process monitoring, and predictive maintenance. Typical applications include wind turbine state monitoring, oil pipeline leak detection, and production line quality monitoring.

**Scientific research measurement and data acquisition**:
From high-energy physics detector data reading (institutions such as CERN use PXI/LabVIEW) to biomedical signal acquisition, LabVIEW is widely used in scientific research data acquisition systems.

**Hardware-in-the-Loop (HIL) simulation**:
In the development of automotive ECUs (Engine Control Units) and aerospace controllers, PXI + FPGA + LabVIEW RT is used to build real-time simulation models, completing controller logic verification before the real hardware is in place.

**Teaching and academic research**:
LabVIEW Community Edition (free) + myDAQ/myRIO (student hardware) are widely used in engineering education, helping students learn data acquisition, signal processing, and control theory in hands-on experiments.

---

## 4. Current status and ecosystem

### 4.1 Version status

As of 2026 Q2, the latest version of LabVIEW is 2025 Q1 (quarterly release model). Since the discontinuation of NXG, NI has resumed continuous development of classic LabVIEW, with the main progress between 2021-2025 including:

- **Interface classes**: the interface abstraction (Interface) migrated back from NXG, enabling LabVIEW to support interface programming similar to Go/Rust
- **Enhanced Python interoperability**: Python Node supports more data types and calling patterns
- **New front panel technology**: a new front panel rendering engine based on .NET/WPF (no longer relying on the traditional Windows GDI)
- **gRPC support**: LabVIEW calls/provides microservices through gRPC, providing a communication foundation for test system service-ization
- **Improved 64-bit support**: the toolchain package coverage of the LabVIEW 64-bit version continues to expand

### 4.2 Market position

| Dimension | Data/evaluation |
|-----------|-----------------|
| Test and measurement market share | about 30-40% (global automated test system market, to be confirmed) |
| Major industry share | Automotive electronics testing (high), aerospace (high), semiconductor (medium-high), consumer electronics (high) |
| Academic market share | Widely used in engineering education (main platform for undergraduate lab courses) |
| Industrial control market share | Low (process control occupied by traditional DCS, discrete control occupied by PLC) — LabVIEW in the industrial field belongs to test systems rather than control systems |
| Direct competitors | Python (PyVISA + PyDAQmx, free open-source alternative), MATLAB (signal processing and mathematical analysis), Keysight VEE, C#/.NET |
| After NI was acquired by Emerson | Test and measurement business integrated into Emerson's automation product portfolio, brand kept as NI |

### 4.3 Community ecosystem

- **NI official forum**: the most active technical Q&A platform, with NI application engineer teams participating directly in answering
- **LAVA (LabVIEW Advanced Virtual Architects)**: independent community forum, the technical discussion center for advanced developers
- **VIPM (VI Package Manager)**: a third-party package manager developed by JKI (similar to npm/PyPI), managing LabVIEW toolchain packages and open-source libraries
- **OpenG (OpenG Toolkit)**: the LabVIEW open-source toolset with the longest history, providing practical functions missing from the standard LabVIEW function library
- **NI Tools Network**: official third-party tool platform (2000+ toolchain packages/plugins)
- **LabVIEW Wiki**: community-maintained knowledge base
- **Certified LabVIEW Architects (CLA)**: only several hundred CLAs worldwide, representing the highest level of LabVIEW development and architecture capability
- **GDevCon / NI Connect**: annual developer conference, showcasing the latest technologies and best practices
- **Number of open-source libraries on VIPM**: thousands (including free and commercial toolchain packages)

### 4.4 Competition and challenges

**Core challenges facing LabVIEW**:
1. **The rise of Python**: Python libraries such as PyVISA and PyDAQmx enable engineers to complete most LabVIEW test and measurement tasks in a free and open-source way. Python's vast ecosystem (numpy, scipy, pandas, matplotlib) far surpasses LabVIEW in data analysis
2. **The Web trend**: young engineers expect Web-based interfaces and deployment methods, while LabVIEW's Windows desktop dependence runs counter to the cloud-native trend
3. **License cost**: the cost of LabVIEW commercial licenses (thousands to tens of thousands of dollars per seat) puts organizations under cost pressure when expanding teams
4. **Text vs graphical controversy**: version control (Git DIFF), code review, and multi-person collaboration of text programming are far superior to graphical code (LabVIEW's .vi files are binary in nature, not suitable for text DIFF)
5. **Shrinking talent market**: the new generation of software engineers generally learns Python/JS/Go, and the supply of LabVIEW skills is decreasing
6. **Vendor Lock-in**: LabVIEW's deep binding with NI hardware puts customers at risk of vendor lock-in

---

## 5. Market positioning

### 5.1 Core competitive advantages

1. **Unified platform**: an end-to-end unified environment from data acquisition to test execution (programming + hardware drivers + UI + analysis + reporting)
2. **Deep hardware integration**: native integration of NI hardware with the LabVIEW driver layer (DAQmx, NI-VISA, NI-RIO) with zero friction
3. **30 years of engineering accumulation**: thousands of built-in signal processing/control/communication function libraries, validated by decades of industrial use
4. **Real-time/FPGA capability**: a single programming language covering Windows RT targets → RT controllers → FPGA hardware, unique in the industry
5. **Low entry barrier**: graphical programming enables engineers without a computer science background to quickly get started with test and measurement programming

### 5.2 Weaknesses and risks

1. **Closed ecosystem limitations**: software is deeply bound to NI hardware, with limited cross-vendor hardware support
2. **Poor support for modern development practices**: poor Git integration experience (binary .vi files cannot be human-readably DIFFed), unnatural CI/CD integration, difficult TDD practice
3. **Performance ceiling**: the execution efficiency of graphical languages is inferior to hand-written C/Rust, and it is powerless for extremely high-performance requirements (nanosecond-level real-time, high-frequency trading)
4. **Complex interoperation with text languages**: calling external DLL/.NET/Python requires additional data format conversion and memory management
5. **Uncertainty of the Emerson acquisition**: the community worries that Emerson may change NI's open strategy or reduce its investment in LabVIEW

### 5.3 Position in the Industry 4.0 landscape

LabVIEW plays the role of a "test and measurement automation platform" rather than a "production control system" in Industry 4.0. Its unique positioning:
- Test systems are the "quality data source" of smart manufacturing — the quality inspection data of all products needs to be generated by test systems
- LabVIEW excels at data acquisition with "laboratory-grade precision + industrial-grade reliability"
- After integration with OPC UA / MQTT, it can serve as the data acquisition layer in the IIoT architecture
- But there is a clear boundary with real production control systems (PLC/DCS) — LabVIEW RT is not regarded as a reliable choice for safety-critical control systems (lacking SIL certification)

---

## 6. Product characteristics

### 6.1 Dataflow programming — graphical functional programming

LabVIEW's dataflow programming is essentially graphical functional programming:
- Immutable data transfer (the data on a wire is transmitted once, and the input data does not change after the node receives it)
- Side-effect-free pure function nodes (standard VIs only depend on inputs and produce outputs)
- Implicit parallelism (the compiler automatically detects concurrency, without manual thread management)
- Philosophical consistency with text functional languages (Haskell, F#, Clojure) is far higher than with object-oriented languages

This characteristic is particularly advantageous for test and measurement scenarios: signals flow from sensors → through filtering → through analysis → to the display, and each step is pure data transformation, naturally suitable for the dataflow paradigm.

### 6.2 Unique advantages of graphical programming vs text programming

1. **Self-Documenting**: a well-designed block diagram is a visual document of the program logic, and engineers can understand the signal processing flow without reading comments
2. **Intuitive debugging**: the Highlight Execution mode lets developers see the "animation" of data flowing on the wires, and the data probe (Probe) hovers over the wires to display values in real time. This "what you see is what you get" debugging experience is unmatched in text debuggers
3. **Low code barrier**: engineers and students without a computer science background (electronics engineering, mechanical engineering, physics, etc.) can build data acquisition programs within hours
4. **Front panel as prototype**: the programming process is simultaneously the UI construction process (the front panel is part of the program), avoiding the common trap of "discovering the UI does not meet requirements only after the backend logic is complete"

### 6.3 Unified execution targets (Same Language, Different Targets)

LabVIEW's most unique capability: programming in the same language and deploying to:
- Windows desktop (standard LabVIEW)
- Real-time controllers (LabVIEW Real-Time → PXI/CompactRIO)
- FPGA hardware (LabVIEW FPGA → hardware logic synthesis)
- Web browsers (G Web → WebAssembly)

This enables engineers to develop and test on a Windows PC and then painlessly deploy to real-time hardware — just switch the run target, without learning a new programming language or rewriting core logic. But in practical applications, the FPGA programming model (parallel hardware thinking) and CPU programming (sequential/dataflow thinking) still differ significantly, requiring different programming skills.

### 6.4 Hardware as Software

The "virtual channel" concept of the DAQmx driver enables engineers to reconfigure hardware connections in software without physically rewiring. Combined with NI's Switch Matrix, one test system can automatically reconfigure connection relationships to adapt to the test requirements of different DUTs. This is LabVIEW's core competitiveness in ATE systems.

### 6.5 The lesson of NXG — a classic case of the Second System Effect

The failure of LabVIEW NXG (2017-2021) is a textbook-level case in the industrial software field:

**NXG's design goals**:
- Replace the classic LabVIEW editor with 30 years of history with a modern IDE
- Support Web VI (applications in the browser)
- Better .NET interop
- A modernized UI framework

**Analysis of failure reasons**:
1. **Toolchain package compatibility break**: thousands of third-party toolchain packages could not run in NXG, and the migration cost was too high
2. **Incomplete functionality**: several years after the NXG release, it still lacked the functionality accumulated over years in classic LabVIEW (core toolchain packages such as FPGA module and RT module were not migrated for a long time)
3. **Community inertia**: communities such as LAVA/GDevCon were accustomed to classic LabVIEW and lacked migration momentum. CLA architects generally refused to adopt NXG in new projects
4. **Dual IDE maintenance cost**: NI needed to maintain two IDEs simultaneously (classic + NXG), causing the update speed of both products to slow down
5. **Windows 37 years of technical debt**: the classic LabVIEW code base has a 30+ year history, and NXG attempted to rewrite from scratch, underestimating the engineering complexity and the implicit dependencies of features

**Implications for OpenDIADS**:
- Do not rewrite a mature industrial platform from scratch (from DCS/Runtime to Studio IDE, incremental evolution rather than big-bang rewrite should be followed)
- Backward compatibility is the lifeline of industrial software (engineers' existing code and investment must be protected)
- The inertia of community and market adoption is far greater than technical advantages

---

## 7. Reference value for OpenDIADS

### 7.1 Dataflow programming vs HAL communication primitive comparison (⭐⭐⭐⭐⭐)

LabVIEW's dataflow programming model has a deep philosophical correspondence with the three primitives of OpenDIADS HAL (Signal/StreamChannel/RPC):

| LabVIEW concept | OpenDIADS HAL mapping | Comparative analysis |
|-----------------|-----------------------|----------------------|
| Wire | Signal primitive (single-write multi-read, latest value) | The wire transmits data from source to target — the target node is triggered to execute as soon as the data arrives. This is consistent with Signal's "latest value overwrite" semantics. But the LabVIEW wire is synchronous (data transfer does not experience time), whereas the HAL Signal can be asynchronous (cross-process/cross-machine) |
| Queue/Channel Wire | StreamChannel (multi-write multi-read, buffered) | The Channel Wire (channel wire) introduced in LabVIEW 2016 simulates the buffering semantics of StreamChannel — data is queued in the channel waiting for consumption. Especially Stream Channel (similar to Kafka partitioned streams), Tagged Channel (Tag Channel = latest value mode, similar to Signal) |
| VI call (sub-VI execution) | RPC (request/response, requiring acknowledgment) | Sub-VI calls are similar to synchronous RPC — the caller waits for the called VI to complete execution and return the result. Asynchronous calls (Start Asynchronous Call) are similar to asynchronous RPC |
| Shared Variable | Signal + HalDiscovery | Network-published shared variables are a data sharing mechanism between multiple nodes — similar to Signal + automatic discovery function |
| Notifier | Signal's "value change notification" | The Notifier notifies all waiting receivers when the value changes — corresponding to Signal's subscription notification mode |

**Key insight**:
LabVIEW's 30+ years of design evolution verified the core correctness of the OpenDIADS D10 decision — "unidirectional latest value" (Signal semantics) and "buffered queue" (StreamChannel semantics) are two communication paradigms that cannot be merged. When LabVIEW introduced Channel Wire in 2016, it explicitly distinguished Tag Channel (similar to Signal = latest value) and Stream Channel (similar to StreamChannel = queue buffering), fully consistent with the primitive division of OpenDIADS.

### 7.2 Implications of the DAQmx channel model for the HAL naming system (⭐⭐⭐⭐)

DAQmx's "physical channel → virtual channel → Task" model provides a direct reference for the OpenDIADS HAL naming system (component.interface.name):

```
DAQmx:  Dev1/ai0 (physical channel) → "Temperature Sensor 1" (virtual channel) → Task (acquisition task)
HAL:    component.interface.name → Signal reader subscription

DAQmx's key design:
- The physical channel address ("Dev1/ai0") is defined in the configuration file, not hardcoded in code
- The virtual channel name is customizable ("Furnace Temp"), logically independent of the physical channel
- Task encapsulates the complete configuration of channel + timing + trigger into an atomic operation unit
→ corresponds to the HAL Config Barrier: configuration changes are batch-committed at cycle boundaries
```

### 7.3 Comparison of the LabVIEW RT real-time model with OpenDIADS D13 thread scheduling (⭐⭐⭐⭐)

| LabVIEW RT scheduling feature | OpenDIADS D13 four-system hybrid thread scheduling |
|-------------------------------|--------------------------------------------------|
| Timed Loop deterministic cycle | RT thread (LinuxCNC explicit function list) |
| CPU core isolation (Core Affinity) | RT thread exclusive CPU core |
| Watchdog Timer timeout detection | HalQoS deadline monitoring (D16) |
| Different Timed Loops with different cycles (multi-rate) | Multi-cycle RT thread group |
| Separation of Host VI (UI) and Target VI (RT) | Separation of front end (Studio/HMI) and Runtime |
| Network Streams (host↔RT communication) | amw_zenoh transport (cross-node Signal/StreamChannel) |
| Non-real-time loops (While Loop) for logging/diagnostics | I/O communication thread + dora-rs event-driven thread |

**LabVIEW RT verified the key design decisions of OpenDIADS**:
- Deterministic real-time loops can run in parallel with HTTP servers and loggers on the same hardware (core isolation + priority scheduling)
- The hybrid mode where "hard real-time" and "soft real-time/non-real-time" tasks coexist is feasible in engineering
- The latency of cross-host communication (host↔RT target) in the 100μs-1ms range is acceptable (consistent with the amw_zenoh ~100μs target)

### 7.4 Implications of graphical programming for OpenDIADS Studio IDE (⭐⭐⭐)

The design philosophy of the LabVIEW IDE has reference value for OpenDIADS Studio IDE:

| LabVIEW IDE feature | OpenDIADS Studio implication |
|---------------------|------------------------------|
| Front panel = UI / block diagram = logic (separated but aligned) | Studio should support the dual-view mode of "HMI layout panel" and "control logic panel" |
| Highlight Execution (dataflow visual debugging) | The OpenDIADS debugging bridge can consider "dataflow visualization" — highlighting the dataflow path of Signal/StreamChannel in debug mode |
| Data probe (hovering real-time value display on wires) | The Studio debugging panel can display real-time Signal values and StreamChannel buffer status on the wires |
| Just-in-time compilation and running (modify and run) | Studio should support a fast iterative development-test-debug cycle |
| Express VI (configuration wizard-generated VI) | Studio can provide a "configuration wizard" to generate standard control loops (PID parameterization, alarm rule configuration, etc.), lowering the entry barrier |
| Wire type color coding (blue = integer, orange = floating point, green = Boolean) | The visualization of Studio's type system should refer to this intuitive type coloring scheme |

**Aspects where directly copying the LabVIEW pattern is not recommended**:
- LabVIEW's block diagrams become extremely large and hard to navigate in large projects (the "spaghetti code" effect). OpenDIADS Studio should retain text programming (Structured Text) as the primary editing mode, with graphical as an auxiliary overview and debugging tool
- Version control of graphical code is a long-unsolved problem (binary .vi files). OpenDIADS Studio project files should use text formats (such as JSON/YAML/TOML) to ensure Git DIFF availability

### 7.5 Hardware abstraction layer design comparison (⭐⭐⭐⭐⭐)

LabVIEW's DAQmx is one of the most successful commercial HAL implementations in the industry. Comparative analysis with OpenDIADS HAL:

| Dimension | DAQmx | OpenDIADS HAL | Analysis |
|-----------|-------|---------------|----------|
| Abstraction granularity | Channel level | Component interface level (component.interface.name) | HAL is finer-grained — one Signal connects to a specific Pin rather than the whole channel |
| Configuration method | Icon configuration wizard + MAX tool | YAML/JSON configuration files + Studio IDE topology view | HAL is more direct; the driver layer configuration in DAQmx relies too much on GUI tools (not conducive to automation) |
| Read/write semantics | DAQmx Read/Write VI (synchronous/asynchronous mode) | Signal's unidirectional read/write + StreamChannel's buffered stream | HAL's semantic classification is clearer (read/write direction determined when Signal is defined) |
| Timing model | Task-level timing and triggering | Thread cycle-level scheduling (D13) | The two are complementary — HAL's Config Barrier is responsible for configuration atomicity, and thread scheduling is responsible for execution determinism |
| Hardware discovery | MAX (Measurement & Automation Explorer) tool | HalDiscovery trait (amw middleware layer) | HAL's discovery mechanism is more general (not dependent on specific GUI tools), but DAQmx's plug-and-play experience is better |
| Error handling | Error Cluster (error cluster, wire propagation) | try-catch + returning Result<T,E> | DAQmx's error cluster pattern propagating error state on wires is an elegant graphical error handling solution |
| Type safety | Terminal color + compile-time type checking | Rust type system (compile-time type correctness guarantee) | HAL's type safety is stronger — Rust's type system eliminates type errors at compile time, rather than relying on color coding |
| Multi-vendor support | NI hardware as the mainstay, third parties through IVI/VISA | amw transport trait pluggable with any protocol stack | HAL's multi-vendor support is more systematic — replacing the underlying implementation through the trait interface |

### 7.6 Inspiration of LabVIEW FPGA for OpenDIADS (⭐⭐⭐)

LabVIEW FPGA's key design features provide ideas for the future expansion of the OpenDIADS Simulator:

- **Single-Cycle Timed Loop (SCTL)**: completes the entire loop body within a single FPGA clock cycle. Corresponds to the OpenDIADS Simulator's accelerated simulation mode — the simulator's simulation step size can be faster than actual physical time (such as 1ms of physical time completed within 1μs of computer time)
- **Hardware parallelism vs software simulation**: FPGA's true parallelism (N independent loops running simultaneously) corresponds to the discrete devices that need to be simulated in parallel via multiple cores in the Simulator
- **Direct pin mapping of FPGA I/O**: corresponds to the I/O interface of the device model in the Simulator's AVD Manager — the state changes of virtual devices are directly reflected in the Signal values

### 7.7 Summary: LabVIEW's key reference weights for OpenDIADS

| Reference area | Importance | Applicable phase | Priority |
|----------------|------------|------------------|----------|
| Dataflow programming vs HAL communication primitive comparison | Extremely high | Phase 1 | P0 |
| Implications of the DAQmx channel model for the HAL naming system | High | Phase 1 | P0 |
| LabVIEW RT real-time scheduling verifies D13 | High | Phase 1-2 | P1 |
| DAQmx vs HAL comparative analysis | High | Phase 1-2 | P1 |
| Graphical IDE design reference (Studio) | Medium | Phase 2 | P2 |
| Inspiration of LabVIEW FPGA for the Simulator | Medium | Phase 3 | P2 |
| NXG failure lesson (rewrite risk warning) | High | Throughout all phases | P0 |
| Error handling pattern (Error Cluster) | Low | Phase 2 | P3 |
| TestStand test management | Low | Phase 3+ | P3 |

### 7.8 Patterns that LabVIEW should not be directly copied

| LabVIEW pattern | Reason not recommended |
|-----------------|------------------------|
| Binary .vi source file format | OpenDIADS project files must be text formats (JSON/YAML/TOML) to ensure Git DIFF availability |
| Patent-protected G language | OpenDIADS should be based on open standards (IEC 61131-3 + custom text DSL) |
| Deep binding with NI hardware | OpenDIADS HAL maintains hardware independence through the amw trait — no special optimization for any specific vendor's hardware |
| The spaghetti problem of graphical programming | OpenDIADS Studio should focus on text programming (ST), with graphical only as an auxiliary overview and debugging tool |
| Highly GUI-dependent hardware configuration (MAX) | HAL configuration should preferentially support declarative text files (YAML/TOML), with GUI configuration as an auxiliary |
| Vendor Lock-in business model | OpenDIADS is fully open-source (Apache 2.0), free for commercial use, avoiding platform lock-in |
| The monolithic architecture of the LabVIEW IDE | OpenDIADS Studio IDE should adopt a plugin architecture (VS Code mode), rather than a monolithic IDE |

---

> **Document version**: 1.0 | **Writing date**: 2026-07-13
> **Data sources**: ni.com/labview, NI official documentation, LabVIEW Wiki, LAVA forums, NIWeek/NI Connect talks over the years, VIPM (vi.lib), multiple LabVIEW user community resources
> **Status**: based on LabVIEW 2025 Q1 and the NI product roadmap after the Emerson acquisition
> **(To be confirmed) annotation**: some market share data is based on industry analyst estimates; specific values are subject to the official financial reports of NI/Emerson

---

### Supplementary notes

#### On the relationship between LabVIEW and Python

The rise of Python in the test and measurement field poses the greatest threat to LabVIEW. The combination of PyVISA + PyDAQmx + NumPy + Matplotlib can complete 80%+ of LabVIEW's typical tasks, and is completely free and open-source. However, LabVIEW still maintains advantages in the following aspects:
- Integration and reliability of hardware drivers (it is feasible for Python to call DAQmx, but error handling is far inferior to native LabVIEW)
- Unified programming model for real-time/FPGA targets (Python has no ability to compile to FPGA)
- Low barrier friendly to non-programmers (graphical programming is more intuitive for electronics engineers and test engineers)
- Full-stack technical support for NI hardware (hardware troubleshooting, repair, calibration services)

#### On the future of LabVIEW after Emerson's acquisition of NI

The industry generally pays attention to Emerson's strategy for LabVIEW after acquiring NI. Current signs (2025-2026) indicate:
- LabVIEW continues as a core product line with an unchanged positioning
- The quarterly release model maintains a stable update cadence
- The integration of NI with Emerson automation products (such as the integration of Ovation DCS with LabVIEW test systems) is in progress
- Community Edition continues to be provided free of charge, lowering the entry barrier for new users
- But there is still uncertainty in the long-term strategic direction — Emerson is a traditional DCS/automation company, while LabVIEW's core users are test and measurement engineers

#### On the comparison between the G language and IEC 61131-3 graphical languages

| Dimension | LabVIEW G language | IEC 61131-3 FBD/LD/SFC |
|-----------|--------------------|------------------------|
| Programming paradigm | Dataflow | Function block diagram/ladder diagram (signal flow/electrical logic) |
| Execution semantics | Triggered when data is ready (asynchronous node execution) | Scan cycle (executes all blocks in a fixed cycle order) |
| Parallelism | Implicit parallelism (compiler automatically detects) | Explicit definition (task cycle + priority assignment) |
| Target domain | Test and measurement/data acquisition | Process control/discrete control/safety control |
| Hardware binding | NI hardware as the core (DAQ/cRIO/PXI) | Hardware-neutral (any PLC/DCS supporting IEC 61131-3) |
| Community size | Millions of users worldwide | Global PLC engineer community (larger in number, but dispersed across many IDEs) |
| Real-time | RTOS-based deterministic execution (< 1μs jitter) | PLC firmware scan-based (1ms-100ms typical cycle) |

#### Fundamental differences between LabVIEW and OpenDIADS in the programming model

LabVIEW's dataflow execution model and OpenDIADS's IEC 61131-3-based periodic scan execution model are two fundamentally different programming paradigms. Understanding the differences between the two helps avoid mistakenly borrowing incompatible patterns when designing OpenDIADS Studio IDE:

| Dimension | LabVIEW dataflow | OpenDIADS IEC 61131-3 periodic scan |
|-----------|------------------|-------------------------------------|
| Execution trigger | Triggered when data is ready — nodes execute immediately after all input data arrives | Fixed-cycle scan — executes all logic in each scan cycle in the order of the task list |
| Execution order | Implicit order defined by data dependencies (wire flow definition) | Explicit order defined by task scheduling (in a predefined order within each cycle) |
| Real-time guarantee | Timed Loop provides deterministic timing, but ordinary While Loops have no timing guarantee | All control tasks are guaranteed a deterministic cycle by the RT thread scheduler |
| Loop semantics | Code in a While Loop may execute in parallel across different iterations (if data dependencies allow) | Scan cycle boundary — all logic completes within the current cycle, without cross-cycle parallelism |
| State management | Shift Register (explicitly defined feedback node in the loop structure) | Persistent member variables of function block instances (function block instances survive across scan cycles) |
| Debugging experience | Highlight Execution traces the dataflow node by node — intuitive but slow | Breakpoints + single-stepping + variable observation — traditional debugging experience

**Implications for OpenDIADS**:
- OpenDIADS Runtime should adopt the IEC 61131-3 periodic scan model (deterministic, predictable), rather than LabVIEW's dataflow model (non-deterministic scheduling order)
- Studio IDE's debugging features can borrow LabVIEW's "dataflow visualization" — highlighting the dataflow path of Signal/StreamChannel in debug mode, helping engineers understand the information flow
- Studio should not attempt to implement complete graphical dataflow programming (that is LabVIEW's domain), but should focus on intelligent assistance for text programming and visual debugging

### Supplementary notes (continued)

#### Detailed analysis of the LabVIEW error handling model

LabVIEW's error handling mechanism is one of the most distinctive designs in its architecture:

**Error Cluster**:
A cluster (similar to a struct) containing three elements:
- `status` (Boolean): whether an error occurred (True = error)
- `code` (I32): error code (0 = no error, non-zero = specific error)
- `source` (String): the VI name and call chain where the error occurred

The Error Cluster propagates between block diagram nodes through wires, similar to the Result/Either pattern in functional programming. But LabVIEW's implementation has the following unique characteristics:

1. **Error propagation is explicit**: every VI with side effects (file read/write, hardware communication, network requests) has Error In and Error Out terminals. When the `status` of Error In is True, most VIs skip execution and pass the error as-is to Error Out — this is an implicit short-circuit evaluation mechanism.

2. **Daisy-chaining pattern**: multiple VIs are chained through the Error Cluster (Daisy-Chaining), forming an implicit sequential structure — even if there are no data dependencies between these VIs, the Error Cluster wire forces serial execution (because each VI must wait for the previous VI to complete before obtaining the error state). This is an elegant but sometimes over-constrained execution order control mechanism.

3. **Merge Errors**: when multiple parallel error streams need to be merged at one point, the Merge Errors VI is used — it merges multiple Error Ins and returns the first one with an error (or returns no error if all are normal).

4. **Error handling loop**: a typical error handling architecture contains within a main While Loop:
   - A Case Structure branching according to the error state (No Error → normal execution path / Error → error handling path)
   - A General Error Handler VI for displaying a user-friendly error dialog or logging to a log

**Comparison with OpenDIADS error handling strategy**:

| Feature | LabVIEW Error Cluster | OpenDIADS (Rust) error handling |
|---------|-----------------------|---------------------------------|
| Type | Dynamic checking (runtime error propagation) | Compile-time checking (Result<T,E> forced handling) |
| Short-circuit propagation | VI skips execution (implicit) | `?` operator (explicit short-circuit propagation) |
| Error merging | Merge Errors VI (explicit merging) | `Iterator::collect()` or custom combinators |
| Order enforcement | Error Cluster wire forces serial execution (side-effect management) | Control flow implicitly defined through the `?` operator |
| User notification | General Error Handler VI (GUI popup) | Logging system + HalQoS alarm |

OpenDIADS HAL's error handling should adopt Rust's Result<T,E> model rather than LabVIEW's Error Cluster model, because:
- Compile-time enforced error handling eliminates an entire class of bugs of "forgetting to check errors" (in LabVIEW, forgetting to connect Error Out to the downstream causes silently swallowed exceptions)
- Rust's type system supports precise error types (rather than I32 error codes + string descriptions)
- The `?` operator is more concise than LabVIEW's wiring pattern and does not cause excessive wiring clutter in complex block diagrams

#### LabVIEW's version control dilemma and the lesson for OpenDIADS

LabVIEW's .vi files are a proprietary binary format, and this design has caused serious version control problems over a period of 30+ years:

**Pain points of LabVIEW version control**:
- **Git DIFF unavailable**: any tiny modification of a binary .vi file produces a completely different binary blob, and Git cannot display human-readable change differences (DIFF)
- **Merge conflicts unsolvable**: after two engineers modify different parts of the same VI, it cannot be automatically merged like text code — because LabVIEW's block diagram layout (wire positions, node arrangement) and logic modifications are mixed together in the binary file
- **Difficult code review**: code reviewers must open the LabVIEW IDE and inspect each VI one by one (rather than browsing DIFF directly in the Git PR interface), greatly reducing review efficiency
- **Tool dependence**: NI provides the VI Compare tool (comparing the differences between two VIs), but it requires a LabVIEW license, and the batch comparison experience for large projects is poor
- **VI Analyzer**: can detect code quality problems, but cannot solve the basic multi-version collaboration requirements

**Industry responses**:
Some LabVIEW teams have tried the following workarounds:
- Each engineer independently develops their own VIs, reducing conflicts through strict module division
- Using SCC (Source Code Control) integration, automatically recording versions when saving VIs (Subversion integration works better than Git)
- Exporting VIs to text format (such as code generated by VI Scripting and then reloaded), but this loses block diagram layout information

**Direct lesson for OpenDIADS**:
OpenDIADS Studio IDE's project file format must be a text format (JSON/YAML/TOML) from day one, ensuring:
1. Git DIFF displays human-readable change differences
2. Merge conflicts can be resolved through standard text merging tools
3. Code review can be completed directly in the GitLab/GitHub PR interface
4. CI/CD pipelines can directly read/modify project files
5. AI programming assistants (such as LLMs) can directly understand and generate project files

**Design principles of OpenDIADS's project file format**:
- Control logic (ST code) → plain text files (.st files)
- HAL topology configuration → YAML files (declarative configuration similar to Kubernetes)
- Signal/StreamChannel connection relationships → JSON/YAML mapping tables
- Project metadata (version, author, dependencies) → TOML files (similar to Cargo.toml)
- HMI layout definition → JSON description structure (parseable by the Web front-end renderer)

#### Comparison of the concurrency model of LabVIEW Actor Framework and OpenDIADS Runtime

LabVIEW Actor Framework (AF, based on the message-driven Actor concurrency model) and OpenDIADS Runtime's thread scheduling model represent two different concurrency design philosophies:

| Dimension | LabVIEW Actor Framework | OpenDIADS Runtime (D13) |
|-----------|-------------------------|-------------------------|
| Concurrency unit | Actor = independently running message processing loop (Launch Actor starts a new Actor) | Thread group (RT thread / I/O thread / stream thread) |
| Communication mechanism | Message queue (Send Message → the Actor's message processing loop receives) | Signal/StreamChannel/RPC three primitives (cross-thread/cross-process) |
| Actor lifecycle | Launch → Run (message processing loop) → Stop (Send Stop + Wait on Notification) | Lifecycle controlled by the Runtime management environment |
| Tree structure | Nested Actor (a parent Actor starts a child Actor, forming a call tree) | Flat structure (all thread groups at the same level, managed uniformly by the scheduler) |
| Error handling | Actor crash sends message to the Caller Actor (error propagation chain) | Thread-level error → HalQoS alarm (no cross-thread crash propagation) |
| Typical application | Large test systems (managing thousands of concurrent test steps) | Industrial control loops (deterministic real-time task scheduling) |

Some design implications of AF for OpenDIADS:
- **Message-driven modularity**: the success of AF proved that the message-driven architecture (Actor independent state + message communication) is suitable for large-scale control/test systems. The MachineAct (QiTech style) of OpenDIADS Runtime can borrow the Actor's isolation principle
- **But do not copy AF's complexity**: AF is known in the LabVIEW community for its "extremely steep learning curve" — even experienced CLAs need weeks to become proficient with AF. OpenDIADS's concurrency model should remain simple and comprehensible

#### Detailed analysis of the LabVIEW compilation model

LabVIEW's compilation process is fundamentally different from text language compilers:

**Compilation sequence**:
1. The engineer edits the block diagram → clicks the Run button (▶)
2. The LabVIEW compiler performs the following steps:
   - Parses the block diagram code into DFIR (DataFlow Intermediate Representation)
   - Performs type propagation (Type Propagation) — starting from the types of controls/indicators, deriving the input/output types of all nodes along the wires
   - Performs dead code elimination (Dead Code Elimination) — removing code paths not connected to any output terminal or indicator
   - Performs common subexpression elimination (Common Subexpression Elimination, CSE)
   - Generates LLVM IR (LabVIEW 2017+ uses the LLVM backend to replace the traditional proprietary code generator) → target machine code
3. The compilation product is loaded into the execution engine and starts executing

**Edit-Compile-Run Loop**:
- Total time is usually between 0.1-2 seconds (depending on VI complexity), almost imperceptible for small VIs
- For large projects (thousands of VIs), the first compilation may take several minutes. Subsequent incremental compilation only re-analyzes modified VIs
- This is similar to Rust's cargo build incremental compilation mode (but LabVIEW's incremental granularity is at the VI level, while Rust is at the crate level)

**Key trade-offs of the LabVIEW compiler**:
- Compilation speed vs runtime performance: LabVIEW prioritizes compilation speed (execution must start within 1 second after the engineer clicks Run), so optimization is less aggressive than Rust's release build
- The impact of the LLVM backend: after LabVIEW 2017+ switched to the LLVM backend, runtime performance improved significantly (especially for numerically intensive VIs), but compilation time also increased. This is consistent with Rust using LLVM as its backend
- The special nature of FPGA compilation: LabVIEW FPGA's compilation flow is completely different — G code is synthesized into VHDL/Verilog, and then goes through the complete FPGA synthesis flow (Place & Route) of Xilinx Vivado / Intel Quartus. FPGA compilation time ranges from minutes to hours (depending on design complexity), which is completely different from OpenDIADS's code compilation

**Implications for the OpenDIADS compilation pipeline**:
- OpenDIADS's AST→HIR→IR compilation pipeline (referring to the truST Platform) should adopt an incremental compilation strategy, prioritizing compilation speed (IDE interactivity) over extreme optimization
- Runtime code execution should support two modes: Debug mode (fast compilation, with debug information) and Release mode (fully optimized, for production deployment)
- Studio IDE's "edit and run immediately" experience should be combined with truST's LSP incremental analysis — automatically triggering Swift Compile after the editor saves, with the feedback loop within 1 second
---

## 4. Current status and ecosystem

### 4.1 Current version and activity

| Version | Release date | Description |
|---------|--------------|-------------|
| LabVIEW 2026 Q1 (25.1) | February 2026 | Current latest stable version |
| LabVIEW 2025 Q1 (25.1) | January 2025 | Introduced Nigel AI code completion |
| LabVIEW 2024 Q3 (24.3) | July 2024 | — |
| LabVIEW 2023 Q3 (23.3) | July 2023 | — |
| LabVIEW NXG 5.1 | January 2021 | Next-generation architecture (based on WPF), but the classic version continued to be developed in sync |

NI has clearly committed to continuing to invest in classic LabVIEW, running in parallel with NXG in dual lines. LabVIEW adopts a quarterly release model (Q1/Q3), and in July 2026 will hold a webinar on Nigel AI code generation capability release.

### 4.2 Community size and user base

- **Global users**: hundreds of thousands of engineers (specific numbers not disclosed)
- **NI Community forum**: an active discussion forum (forums.ni.com)
- **NI Week**: annual user conference (moved to May in 2017)
- **NI Connect**: regional user conferences
- **LabVIEW Developer Days**: offline/online events around the world
- **VI Package Manager**: an active package ecosystem
- **OpenG**: a mature community open-source library collection
- **LAVA (LabVIEW Advanced Virtual Architects)**: a professional user community

### 4.3 Ecosystem

#### Hardware ecosystem

NI has built a complete **hardware-software integrated ecosystem**:
- PXI systems (1,500+ modular instruments)
- cDAQ systems (100+ C series I/O modules)
- cRIO systems (FPGA + RT controllers)
- Third-party instrument support (7,000+ drivers)
- IDNet (Instrument Driver Network): thousands of instrument drivers

#### Software ecosystem

- NI software product line (LabVIEW, TestStand, VeriStand, DIAdem, SystemLink, FlexLogger, InstrumentStudio)
- NI Tools Network (community/official plugin marketplace)
- VIPM (package manager)
- Academic edition software (AVL volume licensing)

#### Training and certification

- LabVIEW Core 1/2/3 courses
- Certified LabVIEW Developer (CLD)
- Certified LabVIEW Architect (CLA)
- Certified LabVIEW Associate Developer (CLAD)

### 4.4 Latest development trends

1. **Emerson's acquisition of NI (October 2023)**
   - Transaction amount: $8.2 billion
   - NI became Emerson's Test & Measurement division
   - Headquarters retained in Austin, Texas
   - Annual revenue (2022): $1.66 billion
   - Covers 40+ countries, about 35,000 customers
   - Ritu Favre (former NI executive) serves as business group president

2. **Nigel AI integration (2025-2026)**
   - The first AI assistant optimized specifically for testing
   - Built into LabVIEW Professional / TestStand / FlexLogger / InstrumentStudio
   - Features: code completion (2026 Q1), code generation (July 2026), sequence generation (TestStand)
   - Based on OpenAI models, hosted on Microsoft Azure
   - Data: does not store user data, not used for model training
   - Commercial license limited to a valid software service agreement

3. **LabVIEW Community Edition (April 2020)**
   - Completely free, non-commercial use
   - Includes all features of the Professional edition, without watermark
   - Includes the NXG Web Module
   - Great benefit for personal learning and open-source projects

4. **LabVIEW+ Suite rising to become the main product**
   - LabVIEW + TestStand + DIAdem + FlexLogger + InstrumentStudio
   - Bundled pricing reduces total cost
   - The HIL version adds VeriStand

5. **Continued investment in classic LabVIEW**
   - Developed in parallel with NXG
   - Continuous quarterly updates from 2024-2026
   - Committed to continuing to invest in core technology and the community
---

## 5. Market positioning

### 5.1 Major application industries

| Industry | Application scenarios | Typical cases |
|----------|-----------------------|---------------|
| **Aerospace and defense** | UAV system testing, electrical rig verification, radar/electronic warfare testing | Airbus UAV testing, Raytheon data analysis automation |
| **Automotive and transportation** | ADAS testing, EV battery testing, fuel cell impedance measurement | Honda fuel cell innovation |
| **Semiconductor and electronics** | Chip verification, production testing, ATE systems | Texas Instruments firmware testing, NXP verification transformation |
| **Life sciences and medical** | Medical device production testing, pharmaceutical process control | Philips scalable test platform |
| **Industrial machinery** | Production line automation, HIL testing | Sub-Zero appliance testing |
| **Energy** | Power system monitoring, renewable energy testing | — |
| **Academia and research** | Scientific research data acquisition, teaching platforms | Widely used in higher education institutions worldwide |
| **Consumer electronics** | Home appliance testing, product verification | — |

### 5.2 Competitor comparison

| Competing product | Type | Difference from LabVIEW |
|-------------------|------|-------------------------|
| **MATLAB/Simulink** | Text + block diagram, numerical computation | Simulink leans toward modeling and simulation, LabVIEW leans toward hardware interaction and testing |
| **TestStand** (NI's own) | Test sequence management | Complementary to LabVIEW, not competition |
| **Python + PyVISA/PyDAQ** | Text language, open-source | High flexibility but lacks an integrated hardware ecosystem and graphical programming environment |
| **Keysight VEE** | Graphical test environment | Development has stopped, market share shrinking |
| **SCADA systems (WinCC/IFix)** | Industrial monitoring and data acquisition | Leans toward process control, not test and measurement |
| **Open-source alternatives (OpenDAQ, EPICS, ScadaBR)** | Open-source data acquisition | Lacks an integrated toolchain and commercial support |
| **DSP Robotics FlowStone** | Graphical programming | Limited to the robotics domain, ecosystem far inferior to LabVIEW |

**LabVIEW's differentiated advantages**:
1. Graphical programming language (G language) — non-programmers can quickly get started
2. Hardware ecosystem with 7,000+ instrument drivers (a unique barrier)
3. Full-stack capability from prototype to production (LabVIEW → TestStand → SystemLink)
4. Nigel AI integration (2025-2026)
5. 40+ years of continuous development, a huge community

### 5.3 Main criticisms and limitations

1. **Proprietary closed source** — no third-party standards committee (not a standardized open-source language)
2. **Non-textual** — version control (diff/merge) is difficult, incompatible with the standard git workflow
3. **Learning curve** — a big gap from drag-and-drop running to high-quality large programs
4. **Performance** — slower than equivalent compiled C code (but can be mitigated through optimization)
5. **High price** — high commercial license cost (Professional ~$4,000+/year)
6. **Niche ecosystem** — smaller community compared to Python/JavaScript
---

## 6. Product characteristics

### 6.1 The unique value of G language graphical programming

**Advantages**:
1. **Low entry barrier** — electronics/test engineers can build functional systems without a programming background
2. **Intuitive** — program logic = engineering block diagram, matching the engineer's thinking mode
3. **Implicit parallelism** — the dataflow graph naturally expresses parallelism, without manual multithreaded programming
4. **What you see is what you get** — synchronous development and debugging of Front Panel + Block Diagram
5. **Hardware integration** — drag-and-drop hardware driver calls

**Limitations**:
- Maintainability of large programs is lower than text languages
- Difficult to compare version differences
- Complex memory management topology

### 6.2 Deep binding of the hardware ecosystem

LabVIEW's greatest moat is its **hardware abstraction layer ecosystem**:

| Driver layer | Function | Analogy to OpenDIADS |
|--------------|----------|----------------------|
| **NI-DAQmx** | Unified API for DAQ devices | Similar to OpenDIADS HAL's data acquisition abstraction |
| **NI-VISA** | Instrument control (GPIB/serial/USB/Ethernet) | Similar to OpenDIADS HAL's protocol abstraction |
| **NI-488.2** | GPIB controller | — |
| **IDNet** | Third-party instrument driver library (7,000+) | — |
| **NI-MAX** | Hardware configuration and management | — |

### 6.3 Successful application cases

1. **Airbus UAV test system**
   - LabVIEW + cRIO + cDAQ
   - Accelerated UAV electrical rig development verification
   - Key advantages: flexibility, precision, speed

2. **Honda fuel cell impedance measurement**
   - LabVIEW + cDAQ + custom hardware
   - New method measures fuel cell impedance, faster and more accurate
   - Efficient transformation from concept to verification

3. **Texas Instruments firmware testing**
   - LabVIEW + TestStand + PXI
   - Improved test throughput, coverage and reliability
   - Coordinated execution of automated test sequences

4. **NXP semiconductor verification transformation**
   - PXI + InstrumentStudio + LabVIEW
   - From manual verification to automated connected workflow
   - Shortened time to market, improved measurement reuse

5. **Raytheon data analysis automation**
   - LabVIEW + DIAdem
   - 95% reduction in test cycle time
   - One-click data analysis + reporting

6. **Philips scalable test platform**
   - LabVIEW + PXI + TestStand
   - COTS components build a flexible test platform
   - Code reuse across R&D and production lines

7. **Sub-Zero appliance testing**
   - LabVIEW HIL testing
   - Strict testing to guarantee product quality
---

## 7. Reference value for OpenDIADS

### 7.1 Graphical programming IDE design philosophy reference

**LabVIEW's Front Panel + Block Diagram pattern** implications for OpenDIADS Studio IDE:

| LabVIEW concept | What OpenDIADS can borrow |
|-----------------|---------------------------|
| **Front Panel** | Provides a what-you-see-is-what-you-get UI designer, suitable for non-programmers |
| **Block Diagram** | Graphical dataflow programming, implicitly expressing parallelism |
| **Connector Panel** | Encapsulates sub-VIs as reusable modules, similar to component-based design |
| **Functions Palette** | Component library classified by function (signal processing/I/O/math/control) |
| **Controls Palette** | Industrial HMI control library (gauges/knobs/indicator lights/trend charts) |
| **Context Help** | Real-time documentation hovering display |
| **Probe Tool** | Runtime data debugging observation |
| **Highlight Execution** | Animation showing the direction of dataflow, extremely suitable for teaching and debugging |

**Designs OpenDIADS may consider**:
- **Dual-view architecture**: configuration view (similar to Front Panel) + logic view (similar to Block Diagram)
- **Dataflow visualization**: expressing data transfer with wires rather than assignment statements
- **Runtime debugging**: dataflow highlighting + probe points
- **Modular VI**: each functional unit can be tested independently, then combined into a larger system

### 7.2 Hardware abstraction layer design (NI-DAQmx / VISA)

LabVIEW's hardware abstraction layer is one of the best references for OpenDIADS HAL design:

**NI-DAQmx design features**:
- **Unified API**: regardless of whether the underlying is USB/cDAQ/PXI, the API interface is consistent
- **Task concept**: encapsulates configurations such as channels, sample rate, and triggering into a task object
- **Automatic resource management**: full lifecycle management of device initialization/configuration/acquisition/cleanup
- **Thread safety**: supports parallel data acquisition
- **DAQ Assistant**: graphical configuration wizard

**NI-VISA design features**:
- **Unified instrument control**: GPIB/Serial/USB/Ethernet with the same API
- **Resource manager**: automatically discovers and enumerates available instruments
- **Session management**: one session per connection
- **Synchronous/asynchronous I/O**: supports blocking and non-blocking operations

**Specific suggestions for OpenDIADS HAL**:
- OpenDIADS's amw_transport layer can refer to VISA's session management pattern (session-based resource handle)
- Can refer to the Task concept of NI-DAQmx (three-phase lifecycle of configuration + execution + cleanup)
- The hardware discovery mechanism can refer to NI-MAX + VISA Resource Manager
- Note: LabVIEW's driver layer is highly bound to NI hardware; OpenDIADS needs to be designed as a **vendor-neutral** general abstraction

### 7.3 RT scheduling reference of the real-time module

**LabVIEW Real-Time Module**'s key architecture:
- Runs on the **VxWorks** or **Linux RT (PREEMPT_RT)** kernel
- **Timed Loop**: deterministic execution cycle (1ms~1s range)
- **Priority Levels**: thread priority management
- **RT FIFO**: real-time data transfer (non-blocking)
- **RT Communication**: target <-> host communication
- **Watchdog**: hardware watchdog protection
- **Deterministic Timing**: guarantees timing determinism

**Implications for OpenDIADS Runtime**:
- OpenDIADS's four-system hybrid thread scheduling (RT / I/O / event / control plane) can refer to the Timed Loop design of LabVIEW RT
- The RT FIFO pattern corresponds to OpenDIADS's StreamChannel (multi-write multi-read buffered queue)
- LabVIEW's Host <-> Target communication pattern corresponds to OpenDIADS's Supervisor <-> Runtime architecture
- Watchdog and system health monitoring mechanisms need to be built into OpenDIADS Runtime

### 7.4 Implications of the dataflow programming model

LabVIEW's dataflow model's verification of OpenDIADS's **Signal/StreamChannel/RPC three primitives**:

| LabVIEW dataflow concept | OpenDIADS correspondence |
|--------------------------|---------------------------|
| **Wire** | Signal (single-write multi-read latest value overwrite) |
| **Queue** | StreamChannel (multi-write multi-read buffered queue) |
| **Notifier** | Signal's event-aware variant |
| **VI Call** | RPC (remote procedure call) |
| **Functional Global Variable** | Signal (global latest value) |
| **Shift Register** | StreamChannel's ring buffer mode |

**Key insight**: LabVIEW proved the **super-strong applicability** of the dataflow model in the test and measurement domain — it is naturally suitable for expressing the pipeline of signal acquisition, processing, display and control. OpenDIADS's three primitives (Signal/StreamChannel/RPC) cover all communication patterns in LabVIEW except the Event Structure, verifying the correctness of the D10 decision.

### 7.5 Other points worth learning

| Topic | LabVIEW approach | OpenDIADS borrowing |
|-------|------------------|---------------------|
| **Version naming** | Year + quarter (2024 Q3) | Can refer to |
| **Community strategy** | Free community edition + VIPM ecosystem | Open-source strategy reference |
| **License model** | Subscription + perpetual + free community edition | Business model reference |
| **Training and certification** | CLAD/CLD/CLA three-level certification | Ecosystem building reference |
| **Driver network** | IDNet 7,000+ drivers | Driver ecosystem building strategy |
| **Hardware platform** | PXI/cRIO/cDAQ three tiers | Hardware standardization strategy |
| **Cross-language interop** | Python/C/.NET/MATLAB fully supported | Multi-language architecture verification |

---

## 8. Appendix

### 8.1 Release history timeline (key nodes)

| Year | Version | Milestone |
|------|---------|-----------|
| 1983 | Project start | LabVIEW project begins |
| 1986 | 1.0 | First release (Macintosh) |
| 1992 | 2.5 | First Sun/Windows edition |
| 1993 | 3.0 | Multi-platform |
| 1998 | 5.0 | — |
| 1999 | RT | **LabVIEW Real-Time released** |
| 2003 | 7.0 (Express) | Express VI simplifies programming |
| 2003 | — | **LabVIEW FPGA Module released** |
| 2005 | 8.0 | Annual NI Week release model |
| 2006 | 8.20 | **Native object-oriented programming** |
| 2009 | 2009 | Changed to year-based naming, 32/64-bit support |
| 2017 | 2017 | **LabVIEW NXG 1.0** released (WPF refactoring) |
| 2020 | 2020 | **Community Edition released free** |
| 2023 | 2023 Q3 | Emerson completes the acquisition for $8.2 billion |
| 2025 | 2025 Q1 | **Nigel AI integration** |
| 2026 | 2026 Q1 | Latest version (25.1) |

### 8.2 Key data summary

| Metric | Data |
|--------|------|
| Age | 40 years (1986-2026) |
| Latest version | LabVIEW 2026 Q1 |
| Free edition | Community Edition (April 2020) |
| Acquisition price | $8.2 billion (Emerson, October 2023) |
| NI annual revenue | $1.66 billion (2022) |
| Global distribution | 40+ countries |
| Number of customers | about 35,000 |
| Instrument drivers | 7,000+ |
| User community | NI Community + LAVA + OpenG |
| Development languages | C, C++, C# |
| Compiler | LLVM-based |
| Supported OS | Windows, macOS, Linux |
| Hardware platforms | PXI, cRIO, cDAQ, USB, GPIB |
| AI assistant | Nigel AI (based on OpenAI + Azure) |