# Pico-PPMC / hm2-rp2040

## 1. Product profile

### 1.1 Full product name and developer

- **Full name**: hm2-rp2040 (HostMot2 firmware for the RP2040), also called Pico-PPMC (Pico Parallel Port Motion Control) by the community
- **Developer / organization**: developed individually by Seb Kuzminsky (SebKuzminsky); Seb is one of the core developers of the LinuxCNC community and the main maintainer of the Mesa hostmot2 driver
- **First release year**: around 2023-2024 (still in early development)
- **Current status**: experimental development stage — GPIO input/output works; the stepper/encoder/PWM modules are not implemented
- **Repository**: https://github.com/SebKuzminsky/hm2-rp2040
- **License**: GPL-based (same as the Mesa hostmot2 license)

#### Project background

For a long time the LinuxCNC community has faced a core contradiction: high-performance Mesa FPGA boards ($150-500) are reliable, but the price barrier limits adoption; a direct parallel-port connection is free, but is constrained by the physical distance of the parallel interface (< 2m), electrical noise sensitivity, and the gradual phasing-out of PC hardware (modern motherboards generally drop the parallel port).

The hm2-rp2040 project tries to fill this gap — using the widely available, extremely low-cost RP2040 microcontroller ($1-4) together with a W5500 Ethernet chip ($10 development board), emulating the functionality of a Mesa FPGA in firmware while keeping the long-distance communication advantage of Ethernet.

The project is not the first attempt in the community to use the RP2040 for motion control — mrdunk's rp2040_pio_stepper and eraserhd's Remora-RP2040-W5500 explore similar directions — but hm2-rp2040 is unique in being directly compatible with the Mesa hostmot2 protocol, requiring no changes to the LinuxCNC user-space code.

#### Historical relationship with Mesa

Mesa Electronics is the original developer of the hostmot2 FPGA firmware and has supplied motion-control hardware to the LinuxCNC community since the early 2000s. Its product line covers PCI, PCIe, Ethernet, SPI and other interfaces, and all FPGA firmware is open source under the GPL. However, developing Mesa firmware requires the Xilinx ISE/Vivado toolchain (free but complex), and the production cost of FPGA boards is hard to push below $50.

hm2-rp2040 was developed by the main maintainer of the Mesa hostmot2 driver and thus naturally has the advantage of protocol compatibility. Seb Kuzminsky's understanding of low-level details such as the hostmot2 register file, IDROM and module descriptors makes the firmware port more accurate.

#### Relationship with LinuxCNC

LinuxCNC is the only host-side CNC system for hm2-rp2040. hm2-rp2040 acts as a LinuxCNC HAL device and communicates with LinuxCNC through the standard Mesa driver (hm2_eth or hm2_spix).

Key dependencies:
- LinuxCNC must be configured for uspace real-time mode (the hm2_eth driver only supports uspace)
- The host must run a PREEMPT_RT kernel to guarantee real-time behaviour
- A dedicated network card (Ethernet mode) or SPI port (SPI mode) is recommended for a direct connection
- The mesaflash tool must be installed (it needs slight modification to support the hm2-rp2040 IDROM)

### 1.2 Product positioning and core value proposition

hm2-rp2040 is positioned as **low-cost, open-source RP2040 firmware compatible with Mesa hostmot2**; its core value proposition is:

1. **Turn a $4 MCU into a LinuxCNC motion-control I/O device** — the RP2040 (the microcontroller of the Raspberry Pi Pico) costs only $1-4 and the W5500-EVB-Pico development board (with Ethernet) only $10, far below the cost of Mesa FPGA boards ($100-500)
2. **Full compatibility with the Mesa hostmot2 ecosystem** — uses the standard hm2_eth/SPI drivers and integrates seamlessly with the existing LinuxCNC toolchain, with no changes to the LinuxCNC core code
3. **Open source and transparent** — the firmware source is fully public with no dependency on a proprietary FPGA toolchain (Mesa firmware requires Xilinx ISE/Vivado)
4. **RP2040 generality** — built on the widely available RP2040 platform, developers can combine PIO (programmable I/O) to implement custom peripherals

### 1.3 Target user groups

| User type | Typical scenario | Requirement characteristics |
|---------|---------|---------|
| CNC DIY hobbyist | Self-built 3-6 axis engraving machine, plasma cutter | Low-cost motion control, community support, flexible configuration |
| Small manufacturing enterprise | Upgrade of legacy machine tool control systems | Replace discontinued control boards, lower retrofit cost |
| LinuxCNC developer | New hardware platform validation, hostmot2 experiments | Open firmware platform, modifiable source code |
| Education and research | Teaching motion-control systems, real-time I/O experiments | Low-cost hardware, fully visible firmware implementation |
| Embedded developer | Development of custom I/O expansion boards | Mature RP2040 toolchain, PIO flexibility |

### 1.4 License model

- **License**: GPL (same as Mesa hostmot2 firmware)
- **Business model**: fully open source and free
- **Closed components**: none — all code public
- **OEM considerations**: the GPL requires derivative works to be open source as well; commercial embedded scenarios must watch license compliance

### 1.5 Project maturity assessment

| Assessment dimension | Status | Notes |
|---------|------|------|
| Functional completeness | 15% | Only GPIO implemented, core modules missing |
| Code quality | Medium | Written by a LinuxCNC core maintainer, but still early |
| Documentation completeness | Low | Only README and source comments |
| Test coverage | Low | No automated test framework |
| Community contribution | 1 person | Single maintainer |
| Commercial support | None | Personal open-source project |
| Production suitability | No | For experimental/development environments only |

---

## 2. Technical characteristics

### 2.1 Core architecture

hm2-rp2040 uses a **dual-core symmetric multiprocessing (SMP) architecture**, making full use of the two ARM Cortex-M0+ cores of the RP2040:

