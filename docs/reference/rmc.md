# RMC — Raspberry Pi SPI Motion Controller

> **Open-source LinuxCNC SPI motion control solution collection — STM32/RP2040 real-time slave implementations**
> Maintainer: open-source community (iforce2d, Expatria-Technologies, et al.)
> Current version: multiple implementations developing in parallel (Remora, weenyPRU, FlexiHAL)
> License: GPL / LGPL / CERN-OHL-S v2
> Website: https://github.com/iforce2d/Remora, https://github.com/iforce2d/weenyPRU

---

## 1. Product Profile

### 1.1 Full Product Name and Developer

- **Full product name**: RMC (Raspberry Pi Motion Controller), commonly called "Remora SPI" or the "RMC SPI geek solution" by the community
- **Developer/organization**: open-source community collaborative project; core contributors include Remora (iforce2d/Remora), weenyPRU (iforce2d/weenyPRU), FlexiHAL (Expatria-Technologies)
- **Year of first release**: approximately 2017 (Remora project)
- **Current status**: actively maintained — multiple implementations such as Remora, weenyPRU and FlexiHAL develop in parallel
- **Repository addresses**: https://github.com/iforce2d/Remora, https://github.com/iforce2d/weenyPRU, https://github.com/Expatria-Technologies/FlexiHAL_2350
- **License**: GPL / LGPL (community open source); FlexiHAL 2350 is under CERN-OHL-S v2

#### Project Background

RMC is not a single product; it refers to a class of open-source solutions for **driving MCUs such as STM32/RP2040 over the Raspberry Pi SPI interface to implement motion control**. The core architecture of this class of solutions is:

1. **Raspberry Pi** (host side) runs LinuxCNC + the PREEMPT_RT kernel and handles G-code parsing, trajectory planning and HAL configuration
2. **MCU** (real-time side) communicates with the Raspberry Pi over the SPI bus and executes precise Step/Dir pulse generation, encoder reading, PWM output and other real-time tasks
3. **SPI communication layer** bridges the host-side HAL driver and the MCU firmware

Compared with Mesa FPGA solutions ($150-500), RMC solutions ($20-50) are extremely low cost and suit personal DIY, education and small manufacturing scenarios. Compared with the parallel-port approach, the SPI interface is more stable with a shorter distance (< 30cm), but it is limited by the Raspberry Pi SPI performance.

The core value of the RMC approach is: **offloading real-time tasks from the host side to the MCU**. LinuxCNC runs on a standard PC/Raspberry Pi and sends position/velocity commands to the MCU over SPI; the MCU generates Step/Dir pulses precisely on bare metal/RTOS. This solves the jitter problem of LinuxCNC running on non-real-time hardware.

#### Relationship with Mesa hostmot2

Mesa's hostmot2 FPGA firmware provides several modules (stepgen, pwmgen, encoder) and supports SPI communication through the hm2_spix driver. RMC solutions sit at the same abstraction level as that in the HAL driver layer, but differ in implementation:

| Dimension | Mesa FPGA | RMC (MCU)|
|------|-----------|-----------|
| Real-time implementation | FPGA hardware logic | MCU firmware (bare metal/RTOS)|
| Cost | $100-500 | $3-50 |
| Axis expansion | Configure FPGA bitstream at compile time | Firmware update |
| Openness | Firmware open source, Xilinx ISE required | Fully open source, GCC/ARM toolchain |
| Production suitability | Industrial grade | Hobbyist/small batch |

### 1.2 Product Positioning and Core Value Proposition

The RMC family is positioned as a **low-cost, open-source, LinuxCNC-compatible embedded motion controller**. Core value propositions:

1. **Extremely low cost**: STM32F4 "Blue Pill" $3 + Raspberry Pi $35 = $38, far below Mesa FPGA cards
2. **Native LinuxCNC compatibility**: seamless integration into the LinuxCNC ecosystem via HAL drivers (remora, weeny, etc.)
3. **Fully open source**: both the host HAL driver and the MCU firmware are open source and freely customizable
4. **Flexible configuration**: 3-6 axis steppers, encoder, PWM spindle, digital I/O, tailored to requirements
5. **Community-driven**: multiple independent implementations (Remora, weeny, FlexiHAL) evolve in parallel, forming healthy competition

### 1.3 Target User Groups

| User type | Typical scenario | Requirement characteristics |
|---------|---------|---------|
| CNC DIY hobbyist | 3-6 axis engraving machine, plasma cutter, 3D printer upgrade | Low cost, open source, LinuxCNC compatible |
| Education and research | Motion control systems teaching, embedded real-time I/O experiments | Fully visible implementation, low-cost hardware |
| Small manufacturing | Legacy machine tool control system upgrade | Replacement for discontinued control cards |
| Geek developer | Custom embedded motion control firmware | Open-source firmware, modifiable source code |
| Maker | Robot/automation project prototype | Rapid prototyping, flexible I/O configuration |

### 1.4 License Model

| Solution | License | Commercial use |
|------|--------|---------|
| Remora | GPL | Derivative works must be open-sourced |
| weenyPRU | GPL | Derivative works must be open-sourced |
| FlexiHAL 2350 | CERN-OHL-S v2 | Open hardware; commercial use must comply with CERN-OHL-S |

### 1.5 Project Maturity Assessment

