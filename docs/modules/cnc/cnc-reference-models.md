# CNC Competitor Architecture Assessment and OpenDIADS Reference Model

> Provenance: reference-port from the donor corpus (see `PROVENANCE.md`); donor design, not an OpenDIADS ruling surface.


> **Document Nature**: OpenDIADS CNC subsystem architecture reference — architecture patterns extracted from 8 mainstream CNC/motion-control systems that have a direct mapping relationship to the HAL design
> **Data Source**: All quoted from the original competitor-analysis documents under `docs/reference/`; contains no independent speculative data
> **HAL Decision Mapping**: Every architecture feature is annotated with the corresponding OpenDIADS HAL design decision ID (D10/D11/D13/D17/D19/D24/D55)
> **Generated Date**: 2026-07-19 | **Version**: 1.0

---

## Table of Contents

1. [Overview](#1-overview)
2. [LinuxCNC — Classic Four-Layer Architecture and HAL Signal System](#2-linuxcnc--classic-four-layer-architecture-and-hal-signal-system)
3. [GRBL — Interrupt-Driven Stepping and Bresenham Algorithm](#3-grbl--interrupt-driven-stepping-and-bresenham-algorithm)
4. [Klipper — Distributed Host/MCU Architecture](#4-klipper--distributed-hostmcu-architecture)
5. [Marlin — Single-Chip G-code and Compact Parser](#5-marlin--single-chip-g-code-and-compact-parser)
6. [Machinekit — LinuxCNC Fork and RTOS Diversity](#6-machinekit--linuxcnc-fork-and-rtos-diversity)
7. [grblHAL — Hardware Abstraction Layer Driver Model](#7-grblhal--hardware-abstraction-layer-driver-model)
8. [Smoothieware — Event-Driven Module System](#8-smoothieware--event-driven-module-system)
9. [TwinCAT CNC — PLC+CNC Unification and EtherCAT Clock](#9-twincat-cnc--plccnc-unification-and-ethercat-clock)
10. [Architecture Comparison Master Table](#10-architecture-comparison-master-table)
11. [OpenDIADS CNC Adopted Reference Model](#11-opendiads-cnc-adopted-reference-model)
12. [OpenDIADS Differentiation Positioning](#12-opendiads-differentiation-positioning)

---

## 1. Overview

### 1.1 Analysis Purpose

The goal of the OpenDIADS CNC subsystem (D55) is to compile G-code source into HAL IR, sharing the HalProgram backend with the existing IEC 61131-3 compiler and achieving zero VM change. This chapter cross-analyzes 8 mainstream CNC/motion-control systems to provide competitor validation for the following design decisions:

- **Architecture layering**: the separation strategy between the real-time control plane and the non-real-time management plane (maps to D19 multi-language three-layer architecture)
- **Communication model**: data exchange mechanisms between components — shared memory, signal bus, RPC, remote protocols (maps to D10 three primitives)
- **Scheduling strategy**: the organization and priority system of real-time threads (maps to D13 four-system hybrid scheduling)
- **Configuration management**: separation of development-form and runtime-form configuration (maps to D17 Config Barrier + D24 YAML/FlatBuffers)
- **Motion control pipeline**: the end-to-end data flow from G-code source to HAL IR to step pulses

### 1.2 Evaluated System Scope

| System | Type | Analysis Focus |
|------|------|---------|
| LinuxCNC | Open-source full-featured CNC | Four-layer architecture, HAL signal system, NML communication, kinematics pluggability |
| GRBL | Embedded CNC firmware | Interrupt-driven stepping, Bresenham algorithm, planning buffer, minimal G-code parsing |
| Klipper | Distributed 3D printing firmware | Host/MCU separation, step compression, MCU protocol, Input Shaper |
| Marlin | Single-chip 3D printing firmware | Compact G-code parser, PID temperature control, compile-time configuration |
| Machinekit | LinuxCNC fork | RTAPI abstraction layer, instcomp dynamic instantiation, PRU step generation |
| grblHAL | GRBL refactor | Core-driver separation architecture, HAL interface definition |
| Smoothieware | Modularized CNC firmware | Event-driven module system, configuration-driven motion control pipeline |
| TwinCAT CNC | Commercial industrial CNC | PLC+CNC unified scheduling, EtherCAT real-time bus, multi-runtime integration |

### 1.3 Analysis Framework

The analysis of each system follows a unified framework: architecture feature extraction → HAL decision mapping → ADOPT/SKIP/ADAPT three-level adjudication.

"ADOPT" means direct adoption as an OpenDIADS design pattern; "SKIP" means skipping due to incompatible architecture direction, a different technology stack, or historical baggage, with an alternative given; "ADAPT" means adopting the core idea but adjusting the implementation to the OpenDIADS technology stack.

---

## 2. LinuxCNC — Classic Four-Layer Architecture and HAL Signal System

### 2.1 Architecture Overview

LinuxCNC is the most important reference system for OpenDIADS — its four-layer architecture and HAL design have undergone 30 years of industrial validation (NIST EMC 1990s → EMC2 2003 → LinuxCNC 2011 → v2.9.10 2026):

```
┌──────────────────────────────────────────────┐
│ GUI Layer (Axis/Gmoccapy/QtVCP/Touchy)        │ ← non-real-time, Tcl/Tk, GTK, Qt
├──────────────────────────────────────────────┤
│ Task Controller (EMCTASK)                     │ ← non-real-time
│ G-code Interpreter (RS274NGC) + Task Coord.   │   NML shared-memory IPC
├──────────────┬───────────────────────────────┤
│ Motion (EMCMOT) │ IO (EMCIO)                  │ ← real-time + non-real-time
│ Trajectory Plan/PID │ Spindle/Coolant/Tool    │
│ Kinematics/SCHED_FIFO │                        │
├──────────────┴───────────────────────────────┤
│ HAL Hardware Abstraction Layer                │ ← real-time, shared memory
│ Pin + Signal + Component + Function + Thread  │
├──────────────────────────────────────────────┤
│ Hardware Drivers (parport/Mesa/EtherCAT/Modbus)│
└──────────────────────────────────────────────┘
```

### 2.2 Detailed Analysis of Core HAL Concepts

HAL's "circuit board analogy" is the most elegant design abstraction in the CNC control field:

| HAL Concept | Electronic Analogy | Data Structure | OpenDIADS Correspondence |
|----------|---------|---------|-------------|
| **Component** | Integrated circuit | Linked-list registration | HAL component registry |
| **Pin** | IC pin | `hal_pin_t { type, dir, *d_ptr, name }` | Endpoint of the Signal primitive |
| **Signal** | Wire | `hal_signal_t { type, *data, readers, name }` | **Signal primitive (D10)** |
| **Function** | Chip function | Code block + exported interface | AMW callback / RT task |
| **Thread** | Clock signal | Function list executed periodically | Real-time thread scheduling (D13) |
| **Parameter** | Tunable resistor | Read/write variable at runtime | HalConfig parameter |

**The key Pin-Signal connection model**:

A LinuxCNC Pin is a **pointer** into the Signal data space, achieving zero-copy data exchange. When an output Pin connects to a Signal, that Pin's `d_ptr` points directly at the Signal's `data` address. All input Pins reading that Signal also point at that address. This is a **single-writer multi-reader latest-value-overwrite** model.

**Mapping D10**: this is fully consistent with the semantics of the OpenDIADS Signal primitive. OpenDIADS extends it in three dimensions:
1. **Type system**: 4 kinds → 14 kinds (11 scalars + String + Blob + Array<T>)
2. **Communication scope**: local shared memory → FlatBuffers serialization over UDS/Zenoh (cross-process/cross-network)
3. **Naming convention**: `component.instance.pin` → `component.interface.name` (D10 convention)

### 2.3 Two-Level Real-Time Threads

LinuxCNC's `base-thread + servo-thread` two-level model defines the classic scheduling paradigm of CNC real-time control:

| Thread | Typical Period | Priority | Execution Content |
|------|---------|--------|---------|
| **base-thread** | 25-50μs | Highest | stepgen pulse generation, encoder reading, parallel-port output |
| **servo-thread** | 500-1000μs | Medium | motion-command-handler, trajectory planning (TP), PID servo loop, forward/inverse kinematics |
| User space | Non-real-time | Normal | GUI, I/O control, file operations |

**Mapping D13**: OpenDIADS's three-level latency model (<1μs RT data plane / ~10μs I/O communication plane / ~100μs control plane) shares the philosophy of LinuxCNC's two-level model but is finer-grained:
- Layer 1 (<1μs): Rust-exclusive, SCHED_FIFO — corresponds to LinuxCNC base-thread
- Layer 2 (~10μs): Rust + C++ FlatBuffers over UDS — corresponds to LinuxCNC servo-thread
- Layer 3 (~100μs): FlatBuffers over Zenoh across 15 languages — corresponds to LinuxCNC user space

### 2.4 Function-Driven Model in Thread Scheduling

One of LinuxCNC's core design philosophies is that **a Function is the basic unit of scheduling, not a component/object**:

```
# add the functions of multiple components to the same thread in the required order
addf stepgen.0.make-pulses base-thread
addf encoder.0.read base-thread
addf parport.0.write base-thread

addf motion-command-handler servo-thread
addf motion-controller servo-thread
addf pid.0.do-pid-calcs servo-thread
```

This design lets system integrators precisely control in which thread and at what frequency each function executes, realizing the separation of "definition" and "scheduling". The OpenDIADS Runtime scheduler can reference this function-level granularity, grouping the RT callbacks of different HAL components into threads of different priority levels.

### 2.5 NML Communication Protocol

NML (Neutral Message Language) is the message-passing protocol between non-real-time layers in LinuxCNC, based on shared-memory IPC:
- Commands and states are passed between GUI ↔ Task ↔ IO via NML
- Message types include: NML commands (RCS/ABORT etc.), NML states (position/velocity/mode)
- Priority channels: command channel (high priority) and status channel (low priority)

**Design problems of NML**:
- Bound to shared memory, cannot cross networks
- No type safety (C `void*` type erasure)
- No version negotiation mechanism

### 2.6 Pluggable Kinematics System

LinuxCNC's 15+ pluggable kinematics modules are implemented through a standard C function interface (`kinematicsForward`/`kinematicsInverse`/`kinematicsType`). It supports the complete topology spectrum from three-axis Cartesian to hexapod parallel. Via the `switchkins` module it supports runtime switching of up to 3 kinematics — this has direct reference value for OpenDIADS multi-scenario simulation.

### 2.7 Adoption Adjudication for OpenDIADS

| Feature | Verdict | Reason and OpenDIADS Mapping |
|------|------|-------------------|
| **Four-layer architecture separation** | **ADOPT** | Clear layering of management ↔ control ↔ real-time ↔ hardware. Mapping: Studio IDE ↔ Runtime ↔ HAL ↔ physical layer |
| **HAL Signal concept** | **ADOPT** | Single-writer multi-reader latest value — directly corresponds to the D10 Signal primitive. OpenDIADS extends the type system and cross-network capability |
| **NML message bus** | **SKIP** | Replaced by D10 StreamChannel (multi-writer multi-reader buffered queue) + RPC (request-response), with clearer semantics |
| **Shared-memory communication** | **SKIP** | Replaced by the D11 amw abstraction layer — FlatBuffers over UDS/Zenoh, not limited to the local machine |
| **Two-level real-time threads** | **ADAPT** | Concept retained, OpenDIADS D13 extends it to three-level latency + multi-type threads |
| **Function-driven scheduling** | **ADOPT** | Function-level granularity scheduling is the reference design for the OpenDIADS Runtime scheduler |
| **HAL component registry** | **ADOPT** | The classification system of 150+ components (motion/signal-processing/logic/math/hardware/communication/PLC/UI/tools) is the organizing reference for the OpenDIADS HAL component registry |
| **halscope/halmeter** | **ADOPT** | Real-time signal oscilloscope + multimeter — maps to the real-time observation panel of the OpenDIADS industrial debug bridge |
| **Pluggable kinematics** | **ADOPT (Phase 3+)** | Kinematics modules pluggable through a standard interface — the kinematics componentization of the OpenDIADS G-code compiler |

---

## 3. GRBL — Interrupt-Driven Stepping and Bresenham Algorithm

### 3.1 Architecture Overview

GRBL is **the exemplary implementation of real-time CNC control on a resource-constrained MCU** — it achieves 30kHz jitter-free step pulses on an ATmega328p (32KB Flash, 2KB RAM, 16MHz). Its core design philosophy is **"complete separation of command interpretation and motion execution"**:

```
Application Layer (gcode.c):
  G-code two-pass parsing → modal group → motion mode (G0/G1/G2/G3)
      ↕
Planning Layer (planner.c):
  16-block ring buffer → two-pass recalculation (Reverse + Forward Pass)
  → trapezoidal acceleration profile
      ↕
Execution Layer (stepper.c, interrupt):
  Bresenham line algorithm + AMASS adaptive multi-axis smoothing → step pulse generation
      ↕
Protocol Layer (protocol.c):
  serial communication (serial.c) → real-time commands → 9-state state machine
      ↕
Hardware Abstraction (cpu_map.h):
  ATmega328p / ATmega2560 / custom platform
```

### 3.2 Bresenham Step Algorithm — The Elegance of Integer Arithmetic

GRBL's choice of the Bresenham line algorithm over DDA (Digital Differential Analyzer) is a rational choice driven by hardware constraints:

| Algorithm | Operation Type | MCU Requirement | Reason for GRBL's Choice |
|------|---------|---------|-------------|
| **Bresenham** | Integer add/subtract | Works without an FPU | ATmega328p has no hardware floating-point unit |
| **DDA** | Floating-point operations | Requires an FPU | Smoother but with resource overhead |

**AMASS (Adaptive Multi-Axis Step Smoothing)** is GRBL's key innovation — increasing Bresenham resolution through bit-shift operations, eliminating low-frequency multi-axis jaggedness:

| AMASS Level | Bit Shift | ISR Frequency Multiplier | Applicable Step Frequency Range |
|------------|--------|------------|--------------|
| Level 0 | 0 | x1 | >20kHz |
| Level 1 | 1 bit | x2 | 5-20kHz |
| Level 2 | 2 bits | x4 | 0-5kHz |
| Level 3 | 3 bits | x8 | Extremely low frequency |

### 3.3 Motion Planning Buffer

GRBL's **16-block ring buffer + two-pass recalculation** is a classic implementation of compact look-ahead planning:

- **Reverse Pass** (backward traversal): from the last block to the first, computing each block's maximum entry speed (constrained by exit speed)
- **Forward Pass** (forward traversal): from the first block to the last, ensuring acceleration does not exceed capability
- **Trapezoidal profile**: `accelerate_steps → plateau_steps → decelerate_steps`

### 3.4 9-State State Machine

GRBL's 9-state state machine (IDLE → QUEUED → CYCLE → HOLD → HOMING → ALARM → CHECK_MODE → SAFETY_DOOR → SLEEP) is a complete reference for embedded CNC state management. All state transitions are triggered by volatile flag bits; interrupts (Reset/Safety Door/Feed Hold) have higher priority than loop startup.

### 3.5 Adoption Adjudication for OpenDIADS

| Feature | Verdict | Reason and OpenDIADS Mapping |
|------|------|-------------------|
| **Interrupt-driven stepping** | **ADOPT (Phase 1)** | Timer ISR-driven step pulse generation — maps to the stepping component of the OpenDIADS RT data plane |
| **16-block planning buffer** | **ADOPT** | Look-ahead planning buffer concept — maps to the D10 StreamChannel bounded queue |
| **Bresenham/AMASS algorithm** | **ADAPT** | Platforms without an FPU use Bresenham, platforms with an FPU use DDA. The OpenDIADS HAL stepping component library provides algorithm options |
| **CPU mapping system (cpu_map.h)** | **ADOPT** | Hardware-independent pin mapping — a reference pattern for OpenDIADS HAL driver platform adaptation |
| **Real-time command volatile flag bits** | **ADAPT** | Concept maps to the D10 RPC primitive — control commands go through the low-latency RPC channel |
| **System state machine** | **ADOPT** | The 9-state model is a reference for Runtime Engine motion state management |
| **Direct GPIO switching** | **SKIP** | Replaced by D10 Signal transport — step events standardized as HAL signals |
| **8-bit AVR target** | **SKIP** | OpenDIADS's minimum hardware baseline is 32-bit ARM (matching the D19 multi-language strategy) |
| **EEPROM configuration** | **ADAPT** | The power-off retention concept is retained — maps to the persistence layer of D17 Config Barrier |

---

## 4. Klipper — Distributed Host/MCU Architecture

### 4.1 Architecture Overview

Klipper is the closest competitor reference to the OpenDIADS Studio ↔ Controller two-layer model. Its core innovation is the distributed architecture of **"the upper machine computes, the lower machine executes"**:

```
Tier 1: Host (Raspberry Pi, Python + C helpers)
  klippy.py:
    G-code parsing (gcode.py) → look-ahead planning (toolhead.py)
    → kinematics (kin_cartesian.py) → Input Shaper (input_shaper.py)
  C helper (chelper/):
    itersolve.c (step time solving) → trapq.c (trapezoidal velocity queue)
    → stepcompress.c (step compression) → steppersync.c (multi-MCU sync)

    ↕ Klipper MCU Protocol (USB/Serial/CAN/SPI)
    ↕ binary message block: Header(2B) + Seq(1B) + Content(VLQ) + CRC16(2B) + Sync(0x7E)

Tier 2: MCU (AVR/STM32/RP2040/ESP32...)
  command dispatch (command.c) → timed scheduling (sched.c)
  → step execution (stepper.c): gpio_out_toggle_noirq() precise toggling

Tier 3: ecosystem layer
  Moonraker (JSON-RPC API) → Mainsail/Fluidd (Vue.js/React Web UI)
```

### 4.2 MCU Protocol — Data Dictionary Mechanism

The core innovation of the Klipper MCU protocol is the **dynamic Data Dictionary** — at MCU build time it automatically collects all command/response descriptions declared by `DECL_COMMAND()` and `sendf()` macros, which zlib compresses into a JSON string stored in MCU Flash. When the Host connects, it downloads, decompresses, and parses the dictionary block by block via the `identify` command, then encodes all subsequent commands using the dictionary.

**Mapping D11 (HalDiscovery)**: the Data Dictionary concept maps directly to the device-type description mechanism of OpenDIADS HalDiscovery. The difference: Klipper's dictionary is generated at compile time and stored in MCU Flash; OpenDIADS HalDiscovery can support runtime dynamic discovery and registration.

### 4.3 Step Compression — 10-50x Bandwidth Optimization

`stepcompress.c` compresses a continuous step-time sequence into the three-parameter format `(interval, count, add)`:
- **interval**: step pulse interval (number of clock ticks)
- **count**: number of steps
- **add**: incremental adjustment of the interval per step (implementing acceleration/deceleration via quadratic fit)

A single `queue_step` command can encode hundreds to thousands of step pulses. The uncompressed raw step stream is about 20-50KB/s, dropping to 2-5KB/s after compression.

### 4.4 Input Shaper — Feed-Forward Vibration Suppression

Klipper's Input Shaper is the most successful application of **open-loop feed-forward control** technology in consumer-grade 3D printing:
- 6 shaper types (ZV/MZV/ZVD/EI/2HUMP_EI/3HUMP_EI)
- MZV is the fold-in scheme original to Klipper's developers (n=3, t=0.75×Td)
- The ADXL345 accelerometer automatically measures resonance frequency (5-133Hz scan)
- The `SHAPER_CALIBRATE` command automatically computes the best shaper_type + shaper_freq

**Mapping OpenDIADS HAL Filter Chain**: Klipper's chain-filtering architecture of "kinematics → Input Shaper → step" directly inspired the Filter Chain design of OpenDIADS HAL — cascading configurable filters (Input Shaper / Low-pass / Dead-band) between Motion Generator → Actuator.

### 4.5 Multi-MCU Clock Synchronization

Klipper supports connecting multiple MCUs simultaneously (CAN bus/USB), using `clocksync.py`'s linear regression model to perform clock drift correction. `steppersync.c` ensures that the step pulses of multiple MCUs align at precise time points — the step events of all MCUs are coordinated onto the same time axis on the Host side.

### 4.6 Jinja2 Macro System

Klipper's G-code macro system supports the Jinja2 template engine + variables + conditional judgment, and is a reference implementation of a lightweight scripting engine:
- After modifying the config file, `RESTART` takes effect immediately — no compilation needed
- Conditional judgment and loops based on printer state variables
- Python extensions (klippy/extras/) can be developed without Jinja2 knowledge

**Mapping OpenDIADS Studio IDE script engine**: the D55 CNC macro system can reference the Klipper pattern — a lightweight template language + predefined control commands, lighter and easier to learn than full IEC 61131-3.

### 4.7 Adoption Adjudication for OpenDIADS

| Feature | Verdict | Reason and OpenDIADS Mapping |
|------|------|-------------------|
| **Host/MCU distribution** | **ADOPT (Phase 2+)** | Directly maps to the OpenDIADS Studio ↔ Controller two-layer project model |
| **Python Host code** | **SKIP** | OpenDIADS Host adopts Rust/C++ (D19); Python does not enter the RT path |
| **MCU Data Dictionary** | **ADAPT** | Concept maps to the device-type description of D11 HalDiscovery |
| **Step compression algorithm** | **ADOPT** | D10 StreamChannel batch processing/compressed transfer — Phase 2+ optimization direction |
| **Input Shaper** | **ADOPT** | OpenDIADS HAL Filter Chain design — cascadable filter architecture |
| **Jinja2 macro system** | **ADOPT** | Studio IDE lightweight scripting engine reference (D55) |
| **printer.cfg without compilation** | **ADOPT (idea)** | The D24 YAML development form + one-time compile to FlatBuffers strategy internalizes this idea |
| **Multi-MCU clock sync** | **ADOPT (Phase 3+)** | HalQoS advanced feature — distributed clock synchronization |

---

## 5. Marlin — Single-Chip G-code and Compact Parser

### 5.1 Architecture Overview

Marlin is **the most widely deployed open-source 3D printer firmware** (16K+ Stars, 200+ board types), adopting a polled main loop + timer interrupt ISR single-chip all-in-one architecture. Its G-code parser and motion planner inherit from GRBL, but for 3D printing scenarios add modules such as temperature PID, auto bed leveling (ABL/UBL/Mesh), extrusion control, and LCD display.

### 5.2 Compact G-code Parser Design

Marlin's G-code parser is a direct inheritance of GRBL's two-pass parsing, supporting 6 kinematics (Cartesian/CoreXY/CoreXZ/Delta/SCARA/Polar/MarkForged). The parser's compactness is reflected in: the parsing of all G-code instructions is completed in the same `gcode.cpp` file, dispatched through a macro-driven command table.

### 5.3 Lessons from Configuration.h Compile-Time Configuration

Marlin's `Configuration.h` contains 2000+ configuration items, controlling feature trimming through conditional compilation `#ifdef`. **Key lessons**:
- **Advantage**: zero runtime overhead, precise code trimming
- **Disadvantage**: every parameter change requires recompiling and reflashing (30-minute iteration cycle), high configuration complexity, error-prone for novices

**OpenDIADS response (D24)**: YAML development form (human-readable, Git-friendly) + FlatBuffers runtime (zero-copy loading, zero heap allocation), avoiding Marlin's "compile-is-configuration" anti-pattern. Core compile-time parameters (such as PIN mapping) can be determined at compile time similar to Marlin, but runtime parameters are configured through the YAML→FlatBuffers pipeline.

### 5.4 Adoption Adjudication for OpenDIADS

| Feature | Verdict | Reason and OpenDIADS Mapping |
|------|------|-------------------|
| **Compact G-code parser** | **ADOPT** | Compact implementation of two-pass parsing + modal group design — parser reference for the G-code compiler |
| **PID temperature control** | **ADOPT (reference)** | Integral clamping, thermal runaway protection, multi-channel parallelism — an industrially validated PID implementation |
| **Single-chip MCU architecture** | **SKIP** | OpenDIADS D19 distributed platform — incompatible with the single-chip all-in-one direction |
| **Configuration.h configuration** | **SKIP (lesson)** | D24 YAML + FlatBuffers + D17 Config Barrier — avoiding "compile-is-configuration" |

---

## 6. Machinekit — LinuxCNC Fork and RTOS Diversity

### 6.1 Architecture Overview

Machinekit forked from LinuxCNC in 2014; its core contribution is the **RTAPI real-time abstraction layer** — enabling HAL components to run unmodified on three real-time kernels: RT-PREEMPT / Xenomai / RTAI:

```
HAL component layer (200+ components, API compatible with LinuxCNC)
    ↕ RTAPI abstraction layer (rtapi_init/rtapi_task_new/hal_create_thread/...)
  ┌──────────┬──────────┬──────────┬──────────┐
  │ POSIX    │ RT-      │ Xenomai  │ RTAI     │
  │ (emul.)  │ PREEMPT  │ (user)   │ (kernel) │
  └──────────┴──────────┴──────────┴──────────┘
    ↕ hardware layer
  x86 PC  |  BeagleBone (ARM PRU)  |  RPi
```

### 6.2 RTAPI Design Philosophy

RTAPI's core design philosophy is the **"minimal sufficient real-time abstraction interface"** — the total number of API functions is < 20, and a typical component needs only 3-5 function calls to start:

```c
comp_id = hal_init("my_component");     // initialize
hal_pin_float_new("my_pin.in", &pin);   // create pin
hal_export_funct("my_func", func, ...);  // export function
// only 3 function calls needed → component starts
```

**Mapping D11 (amw)**: RTAPI's "RTOS-agnostic" philosophy is philosophically consistent with the "replaceable transport/discovery/QoS implementation" of the OpenDIADS amw abstraction layer. The difference lies in the abstraction level: RTAPI abstracts real-time kernel scheduling interfaces; amw abstracts communication middleware transport interfaces.

### 6.3 instcomp — Runtime Dynamic Instantiation

instcomp is Machinekit's important upgrade over the traditional HAL comp — it supports on-demand component instantiation at runtime rather than one-time pre-allocation at load time:

```c
// create instance at runtime: newinst lowpass lp.1
// no need to know the maximum instance count in advance
// dynamic allocation: arbitrary count, arbitrary moment
```

**Mapping D17 (Config Barrier)**: instcomp's runtime dynamic instantiation concept maps directly to D17 — configuration changes are queued to the RT cycle boundary through Config Barrier for batch application, and may include dynamic creation/destruction of components.

### 6.4 PRU Step Generation Technology

Machinekit's `hal_pru_generic` driver uses the PRU (programmable real-time unit, 200MHz, 5ns instruction cycle) of the BeagleBone AM335x to achieve hardware-level precision step pulse generation — the ARM Cortex-A8 host handles the HAL servo loop (1kHz position calculation), and the PRU handles step pulse timing (up to ~4MHz).

### 6.5 Machinetalk Remote Architecture

Machinetalk is the WebSocket + Protocol Buffers remote communication framework introduced by Machinekit, supporting phones/tablets to control CNC via a QtQuickVcp (QML) front end. It validated the feasibility of "separating industrial real-time control from consumer-grade UI".

### 6.6 Lessons from Project Stagnation

Machinekit went from 155 contributors to near standstill (last commit 2024); key lessons:

| Lesson | Machinekit Behavior | OpenDIADS Response |
|------|---------------|-------------|
| **Fork cost** | LinuxCNC divergence of 20000+ commits | D34: do not depend on forks, original design |
| **Community split** | Contributors scattered across 3 repositories | D34: hal-core driven in parallel, reducing split risk |
| **Maintainer fatigue** | Contributors shrunk to single digits | D43: AI-assisted tools reduce maintenance burden |
| **Platform lock-in** | Deep BeagleBone binding | D19: multi-language strategy ensures cross-platform |
| **Insufficient testing** | Lacks CI infrastructure | D30: three-layer QA from Phase 0 |

### 6.7 Adoption Adjudication for OpenDIADS

| Feature | Verdict | Reason and OpenDIADS Mapping |
|------|------|-------------------|
| **RTAPI RTOS abstraction** | **ADOPT (idea)** | Consistent with the philosophy of the D11 amw abstraction layer — underlying implementation replaceable |
| **instcomp dynamic instantiation** | **ADOPT** | Runtime dynamic creation — maps to dynamic configuration changes of D17 Config Barrier |
| **Machinetalk remote HAL** | **ADAPT** | WebSocket + Protobuf validated the feasibility of a remote HAL. OpenDIADS: D19 FlatBuffers + Zenoh |
| **PRU heterogeneous computing** | **ADOPT (Phase 3+)** | Reference architecture for FPGA/MCU cooperation |
| **Project stagnation lessons** | **ADOPT (governance)** | D34/D30/D43 jointly address community sustainability risk |

---

## 7. grblHAL — Hardware Abstraction Layer Driver Model

### 7.1 Architecture Overview

grblHAL is a modernized refactor of GRBL; its core innovation is the **Core-Driver Separation architecture** — fully decoupling the core firmware from the hardware drivers through the `hal_t` hardware abstraction layer structure:

```
grblHAL Core (C, platform-independent):
  G-code parser | motion planner | protocol handler
  task manager | kinematics | plugin framework | system settings
    ↕ hal_t interface (function pointer table)
Hardware drivers (15+ platforms):
  ESP32 | STM32F7xx | STM32H7xx | RP2040 | iMXRT1062 | ...
```

### 7.2 hal_t Structure — Function-Pointer-Driven HAL

grblHAL's `hal_t` structure contains about 50+ function pointers, covering:
- **Step control**: `stepper.*` function family
- **Limits/control**: `limits.*`, `control.*`
- **Coolant/spindle**: `coolant.*`, `spindle.*`
- **Probe/port**: `probe.*`, `port.*`
- **Stream/timer/NVS**: `stream.*`, `timer.*`, `nvs.*`
- **Tool/RGB/peripheral**: `tool.*`, `rgb.*`, `periph.*`

Driver developers need only implement these function pointers to deploy grblHAL onto a new hardware platform.

**Mapping D11 (HalTransport trait)**: grblHAL's `hal_t` structure and OpenDIADS's `HalTransport` trait align in abstraction mode — both achieve replaceability of the underlying implementation through an interface/function pointer table. The difference: grblHAL limits to hardware driver abstraction within a single MCU, while OpenDIADS extends to cross-process/cross-network communication transport abstraction.

### 7.3 Adoption Adjudication for OpenDIADS

| Feature | Verdict | Reason |
|------|------|------|
| **Core-driver separation** | **ADOPT** | Direct reference — separation of the OpenDIADS HAL core trait definitions from the hardware implementation |
| **hal_t function pointer table** | **ADAPT** | Rust traits replace the C function pointer table, type-safe |
| **Plugin framework** | **ADOPT** | Reference for the dynamic loading/registration mechanism of OpenDIADS HAL components |

---

## 8. Smoothieware — Event-Driven Module System

### 8.1 Architecture Overview

Smoothieware adopts a **modularized event-driven architecture**, with the Kernel serving as the central scheduler managing module registration and event dispatch:

```
Kernel (central scheduler):
  Module management | Event dispatch | Config management | Timer management

Communication modules: SerialConsole | GcodeDispatch | Network | Player (SD card)
Motion control: Robot | Planner | Conveyor | Stepper
Tool modules: Extruder | TemperatureControl | Laser | Spindle
Auxiliary modules: Endstops | ZProbe | Switch | Panel (LCD)
```

### 8.2 Motion Control Pipeline

Smoothieware's motion control pipeline is the standard reference implementation of G-code → steps:

```
G-code input
  → GcodeDispatch (parsing)
  → Robot (inverse kinematics + line segmentation)
  → Planner (acceleration look-ahead + Block queue)
  → Conveyor (timing control + G-code execution timing)
  → Stepper (step signal generation, Timer ISR)
```

### 8.3 Lessons from V1→V2 Architecture Evolution

- V1: bare-metal superloop + event bus broadcast → simple but high coupling
- V2: FreeRTOS multi-task + module registry lookup + M-code type-safe handlers
- The huge architectural difference makes user upgrades difficult

**OpenDIADS insight**: the D22 staged compiler strategy (RuSTy → HAL IR → self-developed, HAL IR stable interface) exists precisely to avoid destructive architecture changes like V1→V2. Keep the interface stable and the internal implementation replaceable.

### 8.4 Adoption Adjudication for OpenDIADS

| Feature | Verdict | Reason |
|------|------|------|
| **Motion control pipeline** | **ADOPT** | The G-code → Robot → Planner → Conveyor → Stepper pipeline is the reference for OpenDIADS Runtime motion control |
| **Event-driven modules** | **ADAPT** | Event bus → D10 three primitives (Signal/StreamChannel/RPC) replace broadcasting |
| **config.txt configuration** | **ADOPT (idea)** | Compilation-free configuration validated the feasibility of text configuration in industrial control (D24) |
| **V1→V2 upgrade lessons** | **ADOPT (governance)** | Keep the interface stable, evolve internally — D22 strategy validation |

---

## 9. TwinCAT CNC — PLC+CNC Unification and EtherCAT Clock

### 9.1 Architecture Overview

TwinCAT 3, since its 2011 release, is the most successful commercial PC-based CNC platform; its core architecture is **multi-runtime unified scheduling**:

```
TwinCAT XAE (Engineering, VS Shell):
  IEC 61131-3 PLC Editor | NC Configuration | CNC G-code Editor | HMI Designer
  C++ Module Editor | Safety Editor | System Manager
    ↕ ADS communication protocol (Automation Device Specification)
TwinCAT XAR (Runtime, real-time kernel):
  ┌──────────┬──────────┬──────────┬──────────┬──────────┐
  │ PLC      │ NC PTP   │ NC I     │ CNC      │ Safety   │
  │ Runtime  │ Runtime  │ Runtime  │ Runtime  │ Runtime  │
  └──────────┴──────────┴──────────┴──────────┴──────────┘
     ↕ shared process image (same Task scheduling, fixed execution order)
  EtherCAT Master → servo/step drives (50μs cycle, <1μs jitter)
```

### 9.2 Core Design of Multi-Runtime Unified Scheduling

TwinCAT's biggest difference is **running multiple runtimes on the same IPC using the same real-time Task scheduling engine**:
- **Data synchronization**: all runtimes share the same process image, with no need for data exchange instructions
- **Cycle synchronization**: multiple runtimes can be mounted onto the same Task, guaranteeing a deterministic execution order
- **Unified debugging**: the Visual Studio debugger debugs PLC code and C++ modules simultaneously
- **Version consistency**: TwinCAT Package Manager uniformly manages all runtime versions

For example, a five-axis machining center can simultaneously run:
- PLC Runtime: logic control (start/stop/interlock)
- NC I Runtime: 5-axis interpolation path
- CNC Runtime: G-code parsing and path simulation
- Safety Runtime (TwinSAFE): monitoring emergency stop and safety door
- Vision Runtime: synchronous machining quality inspection
- Analytics Runtime: recording spindle vibration data

**All of the above run on one IPC, managed in one project file.**

**Mapping OpenDIADS**: TwinCAT's multi-runtime unified model is the product vision reference for OpenDIADS's "IEC 61131-3 + G-code dual-language same Runtime scheduling". TwinCAT proved that "(PLC logic + CNC motion control) same-platform deterministic scheduling" is feasible, and has undergone nearly 30 years (1996-2025) of commercial validation.

### 9.3 ADS Communication Protocol

ADS is the unified communication protocol of the TwinCAT system, with core features:
- **Message router**: each device has a unique AMS Port (PLC=350, NC=500, CNC=600)
- **Addressing**: an (IndexGroup, IndexOffset) pair — similar to HalDiscovery's hierarchical addressing
- **Service types**: Read / Write / ReadWrite / Notification (subscribe/push)
- **Transport layer**: TCP/IP / UDP / USB / process data mapping

**Mapping OpenDIADS**: ADS's message routing + Read/Write/Notification pattern corresponds to D10's three primitives (Signal=Notification push, RPC=Read/Write request-response, StreamChannel=streaming transport). AMS Port's configurable device identifier inspired HalDiscovery's address design.

### 9.4 Adoption Adjudication for OpenDIADS

| Feature | Verdict | Reason and OpenDIADS Mapping |
|------|------|-------------------|
| **PLC+CNC unification** | **ADOPT (product vision)** | IEC 61131-3 + G-code same Runtime — maps to D55 |
| **Multi-runtime unified scheduling** | **ADOPT (idea)** | Different runtimes mounted on the same Task scheduler — industrial validation of D13 four-system hybrid scheduling |
| **ADS communication protocol** | **ADAPT** | Message routing pattern maps to HalDiscovery address design |
| **EtherCAT proprietary technology** | **SKIP** | OpenDIADS does not bind to a specific bus protocol (D11 amw transport replaceable) |
| **Visual Studio integration** | **ADOPT (idea)** | The principle of "use a mature IDE rather than self-developing" — OpenDIADS Studio IDE likewise chooses a mature technology stack |
| **TwinCAT/BSD** | **ADOPT (idea)** | The idea of a dedicated real-time operating system — OpenDIADS can reference PREEMPT_RT Linux as the RT-plane OS |

---

## 10. Architecture Comparison Master Table

The table below cross-compares 8 CNC systems across 12 design dimensions, annotating compatibility with OpenDIADS:

| Dimension | LinuxCNC | GRBL | Klipper | Marlin | Machinekit | grblHAL | Smoothieware | TwinCAT CNC | **OpenDIADS Strategy** |
|------|---------|------|---------|--------|------------|---------|-------------|-------------|-----------------|
| **G-code parser** | RS274NGC complete | two-pass parsing subset | Python complete | two-pass parsing subset | RS274NGC complete | two-pass parsing subset | full parsing | DIN 66025 | ADOPT GRBL compact mode + extensions (D55) |
| **Motion planner** | real-time TP look-ahead | 16-block ring buffer | Python look-ahead + C compression | trapezoidal planning | real-time TP look-ahead | 16-block ring buffer | block queue look-ahead | NC interpolator | ADOPT GRBL buffer + Klipper compression |
| **Real-time model** | PREEMPT_RT | bare-metal ISR | Host (Python) + MCU ISR | bare-metal ISR | RT-PREEMPT/Xenomai/RTAI | bare-metal ISR | bare-metal/FreeRTOS | TwinCAT RT kernel | D13 four-system hybrid scheduling |
| **Axis model** | Joint/Axis (9 axes) | 3-axis hardcoded | 7 kinematics | 6 kinematics | Joint/Axis (9 axes) | 3-6 axes | multi-axis | multi-axis interpolation | componentized axis abstraction |
| **Homing** | 7-step sequence | basic loop | basic | basic | 7-step sequence | basic loop | basic | NC built-in | ADOPT LinuxCNC homing sequence |
| **Field bus** | Modbus/EtherCAT (limited) | none (GPIO) | USB/CAN/SPI | none (GPIO) | EtherCAT/Modbus | USB/SPI/Ethernet | USB | EtherCAT (core) | D11 HalTransport abstraction |
| **Programming language** | C + Python | C | Python + C | C++ (Arduino) | C + Python | C | C++ | IEC 61131-3 + C++ | D19 Rust core + layering |
| **Kinematics** | 15+ pluggable modules | Cartesian/arc | 7 kinds (Python+C) | 6 kinds | pluggable modules | Cartesian/arc | 6 kinds | NC built-in | componentized kinematics |
| **Look-ahead** | real-time look-ahead | 16-block look-ahead | Python look-ahead queue | block queue look-ahead | real-time look-ahead | 16-block look-ahead | block queue | NC built-in | ADOPT GRBL 16-block + extensible |
| **Source license** | GPL-2.0 | GPL-3.0 | GPL-3.0 | GPL-3.0 | GPL-2.0 | GPL-3.0 | GPL-3.0 | commercial closed-source | Apache 2.0 |
| **Industrial deployment** | retrofit market | Maker/DIY | Maker/advanced DIY | Maker/OEM | research/education | Maker→light industry | Maker/DIY | full industrial line | target industrial control |
| **OpenDIADS compatibility** | ⭐⭐⭐⭐⭐ | ⭐⭐⭐⭐ | ⭐⭐⭐⭐⭐ | ⭐⭐ | ⭐⭐⭐⭐ | ⭐⭐⭐ | ⭐⭐⭐ | ⭐⭐⭐⭐⭐ |

> Compatibility rating criteria: ⭐⭐⭐⭐⭐ = architecture directly mappable, core pattern ADOPT | ⭐⭐⭐⭐ = partial mapping, important patterns ADOPT | ⭐⭐⭐ = concept referable, needs ADAPT | ⭐⭐ = only a single module has reference value | ⭐ = direction incompatible

---

## 11. OpenDIADS CNC Adopted Reference Model

Based on the cross-analysis of 8 systems, the OpenDIADS CNC reference model extracts key architecture patterns from 4 layers:

### 11.1 LinuxCNC → OpenDIADS: Four-Layer Architecture + HAL Signal

```
LinuxCNC                           OpenDIADS CNC
─────────                          ───────────
GUI layer (multiple GUIs)           Studio IDE (Tauri + React)
Task controller (G-code parse+NML)  Runtime Engine (control plane + HalProgram)
Motion controller (real-time SCHED_FIFO) HAL RT data plane (Rust, <1μs)
HAL hardware abstraction layer      amw (HalTransport/HalDiscovery/HalQoS)
  shared-memory Signal connection   FlatBuffers Signal/StreamChannel/RPC (D10)
```

**Direct adoption**:
- HAL Signal's single-writer multi-reader semantics → D10 Signal primitive
- Pin → Signal connection model (zero-copy pointer) → typed endpoint registration
- Clear responsibility separation of the four-layer architecture → Studio/Runtime/HAL/physical device four layers
- `component.instance.pin` naming convention → `component.interface.name` (D10)

**Enhancement upgrades**:
- 4 data types → 14 types (D19)
- local shared memory → FlatBuffers cross-process/cross-network (D19)
- static halcmd configuration → D17 Config Barrier dynamic configuration

### 11.2 GRBL → OpenDIADS Phase 1: Minimal Step Execution

```
GRBL                                OpenDIADS Phase 1 CNC
───                                 ─────────────────────
main-loop G-code parsing + planning  Host Runtime (Rust)
16-block ring buffer                 StreamChannel bounded queue (D10)
Timer1 ISR step generation           RT thread step HAL component
Bresenham + AMASS                    optional Bresenham/DDA algorithm library
real-time command volatile flag bits RPC control commands (D10)
9-state state machine                Runtime Engine motion state management
```

Phase 1 strategy: establish the G-code compilation → HAL IR pipeline with minimum architecture overhead (D55), without pursuing 5-axis linkage. GRBL's minimal step execution model serves as the MVP CNC motion control reference implementation.

### 11.3 Klipper → OpenDIADS Phase 2+: Distributed Host/MCU

```
Klipper                             OpenDIADS Phase 2+ CNC
───────                             ─────────────────────
RPi (Python Host)                   Studio IDE + Runtime Engine
  G-code parsing                      IEC 61131-3 compiler + G-code component (D55)
  motion planning (Python + C helpers) Runtime planning module (Rust + C++)
  Input Shaper                         HAL Filter Chain
  step compression (stepcompress.c)    StreamChannel batch transfer
MCU (C, timed execution)              Controller MCU (HAL RT plane)
  queue_step execution                Signal/StreamChannel step primitive
```

Phase 2+ strategy: Klipper validated the feasibility of the distributed architecture of "the upper machine computes, the lower machine executes". The OpenDIADS Studio ↔ Controller two-layer project model is a direct mapping of this architecture.

### 11.4 TwinCAT CNC → OpenDIADS Product Vision: PLC+CNC Unification

TwinCAT's success from 1996 to the present, nearly 30 years, has validated the commercial feasibility of a unified PLC+CNC platform:

```
TwinCAT                            OpenDIADS vision
────────                           ─────────────────
PLC Runtime                        IEC 61131-3 Runtime (ST/FBD/LD/SFC)
NC/CNC Runtime                     G-code motion control module (D55)
Safety Runtime (TwinSAFE)          Safety module (LockLevel isolation, D17)
EtherCAT distributed clock         Phase 3+ HalQoS clock synchronization
Visual Studio IDE                  Studio IDE (Tauri + React)
```

### 11.5 CNC Feature Roadmap

```
Phase 1 (MVP): GRBL step mode
  → 3-axis step HAL component → Bresenham/DDA algorithm library → G-code parser component → HalProgram backend

Phase 2 (extension): Klipper distributed mode
  → Studio ↔ Controller IPC → Input Shaper Filter Chain → multi-MCU sync → step compression (D10 StreamChannel)

Phase 3 (advanced): LinuxCNC full-feature mode
  → 5-axis linkage → pluggable kinematics → look-ahead planning → closed-loop PID → halscope-level debugging tools

Phase 4 (industrial): TwinCAT unified mode
  → PLC+CNC unified scheduling → Safety module → EtherCAT/Profinet adaptation → industrial certification
```

---

## 12. OpenDIADS Differentiation Positioning

### 12.1 Core Technical Differences

| Dimension | Common Disease of Existing CNC Systems | OpenDIADS Differentiation |
|------|-----------------|---------------|
| **Native dual-language support** | G-code OR IEC 61131-3 (choose one) | **IEC 61131-3 + G-code native dual-language** — PLC logic in IEC, motion paths in G-code, same HalProgram backend (D55) |
| **Serialization format** | no standardization (shared memory/NML/custom binary) | **FlatBuffers zero-copy** (D19) — cross-language, cross-platform, zero heap allocation |
| **Configuration management** | compile-time/restart-effective (LinuxCNC .hal, Marlin Configuration.h) | **Config Barrier + LockLevel** (D17) — runtime configuration changes queued to the RT cycle boundary for batch application |
| **Simulation capability** | none (requires physical hardware) | **SimulationHarness** — test complete HAL components and motion control logic without hardware |
| **Communication primitives** | single primitive (HAL signal OR G-code serial OR NML) | **three primitives with orthogonal coverage** (D10) — Signal + StreamChannel + RPC |
| **Type system** | 4 kinds (bit/float/s32/u32) | **14 kinds** — 11 scalars + String + Blob + Array<T> |
| **Cross-platform architecture** | single platform (x86 OR ARM OR AVR) | **three-level latency model** (D19) — Rust RT plane + C++ I/O plane + 15-language control plane |
| **Hardware abstraction** | local shared memory (LinuxCNC) / single protocol (Klipper MCU) | **amw trait** (D11) — transport/discovery/QoS three-pole abstraction, implementation replaceable |
| **Debugging tools** | local halscope/halmeter | **industrial debug bridge** — remote real-time signal oscilloscope + distributed tracing + visualization |
| **Open-source license** | GPL-2.0/GPL-3.0 (restrictive commercial use) | **Apache 2.0** — business-friendly |
| **Version compatibility** | no mechanism (LinuxCNC 2.7→2.8 breaking) | **FlatBuffers schema version management** + D22 HAL IR stable interface |
| **Safety model** | none (physical isolation assumption) | **LockLevel** (D17) + **HalQoS security_domain** (D16) |

### 12.2 CNC-Specific Differentiation Features

Beyond the general HAL differentiation above, the OpenDIADS CNC subsystem also has the following proprietary features:

1. **G-code as the 6th source language** (D55): parallel with the five IEC 61131-3 languages ST/IL/LD/FBD/SFC, sharing the HalProgram backend, zero VM change
2. **HAL IR as unified intermediate representation**: both the ST compiler and the G-code compiler generate HAL IR, so PLC logic and CNC motion paths can interact seamlessly in the same Runtime
3. **Motion planner as HAL component**: trajectory planning, kinematics transformation, and interpolator are all implemented as replaceable HAL components rather than built into the kernel
4. **Config Barrier safe tool change**: the tool-change RPC triggered by the multi-process Supervisor is queued to the RT cycle boundary through Config Barrier, avoiding LinuxCNC's "developer self-discipline" style of non-safety
5. **SimulationHarness CNC simulation**: run complete CNC motion pipeline tests on InprocMiddleware without physical hardware, including homing sequences, soft limits, and tool path verification
6. **Dual-language unified debugging**: breakpoints/single-step/variable watch in Studio IDE work simultaneously for IEC 61131-3 code and G-code paths

---

> **Document Version**: 1.0 | **Source Data**: 8 CNC-category competitor documents out of 41 in `docs/reference/`
> **Mapping Decisions**: D10 (three primitives) / D11 (amw) / D13 (hybrid scheduling) / D16 (HalQoS) / D17 (Config Barrier) / D19 (multi-language) / D24 (config format) / D55 (CNC strategy)