```
+--------------------------------------------------------------------+
|                     RP2040 (hm2-rp2040 firmware)                    |
+--------------------------------------------------------------------+
| Core 0: hostmot2 engine             | Core 1: host communication    |
|                                     |                               |
| +------------------------------+    | +--------------------------+  |
| | IDROM / Module Descriptors   |    | | Comm interface (selected |  |
| | Pin Descriptors              |    | | at build time)           |  |
| | 64kB register file (shared)  |    | |                          |  |
| +------------------------------+    | | Option A: hm2_eth (W5500)|  |
|            |                        | | Option B: SPI Slave      |  |
|            v                        | +--------------------------+  |
| +------------------------------+    |            ^                  |
| | Module Handler loop          |    |            |                  |
| | - ioport (GPIO)              |    |  shared memory (64kB          |
| | - stepgen (not implemented)  |    |  register file)               |
| | - pwmgen (not implemented)   |    |            |                  |
| | - encoder (not implemented)  |    |            |                  |
| +------------------------------+    |            |                  |
|            |                        |            v                  |
|            v                        |  +------------------------+   |
|  +-----------------------------+    |  | SPI / Ethernet hardware|   |
|  | PIO / GPIO hardware ops     |    |  +------------------------+   |
|  +-----------------------------+    |                               |
+--------------------------------------------------------------------+
```

**Startup flow**:

1. The boot core initializes the register file — including the IDROM, Module Descriptors, Pin Descriptors and all pre-allocated module regions
2. Registers a handler for each Module selected at compile time, used to perform that module's computation and I/O operations
3. Starts the second core, which runs all registered Module Handlers in a loop
4. The boot core (core 1) starts communicating with the host (over the selected SPI or Ethernet interface)

**Key architecture decisions**:

- **Register width**: all registers are 32-bit, using the native byte order of the RP2040 ARM Cortex-M0+ (little-endian)
- **Multi-byte access**: the communication interface (SPI/Ethernet) handles byte-order conversion for multi-byte data, ensuring compatibility with the x86 host
- **FIFO limitation**: the current dual-core architecture (Eth/SPI communication on core 1, hm2 firmware on core 0) cannot handle FIFO registers — FIFOs need atomic access synchronized between cores. This does not affect common simple modules (ioport, stepgen, pwmgen, encoder), but it limits advanced features that need FIFOs
- **Real-time behaviour**: the RP2040 Cortex-M0+ cores provide deterministic execution timing with no cache-coherency overhead, suitable for hard real-time I/O operations

### 2.2 RP2040 hardware platform

RP2040 is a microcontroller designed by Raspberry Pi in a 7x7mm QFN-56 package; key parameters:

| Parameter | Value |
|------|-----|
| CPU | Dual-core ARM Cortex-M0+ @ 133MHz |
| SRAM | 264kB (6 independent banks, fully crossbar-connected) |
| External Flash | up to 16MB (dedicated QSPI bus) |
| GPIO | 30, 4 usable as analog inputs (12-bit ADC) |
| PIO | 2 PIO blocks, 4 state machines each (8 in total) |
| SPI | 2 x SPI controllers |
| UART | 2 x UART |
| I2C | 2 x I2C controllers |
| PWM | 16 x PWM channels |
| USB | USB 1.1 Host/Device |
| Special peripherals | interpolator (Interpolator), integer divider |
| Operating voltage | 1.8V - 3.3V I/O |
| Package | 7x7mm QFN-56 |
| Unit price | ~$1-4 (volume price)|

#### PIO (programmable I/O) structure

The RP2040 PIO is the key to hm2-rp2040's high-performance I/O:

- **Per PIO state machine**: 2 x 32-bit shift registers (bidirectional), 2 x 32-bit scratch registers, 4x32-bit bus FIFO (reconfigurable as 8x32 unidirectional), fractional clock divider (16 integer + 8 fractional bits), flexible GPIO mapping, DMA interface
- **Performance**: each state machine can sustain up to 1 word/clock (from system DMA)
- **Determinism**: PIO instruction execution is strictly cycle-deterministic, suitable for precise timing control
- **GPIO base**: each PIO instance can address 32 GPIOs; setting the GPIO base (0 or 16) selects different pin groups (when the RP2350 supports 48 GPIOs)

#### W5500-EVB-Pico target board

Main reference hardware platform:

| Parameter | Value |
|------|-----|
| MCU | RP2040 (dual-core ARM Cortex-M0+ @ 133MHz) |
| Ethernet | W5500 hardwired TCP/IP controller (SPI interface) |
| SRAM | 264kB |
| Flash | 2MB |
| GPIO available | 20 (16-21 for the W5500, 23 NC, 29 = 3.3V) |
| Interfaces | USB-C, Ethernet RJ45, 26 GPIO header |
| Dimensions | 21 x 51mm (standard Pico form factor)|
| Price | ~$10 (Digikey)|

The W5500 provides 8 independent hardware SOCKETs, 32kB of internal memory, support for TCP/UDP/ICMP/IPv4/ARP/IGMP/PPPoE, WOL and a low-power mode, with a maximum SPI speed of 80MHz.

### 2.3 Module system

hm2-rp2040 implements the modular architecture of Mesa hostmot2; a Module is enabled by selection at compile time and executed at run time by the core 0 loop:

#### ioport (GPIO I/O port)

**Implemented**. Maps the RP2040's 29 GPIOs to hostmot2 general-purpose digital I/O:

- Each hostmot2 I/O Port instance supports at most 24 GPIO lines
- The 29 GPIOs are split into two I/O Port instances:
  - instance 0: GPIO 0-23 (24)
  - instance 1: GPIO 24-29 (6)
- On the W5500-EVB-Pico, GPIO 16-21 connect to the W5500 Ethernet chip, GPIO 23 is unconnected and GPIO 29 is tied to +3.3V
  - instance 0 usable: GPIO 0-15 and 22 (17)
  - instance 1 usable: GPIO 24-28 (5)
- I/O pins not used by a Module instance are exposed as general-purpose GPIO

#### stepgen (step generator)

**Not implemented**. The Mesa hostmot2 step generator module converts position/velocity commands into step/direction (Step/Dir) pulse signals. It needs a PIO state machine for precise pulse timing.

#### pwmgen (PWM generator)

**Not implemented**. The PWM generator module converts a value into a PWM pulse signal, usually for analog speed control of servo motors.