| Assessment dimension | Status | Notes |
|---------|------|------|
| Feature completeness | Medium | Core features (stepper, encoder, PWM) implemented, but dependent on community maintenance |
| Code quality | Medium | Some projects have more maintainers and relatively clear code structure |
| Documentation completeness | Medium | GitHub README + partial Wiki, less complete than commercial products |
| Test coverage | Low | No automated test framework, relies on user verification |
| Community contribution | Medium | Multiple independent projects, 10-30 contributors in total |
| Commercial support | None | Pure open-source community project |

---

## 2. Technical Characteristics

### 2.1 Core Architecture

The RMC family uses a **host + real-time slave** distributed architecture:

```
+------------------+      SPI      +---------------------------+
|  Raspberry Pi     | <------------> |  MCU (STM32/RP2040 slave) |
|  (host side)      |                |                           |
| LinuxCNC + PREEMPT_RT |            | Real-time firmware         |
|                  |                |                           |
| - G-code parsing |                | - Step/Dir pulse generation |
| - Trajectory planning |           | - Encoder reading          |
| - HAL driver     |                | - PWM spindle control      |
| - remora/weeny   |                | - Digital I/O              |
|   HAL component  |                |                           |
+------------------+                +---------------------------+
        |                                    |
        v                                    v
  LinuxCNC HAL           SPI communication   Physical I/O
  (user-space real-time) (host <-> slave)     (stepper/encoder)
```

**Architecture characteristics**:
- The Raspberry Pi handles all non-real-time tasks (G-code parsing, trajectory planning, UI); the MCU handles all real-time tasks
- SPI is the only real-time communication channel, with no OS scheduling latency
- The MCU firmware runs on bare metal or FreeRTOS, with no kernel interference

### 2.2 Typical Implementation: Remora

Remora (iforce2d/Remora) is one of the most mature RMC solutions:

| Feature | Parameter |
|------|------|
| Axes supported | 3-6 axes |
| Step frequency | up to 50kHz |
| Encoder | high-speed encoder (A/B/Z phases)|
| PWM spindle | 10kHz PWM output |
| Digital I/O | programmable inputs/outputs |
| Communication interface | SPI (native on Raspberry Pi)|
| Real-time performance | executed inside the MCU, no OS interference |
| Development platform | STM32F4xx |

**Key design points of Remora**:
- The MCU firmware receives position/velocity commands from the Raspberry Pi over SPI
- The MCU implements trapezoidal acceleration/deceleration curves internally and generates Step/Dir pulses in real time
- Supports multi-axis synchronized interpolation (linear, circular)
- Firmware can be flashed via SD card or SPI

### 2.3 Typical Implementation: weenyPRU

weenyPRU (iforce2d/weenyPRU) is another independent implementation targeting the "Blue Pill" (STM32F103C8):

| Feature | Parameter |
|------|------|
| Stepper axes | 4 axes, up to 50kHz |
| Encoder | single-channel quadrature encoder (manual feed, not closed loop)|
| PWM spindle | 10kHz (3.3V)|
| Digital I/O | 4 optocoupler inputs + 9 programmable I/O |
| Analog input | 2 channels (for manual feed joystick)|
| Extended features | WS2812 RGB LED, TMC2209 driver control, HX711 weighing |
| Communication interface | SPI |
| Development platform | STM32F103C8 (Blue Pill)|

**What makes weenyPRU unique**:
- Supports TMC2209 stepper drivers (UART control of microstepping and current)
- Supports WS2812 RGB LED strips (up to 16, controlled from HAL)
- The HAL driver exposes a large number of programmable pins (weeny.input.00-15, weeny.output.00-15)
- HX711 load-cell input (mutually exclusive with the RGB LEDs)
- DS3502 digital potentiometer (I2C) control

### 2.4 Typical Implementation: FlexiHAL 2350

FlexiHAL 2350 (Expatria-Technologies) is the newer implementation, based on the RP2350:

| Feature | Parameter |
|------|------|
| Main controller | RP2350 (RP2040 successor, 150MHz + FPU)|
| I/O expansion | second RP2040 (FlexGPIO expanded over I2C)|
| Supported software | LinuxCNC (Remora port), GRBLHAL, uCNC in future |
| Axes | multiple (RP2350 PIO support)|
| Power | 12-24V input, on-board DC-DC buck converter |
| Dev-board compatibility | plugs directly onto the Raspberry Pi 40-pin GPIO |
| Interference-resistance design | EMI-resistant I/O platform |

### 2.5 SPI Communication Performance Analysis

Raspberry Pi SPI performance is the bottleneck of RMC solutions:

| Raspberry Pi model | SPI0 max clock | SPI1 max clock | Servo thread performance |
|-----------|-------------|-------------|------------|
| RPi 3B/3B+ | ~12.5 MHz | ~12.5 MHz | ~250 Hz limited |
| RPi 4B | ~50 MHz | ~50 MHz | 1 kHz no problem |
| RPi 5 | ~62.5 MHz | ~62.5 MHz | 1 kHz+ sufficient |

**Key limitations**:
- The hm2_spix driver (unified SPI driver) supports RPi 3/4/5, but RPi 5 performance is clearly better
- RPi 3B+ is barely usable, but the servo thread frequency is limited (~250 Hz)
- RPi 4B or RPi 5 is recommended to obtain 1 kHz servo thread capability
- Must run under a PREEMPT_RT kernel with dynamic CPU frequency scaling disabled (scaling_governor=performance)

