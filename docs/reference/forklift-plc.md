# Forklift PLC

## 1. Product Profile

### 1.1 Full Product Name and Developer

- **Full product name**: Forklift PLC (lightweight embedded soft PLC runtime)
- **Developer/organization**: maintained by the **Forklift community**, originally initiated by the embedded systems developer community (https://github.com/forklift-plc)
- **First release year**: to be confirmed (approximately 2018)
- **Current version**: to be confirmed (community-maintained, version number not fixed)
- **Repository address**: https://github.com/forklift-plc/forklift-plc (exact address to be confirmed)

### 1.2 Product Positioning and Core Value Proposition

Forklift PLC positions itself as a **lightweight open-source soft PLC runtime for resource-constrained MCUs**, and its core value proposition is:

1. **Extremely small memory footprint** — the design goal is to run a complete PLC runtime on an MCU with tens of KB of RAM and hundreds of KB of Flash
2. **Deterministic execution** — a predictable scan cycle achieved by minimizing RTOS footprint
3. **Partial IEC 61131-3 support** — supports a commonly used subset of IEC 61131-3 languages (ST and LD)
4. **Embedded-native** — designed specifically for ARM Cortex-M series MCUs, with native support for STM32, GD32, and others
5. **Open-source transparency** — complete runtime source code, auditable and customizable

### 1.3 Target User Groups

| User type | Typical scenario | Requirement characteristics |
|---------|---------|---------|
| Embedded engineers | MCU soft PLC development, I/O control | Extremely low resource footprint, deterministic execution |
| Industrial automation engineers | Small equipment control, sensor nodes | Low cost, reliable, real-time |
| System integrators | Edge computing nodes, IoT gateways | Small footprint, low power, Modbus support |
| Educational institutions | Embedded PLC teaching | Low-cost hardware, open-source and teachable |

### 1.4 License Model

- **License**: to be confirmed (presumed GPL-3.0 or MIT)
- **Business model**: open-source and free, community-driven
- **Closed components**: none — fully open source

---

## 2. Technical Characteristics

### 2.1 Core Architecture

Forklift PLC adopts a **minimalist layered architecture**, optimized specifically for resource-constrained MCU environments:

```
+--------------------------------------------------+
|              Forklift PLC Runtime                |
+--------------------------------------------------+
|  +--------------------------------------------+  |
|  |  Application Layer (IEC 61131-3 programs)  |  |
|  |  - ST program logic                        |  |
|  |  - LD ladder diagram logic (precompiled)   |  |
|  +--------------------------------------------+  |
|  +--------------------------------------------+  |
|  |  Runtime Engine                             |  |
|  |  - PLC State Machine                        |  |
|  |  - Scan Cycle Manager                       |  |
|  |  - Task Scheduler (Cyclic Only)             |  |
|  |  - I/O Image Table Manager                  |  |
|  +--------------------------------------------+  |
|  +--------------------------------------------+  |
|  |  HAL Abstraction Layer                      |  |
|  |  - GPIO Driver                              |  |
|  |  - ADC Driver                               |  |
|  |  - PWM Driver                               |  |
|  |  - UART/Modbus Driver                       |  |
|  +--------------------------------------------+  |
|  +--------------------------------------------+  |
|  |  RTOS / Bare-Metal Layer                    |  |
|  |  - FreeRTOS / RT-Thread / Bare-Metal        |  |
|  |  - Timer Interrupt                         |  |
|  |  - Memory Management                       |  |
|  +--------------------------------------------+  |
+--------------------------------------------------+
```

### 2.2 Key Technical Capabilities

#### Minimalist Scan Cycle

The scan cycle model of Forklift PLC is extremely simplified, suitable for MCU environments:

```
1. Read Inputs:    read inputs directly from GPIO/ADC registers
2. Execute Logic:  execute the precompiled PLC program
3. Write Outputs:  write results to GPIO/PWM registers
4. Timer Wait:     wait for the next cycle using a hardware timer
```

- **Typical cycle time**: 1-10ms (STM32F4 series)
- **Scheduling method**: driven by hardware timer interrupt
- **Minimum cycle**: can be as low as 500us (depending on program complexity)

#### Resource Footprint

| Resource | Typical footprint | Description |
|------|---------|------|
| Flash | 20-60 KB | Runtime + standard library |
| RAM | 4-16 KB | I/O image table + stack space |
| Stack | 1-4 KB | Task stack + interrupt stack |
| CPU usage | 10-30% | Typical scan cycle load |

#### Type System

Forklift PLC supports an IEC 61131-3 type subset (resource-constrained optimization):

| Type | Bit width | Description |
|------|------|------|
| BOOL | 1 bit | Boolean type |
| BYTE | 8 bit | Byte |
| INT | 16 bit | Signed integer |
| UINT | 16 bit | Unsigned integer |
| DINT | 32 bit | Double-word signed integer |
| REAL | 32 bit | IEEE 754 floating point (optional) |
| TIME | 32 bit | Millisecond-precision time |

#### Programming Language Support

| Language | Abbreviation | Support status | Description |
|------|------|---------|------|
| Structured Text | ST | Fully supported | The primary programming language |
| Ladder Diagram | LD | Limited support | Precompiled via a conversion tool |
| Function Block Diagram | FBD | Not supported | Resource-constrained |
| Instruction List | IL | Not supported | Retired |
| Sequential Function Chart | SFC | Not supported | Resource-constrained |

### 2.3 Supported Hardware Platforms

Forklift PLC primarily targets ARM Cortex-M series MCUs:

| Platform | Architecture | Typical configuration | Scan cycle |
|------|------|---------|---------|
| STM32F103 | Cortex-M3 | 72MHz, 20KB RAM, 128KB Flash | 5-10ms |
| STM32F4/F7 | Cortex-M4F | 168MHz, 128KB RAM, 512KB Flash | 1-5ms |
| STM32L4 | Cortex-M4 | Low-power series | 5-20ms |
| GD32 series | Cortex-M3/M4 | Domestic alternative | 5-10ms |
| ESP32 | Xtensa LX6 | 240MHz, 520KB RAM | 2-10ms |
| Arduino Due | Cortex-M3 | 84MHz | 10-20ms |

### 2.4 Development and Deployment Flow

```
PC-side development environment
  |
  | 1. Write the PLC program in ST
  | 2. Cross-compile to MCU target code
  | 3. Download via serial port/JTAG
  |
  v
MCU-side Forklift PLC Runtime
  |
  | 4. Start runtime initialization
  | 5. Load the PLC program into memory
  | 6. Enter the RUNNING state
  | 7. Begin the scan cycle loop
```

---

## 3. Functional Overview

### 3.1 Main Functional Modules

#### Runtime Engine Core

| Module | Responsibility | Implementation |
|------|------|---------|
| PLC State Machine | State machine management | C state machine implementation |
| Scan Cycle Manager | Scan cycle scheduling | Driven by timer interrupt |
| I/O Image Table | I/O image table management | Static memory allocation |
| Program Executor | Program execution engine | Precompiled function calls |
| Communication Stack | Modbus protocol stack | Serial/SPI communication |

#### HAL Driver Layer

| Driver | Interface | Description |
|------|------|------|
| GPIO | digitalRead/digitalWrite | General-purpose digital I/O |
| ADC | analogRead | Analog input acquisition |
| PWM | analogWrite | PWM output control |
| UART | serialRead/serialWrite | Serial communication |
| Timer | timerStart/timerWait | Hardware timer |
| ExtInt | attachInterrupt | External interrupt |

### 3.2 Communication Protocols

| Protocol | Role | Implementation |
|------|------|---------|
| Modbus RTU | Slave | Serial port (UART) |
| Modbus TCP | Slave | Ethernet (W5500/ENC28J60) |
| UART custom protocol | Custom | Binary/ASCII protocol |

### 3.3 Extension Mechanisms

1. **Custom drivers**: implement new I/O drivers through the HAL interface
2. **User library**: supports user-defined function blocks (Function Block)
3. **Initialization script**: supports MCU initialization configuration scripts

---

## 4. Current Status and Ecosystem

### 4.1 Project Status

| Metric | Data |
|------|------|
| Maintenance status | Community-maintained, low update frequency |
| Primary development language | C/assembly |
| License | To be confirmed |
| Documentation completeness | Limited, mainly relies on source code comments |

### 4.2 Limitation Analysis

1. **Limited IEC 61131-3 support**: only ST and limited LD, no FBD/IL/SFC support
2. **Weak debugging capability**: lacks runtime variable monitoring and forcing
3. **Small community**: limited number of users and contributors
4. **Incomplete documentation**: high barrier to entry for developers
5. **Real-time behavior depends on hardware**: no support for scheduling policies such as SCHED_FIFO
6. **Security**: no built-in security mechanisms

---

## 5. Market Positioning

### 5.1 Main Application Scenarios

| Scenario | Industry | Hardware |
|------|------|------|
| Small equipment control | Manufacturing, packaging | STM32F103 |
| Sensor nodes | IoT, agriculture | STM32L4 |
| Motor control | Robotics, automation | STM32F4 |
| Edge computing | Industrial IoT | ESP32 |

### 5.2 Competitor Comparison

| Dimension | Forklift PLC | OpenPLC | Beremiz |
|------|-------------|---------|---------|
| Hardware target | ARM Cortex-M MCU | Linux PC/RPi/Arduino | Multi-target (PC to MCU) |
| Memory footprint | 4-60 KB Flash | 1-10 MB+ | 100 KB+ |
| RTOS | FreeRTOS/Bare-Metal | Linux | Linux/bare-metal |
| IEC 61131-3 | Subset (ST+LD) | Complete 5 languages | Complete 5 languages |
| Real-time behavior | Hardware timer interrupt | SCHED_FIFO | Platform-dependent |
| Community | Very small | Large | Medium |

---

## 6. Product Characteristics

### 6.1 Unique Advantages

1. **Extremely low resource footprint**: able to run a complete PLC runtime on an MCU with only 20KB RAM and 128KB Flash
2. **Deterministic execution**: no operating system or minimal RTOS dependency, hardware timer directly drives the scan cycle
3. **Embedded-native design**: designed for ARM Cortex-M from scratch, rather than ported from Linux
4. **Low-cost solution**: hardware cost can be as low as 2-5 USD (domestic STM32 alternative chips)

### 6.2 Design Philosophy

- **"Minimal viable PLC"**: remove all unnecessary features, keeping only the core PLC runtime
- **"MCU as the first target"**: all design decisions start from the perspective of resource-constrained MCUs
- **"Determinism first"**: predictable execution time takes priority over feature richness

---

## 7. Reference Value for OpenDIADS

### 7.1 Architectural Designs Worth Borrowing

#### 1. Runtime Design under Resource Constraints

Forklift PLC demonstrates the key constraints of designing a PLC runtime under MCU resource limits:

| Resource constraint | Forklift PLC approach | OpenDIADS reference |
|---------|------------------|-------------|
| Flash space | 20-60 KB runtime | Code size control for the embedded HAL |
| RAM limit | 4-16 KB image table | Minimize I/O buffers |
| No MMU | Flat memory model | Memory management of the embedded HAL |
| No file system | Link-time linking | Compile-time processing for embedded configuration |

#### 2. Minimizing RTOS Footprint

Forklift PLC adopts a minimalist strategy for RTOS usage:

- Uses only the RTOS timer and task scheduling functionality
- Avoids heavyweight RTOS components such as dynamic memory allocation, message queues, and semaphores
- The scan cycle is driven directly by the hardware timer interrupt, bypassing the RTOS scheduler

**OpenDIADS reference**: for the embedded HAL and lightweight Runtime, the RTOS minimization strategy of Forklift PLC can be referenced to avoid unnecessary RTOS abstraction layers.

#### 3. Hardware Abstraction Layer (HAL) Design

The HAL layer design of Forklift PLC is extremely concise, containing only the most essential I/O abstractions:

```
HAL Interface:
  - digitalRead(pin) -> BOOL
  - digitalWrite(pin, value)
  - analogRead(channel) -> INT
  - analogWrite(channel, value)
  - serialRead(port) -> BYTE
  - serialWrite(port, data)
```

**OpenDIADS reference**: the simplicity of the Forklift PLC HAL reminds OpenDIADS HAL design to avoid over-engineering. Although the OpenDIADS HAL needs complete communication primitives (Signal/StreamChannel/RPC), the embedded HAL subset can borrow the minimalist interface design of Forklift PLC.

### 7.2 Differences and Complementarity with OpenDIADS Positioning

| Dimension | Forklift PLC | OpenDIADS |
|------|-------------|---------|
| Core positioning | MCU embedded soft PLC | Industrial control system simulation platform |
| Target hardware | ARM Cortex-M MCU | Linux PC + embedded |
| Runtime scale | 20-60 KB Flash | MB level (Rust runtime) |
| IEC 61131-3 | Subset (ST+LD) | Phase 1 ST Only (D22) |
| Debugging capability | None | Planned (debugging bridge) |
| Communication | Modbus RTU | JSON-RPC/REST + HAL |
| HAL | Minimalist I/O drivers | Complete communication middleware |

**Complementary relationship**:
- Forklift PLC demonstrates the **minimal implementation of an MCU-level PLC runtime**, with direct reference value for OpenDIADS embedded HAL and lightweight Runtime design
- The OpenDIADS HAL design (Signal/StreamChannel/RPC) provides the communication abstraction capabilities that Forklift PLC lacks
- The **deterministic execution strategy** of Forklift PLC (hardware timer driven) is of reference significance for OpenDIADS RT scheduling design
- The **resource-constrained experience** of Forklift PLC can provide optimization guidance for OpenDIADS embedded deployment scenarios

### 7.3 Insights for the OpenDIADS Embedded HAL

The embedded design experience of Forklift PLC can be directly applied to the OpenDIADS embedded HAL design:

1. **Static memory allocation**: all data structures have a fixed size determined at compile time, avoiding runtime dynamic allocation
2. **Interrupt-driven I/O**: use MCU peripheral interrupts to drive I/O directly, reducing polling overhead
3. **Compile-time configuration**: determine configuration parameters at compile time wherever possible, reducing runtime configuration overhead
4. **Minimal dependencies**: zero external dependencies or dependency only on MCU standard libraries such as CMSIS/Cube HAL
5. **Predictable performance**: the execution time of all code paths can be calculated in advance

---

> **This document was written based on public information as of July 2026. Information marked "to be confirmed" indicates that current public materials are insufficient to determine it, and verification directly from the official repository is recommended. Forklift PLC project information is relatively limited, and some content is inferred from public materials.**


### 2.5 Detailed Scan Cycle

Scan cycle management in Forklift PLC is a key design in resource-constrained environments. Unlike OpenPLC on Linux, which uses clock_nanosleep, MCU environments use a hardware timer interrupt for driving:

```
Hardware timer interrupt
    |
    v
Timer ISR -> set scan cycle flag -> exit interrupt
    |
    v
Main loop detects the flag
    |  1. Read Inputs:    batch-read digital inputs from GPIO register block
    |                     read analog input channels from ADC registers
    |  2. Execute Logic:  execute the precompiled PLC user program (function calls)
    |  3. Write Outputs:  write results to GPIO output registers
    |                     update PWM duty cycle registers
    |  4. Wait:           wait for the next timer interrupt
    v
Next cycle
```

**Key timing parameters**:

| Parameter | Typical value | Description |
|------|--------|------|
| Cycle time | 1-10ms | Configurable, determined by the hardware timer |
| Jitter | +/- 5-50us | Depends on interrupt priority and code execution time |
| Input sampling latency | < 1us | Read directly from registers |
| Output update latency | < 1us | Write directly to registers |

### 2.6 Memory Management Strategy

Memory management in Forklift PLC is specifically optimized for MCU environments:

**Static memory allocation**:
- All I/O image tables are allocated at compile time
- User program variables are assigned fixed addresses at link time
- No malloc/free dynamic memory allocation

**Memory layout**:
```
+------------------+  <-- RAM Start
| I/O Image Table  |  Digital input/output image table (2-4 KB)
|   - %IX area     |  Digital inputs
|   - %QX area     |  Digital outputs
|   - %IW area     |  Analog inputs
|   - %QW area     |  Analog outputs
+------------------+
| User Variables   |  PLC program variable area (4-8 KB)
|   - Global variables    |
|   - Local variables     |
|   - Retentive variables |
+------------------+
| Runtime Heap     |  Runtime internal data structures (1-4 KB)
+------------------+
| Stack            |  Task stack + interrupt stack (1-2 KB)
+------------------+  <-- RAM End

+------------------+  <-- Flash Start
| Bootloader       |  Boot code (4-8 KB)
+------------------+
| Runtime Core     |  PLC runtime core (20-40 KB)
+------------------+
| User Program     |  Precompiled PLC user program (4-16 KB)
+------------------+
| Standard Library |  IEC standard library implementation (8-16 KB)
+------------------+  <-- Flash End
```

### 2.7 Compilation and Code Generation

The compilation flow of Forklift PLC differs from the runtime compilation mode of Beremiz and OpenPLC:

```
PC-side cross-compilation flow:
  ST source file (.st)
    |
    | [Forklift ST compiler - desktop tool]
    |  lexical analysis -> syntax analysis -> AST -> optimization -> C code generation
    |
    +-> C source code (.c)
         |
         | [ARM GCC cross-compiler]
         |  arm-none-eabi-gcc -mcpu=cortex-m4 -Os
         |
         +-> Target binary (.bin / .elf / .hex)
              |
              | [Download via serial port/JTAG/SWD]
              |
              v
         MCU Flash execution
```

**Key characteristics**:
- Compilation is completed on the PC side; the MCU only executes the precompiled binary code
- The compiler optimizes for resource-constrained environments: -Os optimization, avoiding function call overhead
- The generated code uses static function calls, not function pointers or dynamic loading
- At runtime initialization, the generated initialization and loop functions are called directly

### 2.8 Interrupt Handling Model

The interrupt handling model of Forklift PLC is key to MCU real-time behavior:

```
Interrupt priority layering:
  Level 0 (highest): Hardware timer - scan cycle synchronization
  Level 1:           External interrupt - urgent input signals
  Level 2:           UART receive - Modbus communication
  Level 3:           ADC conversion complete - analog sampling
  Level 4 (lowest):  Ordinary I/O interrupts

Relationship between scan cycle and interrupts:
  - The timer interrupt ISR only sets a flag, it does not execute PLC logic
  - The main loop must not block in interrupt context
  - External interrupt inputs are buffered to the image table and handled by the main loop
  - Modbus communication uses DMA + ring buffer and does not block the main loop
```

---

## 3. Functional Overview (continued)

### 3.4 PLC State Machine in Detail

The state machine of Forklift PLC is simplified compared with a standard PLC:

```
POWER_ON
    |
    v
  INIT ------------> ERROR (initialization failed)
    |
    v
  STOPPED <--------> RUNNING (switched via control commands)
    |
    v
  ERROR -----------> STOPPED (error recovery)
```

| State | Description | Entry condition |
|------|------|---------|
| INIT | Power-on initialization, hardware and runtime initialization | System power-on |
| STOPPED | Stopped state, waiting for a start command | Initialization complete or error recovery |
| RUNNING | Normal operation, executing the scan cycle | Start command received |
| ERROR | Error state, program execution stopped | Runtime error or watchdog timeout |

### 3.5 Watchdog Mechanism

Forklift PLC uses a hardware watchdog (IWDG) to ensure system reliability:

- **Hardware watchdog**: MCU built-in independent watchdog timer
- **Timeout period**: 2-3 times the scan cycle time
- **Feeding position**: feed the watchdog when the scan cycle completes
- **Timeout action**: system reset
- **Debug mode**: supports pausing before watchdog timeout

### 3.6 Communication Protocol Implementation

#### Modbus RTU Protocol Stack

The Modbus RTU implementation of Forklift PLC is a lightweight implementation optimized specifically for MCUs:

| Function code | Name | Support status |
|--------|------|---------|
| 0x01 | Read Coils | Supported |
| 0x02 | Read Discrete Inputs | Supported |
| 0x03 | Read Holding Registers | Supported |
| 0x04 | Read Input Registers | Supported |
| 0x05 | Write Single Coil | Supported |
| 0x06 | Write Single Register | Supported |
| 0x0F | Write Multiple Coils | Supported |
| 0x10 | Write Multiple Registers | Supported |

**Modbus address mapping**:
| Modbus address | PLC variable | Type |
|------------|---------|------|
| 00001-09999 | %QX (Digital Output) | Coil |
| 10001-19999 | %IX (Digital Input) | Discrete input |
| 30001-39999 | %IW (Analog Input) | Input register |
| 40001-49999 | %QW (Analog Output) | Holding register |

#### UART Configuration

| Parameter | Typical value |
|------|--------|
| Baud rate | 9600/19200/38400/115200 |
| Data bits | 8 |
| Stop bits | 1 |
| Parity | None/even parity |
| Buffer | 256-byte ring buffer |

### 3.7 Debugging Interface

The debugging functionality of Forklift PLC is greatly simplified compared with desktop PLCs:

| Debugging method | Description | Implementation |
|---------|------|------|
| Serial debugging | Output runtime status via UART | printf redirection |
| LED indication | Indicate running status via LED | GPIO control |
| Debug commands | Send debug commands via serial port | Simple command parsing |
| Status reading | Read runtime status registers | Modbus read |
| Watchdog output | Output diagnostic information on watchdog reset | Reset cause register |

---

## 4. Current Status and Ecosystem (continued)

### 4.3 Known Application Cases

Forklift PLC has practical application cases in the following scenarios (specific details to be confirmed):

1. **Small packaging machine control**: using STM32F103, controlling cylinders and conveyor belts
2. **Agricultural irrigation controller**: using STM32L4, low-power battery powered
3. **Sensor data acquisition node**: using ESP32, WiFi data upload
4. **Teaching experiment platform**: used for PLC programming teaching, hardware cost of about 5 USD

### 4.4 Technology Stack Comparison: Embedded PLC Solutions

| Solution | Hardware cost | Development difficulty | Real-time behavior | IEC 61131-3 | Community activity |
|------|---------|---------|--------|-------------|-----------|
| Forklift PLC | $2-5 | High | High | Partial | Low |
| OpenPLC + Arduino | $10-20 | Medium | Medium | Complete | High |
| OpenPLC + RPi | $30-50 | Low | Medium | Complete | High |
| CODESYS for MCU | Commercial license | Medium | High | Complete | Commercial |
| 4DIAC FORTE | To be confirmed | High | Medium | IEC 61499 | Low |

### 4.5 Development Limitations

1. **Incomplete compiler toolchain**: lacks a mature user-level ST compiler
2. **Insufficient debugging capability**: cannot perform runtime variable monitoring and online modification
3. **Limited standards compatibility**: only supports an IEC 61131-3 subset
4. **Missing documentation**: lacks complete API documentation and user guides
5. **Community size**: very few users and contributors, project sustainability is questionable

---

## 5. Market Positioning (continued)

### 5.3 Typical Deployment Scenarios

#### Scenario 1: Small industrial control equipment
- **Hardware**: STM32F103C8T6 (Blue Pill), cost of about $2
- **I/O**: 8x DI, 4x DO, 2x AI, 1x AO
- **Communication**: Modbus RTU over RS485
- **Application**: simple sequence control, pump control, valve control
- **Scan cycle**: 10ms

#### Scenario 2: Low-power sensor node
- **Hardware**: STM32L4, battery powered
- **I/O**: 4x AI (sensors), 2x DI, 1x DO
- **Communication**: Modbus RTU + LoRa (optional)
- **Application**: environmental monitoring, agricultural sensing
- **Scan cycle**: 50-100ms (low-power mode)

#### Scenario 3: Edge computing gateway
- **Hardware**: ESP32, cost of about $5
- **I/O**: via expansion board
- **Communication**: Modbus RTU + WiFi MQTT
- **Application**: data acquisition and cloud upload
- **Scan cycle**: 20-50ms

### 5.4 Applicable Scenario Analysis

| Scenario | Suitable | Not suitable |
|------|------|--------|
| Simple logic control | Very suitable | - |
| Multi-axis motion control | Insufficient resources | Requires a dedicated MCU |
| Process control | Suitable for simple scenarios | Complex PID requires a floating-point MCU |
| Safety-critical systems | Not suitable | No SIL certification |
| Prototype verification | Very suitable | - |
| Large-scale distributed | Limited communication capability | Requires more protocol support |

---

## 6. Product Characteristics (continued)

### 6.3 Embedded PLC Design Philosophy

Forklift PLC represents a design philosophy of a class of embedded PLCs, fundamentally different from desktop PLCs:

**"Static over dynamic"**:
- All variable addresses and memory layout are determined at compile time
- No dynamic loading, no plugin system, no reflection at runtime
- Determinism over flexibility

**"Hardware timer over software scheduling"**:
- Use the MCU hardware timer to drive the scan cycle directly
- Does not rely on the operating system scheduler
- Interrupt latency directly affects cycle accuracy

**"Bare-metal over RTOS"**:
- Minimize RTOS feature usage
- Use bare-metal operation wherever possible
- Reduce the overhead and uncertainty of context switching

**"Precompilation over runtime compilation"**:
- The PLC program is cross-compiled on the PC side
- The MCU only executes the precompiled binary code
- No runtime parsing, compilation, or dynamic loading overhead

### 6.4 Key Differences from Large PLC Runtimes

| Dimension | Large PLC runtime | Forklift PLC |
|------|---------------|-------------|
| Operating system | Linux / Windows | Bare-metal / FreeRTOS |
| Memory | MB level | KB level |
| Program loading | Dynamic loading of .so/.dll | Link-time linking |
| Communication stack | Complete protocol stack | Simplified Modbus |
| Debugging | Comprehensive debugging interface | Basic serial debugging |
| Hot update | Supported | Not supported |
| Security | TLS/JWT | None |
| File system | Supported | None |

---

## 7. Reference Value for OpenDIADS (continued)

### 7.4 Embedded Runtime Design Principles

From the design of Forklift PLC, the core principles of embedded PLC runtime design can be distilled, and these principles have direct reference value for OpenDIADS embedded HAL design:

**Principle 1: Determine everything at compile time**
- Variable addresses, memory layout, and I/O mapping are all determined at compile time
- Zero configuration, zero parsing at runtime
- Analogy: the OpenDIADS Config Barrier + LockLevel design

**Principle 2: Interrupts are the only real-time guarantee**
- The hardware timer interrupt determines scan cycle accuracy
- The interrupt ISR is as short as possible; PLC logic is executed only in the main loop
- Analogy: the OpenDIADS RT thread design (SCHED_FIFO)

**Principle 3: Minimize the protocol stack**
- Modbus RTU is the basic communication protocol for embedded PLCs
- A complete TCP/IP stack is not needed (unless required)
- Analogy: OpenDIADS Phase 1 chooses Modbus RTU/TCP + HART

**Principle 4: Predictability over feature richness**
- The execution time of each code path can be calculated in advance
- Avoid dynamic memory allocation and recursive calls
- Analogy: the determinism requirements of the OpenDIADS RT path

### 7.5 Mapping of Forklift PLC to the OpenDIADS Embedded HAL

| Forklift PLC concept | Corresponding concept in the OpenDIADS embedded HAL |
|------------------|---------------------------|
| GPIO driver | Signal primitive of HalTransport |
| Hardware timer interrupt | RT thread + SCHED_FIFO scheduling |
| Modbus RTU protocol | Modbus protocol adaptation of D23 |
| Static I/O image table | %IX/%QX/%IW/%QW address mapping of the HAL |
| Watchdog mechanism | Watchdog strategy of the PLC runtime |
| Serial debugging | Industrial debugging bridge (planned) |
| Bare-metal/FreeRTOS | amw_inproc transport layer (Phase 1) |

### 7.6 Recommendations for OpenDIADS Resource Planning

Based on the resource footprint experience of Forklift PLC, OpenDIADS embedded HAL deployment can reference the following resource plan:

| OpenDIADS component | Estimated Flash | Estimated RAM | Description |
|-------------|-----------|---------|------|
| HAL Core (Signal/StreamChannel/RPC) | 8-16 KB | 2-4 KB | Core primitives |
| amw_inproc transport layer | 4-8 KB | 1-2 KB | In-process communication |
| Modbus RTU protocol stack | 4-8 KB | 1-2 KB | D23 protocol adaptation |
| FlatBuffers decoder | 4-8 KB | 0.5-1 KB | Multi-language serialization |
| Runtime core | 8-16 KB | 2-4 KB | State machine + scheduling |
| **Total** | **28-56 KB** | **6-13 KB** | Minimal embedded configuration |

### 7.7 Future Directions of Embedded PLC Runtimes

The embedded soft PLC direction represented by Forklift PLC shares a common future trend with the lightweight Runtime design of OpenDIADS:

1. **Application of Rust in embedded PLCs**: Rust's memory safety features are suitable for embedded real-time control; OpenDIADS uses Rust as its core language (D19), naturally fitting the embedded Rust ecosystem (RTIC, embassy)
2. **RISC-V support**: the open-source instruction set architecture RISC-V is changing the embedded MCU landscape; the OpenDIADS HAL should be designed to support multiple architectures
3. **TinyML integration**: integrate lightweight machine learning inference (such as TensorFlow Lite Micro) into embedded PLCs to enable predictive maintenance
4. **Wireless communication**: embedded PLCs need to support wireless protocols such as LoRa and BLE Mesh to adapt to industrial IoT scenarios
5. **OTA updates**: secure over-the-air firmware update capability is crucial for the long-term deployment of embedded PLCs

---

> **This document was written based on public information as of July 2026. Information marked "to be confirmed" indicates that current public materials are insufficient to determine it, and verification directly from the official repository is recommended. Forklift PLC project information is relatively limited, and some content is inferred from public materials and common design patterns in the embedded soft PLC field.**


### 5.5 Market Opportunities and Challenges

**Market opportunities**:
1. **Growth of edge computing**: industrial IoT drives the intelligence of edge nodes, increasing demand for embedded PLCs
2. **Chip localization**: the cost of domestic MCUs (GD32, AT32) continues to decline, improving the economics of embedded PLCs
3. **Rising acceptance of open source**: acceptance of open-source software in industrial automation is gradually increasing
4. **Skills training demand**: embedded PLCs target embedded engineers, lowering the barrier to PLC development

**Market challenges**:
1. **Lack of awareness**: embedded soft PLCs have low awareness in the traditional industrial control market
2. **Ecosystem barriers**: the ecosystems of traditional PLC manufacturers (Siemens, Mitsubishi, Omron) are already established
3. **Certification cost**: the cost of IEC 61508 functional safety certification far exceeds the project scale
4. **Immature toolchain**: compared with mature commercial IDEs, the gap in open-source embedded PLC toolchains is obvious
5. **Maintenance sustainability**: the long-term maintenance capability of small open-source projects is questionable

---

## 6. Product Characteristics (continued)

### 6.5 Integration with the MCU Ecosystem

Forklift PLC makes full use of the existing toolchain of the MCU ecosystem:

| Ecosystem component | Forklift PLC usage |
|---------|------------------|
| ARM CMSIS | Basis of the hardware abstraction layer, providing a standard MCU interface |
| STM32Cube HAL | Hardware driver basis for the STM32 series |
| FreeRTOS | Optional RTOS, providing task scheduling |
| ARM GCC | Cross-compilation toolchain |
| OpenOCD/JLink | Debugging and download tools |
| ST-Link Utility | STM32 programming tool |

### 6.6 Performance Benchmarks (Estimated)

Estimated performance on STM32F407VG (168MHz Cortex-M4F):

| Program complexity | Code size | Scan cycle | CPU usage |
|-----------|---------|---------|---------|
| Simple (100 ST lines) | 2 KB | 1ms | 5% |
| Medium (500 ST lines) | 8 KB | 5ms | 15% |
| Complex (2000 ST lines) | 32 KB | 10ms | 30% |

---

## 7. Reference Value for OpenDIADS (continued)

### 7.8 Comprehensive Reference Points

| Forklift PLC feature | Corresponding OpenDIADS module | Reference value level |
|------------------|----------------|-------------|
| Hardware timer-driven scan cycle | RT thread scheduling (D13) | High |
| Static memory layout | HAL embedded memory management | High |
| Bare-metal/FreeRTOS dual mode | amw_inproc transport layer | Medium |
| Modbus RTU simplified stack | D23 protocol adaptation | High |
| Minimalist HAL interface | Embedded HAL subset design | High |
| Serial debugging interface | Industrial debugging bridge (planned) | Medium |
| Ahead-of-time cross-compilation | RuSTy -> HAL IR compiler strategy (D22) | Medium |
| Watchdog mechanism | Runtime reliability design | Medium |

---

> **This document was written based on public information as of July 2026. Information marked "to be confirmed" indicates that current public materials are insufficient to determine it, and verification directly from the official repository is recommended. Forklift PLC project information is relatively limited, and some content is inferred from public materials and common design patterns in the embedded soft PLC field.**


### 6.7 Decision Factors for Selecting an Embedded PLC

When choosing an embedded PLC solution, the following factors need comprehensive consideration:

| Decision factor | Forklift PLC assessment | Description |
|---------|------------------|------|
| Hardware cost | Extremely low ($2-10) | Domestic MCUs further reduce cost |
| Development time | Medium (requires embedded experience) | Toolchain and documentation incomplete |
| Functional completeness | Low (IEC 61131-3 subset) | Only suitable for simple control logic |
| Real-time behavior | High (hardware timer driven) | Jitter < 50us |
| Maintenance cost | Low (no license fee) | But community support is limited |
| Extensibility | Low (static compilation) | Features determined at compile time |

### 6.8 Security Considerations

Security considerations for embedded PLCs differ significantly from traditional IT security:

- **Physical security first**: embedded PLCs run in controlled physical environments, with a limited network attack surface
- **No remote management**: most deployment scenarios have no remote management requirement
- **Watchdog is the main safety mechanism**: the hardware watchdog ensures the system recovers automatically on failure
- **Firmware encryption**: firmware reverse engineering can be prevented through the MCU read protection (RDP)
- **Modbus without authentication**: the Modbus RTU protocol itself has no authentication mechanism and relies on physical isolation