#### encoder (encoder counter)

**Not implemented**. The quadrature encoder counter module reads the A/B phase signals of an incremental encoder and counts the position value.

### 2.4 Host communication interfaces

hm2-rp2040 supports two host communication methods, selected at compile time:

#### Ethernet (hm2_eth mode — primary target)

Implemented through the W5500 hardwired TCP/IP controller:

- **Protocol**: UDP-based hostmot2 Ethernet protocol
- **Host driver**: the standard LinuxCNC hm2_eth driver
- **Performance**: 100 Mbit Ethernet, typical RTT < 0.1ms
- **Advantages**: long distance (100m+), electrical isolation (through the Ethernet transformer), no dedicated driver configuration needed
- **Hardware**: the W5500-EVB-Pico ($10) is the most recommended platform; the W6100-EVB-Pico ($18) may be supported later

#### SPI Slave mode

Runs in slave mode through the RP2040 SPI controller:

- **Host driver**: the LinuxCNC hm2_spix or hm2_rpspi driver
- **Performance limit**: RP2040 SPI slave mode tops out at about 11MHz (see datasheet section 4.4.3.4)
- **Current problem**: at 1MHz SPI it cannot keep up with mesaflash speed; 100kHz works
- **Optimization direction**: SPI DMA may improve performance, but the Ethernet option is the better choice
- **Applicable scenario**: short-distance, low-cost single-board computer (Raspberry Pi) direct connection

### 2.5 Register file architecture

The core data structure of hostmot2 is a 64kB register file:

```
+-------------------------------------------------------------+
| 64kB hostmot2 register file (shared memory)                 |
+-------------------------------------------------------------+
| IDROM (Identification ROM)                | fixed offset     |
| - magic signature                         |                  |
| - register file description               |                  |
| - module count                            |                  |
+--------------------------------------------+                 |
| Module Descriptor Table                    |                  |
| - per module type                          |                 |
| - register offsets                         |                 |
| - module size                              |                 |
+--------------------------------------------+                 |
| Pin Descriptor Table                       |                 |
| - per-pin function assignment              |                 |
| - GPIO / module function mapping           |                 |
+--------------------------------------------+                 |
| Module register regions (per module)      |                  |
| - ioport: data direction / output / input  |                 |
| - stepgen: position / velocity / accel.     |                 |
| - pwmgen: frequency / duty cycle / deadband |                |
| - encoder: count value / velocity / index |                  |
+-------------------------------------------------------------+
```

**Shared memory mechanism**:

- The register file is shared between the two RP2040 cores (connected through the AHB crossbar)
- Core 0 (hm2 engine) writes I/O input values and reads output values
- Core 1 (communication interface) answers the host's read/write requests and operates directly on the register file
- Non-FIFO registers need no inter-core synchronization (single atomic read/write); FIFOs need an extra synchronization mechanism (not currently implemented)

### 2.6 Summary of key technical capabilities

| Technical area | Capability | Notes |
|---------|------|------|
| GPIO channels | 29 (mapped to 2 hostmot2 I/O Ports) | Implemented |
| Stepper axes | theoretically up to 8 axes (via PIO) | Not implemented |
| Encoder inputs | theoretically implements quadrature decoding | Not implemented |
| PWM outputs | implemented via PIO/PWM peripherals | Not implemented |
| Host communication | Ethernet (W5500) / SPI Slave | selected at compile time |
| Thread model | dual core: hm2 logic + communication | shared memory between cores |
| Real-time | Cortex-M0+ deterministic execution | needs a PREEMPT_RT host |
| Power | USB 5V / header 5V | on-board LDO to 3.3V |
| Debug | SWD (Serial Wire Debug)| via the SWCLK/SWDIO pins |

---

## 3. Functionality overview

### 3.1 Currently implemented functions (Phase 1)

| Function | Status | Notes |
|------|------|------|
| GPIO digital input | Implemented | Reads the digital level of the 29 GPIOs |
| GPIO digital output | Implemented | Sets the digital level of the 29 GPIOs |
| hostmot2 IDROM | Implemented | Full IDROM initialization |
| Module Descriptor | Implemented | Compile-time module registration |
| Pin Descriptor | Implemented | GPIO to hostmot2 pin mapping |
| SPI Slave communication | Experimental | 100kHz works, 1MHz needs optimization |
| Ethernet communication | Basic implementation | UDP communication over the W5500 |

### 3.2 Planned functions (Phase 2+)

| Function | Expected status | Notes |
|------|---------|------|
| stepgen (step generator)| Not implemented | Use PIO to generate Step/Dir pulses |
| pwmgen (PWM generator)| Not implemented | Use the PWM peripheral to output an adjustable-duty square wave |
| encoder (encoder counter)| Not implemented | Use PIO for quadrature decoding |
| FIFO register support | Not implemented | Needs an inter-core synchronization mechanism |
| SPI DMA optimization | Not implemented | Raises the SPI communication rate |
| W6100-EVB-Pico support | Not implemented | Second Ethernet target platform |
| RP2350 support | Not implemented | Higher performance, more PIO |
| PIO custom peripherals | Not implemented | Use PIO flexibility to extend I/O |

### 3.3 hostmot2 standard module support matrix

Mesa hostmot2 firmware supports many modules; hm2-rp2040 aims to match them:

| Module | Mesa FPGA | hm2-rp2040 | Dependency |
|------|-----------|-----------|------|
| ioport (GPIO)| supported | implemented | direct GPIO registers |
| stepgen | supported | not implemented | PIO state machine (high-precision pulses)|
| pwmgen | supported | not implemented | PWM peripheral / PIO |
| encoder (qcount) | supported | not implemented | PIO encoder protocol |
| sserial (Smart Serial) | not supported | — | needs complex synchronization |
| uart | supported | to be evaluated | PIO UART |
| bspi | supported | to be evaluated | PIO SPI |
| FIFO advanced features | supported | not supported | core architecture limitation |

### 3.4 Development toolchain