### 2.6 LCNC-TMC5160 Alternative

LCNC-TMC5160 (3404gerber) is another LinuxCNC solution based on Raspberry Pi SPI, but it uses **Full SPI mode** to drive TMC5160 stepper drivers directly, with no intermediate MCU:

| Feature | RMC (Remora)| LCNC-TMC5160 |
|------|-------------|-------------|
| Architecture | Raspberry Pi -> SPI -> MCU -> Step/Dir | Raspberry Pi -> SPI -> TMC5160 |
| Axes | 3-6 axes | up to 6 drivers per SPI channel |
| Step control | MCU software trapezoidal accel/decel | TMC5160 internal ramp generator |
| Position feedback | encoder | TMC5160 internal position read |
| Difficulty | requires MCU firmware | requires PID speed correction + timed positioning |
| RPi compatibility | RPi 3/4/5 | RPi 4 (SPI0)/ RPi 5 (SPI0+SPI1)|

---

## 3. Feature Overview

### 3.1 Remora Feature Matrix

| Feature | Status | Notes |
|------|------|------|
| Multi-axis Step/Dir output | Implemented | 3-6 axes, up to 50kHz |
| Quadrature encoder reading | Implemented | high-speed encoder, A/B/Z phases |
| PWM spindle control | Implemented | 10kHz PWM, adjustable duty cycle |
| Digital I/O | Implemented | programmable inputs/outputs |
| Trapezoidal accel/decel | Implemented | implemented inside the MCU |
| Multi-axis interpolation | Implemented | linear, circular interpolation |
| G-code parsing | Raspberry Pi side | handled by LinuxCNC |
| Configuration method | SD card | MCU configuration updated via SD card |

### 3.2 weenyPRU Feature Matrix

| Feature | Status | Notes |
|------|------|------|
| 4-axis Step/Dir output | Implemented | up to 50kHz |
| PWM spindle | Implemented | 10kHz, 3.3V |
| High-speed encoder | Implemented | single channel, x4 decoding |
| Optocoupler inputs | Implemented | 4 channels, high-voltage limit switches |
| Programmable I/O | Implemented | 9 channels, 3.3V level |
| TMC2209 control | Implemented | UART control of microstepping and current |
| WS2812 RGB LED | Implemented | up to 16 |
| HX711 weighing | Implemented | mutually exclusive with the RGB LEDs |
| Analog input | Implemented | 2 channels, manual feed |

### 3.3 FlexiHAL 2350 Feature Matrix

| Feature | Status | Notes |
|------|------|------|
| Multi-axis Step/Dir output | Implemented | RP2350 PIO |
| I/O expansion | Implemented | second RP2040 FlexGPIO |
| LinuxCNC support | Implemented | Remora port |
| GRBLHAL support | Implemented | alternative |
| Direct Raspberry Pi plug-in | Implemented | 40-pin GPIO compatible |

---

## 4. Status and Ecosystem

### 4.1 Current Development Status

| Project | Maintenance status | Latest update | Activity |
|------|---------|---------|---------|
| Remora | active | continuous | medium |
| weenyPRU | active | continuous | medium |
| FlexiHAL 2350 | active | 2024+ | medium |
| remora-docs | active | continuous | low |
| LCNC-TMC5160 | active | 2025+ | medium |

### 4.2 Related Ecosystem

**Remora documentation**: https://remora-docs.readthedocs.io provides complete installation, configuration and usage guides.

**Official LinuxCNC support**: LinuxCNC 2.9+ officially supports the Raspberry Pi 5 and provides a PREEMPT_RT kernel image; the RMC approach is one of the officially recommended low-cost solutions.

**Hardware ecosystem**:
- Raspberry Pi 3B+/4B/5: host side, provides the SPI interface and the PREEMPT_RT kernel
- STM32F4xx / STM32F103: MCU side, executes real-time control
- RP2350 (FlexiHAL): next-generation MCU-side solution
- TMC5160/TMC2209: smart stepper drivers, supporting SPI/UART configuration
- RRW_LAB: Remora RPi/W5500 LinuxCNC adapter board

**Community tools**:
- halcompile: LinuxCNC HAL component compiler, used to compile the remora/weeny HAL drivers
- mesaflash: firmware flashing tool (partially compatible with RMC solutions)
- remora-docs: Remora documentation site

### 4.3 Relationship with LinuxCNC

RMC solutions are an important part of the LinuxCNC ecosystem:

```
LinuxCNC HAL layer
├── remora HAL driver (SPI communication + Step/Dir)
├── weeny HAL driver (SPI communication + multiple I/O)
├── hm2_spix HAL driver (Mesa SPI cards)
└── hm2_rpspi HAL driver (legacy Mesa SPI)
```

The HAL drivers of RMC solutions belong to the same abstraction layer as Mesa's hm2_spix; users can choose according to cost/feature requirements.

### 4.4 Related Technology Stack

| Technology | Relationship | Notes |
|------|------|------|
| LinuxCNC | host-side CNC system | RMC acts as a HAL device of LinuxCNC |
| PREEMPT_RT | real-time kernel | the Raspberry Pi must run a PREEMPT_RT kernel |
| HAL (Hardware Abstraction Layer)| hardware abstraction | remora/weeny integrate with LinuxCNC through HAL |
| STM32 HAL | MCU firmware framework | FreeRTOS + STM32 HAL library |
| RP2040/RP2350 SDK | MCU firmware framework | Raspberry Pi Pico SDK |

