# OpenPLC

## 1. Product Profile

### 1.1 Full Product Name and Developer

- **Full product name**: OpenPLC (open-source programmable logic controller)
- **Developer/organization**: Originally created by Thiago Alves during his doctoral research (University of Sao Paulo / Mississippi State University), later commercially operated by **Autonomy Logic** (https://autonomylogic.com)
- **Initial release year**: 2014 (academic paper published at IEEE GHTC), OpenPLC v1 released in 2015
- **Current version**:
  - OpenPLC Runtime v4: latest stable v4.0.6-beta (2026), v4.1.0-rc.3 (May 2026, pre-release)
  - OpenPLC Editor v4: v4.1.4 (February 2026)
  - OpenPLC v3 (classic): archived (End of Life), no longer maintained
- **Repository**:
  - Runtime v4: https://github.com/Autonomy-Logic/openplc-runtime
  - Editor v4: https://github.com/Autonomy-Logic/openplc-editor
  - OpenPLC v3 (archived): https://github.com/thiagoralves/OpenPLC_v3
  - STruC++ compiler: https://github.com/Autonomy-Logic/strucpp

### 1.2 Product Positioning and Core Value Proposition

OpenPLC positions itself as a **low-cost, open-source, IEC 61131-3 compliant programmable logic controller**, with the following core value proposition:

1. **Breaking the industrial automation cost barrier** — Typical commercial PLCs cost between 100 USD and several thousand USD, while OpenPLC can reduce the cost to 20-200 USD
2. **Fully open-source and transparent** — Provides complete source code, the only PLC platform that offers all source code
3. **Hardware independence** — Runs on virtually any computing platform (from Arduino to industrial PC)
4. **Dual use in academia and industry** — Serves both as an industrial automation platform and as a framework for cybersecurity research

### 1.3 Target User Groups

| User type | Typical scenario | Requirement characteristics |
|---------|---------|---------|
| Academic researchers | ICS security experiments, control system teaching, SCADA simulation | Need full access to source code, ability to modify runtime behavior |
| Industrial automation engineers | Small production line control, remote site edge PLC | Low cost, standard IEC 61131-3 programming, Modbus communication |
| Educational institutions | Automation courses, PLC programming teaching | Low-cost hardware (Arduino/Raspberry Pi), graphical programming |
| Makers/hobbyists | Home automation, greenhouse control, DIY projects | Simple deployment, community support |
| System integrators | Prototype validation, PoC development | Fast iteration, no license fees |
| Industrial cybersecurity researchers | Vulnerability discovery, attack simulation, IDS/IPS development | Full runtime visibility, controllable experimental environment |

### 1.4 License Model

- **License**: GNU General Public License v3.0 (GPL-3.0)
- **Commercial model**: Open-source and free, Autonomy Logic provides commercial support and Autonomy Edge cloud services
- **Closed components**: None — fully open-source
- **OEM consideration**: GPL-3.0 requires derivative works to be similarly open-source; commercial embedded scenarios must pay attention to license compliance

---

## 2. Technical Characteristics

### 2.1 Core Architecture

OpenPLC Runtime v4 adopts a **Dual-Process Architecture**:

```
+--------------------------------------------------------------+
|                   OpenPLC Runtime v4                         |
+--------------------+-----------------------------------------+
|   Process 1: REST API  |   Process 2: PLC Runtime Core (C/C++) |
|   Server (Python)      |                                       |
|                     |  +-----------------------------------+  |
|  +---------------+  |  | PLC State Machine                 |  |
|  | Flask HTTPS   |  |  | INIT -> STOPPED -> RUNNING        |  |
|  | Port 8443     |  |  |                 -> ERROR          |  |
|  | JWT Auth      |  |  +-----------------------------------+  |
|  | TLS           |  |                                         |
|  +-------+-------+  |  +-----------------------------------+  |
|          |          |  | Scan Cycle Manager                |  |
|  +-------+-------+  |  | Read Inputs -> Execute Logic      |  |
|  | WebSocket     |  |  | -> Write Outputs -> Sleep          |  |
|  | Debug Interface|  |  | SCHED_FIFO Real-time Priority     |  |
|  +-------+-------+  |  +-----------------------------------+  |
|          |          |                                         |
|  +-------+-------+  |  +-----------------------------------+  |
|  | Compilation   |  |  | Plugin Driver System              |  |
|  | Orchestrator  |  |  | (Python + C/C++ plugins)          |  |
|  +---------------+  |  +-----------------------------------+  |
|                     |                                         |
+--------+-----------+  +-----------------------------------+  |
         |               | STruC++ Generated .so Library    |  |
         |               | (dlopen() loaded dynamically)     |  |
         +---------------+-----------------------------------+  |
                         Unix Domain Socket IPC
                         /run/runtime/plc_runtime.sock
```

#### Process 1: REST API Server (Python/Flask)

- **Path**: `webserver/`
- **Port**: 8443 (HTTPS, self-signed TLS certificate)
- **Functions**:
  - REST API for OpenPLC Editor communication
  - WebSocket debug interface
  - Compilation orchestration (coordinating the compilation process of PLC programs)
  - User authentication management (JWT)
- **Entry point**: `webserver/app.py`

#### Process 2: PLC Runtime Core (C/C++)

- **Path**: `core/src/plc_app/`
- **Executable**: `build/plc_main`
- **Scheduling policy**: SCHED_FIFO (real-time priority)
- **Functions**:
  - Deterministic scan cycle execution (Deterministic Scan Cycle)
  - PLC state machine management (INIT / RUNNING / STOPPED / ERROR / EMPTY)
  - Communicates with the REST API process through Unix Domain Socket
  - Dynamically loads the compiled PLC program (.so shared library)

#### Inter-Process Communication (IPC)

- **Command Socket**: `/run/runtime/plc_runtime.socket` (text protocol, for start/stop/status commands)
- **Log Socket**: `/run/runtime/log_runtime.socket` (real-time log stream)
- **Client**: `webserver/unixclient.py`
- **Server side**: `core/src/plc_app/unix_socket.c`

### 2.2 Key Technical Capabilities

#### Compiler Technology

The OpenPLC compiler has gone through three evolutions:

| Stage | Compiler | Feature | Status |
|------|--------|------|------|
| v1-v3 | LDmicro (modified) | Ladder Diagram only, generates ANSI C | Deprecated |
| v3 | MatIEC | IEC 61131-3 v2, all 5 languages supported, generates macro-heavy C code | Superseded |
| v4 | **STruC++** | IEC 61131-3 Edition 3, generates C++17 (classes, virtual methods, templates), supports OOP | Current mainstay |

Key features of **STruC++ (released 2025-2026)**:

- Supports all object-oriented features of IEC 61131-3 Edition 3 (methods, interfaces, inheritance, properties)
- Supports CODESYS extensions (POINTER TO, typed literals, 64-bit types)
- Can directly import CODESYS v2 (.lib) and v3 (.library) library files
- Built-in unit test framework — PLC program testing at the compiler level
- Interactive REPL environment (`strucpp source.st --build`)
- Developed based on TypeScript, can run in the browser
- Output format is C++17, generating a readable class hierarchy
- Supported IEC 61131-3 languages: ST (Structured Text), IL (Instruction List), LD (Ladder Diagram), FBD (Function Block Diagram), SFC (Sequential Function Chart)

#### Type System

The IEC 61131-3 type system supported by the OpenPLC runtime contains a rich type hierarchy, implemented in STruC++'s `core/strucpp_runtime/include/`:

| Header file | Lines | Content |
|--------|------|------|
| `iec_types.hpp` | 228 | Type base definitions |
| `iec_array.hpp` | 308 | Array type implementation |
| `iec_char.hpp` | 251 | Character type implementation |
| `iec_date.hpp` | 305 | Date type implementation |
| `iec_dt.hpp` | 433 | Date-time combined type |
| `iec_enum.hpp` | 277 | Enum type implementation |
| `iec_located.hpp` | 221 | Located variables (AT address mapping) |
| `iec_memory.hpp` | 94 | Memory management |
| `iec_pointer.hpp` | 508 | Pointer type |
| `iec_retain.hpp` | 83 | Retentive variables (RETAIN) |
| `iec_std_lib.hpp` | 1,041 | Standard library function implementation |
| `iec_string.hpp` | 1,134 | String type implementation |
| `iec_struct.hpp` | 132 | Struct implementation |
| `iec_subrange.hpp` | 364 | Subrange type |
| `iec_time.hpp` | 441 | Time type |
| `iec_tod.hpp` | 318 | Time-of-Day type (Time of Day) |
| `iec_traits.hpp` | 584 | Type traits template |
| `iec_var.hpp` | 501 | Variable infrastructure |
| `iec_wstring.hpp` | 539 | Wide string type |
| `iec_ptr.hpp` | 216 | Smart pointer |
| `debug_dispatch.hpp` | 340 | Debug protocol dispatch |

#### Scan Cycle

The scan cycle model of OpenPLC follows the standard PLC three-phase cycle:

```
1. Read Inputs: plugin driver reads inputs from hardware (digital_input[], analog_input[])
2. Execute Logic: executes the compiled PLC program (ext_config_run__())
3. Write Outputs: plugin driver writes outputs to hardware (digital_output[], analog_output[])
4. Sleep: uses clock_nanosleep() for precise sleep until the next cycle
```

- **Typical cycle time**: 20-50ms (Raspberry Pi), 5-10ms (industrial PC), 10-20ms (ESP32)
- **Real-time scheduling**: SCHED_FIFO priority, requires root privileges or CAP_SYS_NICE
- **Recommendation**: Dedicated CPU core + PREEMPT_RT kernel (optional but beneficial)

#### PLC State Machine

```
INIT -> STOPPED -> RUNNING -> STOPPED -> RUNNING (loop)
                    -> ERROR -> STOPPED
                    -> EMPTY (no program state)
```

### 2.3 Supported Hardware/Platforms

OpenPLC v4 supports virtually every platform capable of running Linux:

| Platform type | Specific hardware | Recommended scenario | Cycle time |
|---------|---------|---------|---------|
| Single-board computer | Raspberry Pi 3/4/5 | Education, prototyping | 20-50ms |
| Single-board computer | BeagleBone Black | Industrial edge | To be confirmed |
| Single-board computer | x86 Linux PC | High-performance scenarios | 5-20ms |
| Industrial PC | Beckhoff CX, Siemens IOT2000 | Tier 3 industrial | 5-10ms |
| Microcontroller | Arduino Uno/Mega (v3 compatible) | Ultra-low-cost | 10-20ms |
| Microcontroller | ESP32 | IoT edge | 10-20ms |
| Microcontroller | Arduino Nano, MKR series | Small footprint scenarios | To be confirmed |
| Microcontroller | RP2040 (Raspberry Pi Pico) | Ultra-low-cost | To be confirmed |
| Container | Docker (multi-arch: x86_64, ARM64, ARM32) | Cloud/testing | Depends on the host |

### 2.4 Programming Languages and Development Toolchain

#### Supported IEC 61131-3 Languages

| Language | Abbreviation | Type | v4 support status |
|------|------|------|------------|
| Ladder Diagram | LD | Graphical | Fully supported |
| Structured Text | ST | Textual | Fully supported |
| Function Block Diagram | FBD | Graphical | On roadmap (missing in early v4) |
| Instruction List | IL | Textual | Supported (retired but compatible) |
| Sequential Function Chart | SFC | Graphical | On roadmap (missing in early v4) |
| Python scripting | Python | Textual | On roadmap |
| C/C++ inline | C/C++ | Textual | Supported (Arduino target) |

#### Development Toolchain Flow

```
OpenPLC Editor (TypeScript/Electron)
  |
  | 1. Design the PLC program with LD/ST/FBD
  | 2. Editor local compilation: JSON -> XML -> ST -> C/C++ (STruC++)
  | 3. Pack as program.zip
  |
  +-- HTTPS POST /api/upload-file (JWT auth)
  |
  v
OpenPLC Runtime
  |
  | 4. Verify and extract to core/generated/
  | 5. scripts/compile.sh compiles with CMake + GCC
  | 6. Produce build/libplc_<hash>.so shared library
  | 7. dlopen() dynamic loading and execution
  |
  v
SCHED_FIFO real-time execution
```

### 2.5 Thread Model in Detail

The thread model of OpenPLC Runtime v4 is based on SCHED_FIFO real-time priority design, and the core threads include:

| Thread | Role | Scheduling policy | Priority | Responsibility |
|------|------|---------|--------|------|
| PLC scan thread | Main execution | SCHED_FIFO | High (default 50) | Scan cycle loop: read inputs -> execute logic -> write outputs -> sleep |
| Unix Socket listener thread | IPC | SCHED_OTHER | Normal | Handles command and log requests from the REST API process |
| EtherCAT bus thread (v4.1+) | Fieldbus | SCHED_FIFO | High (dedicated) | Periodic data exchange with EtherCAT slaves |
| Plugin driver thread | I/O | Per plugin configuration | Variable | Each plugin can create its own thread for hardware polling |

**Scan cycle timing**:

```
cycle start                              cycle end
  |                                         |
  +-- Read Inputs -------------------- t_read ---+
  +-- Execute Logic ------------------ t_exec ---+
  +-- Write Outputs ------------------ t_write ---+
  +-- Sleep (until next cycle) ------- t_sleep ---+
```

Scan cycle time = t_read + t_exec + t_write + t_sleep. The cycle frequency is set by the user in the runtime configuration (typical value 20ms = 50Hz).

**EtherCAT cycle thread** (added in v4.1.0-rc):

- Dedicated SCHED_FIFO thread for EtherCAT bus data exchange
- Associated with IEC tasks (IEC Task) through tick divisor
- Uses the Welford online algorithm to compute scan cycle statistics (EWMA exponentially weighted moving average)
- Diagnostic data includes: cycle time, jitter (Jitter), frame loss statistics

**Real-time requirements**:

- Requires root privileges or `CAP_SYS_NICE` capability
- Recommended dedicated CPU core (bound through taskset)
- PREEMPT_RT kernel optional but beneficial (reduces scheduling latency)
- Real-time kernel may reduce cycle jitter from +/-500us to +/-50us (to be confirmed)

### 2.6 Architectural Differences Between v4 and v3

| Dimension | OpenPLC v3 (archived) | OpenPLC v4 (current) |
|------|---------------------|-------------------|
| Architecture | Single process (Python Flask + C runtime integrated) | Dual process (Python API Server + C/C++ real-time kernel separated) |
| Compiler | MatIEC (IEC 61131-3 v2, generates C) | STruC++ (IEC 61131-3 Ed 3, generates C++17, supports OOP) |
| Editor | Python 2.7/wxPython desktop app | TypeScript/Electron, cross-platform (Win/Mac/Linux) |
| Code generation | Macro-heavy C, flat-index variable API | C++17 class hierarchy, hierarchical debug addressing |
| Real-time | SCHED_FIFO, single thread | SCHED_FIFO, supports EtherCAT dedicated thread |
| Security | No built-in security | TLS + JWT + file upload validation |
| Deployment | Manual dependency installation | One-click install script + systemd service + Docker |
| Hardware support | Configured through hardware layer code box | Plugin system (Python + C/C++ two types) |
| Debug | Basic | WebSocket real-time variable monitoring and forcing |
| IPC | Python function calls (Web and runtime in the same process) | Unix Domain Socket dual-process communication |
| Maintenance status | Archived (End of Life) | Active development |

### 2.7 STruC++ Compiler Architecture in Detail

STruC++, as the key technical breakthrough of OpenPLC v4, has an architecture divided into the following layers:

#### Frontend

- **Lexical analysis** (Lexer): implemented based on TypeScript, supports UTF-8 encoded ST source code
- **Syntax analysis** (Parser): Recursive Descent Parser, supports IEC 61131-3 Edition 3 syntax
- **Abstract syntax tree** (AST): typed AST nodes represent all IEC language constructs

#### Semantic Analysis

- **Symbol table**: global symbol resolution for variables, function blocks, functions, methods
- **Type checking**: complete IEC 61131-3 Edition 3 type system validation
- **Overload resolution**: function and operator overload disambiguation
- **OOP semantics**: method invocation, interface implementation, inheritance hierarchy validation

#### Backend

- **Code generation**: translate the AST into C++17 source code
- **Generated artifacts**: `Configuration` class (entry point), `Task` class (each IEC task), `Program`/`FunctionBlock` instances
- **Runtime executable export**: `--build` mode generates a standalone executable, supports interactive REPL
- **Shared library export**: generates `.so` files for loading by the runtime's `dlopen()`

#### Test Framework

```
# Compile and run tests
strucpp source.st --test tests.st

# Interactive run (REPL mode)
strucpp my_program.st --build

# See help commands in the runtime
> help
> cycle           # Execute one scan cycle
> force %QX0.0 true  # Force output
> inspect %IW0       # Inspect input variables
```

#### STruC++ and Runtime ABI Contract

Runtime v4 interacts with the generated .so through the following C-linkage exported symbols:

| Symbol | Type | Purpose |
|------|------|------|
| `strucpp_get_config()` | Function | Get the Configuration entry point |
| `strucpp_set_locks()` | Function | Provide mutex pointers |
| `strucpp_get_located_vars()` | Function | Get the located variable descriptor table |
| `strucpp_get_located_var_count()` | Function | Get variable count |
| `strucpp_debug_array_count()` | Function | Debug protocol array count |
| `strucpp_debug_elem_count()` | Function | Debug protocol element count |
| `strucpp_debug_set()` | Function | Write variable (debug) |
| `strucpp_debug_read()` | Function | Read variable (debug) |
| `g_config` | Global variable | Configuration_CONFIG0 instance pointer |

---

## 3. Feature Overview

### 3.1 Main Function Modules

#### Runtime Core Modules

| Module | Path | Responsibility |
|------|------|------|
| PLC main loop | `core/src/plc_app/plc_main.c` | Runtime entry, signal handling, initialization |
| State management | `core/src/plc_app/plc_state_manager.cpp` | PLC state machine management, .so load/unload |
| Scan cycle | `core/src/plc_app/scan_cycle_manager.c` | Deterministic timing control |
| Debug protocol | `core/src/plc_app/debug_handler.c` | WebSocket debug protocol implementation |
| I/O buffer | `core/src/plc_app/image_tables.cpp` | I/O image table management |
| Watchdog | `core/src/plc_app/utils/watchdog.c` | System health monitoring |
| Logging | `core/src/plc_app/utils/log.c` | Circulating log buffer |
| Timer | `core/src/plc_app/utils/timing.c` | High-precision time management |

#### Web Server Modules

| Module | Path | Responsibility |
|------|------|------|
| REST API | `webserver/restapi.py` | Program upload, status query, control API |
| WebSocket debug | `webserver/debug_websocket.py` | Real-time variable monitoring and forcing |
| Compilation orchestration | `webserver/plcapp_management.py` | Compilation process coordination |
| Runtime management | `webserver/runtimemanager.py` | PLC process start/stop |
| Configuration management | `webserver/config.py` | Runtime configuration |
| Authentication | `webserver/credentials.py` | TLS certificate generation |

#### Supported Communication Protocols

| Protocol | Role | Port | Purpose |
|------|------|------|------|
| Modbus TCP | Server + Client | 502 | SCADA/HMI communication |
| Modbus RTU | Server + Client | Serial port | Serial device communication |
| EtherNet/IP | Server | 44818 (to be confirmed) | Allen-Bradley compatible |
| PCCC | Server | - | Allen-Bradley legacy protocol |
| DNP3 | Server | 20000 | Power/energy industry |
| Snap7 (S7) | Server | 102 (to be confirmed) | Siemens S7 compatible |
| EtherCAT | Master | - | High-speed fieldbus |
| OPC UA | Server (plugin) | 4840 (to be confirmed) | Information model integration |

#### Communication Protocol Address Mapping

OpenPLC uses standard PLC memory areas for protocol access:

| Memory area | Data type | Purpose |
|---------|---------|------|
| %IX0.0-%IX0.n | bool | Digital input |
| %QX0.0-%QX0.n | bool | Digital output |
| %IW0-%IWn | int | Analog input |
| %QW0-%QWn | int | Analog output |
| Modbus Holding Registers | int16_t | Optional communication area |

### 3.2 Key Workflows

#### Workflow: PLC Program Development and Deployment

1. **Create** — Design the program with LD, ST, or FBD in OpenPLC Editor v4
2. **Local compilation** — Editor compiles the program to ST, then compiles it to C++17 through STruC++, and packs it as program.zip
3. **Upload** — Editor uploads to Runtime via HTTPS POST `/api/upload-file` (JWT auth)
4. **Remote compilation** — Runtime verifies and decompresses, then compiles to a .so shared library with CMake + GCC
5. **Execution** — Runtime loads the .so through `dlopen()`, enters RUNNING state, and starts the scan cycle
6. **Debug** — Editor connects to `/api/debug` via WebSocket for real-time variable monitoring and forcing

#### Workflow: Hardware I/O Integration

1. Create or configure `plugins.conf` in Runtime
2. Choose the plugin type: Python (type=0) or Native C/C++ (type=1)
3. Implement the core callback functions:
   - `read_inputs()` — read inputs from hardware
   - `write_outputs()` — write outputs to hardware
   - `update_config()` — configuration update handling
4. Python plugins support isolated virtual environments (per-plugin venv)

### 3.3 Extension Mechanisms

Extension in OpenPLC is mainly implemented through three mechanisms:

1. **Plugin System**:
   - Python plugins run in isolated virtual environments
   - C/C++ native plugins are compiled directly into the runtime
   - Plugin types are configured in `plugins.conf`
   - Example plugins are located in `core/src/drivers/plugins/python/` and `core/src/drivers/plugins/native/`

2. **Custom hardware drivers**:
   - Implement `updateBuffersIn()` and `updateBuffersOut()` through the HAL interface
   - Includes digital input/output, analog input/output, Modbus registers
   - Supports EtherCAT slave configuration (EtherCAT Slave Information file parsing)

3. **STruC++ compiler extensions**:
   - Proprietary `.stlib` library format (JSON with metadata + ST/C++ source code)
   - Can import CODESYS v2 (.lib) and v3 (.library) library files
   - Supports user-defined function blocks and libraries

### 3.4 Compilation Pipeline in Detail

The compilation flow of OpenPLC v4 executes partly on the Editor side and partly on the Runtime side, forming a unique staged compilation pipeline:

#### Level 1: Editor-side pre-compilation (TypeScript)

```
Ladder diagram/function block diagram (graphical elements in the graphical editor)
  -> JSON serialization
  -> XML intermediate representation (IEC 61131-3 standard XML format, saved as .xml)
  -> ST code generation (structured text, saved as .st)
  -> STruC++ frontend parsing (syntax + semantic analysis)
  -> C++17 source code generation
  -> Packed as program.zip (containing .cpp source files and CMakeLists.txt)
```

#### Level 2: Runtime-side remote compilation (C/C++)

```
Editor HTTPS POST -> /api/upload-file (JWT auth)
  -> Runtime webserver receives and saves to core/generated/
  -> scripts/compile.sh calls CMake configuration
  -> GCC compiles to .so shared library
  -> Outputs to build/libplc_<sha256>.so
```

#### Level 3: Runtime dynamic loading

```
plc_state_manager.cpp calls dlopen("build/libplc_<sha256>.so", RTLD_NOW)
  -> dlsym("strucpp_get_config") obtains the Configuration entry point
  -> dlsym("strucpp_set_locks") sets the mutex
  -> Traverse ConfigurationInstance, locate all IEC variables
  -> Bind image_tables buffer pointers to located variables
  -> Enter RUNNING state, start the scan cycle
```

- **Compilation cache**: Runtime caches already-compiled .so files; when the same program is uploaded, no recompilation is needed
- **Incremental compilation**: Recompilation is triggered only when the IEC source code changes (detected through content hash)

### 3.5 Hardware Abstraction Layer (HAL) Design

Although OpenPLC's HAL shares its name conceptually with LinuxCNC HAL, its implementation is more lightweight. It is a callback-function-based plugin interface:

```
+------------------------------+
|      OpenPLC Runtime         |
|                              |
|  +------------------------+  |
|  |    HAL interface layer |  |
|  |  updateBuffersIn()     |  |
|  |  updateBuffersOut()    |  |
|  +--------+---------------+  |
|           |                  |
|  +--------+---------------+  |
|  |    Plugin driver layer |  |
|  |  +------+ +--------+   |  |
|  |  |RPi   | |Modbus  |   |  |
|  |  |GPIO  | |RTU     |   |  |
|  |  +------+ +--------+   |  |
|  +--------+---------------+  |
|           |                  |
|  +--------+---------------+  |
|  |  Physical HW/sim layer  |  |
|  |  GPIO / serial / network |  |
|  +------------------------+  |
+------------------------------+
```

**HAL data buffers**:

| Buffer array | Type | Read/write location |
|---------|------|---------|
| `bool digital_input[]` | Digital input | Updated in `updateBuffersIn()` |
| `bool digital_output[]` | Digital output | Read in `updateBuffersOut()` |
| `int analog_input[]` | Analog input | Updated in `updateBuffersIn()` |
| `int analog_output[]` | Analog output | Read in `updateBuffersOut()` |
| `int16_t input_register[]` | Modbus input register | Optional, used by the Modbus driver |
| `int16_t holding_register[]` | Modbus holding register | Optional, used by the Modbus driver |

**Custom hardware driver development**: Developers need to implement two core functions:

- `updateBuffersIn()` — read the current state of physical inputs into `digital_input[]` and `analog_input[]`
- `updateBuffersOut()` — write `digital_output[]` and `analog_output[]` to the physical outputs

### 3.6 Debug Protocol

The debug protocol of OpenPLC v4 is based on WebSocket and supports the following functions:

| Function code | Name | Purpose |
|-------|------|------|
| FC 0x41 | ARRAY_COUNT | Get the variable array count |
| FC 0x42 | ELEM_COUNT | Get the element count of a specified array |
| FC 0x43 | SIZE | Get the variable byte size |
| FC 0x44 | SET | Write variable value (supports Force) |
| FC 0x45 | READ | Read variable value |

Debug session flow:
1. Editor connects to Runtime's `/api/debug` endpoint via WebSocket
2. Editor sends FC 0x45 to poll variables in the watch list
3. Editor forces variable values via FC 0x44 (Force)
4. Runtime updates the debug buffer at the end of each scan cycle
5. Editor computes variable changes and updates the UI display

In v4, the debug protocol was upgraded from flat-index addressing to hierarchical addressing (`arr_idx.elem_idx`), supporting hierarchical browsing of complex data structures.

---

## 4. Current Status and Ecosystem

### 4.1 Current Version and Activity

| Metric | Data |
|------|------|
| OpenPLC v3 GitHub Stars | ~1,565 |
| OpenPLC Editor v4 GitHub Stars | ~228 (TypeScript) |
| OpenPLC Runtime v4 GitHub Stars | ~132 (Python + C/C++) |
| STruC++ GitHub Stars | ~44 (TypeScript) |
| OpenPLC v3 Forks | ~598 |
| OpenPLC Editor v4 Contributors | ~30 |
| v3 status | Archived (Archived / End of Life) |
| v4 latest stable | v4.0.6-beta |
| v4 latest pre-release | v4.1.0-rc.3 (2026-05-22) |
| Editor latest version | v4.1.4 (2026-02-28) |
| Main development languages | TypeScript (Editor), C/C++ (Runtime Core), Python (API Server) |

### 4.2 Community Size/User Base

- **Academic papers**: Google Scholar search for "OpenPLC" returns more than 200 related papers (as of 2026)
- **Main research directions**: ICS cybersecurity (most), industrial control system simulation, intrusion detection, Modbus protocol security
- **Core paper citations**: 2014 original paper cited 104 times; 2018 Computers & Security paper cited extensively
- **Industrial applications**: Small manufacturing, water treatment, HVAC, agricultural irrigation, intelligent transportation
- **User forum**: https://openplc.discussion.community — 9,000+ posts, active community

### 4.3 Ecosystem

| Ecosystem component | Description |
|---------|------|
| **OpenPLC Editor** | Cross-platform desktop IDE (Windows/macOS/Linux), based on TypeScript/Electron |
| **OpenPLC Runtime** | Headless PLC runtime, supports REST API remote control |
| **STruC++** | Next-generation IEC 61131-3 compiler |
| **OpenPLC61850** | Academic branch — adds IEC 61850 MMS protocol support |
| **OpenPLC Aqua** | Security-enhanced branch — adds encryption, whitelist, TLS, and other features |
| **Autonomy Edge** | Commercial cloud service — remote management of OpenPLC Runtime |
| **HMI Builder** | Web-based HMI builder tool |
| **Third-party extension boards** | Pixtend (Raspberry Pi industrial I/O expansion), Sequent Microsystems Mega-IO HAT |

### 4.4 Latest Development Trends

1. **STruC++ compiler replaces MatIEC** — The OpenPLC community's twenty-year compiler dependency is broken; STruC++ supports IEC 61131-3 Edition 3 and CODESYS compatibility
2. **v4 full rewrite** — Editor migrated from Python/wxPython to TypeScript/Electron; Runtime adopts a dual-process architecture
3. **EtherCAT support enhancement** — v4.1.0 adds SCHED_FIFO-based EtherCAT bus threads, scan statistics, and Welford diagnostics
4. **Security enhancement** — TLS encryption + JWT authentication built in from the start of v4 design
5. **OPC UA integration** — Supports the OPC UA protocol through the plugin system
6. **.so-based dynamic loading** — STruC++ generates shared libraries, loaded by the runtime through `dlopen()`, supporting hot-update potential
7. **CI/CD integration** — STruC++'s built-in test framework supports automated execution of PLC program tests in CI pipelines

### 4.5 Security Assessment

The security characteristics of OpenPLC differ significantly across versions:

#### v3 security deficiencies (known)

OpenPLC v3 did not consider security at the start of its design; known issues include:

- **Lack of encryption**: All communication (Web, Modbus) is in plaintext
- **Lack of authentication**: The Web interface uses default credentials (openplc/openplc), and Modbus has no authentication
- **Lack of integrity protection**: Uploaded program files have no digital signature or hash verification
- **Historical program leakage**: Attackers can obtain all previously uploaded PLC programs
- **Control logic injection**: User programs running in memory can be modified without credentials
- **Hardware layer code box**: Allows arbitrary code execution (CVE-2021-31630)
- **Insufficient file upload validation**: May lead to path traversal or file inclusion attacks

These issues have been verified by multiple academic papers (IEEE Access 2024, INF 2023, etc.).

#### v4 security enhancements

OpenPLC Runtime v4 has built-in security features from the start of its design:

- **TLS encryption**: All HTTP communication is encrypted through self-signed TLS certificates
- **JWT authentication**: Users receive a JSON Web Token after login; API requests require a Bearer Token
- **File upload validation**: Strict file type and content validation
- **Unix Domain Socket isolation**: The API process and the real-time kernel communicate via IPC without sharing memory
- **Plugin isolation**: Each Python plugin runs in an independent virtual environment

#### Known limitations

- **No SIL certification**: OpenPLC has not passed IEC 61508 functional safety certification and is not suitable for safety-critical applications
- **No redundancy architecture**: No dual-machine hot standby or failover mechanism
- **No audit log**: Operation logging functionality is limited
- **No access control granularity**: Only user/password-level authentication is supported, not role-based permission management
- **Operating system dependency**: Security depends heavily on the hardening level of the underlying operating system

#### Academic security enhancement branches

| Branch | Enhancement features |
|------|---------|
| **OpenPLC Aqua** | Credential encryption + Web server whitelist + SSL/TLS + intrusion detection |
| **OpenPLC61850** | IEC 61850 MMS protocol support, including corresponding security considerations |
| **AESI-PLC** | ST file integrity verification + memory protection + encrypted communication |

---

## 5. Market Positioning

### 5.1 Main Application Industries and Scenarios

| Industry | Typical application | Deployment tier |
|------|---------|---------|
| Education/academia | PLC programming teaching, automation courses, research experiment platform | Tier 1 (Raspberry Pi) |
| Cybersecurity research | ICS attack simulation, vulnerability research, intrusion detection systems | Tier 1-2 (Linux PC) |
| Small manufacturing | Simple production line control, pump sequence control, packaging control | Tier 2-3 (industrial Pi) |
| HVAC | HVAC control, building automation | Tier 2 (Raspberry Pi) |
| Agriculture | Irrigation control, greenhouse environment monitoring, livestock automation | Tier 1-2 |
| Water utility | Water treatment plant control, pump station remote control | Tier 2 (edge gateway) |
| Intelligent transportation | Traffic light control (with actual cases) | Tier 2 |
| Energy | Photovoltaic tracking, substation monitoring (via OpenPLC61850) | Tier 2-3 |

**Four deployment tiers**:

| Tier | Hardware | Cost | Cycle time | Applicable scenarios |
|------|------|------|---------|---------|
| Tier 1 | Raspberry Pi + generic I/O HAT | 80-200 USD | 50-100ms | Education, PoC, non-critical control |
| Tier 2 | Raspberry Pi + industrial expansion board (Pixtend) | 400-800 USD | 20-50ms | Edge PLC, remote sites |
| Tier 3 | Industrial PC + EtherCAT | 1,500-5,000 USD | 5-10ms | Multi-axis control, high-speed scanning |
| Tier 4 | Arduino/ESP32 bare metal | 20-60 USD | 10-20ms | Remote sensors, IoT terminals |

### 5.2 Competitor Comparison

| Dimension | OpenPLC | CODESYS | Beckhoff TwinCAT | Siemens S7 | Arduino PLC IDE |
|------|---------|---------|-----------------|-----------|----------------|
| Open source | Fully open-source (GPL-3.0) | Commercial (limited free version) | Commercial | Commercial | Commercial (based on OpenPLC) |
| License fee | Zero | Limited features in free version | License purchase required | High | Free for Arduino boards |
| IEC 61131-3 | 5 languages (Ed 3) | Fully supported | Fully supported | Supported | Partially supported |
| Safety certification | No SIL | SIL 2/3 | SIL 2/3 | SIL 3 | None |
| Real-time | Soft real-time (no hard real-time kernel) | Hard real-time | Hard real-time | Hard real-time | Limited |
| Hardware support | Very broad (Arduino to PC) | Windows + specific hardware | Windows + Beckhoff | Siemens hardware | Arduino family |
| Communication protocols | 5+ types (Modbus/ENIP/EtherCAT) | Very many protocols supported | Very many protocols supported | Profinet/ProfiBus | Mainly Modbus |
| Community size | Medium (large in academia) | Large | Large | Very large | Medium |
| Total cost of ownership | Very low | Medium | High | Very high | Very low |
| Commercial support | Limited (Autonomy Logic) | Complete | Complete | Complete | Arduino support |

### 5.3 Industry Citation Cases

The following are actual deployment cases of OpenPLC in industry and research (from public literature and community reports):

#### Academic and educational

- **Mississippi State University** (2014-2018): the original paper's home institution, continuously used for ICS security courses
- **Shanghai Jiao Tong University** (2022): a real-time anomaly detection framework based on OpenPLC
- **Lancaster University** (2023): reference platform for the secure PLC programming community-driven initiative
- **Brandenburg University of Technology** (2023-2024): multiple OpenPLC vulnerability discovery and security enhancement studies

#### Industrial and public services

- **Intelligent transportation systems**: community reports show multiple traffic light control systems deployed based on OpenPLC
- **Water treatment**: water treatment plant simulation and monitoring scenarios verified in academic papers
- **Agricultural automation**: irrigation control and greenhouse environment monitoring (multiple deployment tiers)
- **HVAC control**: HVAC control in building automation scenarios

#### Industrial control security research

OpenPLC has become the **standard simulation platform** for ICS security. As of 2024, more than 50 academic papers use it as an experimental subject, covering:

- Modbus protocol injection attacks and defenses
- Control logic injection and tampering attacks
- Man-in-the-Middle attacks and replay attacks
- Machine-learning-based anomaly detection systems
- PLC malware detection methods
- Proprietary protocol reverse engineering

---

## 6. Product Features

### 6.1 Unique Advantages over Comparable Products

1. **The only fully open-source industrial-grade PLC**:
   - Provides all source code (Runtime + Editor + Compiler)
   - No black-box components — all communication protocols and runtime behavior are fully transparent
   - The only PLC platform that can be fully reproduced in academic papers

2. **Extremely low cost**:
   - Hardware cost as low as 20 USD (Arduino)
   - Zero license fees
   - Flexible deployment tiers; the same software stack can scale from Arduino to industrial PC

3. **Extremely broad hardware compatibility**:
   - Full-platform coverage from 8-bit AVR to 64-bit ARM/x86
   - The only modernized PLC software that supports the Arduino family
   - Docker support makes cloud-native deployment possible

4. **Academic research framework**:
   - Has become the de facto standard framework for ICS cybersecurity research
   - Hundreds of academic papers use it as an experimental platform
   - Multiple academic branches (OpenPLC61850, OpenPLC Aqua)

5. **Compiler innovation**:
   - STruC++ is the first open-source compiler that supports IEC 61131-3 Edition 3
   - Built-in unit test framework (PLC program testing without a specific IDE or hardware)
   - Browser-executable (based on TypeScript)

### 6.2 Signature Features or Design Philosophy

- **"Dual-process decoupled architecture"** — Separates REST API processing from real-time PLC execution, ensuring real-time behavior is not affected by Web requests
- **"Hardware-independent IEC 61131-3 runtime"** — Decoupled through the HAL layer; the same PLC program can run on different hardware
- **"Dynamic .so loading"** — The compiled PLC program is dynamically loaded by the runtime as a shared library, supporting full runtime polymorphism of C++ classes
- **"Compiler with built-in unit testing"** — STruC++'s `--test` mode pioneered CI/CD for PLC development
- **"Advancing industrial application through academic validation"** — Growing from a doctoral project into an industrially usable platform

### 6.3 Innovative Design Philosophy

OpenPLC's design philosophy contains several ideas worth noting:

#### The evolution path "from academia to industry"

OpenPLC started as a doctoral project and, after 12 years of development, became an industrially usable platform. Its evolution path is:

1. **Phase 1 (2014-2015)**: paper concept validation, only supports Arduino + LD
2. **Phase 2 (2016-2018)**: OpenPLC v2, software PLC mode + Modbus support
3. **Phase 3 (2018-2023)**: OpenPLC v3, MatIEC compiler + Web UI + multi-protocol
4. **Phase 4 (2023-2026)**: OpenPLC v4, STruC++ + TypeScript IDE + dual-process architecture

The reference value of this evolution path for OpenDIADS is that there is no need to pursue feature completeness from the start; instead, maturity comes gradually through continuous community-driven iteration.

#### "Compiler-centric" design

OpenPLC concentrates key innovation at the compiler level (from MatIEC to STruC++), rather than at the runtime level. The benefits of this strategy are:

- Compiler improvements can immediately benefit all target platforms (Arduino, Raspberry Pi, Linux PC)
- Compiler-level optimizations (OOP, type system, test framework) are unaffected by runtime architecture changes
- Independent of specific hardware or operating systems, maximizing cross-platform benefits

#### "Ready-to-use" deployment philosophy

OpenPLC v4 emphasizes lowering the deployment barrier through one-click install scripts, systemd service automation, and Docker containerization. This contrasts sharply with the traditional industrial automation model, which requires professional engineers and takes days to deploy.

---

## 7. Reference Value for OpenDIADS

### 7.1 Architectural Designs/Ideas Worth Borrowing

#### 1. Dual-process separation architecture

OpenPLC v4 separates the **REST API process** (Python/Flask) from the **PLC real-time kernel** (C/C++ SCHED_FIFO), communicating through a Unix Domain Socket. This design ensures:

- The HTTP overhead of the REST API and the Python GIL do not pollute the real-time path
- The PLC kernel can be restarted independently at any time without affecting the API service
- The security layer (TLS/JWT) is concentrated in the API process, avoiding burden on real-time threads

**OpenDIADS reference**: The Runtime module may consider a similar separation architecture — decoupling the control plane (management API) from the data plane (real-time control).

#### 2. IEC 61131-3 compiler flow

```
IEC 61131-3 Source (ST/LD/FBD/IL/SFC)
  -> XML Intermediate
  -> ANSI C / C++17 Code Generation (MatIEC / STruC++)
  -> GCC/CMake Binary Compilation
  -> Dynamic Loading (.so / dlopen)
```

**OpenDIADS reference**: If IEC 61131-3 support is needed, this three-stage compilation pipeline can be borrowed (source language -> intermediate representation -> compilation -> dynamic loading).

#### 3. Pluggable I/O drivers

OpenPLC's plugin system abstracts hardware through `read_inputs()` / `write_outputs()` callback functions, supporting both Python and C/C++ plugin types. This is highly consistent with the `HalTransport` trait idea in the OpenDIADS HAL design.

#### 4. Dual-purpose positioning

OpenPLC demonstrates that a control platform can simultaneously serve two distinct markets: **industrial applications** and **academic research**. The OpenDIADS Studio IDE + Simulator combination also has the potential to cover both development and simulation scenarios.

### 7.2 Portability/Adaptability of Technical Modules

| Technical module | Description | Portability value |
|---------|------|---------|
| **STruC++ IEC 61131-3 compiler** | Generates C++17, supports Edition 3 | High, if OpenDIADS needs PLC language support |
| **MatIEC lexer/parser** | Mature flex/bison implementation | Medium, can serve as an ST parsing reference |
| **Modbus protocol stack** | Mature TCP/RTU Server+Client implementation | High, OpenDIADS ultimately needs Modbus integration |
| **Plugin system architecture** | Unified hardware I/O abstraction | High, complementary to the OpenDIADS HAL design |
| **Scan cycle management** | clock_nanosleep high-precision timing | Medium, OpenDIADS RT scheduling can reference |
| **PLC state machine** | INIT/STOPPED/RUNNING/ERROR model | High, standard IEC state model |

### 7.3 Differences and Complementarity with OpenDIADS Positioning

| Dimension | OpenPLC | OpenDIADS |
|------|---------|---------|
| Core positioning | Open-source PLC runtime (replacement for commercial PLC) | Industrial control system simulation platform |
| Target users | PLC programmers, industrial control engineers, security researchers | Control engineers, system integrators, developers |
| Programming approach | IEC 61131-3 languages | Multiple languages + visual development (in planning) |
| Real-time | SCHED_FIFO soft real-time | Hard real-time + simulation dual mode (in planning) |
| Compiler | STruC++ (IEC 61131-3 -> C++17) | To be determined (in planning) |
| Communication | Modbus/DNP3/ENIP/EtherCAT | JSON-RPC/REST + HAL (in planning) |
| HAL | Lightweight plugin abstraction (read/write callbacks) | Complete communication primitive system (Signal/StreamChannel/RPC) |
| Hardware support | Very broad (Arduino to PC) | Simulation-first + physical HAL interface (in planning) |
| Safety certification | None | None (simulation platform does not require SIL) |

**Complementary relationship**:

- OpenPLC's **compiler and runtime** can serve as the low-level control execution engine of OpenDIADS
- OpenDIADS's **HAL design** (3 signal primitives + amw abstraction + 14 type system) is conceptually richer than OpenPLC's HAL and can provide a more powerful communication abstraction
- The hardware abstraction layer philosophy of both is consistent, but the design depth differs — OpenPLC's HAL is a simple function callback, while OpenDIADS's HAL is a complete communication middleware
- OpenDIADS can use OpenPLC as a **reference implementation** or **simulation target** — compiling IEC 61131-3 programs and running them in the OpenDIADS Simulator

### 7.4 Detailed Comparative Analysis: OpenDIADS HAL vs OpenPLC HAL

| Dimension | OpenPLC HAL | OpenDIADS HAL (design) |
|------|------------|-------------------|
| Design goal | Unified I/O hardware access interface | Complete real-time communication middleware |
| Primitives | updateBuffersIn/Out callbacks | Signal + StreamChannel + RPC |
| Type system | 6 buffer arrays (bool/int) | 14 types (11 scalars + String + Blob + Array<T>) |
| Thread model | Cyclic scanning (single thread) | Multi-type threads (RT/I/O/event-driven) |
| Discovery mechanism | None (static configuration) | HalDiscovery (3 addressing: anycast/group/unicast) |
| QoS | None | HalQoS (deadline/liveliness/security_domain) |
| Serialization | Direct memory access | FlatBuffers (multi-language interoperation) |
| Multi-language | C/C++ + Python | Rust + C++ + 15 languages (layered) |
| Real-time | SCHED_FIFO scanning | Layered latency (< 1us / ~10us / ~100us) |
| Configuration management | plugins.conf + hardware layer code box | Config Barrier + LockLevel |

OpenPLC's HAL is a typical **I/O abstraction layer** (solving "how to read/write from different hardware"), while OpenDIADS's HAL is a **real-time communication middleware** (solving "how to reliably and in real time exchange data between distributed heterogeneous nodes"). The two have essential differences in design depth and abstraction level, but the simplicity of OpenPLC's HAL (only 6 arrays + 2 functions) reminds OpenDIADS designers to avoid over-engineering.

### 7.5 Open-Source Ecosystem Comparison

| Dimension | OpenPLC ecosystem | OpenDIADS (current/planned) |
|------|-------------|-------------------|
| Contributors | 30+ active contributors (Editor v4) | None (early-stage project) |
| Academic citations | 200+ papers | 0 |
| Commercial support | Autonomy Logic + cloud services | None |
| Community | Forum with 9,000+ posts | None |
| Industrial deployment | Thousands (estimated) | 0 |
| Security research | Extensive (ICS security standard platform) | None |
| Protocol integration | Modbus/DNP3/ENIP/EtherCAT/S7 | JSON-RPC/REST (in planning) |
| Hardware support | 20+ platforms | Simulation-first |

OpenPLC provides OpenDIADS with a reference path for open-source industrial control ecosystem building: starting from academic research, expanding features through continuous community contributions, establishing authority in specific domains (such as ICS security), and then penetrating into broader industrial applications.

---

> **This document is based on public information as of July 2026. Some data (such as detailed features of specific versions) may change as OpenPLC versions iterate. Information marked "to be confirmed" indicates that current public material is insufficient to determine it, and it is recommended to verify directly from the official repository.**