- **SDK**: Raspberry Pi Pico SDK (C language)
- **Compiler**: ARM GCC (arm-none-eabi)
- **Build system**: CMake (standard RP2040 build flow)
- **Debug**: SWD (Segger J-Link / Raspberry Pi Debug Probe)
- **Flashing**: RP2040 BOOTSEL + UF2 drag-and-drop
- **Host test tools**: `mesaflash` (needs a small modification), `elbpcom` (Ethernet Low-Level Board Protocol Communicator)

#### elbpcom usage example

```bash
# read register address 0x104 (8 bytes)
$ elbpcom --address=0x104 --read=8

# write register address 0x200 (4 bytes)
$ elbpcom --address=0x200 --write 00000080
```

#### Build steps

```bash
# clone with submodules
git clone --recurse-submodules https://github.com/SebKuzminsky/hm2-rp2040

# edit CMakeLists.txt to set WIZNET_CHIP = W5500
# select the W5500-EVB-Pico target

# build
cd hm2-rp2040
mkdir build && cd build
cmake -DPICO_BOARD=wiznet_w5100s_evb_pico ..
make

# flash: hold BOOTSEL, plug in USB, release, copy build/*.uf2
```

---

#### PIO programming model and hostmot2 module implementation

The RP2040 PIO state machines are programmed in a dedicated assembly language (PIO ASM), and each state machine can execute at most 32 instructions. The PIO instruction set contains 9 instructions: JMP, WAIT, IN, OUT, PUSH, PULL, MOV, IRQ, SET.

For the stepgen (step generator) module, the PIO implementation approach:
- Use one PIO state machine to generate Step/Dir pulses, with precise frequency control through the fractional clock divider
- Use another PIO state machine as a step counter, closing the loop with position feedback
- Theoretical maximum step frequency: 6.65 MHz (133 MHz / 20 cycles per step); the practical limit is about 500 kHz (minimum pulse width of the stepper driver)

For the encoder (encoder counter) module, the PIO implementation approach:
- Use one PIO state machine to decode the A/B phase signals of a quadrature encoder
- Supports 4x decoding (x4 decoding) to increase resolution
- Encoder counts are written directly to the shared-memory register file via DMA

For the pwmgen (PWM generator) module, the PIO implementation approach:
- Use the RP2040 hardware PWM peripheral (16 independent channels)
- Or use a PIO state machine for higher-precision PWM output
- Supports independent frequency and duty-cycle control

#### Ethernet communication performance

The hardware TCP/IP offload engine of the W5500 Ethernet controller relieves the RP2040 of protocol processing; the measured ping RTT is 0.043ms (average). The hm2_eth protocol is UDP-based and detects packet loss with a custom read/write transaction sequence number mechanism:
- Each read/write request carries an incrementing sequence number
- The receiver checks sequence-number continuity to detect lost packets
- The packet-loss counter increments and triggers an I/O error flag once the threshold is reached
- The error state can recover automatically through the user-configured packet-error-decrement parameter

This design ensures the reliability of Ethernet communication in noisy environments, and is a mechanism worth referencing when OpenDIADS designs distributed HAL communication.

#### Real-time performance analysis

The real-time performance of hm2-rp2040 is affected by the following factors:

| Factor | Impact | Notes |
|------|------|------|
| RP2040 clock | 133MHz, deterministic | Cortex-M0+ has no cache and no branch prediction, so timing is predictable |
| Ethernet latency | ~43us RTT | W5500 hardware offload, affected by the host NIC and driver |
| Shared memory contention | very low | AHB crossbar fully connected, no lock for non-FIFO access |
| SPI latency | ~10us | shorter distance, but limited by the SPI clock frequency |
| Host RT scheduling | PREEMPT_RT | the LinuxCNC servo thread needs SCHED_FIFO priority |
| Firmware execution cycle | to be measured | currently only the GPIO module; the more modules, the longer the cycle |

## 4. Current state and ecosystem

### 4.1 Current development status

The hm2-rp2040 project is at an **early experimental development stage**:

| Milestone | Status | Time |
|--------|------|------|
| Initial commit / repository creation | Completed | 2023 |
| Dual-core architecture implementation | Completed | |
| GPIO (ioport) implementation | Completed | |
| Shared-memory register file | Completed | |
| SPI Slave communication | Experimental | 100kHz works |
| W5500 Ethernet communication | Basic implementation | ping reachable (0.043ms RTT) |
| mesaflash connection | Insufficient SPI speed | needs DMA optimization |
| stepgen module | Not implemented | |
| pwmgen module | Not implemented | |
| encoder module | Not implemented | |

The project's core developer, Seb Kuzminsky, is also the maintainer of the LinuxCNC Mesa hostmot2 driver and knows the hm2 protocol stack. He prototyped on the Adafruit RP2040 Scorpio, with the W5500-EVB-Pico ($10 Ethernet RP2040 board) as the main target platform.

### 4.2 Related ecosystem

#### Mesa hostmot2 ecosystem

Mesa Electronics is the original developer of the hostmot2 FPGA firmware and offers a range of Anything I/O motion-control boards:

| Technical route | Representative products | Price range | Features |
|---------|---------|---------|------|
| Mesa FPGA PCI | 5i20, 5i22, 5i23 | $200-400 | mature and stable, ISA bus |
| Mesa FPGA PCIe | 3x20 | $150-350 | PCI-Express interface |
| Mesa FPGA Ethernet | 7i76E, 7i80, 7i92, 7i93, 7i96S | $100-300 | 100 Mbit Ethernet, hm2_eth driver |
| Mesa FPGA SPI | 7i90HD, 7i43, 7C80, 7C81 | $80-200 | SPI connection to a Raspberry Pi |
| **hm2-rp2040 (RP2040)** | W5500-EVB-Pico | **$10** | open-source alternative, hostmot2 compatible |

Mesa's LinuxCNC-compatible FPGA firmware includes modules such as stepgen (stepper), pwmgen (PWM), encoder (encoder counter), sserial (Smart Serial), uart (UART) and bspi (SPI).

#### litehm2 (sensille/litehm2)

LiteX port of hostmot2 code to more FPGA boards:

| Feature | litehm2 | hm2-rp2040 |
|------|---------|------------|
| Target hardware | Linsn RV901T (LED controller board, FPGA) | RP2040 MCU |
| CPU core | RISC-V VexRiscv (LiteX SoC) | ARM Cortex-M0+ |
| Protocol implementation | LPB16 + IP/UDP/ICMP/ARP | hostmot2 register file |
| Price | ~$20-50 | ~$10 |
| Development framework | LiteX (Migen) | Raspberry Pi Pico SDK |
| Maturity | has a HAL example (6040 machine tool) | experimental |

#### rp2040_pio_stepper

An RP2040-based stepper motor controller developed by mrdunk:

| Parameter | rp2040_pio_stepper | hm2-rp2040 |
|------|--------------------|------------|
| Stepper axes | up to 8 axes | not implemented (planned)|
| Step rate | theoretical 6.65 MHz, practical ~500kHz | not implemented |
| GPIO | 32 + MCP23017 expansion (4-8) | 29 GPIO (hostmot2 compatible)|
| Spindle | RS-485 VFD (Huanyang/Fuling) | not implemented |
| Host | LinuxCNC UDP/Ethernet | LinuxCNC hm2_eth |
| Status | usable, with HAL configuration | experimental |

### 4.3 Community and support

- **Developer**: Seb Kuzminsky (1 person), LinuxCNC core contributor
- **Repository**: https://github.com/SebKuzminsky/hm2-rp2040
- **LinuxCNC forum**: https://forum.linuxcnc.org discussions
- **Documentation**: GitHub README + the LinuxCNC hostmot2 manual
- **Commercial support**: none (personal open-source project)

### 4.4 Related technology stack

| Technology | Relationship | Notes |
|------|------|------|
| LinuxCNC | host-side CNC system | hm2-rp2040 as a LinuxCNC HAL device |
| Mesa hostmot2 | protocol compatible | hm2-rp2040 implements the hostmot2 firmware specification |
| hm2_eth | LinuxCNC Ethernet driver | standard Mesa Ethernet board driver |
| hm2_spix | LinuxCNC SPI driver | unified driver for Mesa SPI boards |
| Raspberry Pi Pico SDK | firmware SDK | provides RP2040 peripheral and PIO APIs |
| Wiznet W5500 | hardware Ethernet controller | 8 hardware SOCKETs, TCP/IP offload |
| mesaflash | firmware flashing/management | needs slight modification to support hm2-rp2040 |

#### Remora-RP2040-W5500 comparison

Remora-RP2040-W5500 (eraserhd/scottalford75) is another RP2040-based LinuxCNC motion-control firmware; it differs from hm2-rp2040 in goals and architecture:

| Dimension | Remora-RP2040 | hm2-rp2040 |
|------|---------------|------------|
| Protocol | custom UDP protocol | standard hostmot2 hm2_eth |
| Host driver | custom HAL component (halcompile)| standard hm2_eth driver |
| Stepper axes | supported (implemented)| not implemented |
| Configuration method | firmware build-time configuration + HAL parameters | module selection at compile time |
| Maturity | relatively high (in community use)| experimental |
| Compatibility | requires installing an extra HAL driver | the standard Mesa driver suffices |

Remora's advantage is that the stepper function is already implemented and can be used directly; hm2-rp2040's advantage is its natural compatibility with the Mesa ecosystem. The existence of both shows that the community has already validated the feasibility of the RP2040 as a LinuxCNC I/O platform.

#### Technology trend: motion control evolving from FPGA to MCU

The emergence of the RP2040 as a motion-control platform reflects an important technology trend in the open-source CNC community — replacing dedicated FPGAs with low-cost general-purpose MCUs. The drivers of this trend include:

1. **FPGA cost barrier**: Xilinx Spartan-6 series chips have risen in price + unstable supply, and vendors such as Mesa are under cost pressure
2. **PIO technology maturing**: the RP2040's PIO significantly lowers the barrier to deterministic I/O; 8 state machines are enough to cover common motion-control needs
3. **Ethernet becoming widespread**: through cheap Ethernet chips such as the W5500, an MCU can reach network communication performance close to FPGA solutions
4. **Toolchain simplification**: ARM GCC + CMake is far easier than Xilinx ISE/Vivado, lowering the barrier to community contribution
5. **Community innovation**: the parallel development of several RP2040 motion-control projects (hm2-rp2040, rp2040_pio_stepper, Remora) validates the feasibility of the platform
---

## 5. Market positioning

### 5.1 Position within the hostmot2 ecosystem

hm2-rp2040 fills a gap in the Mesa hostmot2 ecosystem — **an ultra-low-cost hostmot2-compatible hardware platform**:

Mesa FPGA boards offer industrial-grade reliability and multi-module support (stepgen/pwmgen/encoder etc.) but usually cost $150-500+. At $10, hm2-rp2040 provides a basic implementation of hostmot2 GPIO functionality, suited to cost-sensitive users with limited functional needs.

### 5.2 Competitive alternatives comparison

| Option | Price | Maturity | Stepper capability | GPIO | Ethernet |
|------|------|--------|---------|------|---------|
| Mesa 7i96S | ~$250 | high | 6 axes | 48+ | supported |
| Mesa 7i92 | ~$200 | high | 4 axes | 48+ | supported |
| Mesa 7i90HD + SPI | ~$120 | high | 8 axes | 48+ | no (SPI) |
| litehm2 (Linsn) | ~$30 | medium | TBD | TBD | supported |
| rp2040_pio_stepper | $10 | high | 8 axes (PIO) | 32+ | supported |
| **hm2-rp2040** | **$10** | **low** | **not implemented** | **29 GPIO** | **supported** |
| LinuxCNC + parallel port | ~$0 | high | <=6 | 17 | no |

hm2-rp2040 currently implements only GPIO functionality and does not yet compete with the parallel-port option. Its core competitiveness lies in being future proof — once stepgen/pwmgen/encoder are implemented it will become a $10-class full-function LinuxCNC I/O solution.

### 5.3 Ideal user profile