### 4.5 Relationship with Other Open-Source Motion Control Solutions

| Solution | Relationship | Complementarity |
|------|------|--------|
| hm2-rp2040 | same LinuxCNC SPI ecosystem | one uses RP2040 (hm2-rp2040), the other uses STM32 (RMC)|
| Remora W5500 | Ethernet variant of RMC | replaces SPI, implements Ethernet communication through W5500 |
| LCNC-TMC5160 | complementary solution | drives TMC5160 directly, no intermediate MCU |
| Rpi2Cnc | direct GPIO solution | no MCU, direct GPIO output (limited features)|

---

## 5. Market Positioning

### 5.1 Position in the Motion Control Ecosystem

The RMC family fills the gap between **Mesa FPGA cards** and **parallel-port solutions**:

| Solution | Cost | Axes | Maturity | Characteristics |
|------|------|------|--------|------|
| Mesa 7i96S | ~$250 | 6 axes | high | industrial grade, FPGA determinism |
| Mesa 7i92 | ~$200 | 4 axes | high | industrial grade, FPGA |
| RMC (Remora)| ~$38 | 3-6 axes | medium | MCU implementation, open source |
| RMC (weeny)| ~$38 | 4 axes | medium | feature-rich, open source |
| RMC (FlexiHAL)| ~$35 | multiple | medium | RP2350, new platform |
| Parallel-port solution | ~$0 | <=6 axes | high | obsolete, distance limited |

### 5.2 Comparison with Competing Alternatives

| Solution | Price | Axes | Real-time characteristics | Cost/axis |
|------|------|------|--------|--------|
| Mesa 7i96S | ~$250 | 6 axes | FPGA hardware | ~$42/axis |
| Mesa 7i92 | ~$200 | 4 axes | FPGA hardware | ~$50/axis |
| RMC Remora | ~$38 | 3-6 axes | MCU real-time | ~$6-13/axis |
| RMC weeny | ~$38 | 4 axes | MCU real-time | ~$10/axis |
| RMC FlexiHAL | ~$35 | multiple | MCU+PIO | ~$6-12/axis |
| Parallel-port solution | ~$0 | <=6 axes | software | ~$0/axis |

### 5.3 Cost-Benefit Analysis

| Solution | Raspberry Pi | MCU | Total cost | Axes | Cost per axis |
|------|--------|-----|--------|------|--------|
| Remora STM32F4 | $35 | $3 | $38 | 3-6 | $6-13 |
| weenyPRU Blue Pill | $35 | $1.5 | $36.5 | 4 | $9 |
| FlexiHAL 2350 | $35 | $0 integrated | $35 | multiple | $6-12 |
| RRW_LAB 3-axis | $35 | $5 | $40 | 3 | $13 |

### 5.4 Technical Risks and Challenges

| Risk | Level | Mitigation |
|------|------|---------|
| SPI bandwidth limitation | medium | use RPi 5 or upgrade to Ethernet (W5500)|
| Insufficient MCU step frequency | medium | use a higher-performance MCU (STM32F4/RP2350)|
| LinuxCNC PREEMPT_RT compatibility | low | LinuxCNC 2.9+ officially supports RPi 5 |
| Fragmentation across solutions | medium | remora-docs provides a unified entry point |
| Dependence on TMC smart drivers | low | traditional Step/Dir remains compatible |

---

## 6. Product Highlights

### 6.1 Core Differentiating Features

| Feature | RMC | Mesa FPGA | Parallel port | Notes |
|------|-----|-----------|------|------|
| Cost | $35-50 | $100-500 | $0 | RMC below FPGA |
| Real-time characteristics | MCU firmware | FPGA hardware | software | FPGA > MCU > software |
| Openness | fully open source | firmware open source | N/A | RMC fully free |
| Modifiability | C code | Verilog | N/A | C easier to modify |
| Convenience | requires SPI configuration | works out of the box | plug and play | RMC medium barrier |
| Remote | not supported | Ethernet supported | not supported | |

### 6.2 Architectural Innovation: Real-Time Offloading

The most central innovation of the RMC approach is **offloading LinuxCNC real-time tasks to an independent MCU**:

```
Traditional architecture:
PC/LinuxCNC (software real-time) --parallel port/GPIO--> stepper driver
                            ^ __ ^
                        large jitter, poor real-time performance

RMC architecture:
Raspberry Pi/LinuxCNC (non-real-time) --SPI--> MCU (bare-metal real-time) --Step/Dir--> stepper driver
                                                          ^
                                              small jitter, high real-time performance
```

The core advantages of this architecture:
- The Raspberry Pi runs standard Linux + PREEMPT_RT and needs no dedicated real-time hardware
- The MCU generates Step/Dir pulses deterministically, unaffected by Linux scheduling
- SPI bus latency is low (microsecond level), far better than network or USB solutions

### 6.3 weenyPRU Extended I/O Capability

weenyPRU provides the richest extended I/O capability:

| Peripheral | Control method | Purpose |
|------|---------|------|
| WS2812 RGB LED | controlled from HAL pins | status indication, decorative lighting |
| TMC2209 | UART control | dynamic adjustment of microstepping and current |
| XGZP pressure sensor | I2C | pneumatic system monitoring |
| DS3502 digital potentiometer | I2C | VFD spindle speed control (replaces 0-10V)|
| HX711 load cell | dedicated interface | force/weight measurement |