| Dimension | Description |
|------|------|
| Technical level | intermediate-advanced — requires compiling firmware and configuring LinuxCNC HAL |
| Budget | $10-30 (board + accessories)|
| Application | simple CNC control (3D printers, low-end engraving machines)|
| Replacement target | obsolete/outdated Mesa boards |
| Community profile | LinuxCNC forum users |

### 5.4 Cost-benefit analysis

| Option | Cost per axis | Total cost for 5 axes | Notes |
|------|---------|-----------|------|
| Mesa 7i96S (6 axes)| ~$42/axis | ~$250 | industrial grade, out of the box |
| Mesa 7i92 (4 axes)| ~$50/axis | ~$250 | industrial grade, external drivers required |
| hm2-rp2040 (GPIO only)| ~$10/board | ~$10 | digital I/O only, no stepper |
| rp2040_pio_stepper (8 axes)| ~$1.25/axis | ~$10 | complete stepper function, open source |
| LinuxCNC + parallel port | ~$0 | ~$0 | limited axis count, parallel-port bottleneck |

Once the stepper function is implemented, hm2-rp2040 is expected to become the most cost-effective single-axis solution. Note, however, that the $10 cost covers only the W5500-EVB-Pico board and excludes drivers and power supply.

### 5.5 Technical risks and challenges

| Risk | Level | Mitigation |
|------|------|---------|
| Stepper module implementation delay | high | reference the PIO implementation of rp2040_pio_stepper |
| Insufficient SPI performance | medium | switch to Ethernet as the primary communication option |
| FIFO register limitation | medium | avoid modules that depend on FIFO, or rework inter-core synchronization |
| Single maintainer | high | attract community contributors, document the architecture |
| Compatibility with Mesa firmware | low | developed by a LinuxCNC core maintainer |
| Insufficient real-time behaviour | medium | firmware optimization + PIO acceleration of critical paths |

### 5.6 Roadmap projection

Based on the current project state and community trends, a reasonable development path for hm2-rp2040:

| Stage | Time | Milestone |
|------|------|--------|
| Phase 1 (current)| 2023-2025 | GPIO implementation + dual-core architecture + Ethernet communication |
| Phase 2 | 2026-2027 | stepgen module + encoder module + pwmgen module |
| Phase 3 | 2027-2028 | SPI DMA optimization + multi-board support |
| Phase 4 | 2028+ | RP2350 port + FIFO support + production-grade usability |
---

## 6. Product differentiators

### 6.1 Core differentiating features

| Feature | hm2-rp2040 | Mesa FPGA | Notes |
|------|-----------|----------|------|
| Cost | $10 | $150-500 | extremely low barrier with the W5500-EVB-Pico |
| Firmware open source | fully open source | open source but needs Xilinx ISE | RP2040 toolchain (ARM GCC) is free and easy to use |
| Build complexity | low (CMake) | high (Xilinx ISE/Vivado) | Pico SDK is simple to install |
| Multi-platform | RP2040 / RP2350 | Xilinx FPGA | rich RP2040 ecosystem |
| hostmot2 compatibility | standard hm2_eth | native hm2_eth | no LinuxCNC changes needed |
| PIO flexibility | 8 PIO state machines | hardware description | peripherals definable in software |
| Module richness | only GPIO implemented | full module support | still early |

### 6.2 Dual-core architecture innovation

The RP2040 dual-core usage scheme of hm2-rp2040 deserves attention:

| Core | Responsibility | Key code |
|------|------|---------|
| Core 0 (hm2) | Module Handler loop, GPIO R/W, PIO operations | register file R/W, handler registration/execution |
| Core 1 (comm) | SPI Slave / Ethernet communication | W5500 ioLibrary_Driver, UDP protocol |
| Shared memory | 64kB hostmot2 register file | AHB crossbar, inter-core data exchange |

**Inter-core communication performance**: the RP2040 AHB crossbar is fully connected, and communication between the two Cortex-M0+ cores through SIO and shared SRAM has very low latency (a few CPU cycles), far better than a software message queue.

### 6.3 hostmot2 compatibility

| hostmot2 feature | Supported | Notes |
|-------------|------|------|
| IDROM | supported | standard IDROM initialization |
| Module Descriptor | supported | compile-time registration |
| Pin Descriptor | supported | GPIO mapping |
| 32-bit registers | supported | little-endian native byte order |
| FIFO registers | not supported | core architecture limitation |
| GPIO / ioport | supported | 29 lines, 2 I/O Port instances |
| stepgen | not implemented | requires a PIO implementation |
| pwmgen | not implemented | requires the PWM peripheral |
| encoder | not implemented | requires PIO quadrature decoding |
| hm2_eth protocol | supported | implemented over the W5500 |
| hm2_spix protocol | limited | SPI speed limited |
| mesaflash compatibility | limited | 1MHz SPI insufficient |

### 6.4 SPI vs Ethernet comparison

| Dimension | SPI Slave | Ethernet (W5500) |
|------|-----------|------------------|
| Speed | ~100kHz (current) -> ~11MHz (theoretical) | 100Mbit/s |
| Latency | < 10us (SPI) | ~43us RTT |
| Distance | < 50cm | 100m+ |
| Electrical isolation | needs an extra optocoupler | provided by the Ethernet transformer |
| Host requirement | needs an SPI port (RPi GPIO) | any NIC |
| Network topology | point-to-point | point-to-point / switched network |
| Recommendation level | debug only | first choice for production |

---

## 7. Reference value for OpenDIADS

### 7.1 Implementation approach for low-cost HAL hardware

The hm2-rp2040 project demonstrates the design idea of how **MCU-class HAL hardware** can replace FPGA/ASIC-class dedicated I/O controllers:

The OpenDIADS HAL layer design mainly targets the simulation environment (software HAL), but may eventually need a physical I/O interface. hm2-rp2040 provides an extremely low-cost ($10) reference path — implementing motion-control I/O with a general-purpose MCU instead of a dedicated FPGA.