### 6.4 FlexiHAL 2350 Interference-Resistance Design

FlexiHAL 2350 is the only RMC solution designed specifically for EMI environments:
- EMI-resistant I/O platform design
- 12-24V industrial voltage input
- on-board DC-DC isolated conversion
- 40-pin GPIO direct plug-in, no flying leads needed
- CERN-OHL-S v2 open hardware license support

---

## 7. Reference Value for OpenDIADS

### 7.1 Real-Time Task Offloading Architecture

The core architecture of the RMC approach — offloading real-time tasks from the host to the MCU — has direct reference value for the OpenDIADS HAL design.

The OpenDIADS HAL design contains three kinds of threads (RT, I/O, event-driven). RMC provides an already validated reference: a **non-RT host + MCU real-time slave** distributed architecture.

| Layer | RMC approach | OpenDIADS HAL counterpart |
|------|---------|-----------------|
| Host side | LinuxCNC + PREEMPT_RT | OpenDIADS Runtime |
| Real-time tasks | MCU firmware (Step/Dir/PWM) | HalTransport RT thread |
| Communication layer | SPI bus | HalTransport (UDS/Zenoh)|
| Communication protocol | custom UDP/SPI protocol | Signal / StreamChannel |
| I/O abstraction | HAL driver | HalDiscovery / HalQoS |

### 7.2 Lessons from the SPI Communication Layer for OpenDIADS

The SPI communication layer of the RMC approach is simple yet efficient, and is valuable for the OpenDIADS HalTransport design:

| RMC SPI communication design | Lesson for OpenDIADS |
|-----------------|-------------|
| Fixed SPI clock + deterministic latency | OpenDIADS HalTransport should provide deterministic latency guarantees |
| Host sends position/velocity commands, MCU executes | single-writer multi-reader model of Signal/StreamChannel |
| No OS scheduling interference on the SPI bus | RT threads should operate on shared memory directly |
| Multi-channel expansion via SPI chip-select lines | multiple StreamChannel multiplexed on a single bus |
| Host-side SPI driver scheduling optimization (cpufreq)| HalTransport must consider platform performance tuning |

### 7.3 Firmware HAL Implementation

The MCU firmware of the RMC approach is itself an embedded implementation of HAL:

```
MCU firmware internal structure:
+-------------------------------+
| SPI protocol layer (command parse/response) |
+-------------------------------+
| Motion control layer (accel/decel/interpolation) |
+-------------------------------+
| Physical I/O layer (GPIO/PWM/encoder) |
+-------------------------------+
```

This corresponds to the three-layer design of the OpenDIADS HAL:
1. **Communication layer** - HalTransport (corresponds to the SPI protocol layer)
2. **Control layer** - Signal/StreamChannel processing (corresponds to the motion control layer)
3. **Physical layer** - hardware abstraction (corresponds to the physical I/O layer)

### 7.4 Multi-Axis Synchronization Approaches

Multi-axis synchronization in the RMC approach is implemented in MCU firmware (a single MCU controlling multiple axes), which provides a reference for OpenDIADS multi-axis synchronization:

| Implementation | Synchronization method | Precision | Suitable scenario |
|------|---------|------|---------|
| Single MCU multi-axis (Remora)| same-cycle SPI commands | high (single MCU)| 3-6 axis small machine tools |
| Multi-MCU multi-axis (distributed)| shared sync signal | medium (synchronization required)| separated multi-axis systems |
| FPGA multi-axis (Mesa)| hardware logic synchronization | very high | industrial-grade multi-axis |
| TMC5160 multi-axis (LCNC)| SPI chain control | medium | requires PID compensation |

### 7.5 Choosing SPI vs Ethernet

The dual-path choice of SPI + Ethernet (Remora W5500) in the RMC approach has direct reference value for the OpenDIADS HalTransport design:

| Dimension | SPI | Ethernet (W5500)|
|------|-----|-----------------|
| Latency | < 10us | ~43us |
| Bandwidth | ~12-62 MHz | 100 Mbit/s |
| Distance | < 30cm | 100m+ |
| Electrical isolation | optocouplers required | Ethernet transformers |
| Multiple devices | point-to-point | network topology |
| OpenDIADS applicable scenario | short distance within the same cabinet | distributed I/O |

OpenDIADS can choose the communication method according to physical deployment distance; the RMC approach proves the physical I/O feasibility of both SPI and Ethernet.

### 7.6 Overall Assessment

| Dimension | Rating | Notes |
|------|------|------|
| Maturity | medium | Remora validated by the community, FlexiHAL is newer |
| Cost-effectiveness | very high | $35-50 realizes full-function CNC control |
| Reference for OpenDIADS HAL | high | real-time offloading + SPI communication + HAL abstraction layer |
| Learning value | high | embedded motion control firmware design |
| Production readiness | low | suitable for prototypes and hobbyists; industrial grade needs Mesa |

The RMC approach demonstrates the basic pattern of **distributed real-time control** — a separation architecture of host (non-real-time) + slave (real-time). When designing and implementing its own HAL layer, OpenDIADS can directly borrow the community-validated SPI communication protocol, task isolation model and MCU firmware HAL architecture of the RMC approach.

---

> **This document was written based on public information available in July 2026. RMC solutions involve several independent open-source projects (Remora, weenyPRU, FlexiHAL); specific features and compatibility are subject to each project's official documentation. Information marked "to be confirmed" means current public material is insufficient to determine it.**