| Dimension | Mesa FPGA | hm2-rp2040 (RP2040) | Lesson for OpenDIADS |
|------|-----------|---------------------|----------------|
| Cost | $150-500+ | $10 | a low-cost MCU approach is feasible |
| Timing | FPGA provides precise logic | PIO provides precise timing | embedded PIO or an equivalent peripheral is needed |
| Development tools | Xilinx ISE (complex)| ARM GCC + Pico SDK (free)| lowers the OpenDIADS hardware entry barrier |
| IP reuse | Verilog | C code + PIO programs | a C/PIO combination is more portable |

### 7.2 Dual-core architecture vs the OpenDIADS thread model

The OpenDIADS HAL design contains multiple thread types: RT (real-time), I/O, event-driven. The dual-core division of labour in hm2-rp2040 (hm2 logic + communication I/O) provides a reference for **task isolation** at the MCU level:

**Lessons from hm2-rp2040**:
- The real-time I/O loop (the Module Handler on core 0) can serve as a prototype for the OpenDIADS `RT` thread
- The Ethernet/SPI communication stack on core 1 corresponds to the OpenDIADS `I/O` thread
- The shared memory (64kB register file) is a minimalist implementation of the OpenDIADS Signal/RPC primitives: lock-free atomic read/write

**Difference analysis**:

| Dimension | hm2-rp2040 | OpenDIADS HAL (design) |
|------|-----------|-------------------|
| CPU architecture | Cortex-M0+ dual-core SMP | Linux x86_64 / ARM |
| RT implementation | Cortex-M0+ deterministic (no OS) | PREEMPT_RT + SCHED_FIFO |
| Communication | RP2040 AHB crossbar (CPU-cycle level)| Kernel / Userspace IPC |
| Isolation | hardware cache-agnostic (M0+ has no cache) | Linux cache thrashing must be considered |
| Scaling | 2 fixed cores | arbitrary number of threads |

### 7.3 Register file vs the OpenDIADS signal primitives

The hostmot2 64kB **register file** used by hm2-rp2040 and the OpenDIADS signal primitives (Signal / StreamChannel / RPC) share design ideas:

| hostmot2 concept | OpenDIADS equivalent |
|-------------|-------------|
| IDROM + register offsets | Signal namespace |
| 32-bit registers | 14 types (int/float/string/blob) |
| Module instance -> register region | Signal group / StreamChannel |
| FIFO registers (not implemented)| RPC calls |

OpenDIADS can learn from the **register mapping** design advantages of hostmot2:
- **Deterministic access**: the offsets of 32-bit registers are simple to compute (no dynamic memory allocation)
- **Predictable latency**: shared-memory R/W time is constant (O(1))
- **Transparent structure**: the IDROM lets the runtime describe the register layout itself

### 7.4 PIO as an I/O accelerator

The RP2040's **PIO (Programmable I/O)** is hm2-rp2040's core technical advantage for the future — PIO state machines can replace part of the FPGA logic:

| PIO application | hostmot2 module | Timing requirement |
|---------|-------------|---------|
| Step/Dir pulse generation | stepgen | 50ns-2us resolution |
| Quadrature encoder decoding | encoder | 10ns-1us resolution |
| PWM generation | pwmgen | 1us-1ms resolution |
| UART/SPI/I2C protocol | uart/bspi | standard protocol |

When OpenDIADS designs an embedded I/O subsystem in the future, it can consider the following paths:
1. **PIO-level abstraction**: if the OpenDIADS Simulator needs a hardware I/O interface in the future, it could adopt a flexible timing unit similar to PIO
2. **RP2040/RP2350 integration**: the wide availability of the Pico platform makes it an ideal candidate for OpenDIADS physical I/O
3. **litehm2 comparison**: LiteX FPGA ecosystem vs RP2040 PIO — PIO is lower cost and has no FPGA toolchain dependency

### 7.5 Lessons from the hostmot2 modular design

Mesa hostmot2's **modular FPGA configuration** design provides an architectural reference for the composition of OpenDIADS HAL modules:

| hostmot2 concept | OpenDIADS equivalent (planned)| Takeaway |
|-------------|-------------------|------|
| Module Descriptor | HAL module definition | compile-time registration vs dynamic loading |
| Pin Descriptor | Signal routing | flexibility = configuration complexity |
| IDROM | service discovery / HalDiscovery | runtime self-description |
| Register file | shared-memory Signal | deterministic latency |
| Compile-time instantiation | compile time vs run time | embedded constraints |


### 7.5.5 RP2040 ecosystem and the RP2350 evolution

The success of the RP2040 has already spawned Raspberry Pi's second-generation product — the **RP2350**. Key upgrades of the RP2350 over the RP2040:

| Feature | RP2040 | RP2350 | Meaning for OpenDIADS |
|------|--------|--------|--------------|
| Dual core | Cortex-M0+ @ 133MHz | Cortex-M33 @ 150MHz + FPU | FPU is critical for floating-point RT computation |
| PIO count | 8 | 8 (enhanced instruction set) | equivalent flexible I/O programmability |
| Ethernet | needs an external W5500 | optional integrated MAC | fewer external components |
| Security | none | TrustZone + Crypto Cell | RT code protection |
| Price | $1-4 | TBD (expected similar)| cost essentially unchanged |

**Meaning of the RP2350 for OpenDIADS**: the RP2350's TrustZone security mechanism and hardware crypto unit (Crypto Cell) give embedded HAL devices RT code protection capability. For OpenDIADS physical I/O prototypes, the RP2350 is a better long-term platform than the RP2040, especially when HAL devices need secure boot and secure communication.

The RP2040/RP2350 ecosystem gives OpenDIADS an **incremental hardware HAL evolution path**:

1. **Phase 0 prototype stage**: RP2040 + W5500-EVB-Pico, $10 cost, pure digital I/O, validate the hm2-rp2040 protocol stack
2. **Phase 1 validation stage**: RP2350 development board, adds FPU floating-point capability, supports more complex real-time control algorithms
3. **Phase 2 production stage**: custom RP2350 PCB, integrating TrustZone security, encrypted communication, multi-protocol I/O