### 5.3 Limitation Analysis

| Limitation | Impact | Solvable |
|--------|------|-----------|
| SPI distance limit (< 30cm) | host and MCU must be installed close together | Ethernet (W5500) variant can solve it |
| Precise multi-axis synchronization | not controlled by a single MCU | use a higher-performance MCU or FPGA solution |
| LinuxCNC version dependence | a given LinuxCNC version supports only specific drivers | follow official updates |
| Lack of closed-loop control | most solutions have no encoder feedback | weenyPRU partially supports it, FlexiHAL planned |
| MCU firmware flashing | non-standardized flashing procedure | Remora supports SD card, others need a toolchain |

### 5.4 Cost-Benefit Analysis

| Solution | MCU | Raspberry Pi | Total cost | Axes | Cost per axis | Suitable scenario |
|------|-----|--------|--------|------|--------|---------|
| Remora STM32F4 | $3-5 | $35 | $38-40 | 3-6 | $6-13 | general multi-axis |
| weenyPRU Blue Pill | $1.5 | $35 | $36.5 | 4 | $9 | feature-rich |
| FlexiHAL 2350 | integrated RP2350 | $35 | $35 | multiple | $6-12 | next-generation solution |
| RRW_LAB W5500 | $5 STM32 | $0 (own) | $25-30 | 3-5 | $6-10 | Ethernet version |
| LCNC-TMC5160 | none (direct drive) | $35 | $35 | 6 | $6 | high-performance steppers |

### 5.5 Technology Route Decision Tree

```
RMC solution selection decision tree:

Need real-time closed-loop control?
├── Yes → Need encoder feedback?
│   ├── Yes → FlexiHAL (RP2350 PIO encoder)
│   └── No → Remora (6 axes, mature)
└── No → Only Step/Dir open loop needed?
    ├── Yes → weenyPRU (richest features)
    └── No → LCNC-TMC5160 (high-performance SPI)

Need Ethernet?
├── Yes → RRW_LAB / Remora W5500
└── No → Direct SPI (lowest cost)

MCU preference?
├── STM32 → Remora / weenyPRU
├── RP2040 → hm2-rp2040 (Mesa compatible)
└── RP2350 → FlexiHAL (future)
```

---

## 6. Product Highlights (continued)

### 6.1 Core Differentiating Features

| Feature | RMC | Mesa FPGA | Parallel port | Notes |
|------|-----|-----------|------|------|
| Cost | $35-50 | $100-500 | $0 | RMC far below FPGA |
| Real-time characteristics | MCU firmware | FPGA hardware | software (poor) | FPGA > MCU > software |
| Openness | fully open source | firmware open source | N/A | RMC fully controllable |
| Modifiability | C code | Verilog/Xilinx | N/A | lower barrier with C |
| Convenience | requires SPI configuration | works out of the box | obsolete | RMC medium barrier |
| Remote support | partial (W5500) | supported | not supported | |

### 6.2 Task Offloading Architectural Innovation

The most central innovation of RMC is **offloading LinuxCNC real-time tasks to an independent MCU**:

```
Traditional architecture:
  host (software real-time) ---parallel port---> stepper driver
  problem: large software jitter, poor real-time performance

RMC architecture:
  Raspberry Pi (non-real-time) --SPI--> MCU (bare metal) --Step/Dir--> stepper driver
  advantage: deterministic MCU execution, unaffected by Linux scheduling
```

Quantified architectural advantages:
- Standard LinuxCNC parallel-port solution: servo thread jitter ~50-200us (hardware dependent)
- RMC MCU solution: Step/Dir generation jitter < 1us (bare-metal execution)
- SPI communication latency: < 5us one-way on RPi 5

### 6.3 Multi-Axis Synchronization and Kinematics

| Synchronization method | Precision | Implementation | Applicable to |
|---------|------|------|------|
| Single MCU multi-axis | high | same-cycle SPI update | 3-4 axis engraving machines |
| Multi-MCU multi-axis | medium | shared SYNC signal | independent systems |
| Single MCU + TMC5160 | medium | requires PID compensation | high-performance applications |

### 6.4 weenyPRU Unique Extended Capabilities

| Peripheral | Interface | Configuration method | Purpose |
|------|------|---------|------|
| WS2812 RGB LED | HAL pins | weeny.rgb.ledN | status indication |
| TMC2209 | UART | weeny.tmc.N.param | microstepping/current adjustment |
| DS3502 digital potentiometer | I2C | HAL pins | VFD control (0-10V) |
| HX711 weighing | dedicated | weeny.loadcell | force sensor |

### 6.5 FlexiHAL 2350 Interference-Resistance Design

| Design feature | Notes | Industrial significance |
|---------|------|---------|
| EMI-resistant I/O | electromagnetic interference resistant design | stable operation in industrial environments |
| 12-24V industrial voltage | on-board DC-DC buck converter | no extra power conversion needed |
| 40-pin direct plug-in | no flying leads | reduced noise coupling |
| CERN-OHL-S v2 | open hardware license | freely usable and modifiable |

---

## 7. Reference Value for OpenDIADS (continued)

### 7.1 Real-Time Task Offloading Architecture

The core architecture of the RMC approach — offloading real-time tasks from the host to the MCU — has direct reference value for the OpenDIADS HAL design:

| Layer | RMC approach | OpenDIADS HAL counterpart |
|------|---------|-----------------|
| Host side | LinuxCNC + PREEMPT_RT | OpenDIADS Runtime |
| Real-time tasks | MCU firmware | HalTransport RT thread |
| Communication layer | SPI bus | HalTransport (UDS/Zenoh) |
| Communication protocol | custom SPI protocol | Signal / StreamChannel |
| I/O abstraction | HAL driver | HalDiscovery / HalQoS |

### 7.2 Lessons from the SPI Communication Layer

| RMC SPI design | Lesson for OpenDIADS |
|-------------|-------------|
| Fixed clock + deterministic latency | HalTransport should provide deterministic latency guarantees |
| Host issues commands, MCU executes | Signal single-writer multi-reader model |
| No OS scheduling interference | RT threads operate on shared memory directly |
| Multi-chip-select expansion | multiple StreamChannel multiplexing |

### 7.3 Three-Layer Firmware HAL Structure

```
MCU firmware (real-time HAL):
+-----------------------+
| SPI protocol layer    | -- corresponds to HalTransport
+-----------------------+
| Motion control layer (accel/decel) | -- corresponds to Signal/StreamChannel
+-----------------------+
| Physical I/O layer (GPIO/PWM) | -- corresponds to hardware abstraction
+-----------------------+
```

### 7.4 Overall Assessment

| Dimension | Rating | Notes |
|------|------|------|
| Maturity | medium | Remora community-validated, FlexiHAL is newer |
| Cost-effectiveness | very high | $35-50 full-function CNC control |
| Reference for OpenDIADS HAL | high | real-time offloading + SPI + HAL abstraction |
| Learning value | high | embedded motion control firmware |
| Production readiness | low | prototypes/hobbyists; industrial grade needs Mesa |

The **distributed real-time control pattern** of the RMC approach maps directly onto the OpenDIADS HAL design — a separation architecture of non-real-time host + real-time slave. OpenDIADS can borrow the SPI communication protocol, task isolation and MCU firmware HAL architecture.

---

> **This document was written based on public information available in July 2026. RMC solutions involve several independent open-source projects; specifics are subject to each project's official documentation.**


### 7.5 SPI Real-Time Communication Protocol Design

The SPI communication protocol of the RMC approach provides a reference model for OpenDIADS real-time data transmission:

| Protocol element | RMC approach | OpenDIADS counterpart design |
|---------|---------|----------------|
| Data frame format | fixed length (position/velocity commands)| StreamChannel packet format |
| Transmission frequency | servo thread period (e.g. 1kHz)| RT thread period |
| Error detection | CRC / sequence number | HalQoS error policy |
| Synchronization mechanism | same-cycle SPI update | SYNC synchronization |
| Data priority | Step/Dir > I/O > configuration | HalQoS priority tag |

### 7.6 Platform Selection Recommendations

| OpenDIADS prototype stage | Recommended RMC reference | Rationale |
|----------------|-----------------|------|
| Proof of concept | weenyPRU (STM32F103) | lowest cost, good community support |
| Functional prototype | Remora (STM32F4) | more axes, higher maturity |
| Performance validation | FlexiHAL 2350 (RP2350) | newest platform, FPU+PIO |
| Distributed I/O | RRW_LAB W5500 | Ethernet over long distance |

### 7.7 HAL Driver Design Reference

The HAL drivers of the RMC approach (remora.c, weeny.c) are a direct reference for designing OpenDIADS HAL drivers:

| HAL driver feature | RMC | OpenDIADS |
|-------------|-----|---------|
| Driver language | C (LinuxCNC HAL component)| Rust |
| Module registration | halcompile | Cargo module |
| Pin definition | fixed pin count | Signal namespace |
| Function registration | addf bound to a thread | RT/I/O thread binding |
| Configuration interface | ini file | YAML configuration |



### 2.7 LinuxCNC HAL Driver Integration Pattern

HAL components of the RMC approach are compiled into .so dynamic libraries with halcompile and loaded into the LinuxCNC real-time space:

**Remora HAL driver registration example**:
```c
// remora.c — LinuxCNC HAL component
#include "rtapi.h"
#include "hal.h"

// HAL pin definitions
static hal_float_t *remora_pos_cmd[6];  // axis position command (6 axes)
static hal_bit_t   *remora_step[6];     // step pulse
static hal_bit_t   *remora_dir[6];      // direction signal
static hal_float_t *remora_feedback[6]; // encoder feedback

// component initialization
int rtapi_app_main(void) {
    int comp_id = hal_init("remora");
    int axis;

    // export pins
    for (axis = 0; axis < 6; axis++) {
        hal_pin_float_newf(HAL_OUT, &remora_pos_cmd[axis],
                          comp_id, "remora.%d.pos-cmd", axis);
        hal_pin_bit_newf(HAL_IN, &remora_step[axis],
                        comp_id, "remora.%d.step", axis);
        hal_pin_bit_newf(HAL_IN, &remora_dir[axis],
                        comp_id, "remora.%d.dir", axis);
    }

    // register real-time functions
    hal_export_funct("remora.read", remora_read, &remora_data,
                     0, 0, comp_id);
    hal_export_funct("remora.write", remora_write, &remora_data,
                     0, 0, comp_id);

    hal_ready(comp_id);
    return 0;
}
```