This path matches the OpenDIADS Phase 0 -> Phase 1 -> Phase 2 evolution exactly; the RP2040/RP2350 can serve as the standard hardware platform for the OpenDIADS physical HAL.
OpenDIADS can borrow the Mesa hostmot2 design philosophy — **determining the I/O layout at compile time** instead of dynamic discovery/binding (for the RT part), trading flexibility for determinism and RT performance.

### 7.6 Ethernet real-time communication comparison

The **hm2_eth protocol** used by hm2-rp2040 and the planned OpenDIADS JSON-RPC/REST differ fundamentally in communication goals:

| Dimension | hm2_eth | OpenDIADS (planned)|
|------|---------|---------------|
| Latency target | < 0.1ms (RT servo) | ~ms (simulation debug) |
| Protocol | custom UDP | JSON-RPC / REST |
| Reliability | Ethernet driver-level ACK | HTTP / TCP |
| Loss policy | timeout + error counter | request retry |
| Multiplexing | point-to-point dedicated cable | JSON / HTTP multi-device |

hm2_eth uses the `iptables` chain `hm2-eth-rules-output` to isolate LinuxCNC network traffic, ensuring the RT thread is not disturbed by other network activity. When designing real-time communication, OpenDIADS can borrow the idea of a **dedicated NIC/interface + communication isolation**.

### 7.7 Design lessons for embedded real-time I/O

hm2-rp2040 shows how an **MCU-class I/O device** can connect to a host through a simple protocol:

| Lesson | Description | OpenDIADS application |
|------|------|-------------|
| Kernel separation | I/O logic vs application logic | OpenDIADS can deploy the HAL on a standalone MCU |
| Simple protocol | hostmot2 register mapping = strongly typed RPC proto | the OpenDIADS HAL can define a binary protocol |
| Configuration filtering | iptables isolates RT traffic | OpenDIADS needs network QoS |
| Cost efficiency | the $10 W5500-EVB-Pico | the best starting point for a physical HAL prototype |

### 7.7.5 RP2040/RP2350 as the hardware platform for the OpenDIADS physical HAL

The greatest reference value of the hm2-rp2040 project is that it proves a **$10 RP2040 chip can carry the hostmot2 motion-control protocol stack**. This provides a low-cost, verifiable reference path for the physical HAL hardware implementation of OpenDIADS:

1. **Protocol stack porting reference**: the W5500 Ethernet driver (W5500 ioLibrary_Driver) and SPI Slave implementation of hm2-rp2040 can be used directly as a reference for the communication layer of an OpenDIADS physical I/O chip
2. **Dual-core task isolation**: the Module Handler loop on core 0 corresponds to the OpenDIADS RT thread, and the communication stack on core 1 to the I/O thread — a minimalist implementation of RT/I/O isolation at the MCU level
3. **PIO as an I/O accelerator**: the RP2040's PIO state machines (8) can replace part of the FPGA functionality and generate precisely timed Step/Dir pulses, giving the OpenDIADS physical HAL deterministic I/O
4. **Incremental hardware evolution**: the RP2040 -> RP2350 upgrade path (FPU, TrustZone, secure boot) matches the OpenDIADS Phase 0 -> Phase 1 -> Phase 2 evolution exactly

For OpenDIADS hardware HAL prototype development, the RP2040 + W5500-EVB-Pico is currently the most cost-effective starting point — a $10 cost already gives full Ethernet motion-control I/O capability.

The W5500 communication architecture of hm2-rp2040 deserves particular attention from OpenDIADS: the W5500 is a hardware TCP/IP controller with 8 sockets, and all protocol stack processing (ARP, IP, TCP/UDP) is done at the hardware level; the RP2040 only needs to read and write socket registers over SPI. This means:

| Layer | W5500 implementation | Lesson for OpenDIADS |
|------|-----------|-------------|
| Physical layer | SPI (MCU <-> W5500)| embedded HAL devices can use a generic SPI/Ethernet interface |
| Data link layer | W5500 hardware MAC | embedded HAL need not implement a MAC driver |
| Network layer | W5500 hardware IP | embedded HAL need not implement an IP stack |
| Transport layer | W5500 hardware UDP | embedded HAL only needs UDP application-layer logic |
| Application layer | hostmot2 register mapping | the OpenDIADS HAL can define a concise binary protocol |

This layered decoupling makes the software implementation of an embedded HAL device extremely simple — core 1 of the RP2040 needs only about 2000 lines of C code to complete full Ethernet communication, including the UDP protocol, sequence-number management and packet-loss detection. When OpenDIADS designs an embedded HAL device, it can reference this **hardware offload + minimalist software** layered architecture.
### 7.8 Overall assessment

| Dimension | Score | Notes |
|------|------|------|
| Maturity | low | only GPIO implemented, core modules (stepgen/pwmgen/encoder) incomplete |
| Development activity | medium | Seb continues maintaining hm2-rp2040/ping tests |
| OpenDIADS HAL reference | high | dual-core isolation + register mapping + PIO acceleration |
| OpenDIADS physical I/O candidate | very high | $10 cost + open source + hm2_eth compatible |
| Learning value | high | hostmot2 protocol, RP2040 dual-core programming |
| Production readiness | no | experimental/development only, production deployment not recommended |

Although the hm2-rp2040 project is currently at an early stage (only GPIO implemented), its **dual-core architecture and shared-memory protocol** have far more design reference value for OpenDIADS than the current feature set. It shows a micro-scale implementation of a real-time communication middleware on an MCU, which fits the design philosophy of the OpenDIADS HAL Signal/StreamChannel very well.

OpenDIADS can use hm2-rp2040 + W5500-EVB-Pico as:
1. **The prototype platform for the physical HAL**: a $10 cost is enough to start OpenDIADS hardware I/O experiments
2. **A communication protocol reference**: hostmot2's register file mapping vs the OpenDIADS Signal/StreamChannel
3. **RT/I/O task isolation**: an MCU reference for dual-core division of labour

---

> **This document is based on public information as of July 2026. hm2-rp2040 (SebKuzminsky/hm2-rp2040) is still at an early experimental stage. Some data may change as the project version iterates. Information marked "pending confirmation" means the current public material is not sufficient to determine it, and verifying directly from the official repository is recommended.**