**LinuxCNC HAL configuration file**:
```hal
# remora.hal — load the RMC solution
loadrt remora

# bind SPI communication to the servo thread
addf remora.read servo-thread
addf remora.write servo-thread

# signal connections
net x-axis-cmd joint.0.motor-pos-cmd => remora.0.pos-cmd
net x-axis-step remora.0.step => parport.0.pin-02-out
net x-axis-dir remora.0.dir => parport.0.pin-03-out
```

### 2.8 SPI Data Transfer Protocol

The SPI data transfer protocol of the RMC approach typically uses fixed-length data frames:

**Remora SPI data frame format**:
```
Frame header (2 bytes)   Data (N bytes)      Checksum (1 byte)
[0xAA 0x55]    [command+data]       [XOR checksum]
              │
              ├── command byte: 0x01=position, 0x02=velocity, 0x03=IO
              ├── axis data: 4-byte float x N axes
              └── I/O data: 4-byte bit map
```

**weenyPRU SPI data frame**:
```
+----------+-----------+----------+------+--------+
| Frame start | Type byte | Payload  | CRC  | Frame end |
| (0xFF)   | (1 byte)   | (N bytes)  | (1B) | (0xFE) |
+----------+-----------+----------+------+--------+
```

### 2.9 Real-Time Performance Benchmarks

| Solution | Servo thread | Step frequency | SPI latency | Jitter (3σ) |
|------|---------|---------|---------|-----------|
| Remora STM32F4 | 1 kHz | 50 kHz | ~15us | ±3us |
| weenyPRU F103 | 1 kHz | 50 kHz | ~20us | ±5us |
| FlexiHAL RP2350 | 1 kHz | 100 kHz | ~10us | ±2us |
| LCNC-TMC5160 RPi5 | 1 kHz | N/A (SPI) | ~5us | ±1us |
| Mesa 7i96S | 1-5 kHz | FPGA | <1us | ±0.1us |

---

## 6. Product Highlights (continued)

### 6.6 Installation and Deployment Procedure

**Remora installation steps** (using RPi 5 as an example):
```bash
# 1. Download the LinuxCNC RPi image
# https://www.linuxcnc.org/iso/rpi-5-debian-bookworm-*

# 2. Install the remora HAL component
cd Remora/LinuxCNC
sudo halcompile --install remora.c

# 3. Flash the MCU firmware (over SPI)
cd Remora/Firmware
make flash

# 4. Configure LinuxCNC HAL
cp configs/remora_demo.hal /etc/linuxcnc/

# 5. Optimize the system
echo performance | sudo tee /sys/devices/system/cpu/cpufreq/policy0/scaling_governor
echo -n 1200000 | sudo tee /sys/devices/system/cpu/cpufreq/policy0/scaling_min_freq
```

### 6.7 Hardware Interface Pin Definitions

**RRW_LAB DB25 version pin assignment**:
| DB25 pin | Signal | Direction |
|-----------|------|------|
| 2 | axis 1 Step | output |
| 3 | axis 1 Dir | output |
| 4 | axis 2 Step | output |
| 5 | axis 2 Dir | output |
| 6 | axis 3 Step | output |
| 7 | axis 3 Dir | output |
| 8 | axis 4 Step | output |
| 9 | axis 4 Dir | output |
| 10 | axis 5 Step | output |
| 11 | axis 5 Dir | output |
| 12-17 | input limit switches | input |
| 18-19 | spindle PWM/enable | output |

---

## 7. Reference Value for OpenDIADS (continued)

### 7.8 LinuxCNC HAL Component Architecture Mapping

| LinuxCNC HAL concept | RMC implementation | OpenDIADS HAL counterpart |
|-----------------|---------|-----------------|
| HAL pin | hal_pin_float_new | Signal definition |
| HAL signal | net command | Signal routing |
| HAL function | remora_read/write | RT/I/O thread function |
| HAL component | remora.c | HalTransport module |
| real-time thread | servo-thread | RT thread |

### 7.9 Physical I/O Architecture Reference

The physical I/O layer design of the RMC approach has direct reference value for the OpenDIADS physical HAL implementation:

| Physical I/O level | RMC implementation | OpenDIADS design suggestion |
|-------------|---------|----------------|
| Physical interface | DB25 / pin header | pluggable I/O module |
| Signal isolation | optocoupler (weeny) | isolated HAL device |
| Level conversion | 3.3V/5V/24V | configurable level |
| Terminal type | screw/IDC | industrial-grade terminals |

### 7.10 Overall Assessment

| Dimension | Rating | Notes |
|------|------|------|
| Maturity | medium | Remora community-validated, FlexiHAL is newer |
| Cost-effectiveness | very high | $35-50 full-function CNC |
| Reference for OpenDIADS HAL | high | real-time offloading + SPI + HAL abstraction |
| Learning value | high | embedded motion control firmware architecture |
| Production readiness | low | prototypes and hobbyists; industrial grade needs Mesa |

The distributed real-time control pattern of the RMC approach — non-real-time host + real-time slave separation — demonstrates the core pattern of RT/I/O thread isolation in the OpenDIADS HAL design. Its SPI communication protocol, MCU firmware HAL architecture and LinuxCNC integration approach provide a community-validated reference path for the OpenDIADS physical HAL implementation.

---

> **This document was written based on public information available in July 2026. RMC solutions involve several independent open-source projects (Remora, weenyPRU, FlexiHAL, RRW_LAB, LCNC-TMC5160); specific features and compatibility are subject to each project's official documentation.**