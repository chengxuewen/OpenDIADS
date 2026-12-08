# Machinekit

**📜 Historical Reference** — Low activity after the community split. The last meaningful version is around 2017. This analysis is kept as a real-time control architecture reference.
## 1. Product Profile

### 1.1 Full Product Name and Developer

- **Full product name**: Machinekit (later split into Machinekit-HAL + Machinekit-CNC)
- **Developer/organization**: Open-source community, initiated by Michael Haberler, Charles Steinkuehler, John Morris and others, maintained by the Machinekit community (https://www.machinekit.io)
- **First release year**: 2014 (forked from LinuxCNC)
- **Current versions**:
  - Machinekit-HAL (active repository): last commit 2024-09, no official release number
  - Machinekit (original repository): archived (Archived), no longer developed
  - Machinekit-CNC (CNC feature split repository): last commit 2020-03, inactive
- **Repository addresses**:
  - Machinekit-HAL: https://github.com/machinekit/machinekit-hal
  - Machinekit (archived): https://github.com/machinekit/machinekit
  - Machinekit-CNC: https://github.com/machinekit/machinekit-cnc
- **Project website**: https://www.machinekit.io
- **Developer count**: 155 contributors (cumulative for the original Machinekit repository), 100 (Machinekit-HAL repository)

### 1.2 Product Positioning and Core Value Proposition

Machinekit is positioned as a **cross-platform real-time machine control framework**, with core value propositions:

1. **Hardware independence** — unified operation from x86 PC to ARM embedded single-board computers (BeagleBone, Raspberry Pi)
2. **Real-time environment diversity** — support for the three major real-time Linux kernel approaches RT-PREEMPT, Xenomai, RTAI
3. **HAL abstraction layer** — component-based hardware abstraction architecture, 200+ ready-made modules, rapid assembly of machine control systems
4. **Open ecosystem** — 30-year evolution from NIST EMC public-domain code to a modern machine control framework

### 1.3 Target User Groups

| User type | Typical scenario | Requirement characteristics |
|---------|---------|---------|
| CNC machine tool integrator | Milling/lathe/laser cutter/plasma control | Needs integrated motion control + PLC + hardware drive solution |
| Robot engineer | Robotic arm control, multi-axis coordination | Standardized hardware interface, real-time joint control |
| Embedded developer | BeagleBone/RPi platform machine control | PRU step generation, low-latency I/O |
| Industrial automation integrator | Special machine automation | Modular HAL components, customizable threads |
| Education/research institution | Motion control teaching, real-time system experiments | Open source transparency, complete HAL documentation |
| 3D printer maker | DIY CNC/3D printing control system | Low-cost embedded solution, community support |

### 1.4 License Model

- **License**: GNU General Public License v2.0 (GPL-2.0), originating from LinuxCNC
- **Business model**: fully open source, maintained by community volunteers
- **Closed components**: none — fully open source
- **OEM consideration**: GPL-2.0 requires derivative works to be open source as well; commercial embedded scenarios need to watch license compliance

---

## 2. Technical Characteristics

### 2.1 Core Architecture

Machinekit adopts a **Three-Tier Architecture**, derived from the NIST EMC design:

```
+-----------------------------------------------------------+
|                Machinekit System Architecture              |
+-----------------------------------------------------------+
|                                                           |
|  Layer 1: User Interface Layer                             |
|  +-----------------------------------------------------+  |
|  | AXIS GUI | Touchy | QtQuickVcp | Machinetalk | CLI   |  |
|  +-----------------------------------------------------+  |
|                        |                                  |
|  Layer 2: Control Layer - NML Communication               |
|  +-----------------------------------------------------+  |
|  | Task Planner             | I/O Controller (IO Control)| |
|  | G-code Interpreter       | PLC (ClassicLadder)        | |
|  | Motion Controller                                     | |
|  +-----------------------------------------------------+  |
|                        |                                  |
|  Layer 3: HAL Layer (Hardware Abstraction Layer)          |
|  +-----------------------------------------------------+  |
|  | HAL Component Library (200+ Components)               | |
|  | Step generator | PID controller | Encoder | Parallel port | GPIO | PRU | |
|  | Signal connection | Thread scheduling | Real-time functions | |
|  +-----------------------------------------------------+  |
|                        |                                  |
|  RTOS Abstraction Layer (RTAPI - Real-Time API)            |
|  +-----------------------------------------------------+  |
|  | RT-PREEMPT | Xenomai | RTAI | POSIX (simulation mode) | |
|  +-----------------------------------------------------+  |
|                        |                                  |
|  Hardware Layer (ARM/x86/PRU/FPGA)                         |
|  +-----------------------------------------------------+  |
|  | BeagleBone | Raspberry Pi | x86 PC | FPGA expansion board | |
|  +-----------------------------------------------------+  |
+-----------------------------------------------------------+
```

#### Architecture Layer Details

Machinekit's design inherits from LinuxCNC's EMC2 architecture, divided into three logical layers:

| Layer | Component | Function |
|------|------|------|
| **User interface layer** | AXIS (Tk GUI), Touchy (touch screen), QtQuickVcp (Qt5 QML), Machinetalk (WebSocket/JSON) | Human-machine interaction, G-code dispatch, status monitoring |
| **Control layer** | Task (task planner), Motion (motion controller), IO (I/O controller), Interpreter (G-code interpreter) | G-code parsing, trajectory planning, PLC logic, I/O management |
| **HAL layer** | 200+ HAL components (drive/logic/control/signal processing) | Hardware abstraction, real-time functions, signal connection, thread scheduling |

#### Key Differences from LinuxCNC

Machinekit and LinuxCNC share a common ancestor but went in different directions:

| Dimension | LinuxCNC | Machinekit |
|------|---------|------------|
| Target platform | Mainly x86 PC | ARM embedded (BeagleBone/RPi) + x86 |
| Real-time approach | Mainly RTAI | RT-PREEMPT + Xenomai + RTAI multi-choice |
| Configuration system | Traditional .ini + .hal files | Traditional + new instantiable components |
| CNC features | Core component | Split into the machinekit-cn repository |
| User interface | AXIS (Tk) / Touchy | New QtQuickVcp (Qt5 QML) / Machinetalk |
| PRU support | Limited | Built-in hal_pru_generic driver |
| Community activity | Active (LinuxCNC 2.9/2.10) | Low (last commit 2024) |

### 2.2 HAL (Hardware Abstraction Layer) Details

HAL is Machinekit's **core innovation** and the direct design source referenced by OpenDIADS.

#### HAL Basic Concepts

```
+---------------------------------------------------+
|                    HAL System                      |
|                                                     |
|  Component              Component                   |
|  +----------------+     +----------------+          |
|  |  PIN: in       |     |  PIN: out      |          |
|  |  PIN: out      |-----|  PIN: in       |          |
|  |  PARAM: scale  |signal|  PARAM: max    |          |
|  |  FUNC: update  |     |  FUNC: process |          |
|  +----------------+     +----------------+          |
|                                                     |
|  Thread: servo-thread (1kHz)                         |
|  Thread: base-thread (10kHz)                         |
+---------------------------------------------------+
```

HAL's core abstract concepts:

| Concept | Electronic analogy | Description |
|------|---------|------|
| **Component** | Integrated circuit | Software module with input/output and behavior definitions |
| **Pin** | IC pin | Component input/output data port |
| **Signal** | Wire | Data channel connecting component pins |
| **Parameter** | Variable resistor | Behavior adjustment parameter of a component |
| **Function** | Sub-circuit function | Real-time code block within a component called by a thread |
| **Thread** | Clock signal | Real-time thread that schedules functions at a fixed period |

#### HAL Data Types

HAL component pins support the following data types:

| Type | Description | Example |
|------|------|------|
| `bit` | Boolean value (true/false) | Limit switch state |
| `float` | Double-precision floating point (double) | Position command, PID output |
| `s32` | 32-bit signed integer | Encoder count |
| `u32` | 32-bit unsigned integer | Step pulse count |

#### HAL Real-Time Threads

Machinekit's real-time execution is based on two default threads:

| Thread | Period | Priority | Purpose |
|------|------|--------|------|
| **servo-thread** | 1ms (1kHz) typical | High | Motion control, PID closed loop, trajectory interpolation |
| **base-thread** | 100μs (10kHz) typical | Highest | Step pulse generation, high-speed I/O, PWM |

Threads add functions via the `addf` command, executed in the order added.

### 2.3 RTAPI (Real-Time API) Abstraction Layer

RTAPI is one of Machinekit's key innovations — it provides a **RTOS-independent real-time programming interface**, so that HAL components can run on different real-time kernels without modification:

```
+------------------------------------------------------+
|                RTAPI Abstraction Layer                 |
|                                                       |
|  Unified API: rtapi_init()  rtapi_task_new()          |
|               rtapi_prio_highest()  rtapi_delay()     |
|               hal_export_funct()  hal_create_thread() |
+------------------------------------------------------+
          |           |            |          |
          v           v            v          v
+---------+   +-------+   +--------+   +------+
|POSIX    |   |RT-    |   |Xenomai |   |RTAI  |
|(sim)    |   |PREEMPT|   |user sp.|   |kernel|
+---------+   +-------+   +--------+   +------+
```

#### RTAPI Core Functions

| Function | Purpose |
|------|------|
| `rtapi_init(char *name)` | Initialize the RTAPI module, return module ID |
| `rtapi_exit(int comp_id)` | Exit and release RTAPI resources |
| `rtapi_prio_highest()` | Get the highest real-time priority |
| `rtapi_task_new()` | Create a new real-time task |
| `rtapi_snprintf()` | Real-time safe formatted output |
| `rtapi_print()` | Real-time safe print function |
| `hal_init(char *name)` | Initialize a HAL component (calls rtapi_init) |
| `hal_create_thread()` | Create a real-time thread |
| `hal_add_funct_to_thread()` | Add a function to a thread |
| `hal_export_funct()` | Export a HAL function for thread scheduling |

#### Unified Build System

Machinekit's Unified Build supports generating binaries for multiple RTOS flavors in **one build**:

| RT flavor | Type | Description |
|-----------------|------|------|
| **posix** | User space | No real-time kernel requirement, used for development and simulation |
| **rt-preempt** | User space | Soft real-time based on the RT-PREEMPT kernel patch |
| **xenomai** | User space | Hard real-time based on the Xenomai dual-kernel |
| **xenomai-kernel** | Kernel module | Xenomai kernel thread (deprecated) |
| **rtai** | Kernel module | RTAI real-time kernel (mainly x86) |

Build configuration examples:
```bash
# Build Xenomai + POSIX flavor for BeagleBone
./configure --with-platform=beaglebone --with-xenomai --with-posix

# Build all flavors for x86 PC
./configure --with-rt-preempt --with-xenomai --with-posix
```

### 2.4 Supported Hardware Platforms

| Platform | CPU architecture | Recommended real-time approach | Step generation method |
|------|---------|------------|------------|
| x86 PC | x86_64 | RT-PREEMPT / RTAI | Parallel port / FPGA expansion card |
| BeagleBone Black | ARM Cortex-A8 (AM335x) | Xenomai | PRU (programmable real-time unit) |
| BeagleBone White | ARM Cortex-A8 (AM335x) | Xenomai | PRU + BeBoPr expansion board |
| Raspberry Pi 2/3/4 | ARM Cortex-A53/A72 | RT-PREEMPT | GPIO bit-banging |
| Odroid U3/XU4 | ARM Cortex-A7/A15 | RT-PREEMPT | GPIO |
| PocketBeagle | ARM Cortex-A8 (AM335x) | Xenomai | PRU |

### 2.5 PRU Step Generation Technology

Machinekit's **hal_pru_generic** driver is the key innovation of the BeagleBone platform:

```
+------------------------------------------------------+
|     BeagleBone AM335x + Machinekit PRU Architecture    |
|                                                       |
|  Host (ARM Cortex-A8, Linux + Xenomai)                 |
|  +--------------------------------------------------+ |
|  | Machinekit HAL (servo-thread @ 1kHz)              | |
|  | Position calc -> step timing -> send to PRU shared memory | |
|  +-----------------------+--------------------------+ |
|                          |                            |
|  PRU-0 (Programmable Realtime Unit @ 200MHz)           |
|  +-----------------------+--------------------------+ |
|  | PRU firmware (task chain)                          | |
|  | Step pulse generation | PWM generation | Encoder count | |
|  | Timing accuracy: ~5ns (PRU single-cycle instruction) | |
|  +--------------------------------------------------+ |
|                          |                            |
|  BeBoPr expansion board (GPIO level conversion)        |
|  +--------------------------------------------------+ |
|  | Step drive interface | Limit switch | Probe | Analog input | |
|  +--------------------------------------------------+ |
+------------------------------------------------------+
```

PRU key characteristics:

| Characteristic | Value |
|------|-----|
| PRU frequency | 200MHz (AM335x) |
| Instruction cycle | 5ns |
| Step frequency upper limit | ~4MHz (simple configuration) |
| Shared memory | 12KB (PRU0 + PRU1) |
| Task chain mechanism | Dynamically linked PRU code fragments |
| Minimum period | Depends on task chain length |

The PRU driver uses a **tasklet task chain** architecture — dynamically linking PRU code fragments for functions such as step, PWM, and encoder into an execution chain, configured on demand at runtime.

### 2.6 Motion Controller

The Motion controller is the core of the control layer, responsible for trajectory interpolation and servo control:

```
G-code command
    |
    v
NML message queue (Neutral Message Language)
    |
    v
Motion controller
+----------------------------------------------+
| TP (Trajectory Planner)                       |
| - Linear interpolation (G01)                 |
| - Circular interpolation (G02/G03)           |
| - Acceleration/deceleration control          |
| - Look-ahead queue                           |
+----------------------------------------------+
    |
    v
+----------------------------------------------+
| Kinematics                                    |
| - Three-axis mill (trivkins)                 |
| - Five-axis kinematics                        |
| - Parallel kinematics (Delta/SCARA)           |
| - Custom kinematics module                    |
+----------------------------------------------+
    |
    v
+----------------------------------------------+
| Servo Loop @ 1kHz                             |
| - PID position loop                           |
| - Feed-forward control                        |
| - Encoder feedback                            |
+----------------------------------------------+
    |
    v
HAL pins: axis.N.motor-pos-cmd etc.
```

### 2.7 Component Generator

Machinekit provides two tools to simplify HAL component development:

#### comp (traditional component generator)

comp is the legacy component generator from LinuxCNC, generating C code from .comp description files:

```c
// Example: ddt.comp - differentiator component
component ddt "Compute the derivative of a signal";
pin in float in "The signal to differentiate";
pin out float out "Its derivative";
function _;
;;
double previous;
void _(_inst inst) {
    out = in - previous;  // compute the derivative
    previous = in;        // save the current value
}
```

#### instcomp (instantiable component generator)

instcomp is Machinekit's new component generator, supporting dynamic instance creation at runtime:

```c
// Example: use instcomp to create an instantiable low-pass filter
component lowpass "First order low-pass filter";
pin in float in "Input signal";
pin out float out "Filtered output";
param rw float cutoff "Cutoff frequency in Hz";
function _;
;;
double state;
void _(_inst inst) {
    double dt = 1.0 / fperiod;  // compute the timestep from the period
    double tau = 1.0 / (2 * M_PI * cutoff);
    double alpha = dt / (tau + dt);
    state = state + alpha * (in - state);
    out = state;
}
```

| Characteristic | comp | instcomp |
|------|------|---------|
| Instance creation time | Created once at load time | Created on demand at runtime |
| Flexibility | Must know the maximum instance count in advance | Any number, any time |
| Memory efficiency | Static allocation | Dynamic allocation |
| Code complexity | Lower | Slightly higher |
| Components converted | Traditional components | 80+ components migrated |
| Applicable scenarios | Simple drivers, fixed configuration | Multiple instances, dynamic scenarios |

### 2.8 Three Key Driver Components

#### stepgen (step generator)

Converts position commands into step pulse sequences:

```
axis.N.motor-pos-cmd (float)
    |
    v
stepgen.N
+--------------------------------------------------+
| Position loop                                     |
| - Position error calculation                      |
| - Velocity feed-forward                           |
| Step generation                                   |
| - Acceleration/deceleration control               |
| - Step direction output (step/dir)                |
+--------------------------------------------------+
    |
    v
HAL pins: stepgen.N.step (bit), stepgen.N.dir (bit)
```

Key parameters:

| Parameter | Type | Typical value | Description |
|------|------|--------|------|
| `position-scale` | float | 1000.0 | Steps per millimeter |
| `max-velocity` | float | 500.0 | Maximum velocity (mm/s) |
| `max-acceleration` | float | 1000.0 | Maximum acceleration (mm/s²) |
| `step-type` | s32 | 0-3 | Step pulse type |

#### PID (PID controller)

General-purpose PID closed-loop controller:

```
cmd (float) -----> + ----> PID ----> output
                    ^          |
                    |          v
feedback (float) ---+      enable (bit)
```

| Parameter | Description |
|------|------|
| `Pgain` | Proportional gain |
| `Igain` | Integral gain |
| `Dgain` | Derivative gain |
| `bias` | Output bias |
| `FF0` / `FF1` / `FF2` | Feed-forward coefficients |
| `maxoutput` | Maximum output limit |
| `maxerror` | Maximum error limit |
| `deadband` | Deadband range |

#### encoder (encoder counting)

```c
// Encoder HAL pins
pin in bit encoder.N.phase-A;    // A-phase signal
pin in bit encoder.N.phase-B;    // B-phase signal
pin in bit encoder.N.index;      // Z-phase index
pin out s32 encoder.N.count;     // Encoder count
pin out float encoder.N.velocity; // Velocity estimate
param rw float encoder.N.scale;  // Scale factor
```

### 2.9 Hardware Driver HAL Components

Machinekit supports a rich set of hardware driver components:

| Driver component | Description | Platform |
|---------|------|------|
| `hal_parport` | Parallel port GPIO driver | x86 PC |
| `hal_pru_generic` | PRU step/PWM driver | BeagleBone |
| `hm2_eth` | HostMot2 FPGA Ethernet driver | Mesa card |
| `hm2_pci` | HostMot2 FPGA PCI driver | Mesa card |
| `hal_bb_gpio` | BeagleBone GPIO driver | BeagleBone |
| `serport` | Serial port Modbus driver | Universal |
| `pluto_servo` | Pluto-P FPGA step driver | x86 |
| `hal_stg` | Servo terminal block driver | x86 |

### 2.10 Logic and Control Components

| Component | Description | Type |
|------|------|------|
| `and2` / `or2` / `not` | Standard logic gates | bit logic |
| `mux2` / `mux4` / `mux8` | Multiplexers | bit/float selection |
| `integ` | Integrator | float math |
| `ddt` | Differentiator | float math |
| `limit1` / `limit2` / `limit3` | Limiters | float limiting |
| `wcomp` | Window comparator | float→bit |
| `sum2` / `sum4` | Weighted sum | float arithmetic |
| `scale` | Scale offset | float linear transform |
| `deadzone` | Deadband processing | float deadband |
| `biquad` | Biquad filter | float IIR filter |
| `classicladder` | PLC ladder diagram | IEC 61131-3 LD |
| `logic` | Multi-input logic gates | bit logic (configurable) |

### 2.11 Machinetalk Communication Protocol

Machinekit introduces **Machinetalk** — a remote communication protocol based on WebSocket and Protocol Buffers:

| Characteristic | Technical detail |
|------|---------|
| Transport layer | WebSocket (ws://) |
| Serialization | Protocol Buffers (protobuf) |
| Message pattern | Publish/subscribe (Pub/Sub) |
| Data channel | Machinetalk channel (Value/Command) |
| UI support | QtQuickVcp (QML) front end |
| Remote access | Mobile/tablet control supported |

Machinetalk allows a user interface (such as QtQuickVcp) to communicate with the Machinekit real-time kernel over the network, realizing a **distributed architecture**:

```
+-----------+        +-----------+        +-----------+
| QtQuickVcp|        | Phone/Tablet |     | Web UI     |
| (QML UI)  |        | (HTML5)   |        | (JavaScript)|
+-----+-----+        +-----+-----+        +-----+------+
      |                      |                    |
      +----------------------+--------------------+
                            |
                    WebSocket / JSON
                            |
                    +-------v-------+
                    |  Machinetalk  |
                    |  server       |
                    +-------+-------+
                            |
                    HAL data channel
                            |
                    +-------v-------+
                    |  Machinekit   |
                    |  HAL core     |
                    +---------------+
```

### 2.12 QtQuickVcp User Interface

Machinekit's modern UI framework, based on Qt5 QML:

| Characteristic | Description |
|------|------|
| Framework | Qt5 Quick (QML) + C++ |
| Communication | Machinetalk (WebSocket) |
| Remote | Mobile/tablet/desktop supported |
| Components | Virtual joystick, DRO, status machine |
| Extension | QML plugin-style UI design |

---

## 3. Function Overview

### 3.1 Main Function Modules

#### HAL Core Modules

| Module | Path | Responsibility |
|------|------|------|
| HAL library | `src/hal/lib/hal.c` | HAL core library: signal, pin, parameter management |
| HAL commands | `src/hal/utils/halcmd/` | halcmd CLI tool |
| RTAPI | `src/rtapi/` | Real-time API abstraction layer |
| Component generator | `src/hal/components/comp` | .comp file to C code generator |
| Thread management | `src/hal/lib/hal_thread.c` | Real-time thread creation and management |
| Shared memory | `src/hal/lib/hal_memory.c` | HAL shared memory management |

#### Motion Control Modules

| Module | Path | Responsibility |
|------|------|------|
| Trajectory planning | `src/emc/motion/tp.c` | Trajectory planning and interpolation |
| Kinematics | `src/emc/kinematics/` | Machine tool kinematics transform |
| Servo loop | `src/emc/motion/` | PID servo control |
| Step generation | `src/hal/components/stepgen.c` | Step pulse generation |

#### User Interface

| UI | Description | Technology |
|----|------|------|
| AXIS | Traditional 3D CNC GUI | Tcl/Tk |
| Touchy | Touch screen GUI | Tcl/Tk |
| QtQuickVcp | Modern QML GUI | Qt5 QML |
| halshow | HAL real-time diagnostics | Tcl/Tk |
| halscope | HAL signal oscilloscope | Tcl/Tk |
| halmeter | HAL signal meter | GTK/Tcl |

### 3.2 HAL Configuration Flow

```
# A typical CNC machine tool HAL configuration

# 1. Load real-time components
loadrt stepgen step_type=0,0
loadrt pid num_chan=2
loadrt hal_parport

# 2. Add functions to threads
addf stepgen.0.update-reset base-thread
addf stepgen.0.make-pulses base-thread
addf stepgen.1.update-reset base-thread
addf stepgen.1.make-pulses base-thread
addf pid.0.do-pid servo-thread
addf pid.1.do-pid servo-thread

# 3. Create signals
net X-pos-cmd <= axis.0.motor-pos-cmd => stepgen.0.position-cmd
net X-pos-fb <= encoder.0.position => axis.0.motor-pos-fb
net X-enable <= iocontrol.0.enable => stepgen.0.enable

# 4. Connect hardware
net X-step <= stepgen.0.step => parport.0.pin-02
net X-dir  <= stepgen.0.dir  => parport.0.pin-03
net X-en   <= stepgen.0.enable => parport.0.pin-04
```

### 3.3 halcmd Command Reference

| Command | Function | Example |
|------|------|------|
| `loadrt` | Load a real-time component | `loadrt stepgen step_type=0,0` |
| `loadusr` | Load a user-space component | `loadusr halscope` |
| `newinst` | Create a component instance | `newinst lowpass lp.0` |
| `addf` | Add a function to a thread | `addf stepgen.0.update-reset base-thread` |
| `net` | Create a signal connection | `net X-pos <= axis.0.motor-pos-cmd` |
| `setp` | Set a parameter value | `setp stepgen.0.max-velocity 500` |
| `getp` | Read a parameter value | `getp stepgen.0.position-scale` |
| `show pin` | Show all pins | `show pin` |
| `show sig` | Show all signals | `show sig "X-*"` |
| `show thread` | Show all threads | `show thread` |
| `unloadrt` | Unload a real-time component | `unloadrt hal_parport` |
| `start` | Start real-time threads | `start` |
| `stop` | Stop real-time threads | `stop` |

### 3.4 INI Configuration File

Machinekit uses .ini files as the system configuration entry point:

```ini
[MACHINE]
MACHINE = My CNC Mill
DEBUG = 0

[DISPLAY]
DISPLAY = axis
GEOMETRY = xyz
LATHE = 0

[TRAJ]
AXES = 3
MAX_VELOCITY = 500
MAX_ACCELERATION = 2000
DEFAULT_VELOCITY = 300
DEFAULT_ACCELERATION = 1000

[AXIS_0]
TYPE = LINEAR
UNIT_CONVERSION = 1.0
MIN_LIMIT = -500
MAX_LIMIT = 500
MAX_VELOCITY = 500
MAX_ACCELERATION = 1000
BACKLASH = 0.01

[EMCMOT]
BASE_PERIOD = 100000    # 100μs (10kHz base thread)
SERVO_PERIOD = 1000000  # 1000μs (1kHz servo thread)

[HAL]
HALFILE = my_machine.hal
HALFILE = custom_io.hal
HALCMD = loadusr halscope
```

### 3.5 HAL Real-Time Debugging Tools

#### halshow (HAL status tree)

halshow provides a real-time tree view of HAL status, containing six main nodes:

| Node | Content |
|------|------|
| Components | All loaded HAL components and their IDs |
| Pins | All HAL pins and their current values |
| Signals | All HAL signals and the pins they connect |
| Parameters | All HAL parameters |
| Functions | All exported HAL functions |
| Threads | All real-time threads and function execution order |

#### halscope (HAL oscilloscope)

A signal monitoring tool similar to a digital oscilloscope:

| Function | Description |
|------|------|
| Channel count | Up to 16 signal channels |
| Trigger mode | Rising edge/falling edge/level |
| Sampling rate | Real-time thread period |
| Time base | Adjustable (ms/div) |
| Display | Waveform graph, numeric values |

#### halmeter (HAL meter)

A simple numeric display tool supporting multiple independent meter windows.

### 3.6 Real-Time Kernel Configuration

Machinekit supports three mainstream real-time Linux approaches:

#### RT-PREEMPT Configuration

```bash
# Install the RT-PREEMPT kernel
sudo apt-get install linux-image-rt-amd64  # Debian
# or
sudo apt-get install linux-image-rt  # Ubuntu

# Build Machinekit
./configure --with-rt-preempt
make
sudo make install
```

#### Xenomai Configuration

```bash
# BeagleBone Xenomai kernel
# Use the Machinekit prebuilt Debian image
# bone-debian-8.7-machinekit-armhf-2017-02-12-4gb.img.xz

# Build
./configure --with-platform=beaglebone --with-xenomai
make
sudo make install
```

#### RTAI Configuration

```bash
# x86 PC uses RTAI
./configure --with-rtai
make
sudo make install
```

---

## 4. Current State and Ecosystem

### 4.1 Current Versions and Activity

| Metric | Data |
|------|------|
| Machinekit-HAL GitHub Stars | ~123 |
| Machinekit-HAL Forks | ~70 |
| Machinekit-HAL Contributors | 100 |
| Original Machinekit Stars | ~350 (archived) |
| Original Machinekit total commits | 19,926 |
| Original Machinekit contributors | 155 |
| Machinekit-HAL last update | 2024-09 |
| Machinekit-CNC last update | 2020-03 |
| Original Machinekit last update | 2020-04 (archived) |
| Main development languages | C (57.8%), CMake (16.1%), C++ (9.7%), Python (7.7%) |
| APT package support | Debian 9/10/11, Ubuntu 18.04/20.04/21.04 |

### 4.2 Community Scale/User Base

- **GitHub**: 125 open issues (Machinekit-HAL) — indicating active but slow issue tracking
- **Forum**: Google Groups "machinekit" — legacy support and discussion
- **Matrix**: #machinekit:matrix.org — real-time chat
- **Open Hub**: analysis shows zero commits in the past 12 months — indicating very low community activity
- **Academic citations**: cited by a few papers as an embedded real-time control case
- **Industrial application**: a small amount used for Hobby CNC, 3D printing, special machine control

### 4.3 Ecosystem

| Ecosystem component | Note |
|---------|------|
| **Machinekit-HAL** | Core HAL real-time framework (currently active repository) |
| **Machinekit-CNC** | CNC motion control suite (contains G-code interpreter, task planning, motion control) |
| **QtQuickVcp** | Qt5 QML user interface framework |
| **Machinetalk** | WebSocket/Protobuf communication protocol |
| **hal_pru_generic** | BeagleBone PRU step/PWM driver |
| **BeBoPr** | BeagleBone CNC expansion board (step drive + I/O) |
| **Machinekit Debian Images** | Prebuilt BeagleBone SD card images |
| **Machinekit Documentation** | Online documentation (machinekit.io) |
| **Automatic Package Build** | Jenkins CI automatic packaging (discontinued) |

### 4.4 Latest Development Trends

1. **Development stagnation** — Machinekit-HAL last commit was 2024-09, the original Machinekit repository was archived in 2020, the whole project has essentially stalled
2. **Feature simplification** — the original Machinekit was split into Machinekit-HAL (core HAL) + Machinekit-CNC (CNC features), pursuing a lean core
3. **LinuxCNC divergence** — the code differences between the two projects keep growing (+20,613 / -5,114 differing commits)
4. **Platform expansion** — the shift from x86 to ARM embedded platforms is the core value, BeagleBone PRU integration is a unique selling point
5. **RTOS diversity** — Unified Build realizes one build with multiple deployments across RTOS flavors
6. **HAL component modernization** — the instcomp instantiable component generator is an important architectural upgrade
7. **Machinetalk communication** — introducing WebSocket remote control is an attempt toward a distributed architecture

### 4.5 Security Assessment

#### Known Security Considerations

- **No built-in network security** — traditional LinuxCNC design assumes the machine control network is physically isolated, no encryption/authentication
- **Machinetalk expansion** — WebSocket communication increases the network attack surface
- **Real-time kernel dependency** — security depends heavily on the underlying RTOS kernel security configuration
- **Shared memory access** — HAL shared memory has no access control
- **No SIL certification** — not suitable for safety-critical applications (IEC 61508)
- **No redundancy architecture** — no hot-standby/failover mechanism

#### Historical Security Incidents

- **CVE records** — Machinekit itself has no known CVEs (but inherits its components as a LinuxCNC fork)
- **Community countermeasures** — standard practice is to protect Machinekit systems through network isolation and firewalls

---

## 5. Market Positioning

### 5.1 Main Application Industries and Scenarios

| Industry | Typical application | Recommended platform |
|------|---------|---------|
| CNC machining | Milling/lathe/plasma/laser/waterjet | BeagleBone + BeBoPr / x86 + Mesa |
| 3D printing | FDM/SLA 3D printer control | BeagleBone / RPi |
| Robotics | Multi-axis robotic arm control | BeagleBone + I/O expansion |
| Special machines | Packaging/assembly/test equipment | Platform on demand |
| Education and training | Motion control and real-time system teaching | BeagleBone low-threshold solution |
| DIY/maker | Personal CNC project | RPi low-cost solution |

### 5.2 Competitor Comparison

| Dimension | Machinekit | LinuxCNC | GRBL | Marlin | Klipper |
|------|-----------|---------|------|--------|---------|
| Open source | Fully open source (GPL-2.0) | Fully open source (GPL-2.0) | Open source (GPL-3.0) | Open source (GPL-3.0) | Open source (GPL-3.0) |
| Target platform | ARM + x86 | Mainly x86 | AVR (8-bit) | AVR/ARM (32-bit) | Linux + MCU |
| Real-time approach | RT-PREEMPT/Xenomai/RTAI | Mainly RTAI | Bare-metal ISR | Bare-metal ISR | Linux + separate MCU |
| Axis count | 9 axes (theoretical) | 9 axes | 3 axes | 4-5 axes | 6+ axes |
| HAL architecture | 200+ components | Similar component library | None | None | None (Python + MCU) |
| Closed-loop control | Supported (PID + encoder) | Supported | Open loop | Open loop | Open loop |
| Step precision | Depends on RTOS jitter | PCI FPGA | ~25μs | ~50μs | 25μs |
| Learning cost | High | High | Low | Low | Medium |
| Development activity | Very low (stalled) | Medium active | Medium (grblHAL active) | Highly active | Highly active |

### 5.3 Detailed Comparison with LinuxCNC

| Dimension | LinuxCNC | Machinekit |
|------|---------|------------|
| Maintenance status | Active development (2.10 released 2024) | Essentially stalled (last commit 2024-09) |
| Community size | Large | Very small |
| Platform | Mainly x86 | ARM + x86 |
| PRU support | Limited (requires porting) | Native hal_pru_generic |
| User interface | AXIS/Touchy/GS2 | AXIS/Touchy/QtQuickVcp |
| Real-time choice | Mainly RTAI (optional RT-PREEMPT) | RT-PREEMPT/Xenomai/RTAI |
| Documentation | Detailed | Medium |
| Commercial support | Yes (third party) | No |
| Upgrade path | LinuxCNC 2.8→2.9→2.10 | No clear roadmap |

---

## 6. Product Features

### 6.1 Unique Advantages over Similar Products

1. **HAL hardware abstraction layer** — a unique electronic breadboard abstraction, 200+ ready-made components can assemble any machine control system
   - Circuit-model design of components/pins/signals/threads, lowering the barrier to embedded real-time control development
   - comp/instcomp component generators, create new HAL components in a few lines of code
   - HAL status visible in real time (halshow/halscope/halmeter)

2. **RTOS-independent RTAPI abstraction** — write once, run on RT-PREEMPT/Xenomai/RTAI
   - Unified Build realizes multi-flavor one-build multiple-deploy
   - Use POSIX simulation during development, switch to a real-time kernel at release

3. **Native support for embedded ARM platforms** — deep optimization for BeagleBone PRU
   - hal_pru_generic uses PRU to achieve 5ns precision step pulses
   - Debian Machinekit prebuilt images, ready out of the box
   - BeBoPr expansion board provides a complete interface for CNC applications

4. **Complete CNC software stack** — full-chain coverage from G-code parsing to step pulses
   - Supports 9-axis motion control
   - Multi-target kinematics transform (three-axis/five-axis/parallel)
   - Look-ahead trajectory planning

5. **Machinetalk remote architecture** — WebSocket-based distributed control
   - QtQuickVcp QML front end, mobile/tablet support
   - Separation of industrial real-time control and consumer-grade UI

### 6.2 Signature Features or Design Philosophy

- **"HAL is an electronic breadboard"** — through the circuit model of pins/signals/components, simplifying complex embedded real-time control design to stacking blocks
- **"RTOS independence"** — the RTAPI abstraction layer chooses the right abstraction granularity, one program runs on all RTOSes
- **"INSTCOMP instantiation"** — traditional real-time components must pre-allocate all resources, instcomp realizes dynamic creation at runtime
- **"Embedded Linux + PRU"** — using BeagleBone's heterogeneous computing (ARM + PRU) to combine general computing with hard real-time
- **"From NIST EMC to a modern framework"** — continuous evolution from the 1990s to the 2020s, validating the correctness of the HAL architecture design

### 6.3 Innovative Design Philosophy

#### HAL's "circuit board" design philosophy

Machinekit's HAL brings electronic circuit design concepts into software architecture:

```
Electronic circuit           HAL
Real components              HAL components
IC pins                      HAL pins
Wires                        HAL signals
Variable resistor            HAL parameters
Clock period                 HAL threads
Oscilloscope                 halscope
Multimeter                   halmeter
```

This analogy lowers the barrier to understanding the complexity of industrial control systems, enabling machine integrators to design control systems the way they design electronic circuits.

#### "Component composability"

The core design principle of HAL components is **composability** — the standard pins of any component can be connected via signals to the standard pins of any other component:

```bash
# Connect PID output to step generator input
net X-vel-cmd <= pid.0.output => stepgen.0.velocity-cmd

# Connect limit switch state to motion controller
net X-lim-min <= parport.0.pin-10 => axis.0.neg-lim-sw-in

# Connect emergency stop button to global enable
net estop <= parport.0.pin-12 => iocontrol.0.emc-enable-in
```

#### "RTAPI's minimal interface"

RTAPI's design philosophy is a **minimal-sufficient real-time abstraction interface**:

```c
// RTAPI core function count < 20
// A typical component only needs to call 3-5 functions
int comp_id;
comp_id = hal_init("my_component");    // initialize
hal_pin_float_new("my_pin.in", &pin);  // create pin
hal_export_funct("my_func", func, ...); // export function
// -> only 3 functions needed to start a component
```

---

## 7. Reference Value for OpenDIADS

### 7.1 Architectural Designs/Ideas Worth Borrowing

#### 1. HAL component/pin/signal/thread abstraction

Machinekit's HAL provides a **complete "electronic breadboard" abstraction**, which is the most direct reference source for the OpenDIADS HAL design:

| Machinekit HAL concept | OpenDIADS corresponding concept | Reference significance |
|--------------------|-----------------|---------|
| Component | HAL Transport / Driver | Modular component with a unified interface |
| Pin | Signal (signal primitive) | Typed input/output port |
| Signal | HalTransport | Inter-component data channel |
| Thread | Real-time thread scheduling | Fixed-period function scheduling |
| Function | RT callback | Schedulable code within a component |

**OpenDIADS reference**: OpenDIADS's `Signal` primitive (single-write multi-read latest-value overwrite) is consistent with the Machinekit HAL `net` signal concept, but OpenDIADS adds typing (14 types vs 4) and multi-node communication (cross-process/cross-network) capability.

#### 2. RTAPI's RTOS-independent abstraction

Machinekit's RTAPI provides a **RTOS-independent real-time programming interface**, so that components run on different RTOSes without modification. This idea is highly consistent with the OpenDIADS `amw` (OpenDIADS Middleware) abstraction layer:

```
RTAPI (Machinekit)       amw (OpenDIADS)
------------             -------------
hal_init()               HalTransport::init()
hal_create_thread()      AMW thread management
hal_export_funct()       RPC/Signal callback registration
hal_add_funct_to_thread() thread scheduler
```

**OpenDIADS reference**: OpenDIADS's `amw` abstraction layer (D11) can refer to RTAPI's design pattern, but OpenDIADS adds richer communication primitives (Signal/StreamChannel/RPC) and stricter QoS (deadline/liveliness/security_domain).

#### 3. Component generators (comp/instcomp)

Machinekit's comp and instcomp component generators allow creating new HAL components with very little code. This idea has important reference value for OpenDIADS HAL driver development:

```c
// Machinekit comp — 10 lines to create a component
component my_filter;
pin in float in;
pin out float out;
param rw float cutoff;
function _;
;;
// ... implementation

// Similar implication for OpenDIADS HAL components:
// provide amw component macros/DSL, standardize driver development
// reduce repetitive boilerplate code
```

**OpenDIADS reference**: if OpenDIADS provides a HAL driver SDK in the future, it can borrow the declarative component description pattern of comp/instcomp.

#### 4. Real-time thread tiers (servo-thread / base-thread)

Machinekit's dual thread tiers (1kHz servo + 10kHz base) provide a clear real-time scheduling model:

| Thread | Typical period | OpenDIADS correspondence |
|------|---------|-------------|
| base-thread | 100μs (10kHz) | RT data plane (< 1μs) |
| servo-thread | 1ms (1kHz) | I/O communication layer (~10μs) |
| (no correspondence) | - | Control plane/HMI (~100μs) |

**OpenDIADS reference**: OpenDIADS's latency layering (D19: < 1μs / ~10μs / ~100μs) is finer-grained than Machinekit's thread tiers, but the design idea is the same — assign tasks with different real-time requirements to threads of different frequencies.

### 7.2 Portability/Adaptation of Technical Modules

| Technical module | Description | Porting value |
|---------|------|---------|
| **HAL component library architecture** | Classification and interface design of 200+ ready-made components | High, OpenDIADS HAL component registry can refer to it |
| **RTAPI abstraction layer** | RTOS-independent real-time API | Medium, amw already covers it but the idea is consistent |
| **instcomp instantiation pattern** | Dynamic component instance creation at runtime | High, OpenDIADS dynamic component loading can refer to it |
| **Machinetalk protocol** | WebSocket + Protobuf remote control | Medium, OpenDIADS JSON-RPC already has a similar design |
| **halshow/halscope debug tools** | HAL status visualization | High, OpenDIADS Studio IDE debugging can borrow |
| **PRU driver pattern** | Heterogeneous computing (main processor + real-time co-processor) | High, if OpenDIADS needs FPGA/MCU cooperation |
| **halcmd CLI command system** | Unified command-line tool | Medium, reference for OpenDIADS CLI tool design |

### 7.3 Differences and Complementarity with OpenDIADS Positioning

| Dimension | Machinekit | OpenDIADS |
|------|-----------|---------|
| Core positioning | General machine control framework | Industrial control system simulation platform |
| Target users | CNC integrators, robot engineers | Control engineers, system integrators |
| Programming style | HAL configuration script + G-code + PLC | Multiple languages + visual development |
| Real-time performance | RT-PREEMPT / Xenomai hard real-time | Hard real-time + simulation dual-mode |
| Communication | HAL signals (local) + Machinetalk (remote) | HAL primitives (Signal/StreamChannel/RPC) + JSON-RPC |
| HAL design | Components + pins + signals (4 types) | Communication primitives (14 types + String + Blob + Array) |
| Hardware support | ARM (BeagleBone/RPi) + x86 | Simulation-first + HAL interface |
| Maintenance status | Essentially stalled | Early development (zero source code) |

**Complementary relationship**:

- Machinekit's **HAL design philosophy** is the most direct reference source for the OpenDIADS HAL design, but OpenDIADS is richer in communication primitives, type system, QoS and so on
- Machinekit's **stagnation lesson** has a cautionary value for OpenDIADS's long-term maintenance strategy: large-scale forking + community split led to developer dispersion and project stagnation
- OpenDIADS's **Simulator feature** can include simulation of Machinekit HAL scenarios, so developers can test HAL components without physical hardware
- Machinekit's **Machinetalk/WebSocket remote architecture** provides a reference for the remote debugging feature of the OpenDIADS Studio IDE

### 7.4 Detailed Comparison Analysis: OpenDIADS HAL vs Machinekit HAL

| Dimension | Machinekit HAL | OpenDIADS HAL (design) |
|------|--------------|-------------------|
| Design goal | Machine control component interconnection (local real-time) | Complete real-time communication middleware (distributed heterogeneous) |
| Abstraction model | Electronic breadboard (component/pin/signal) | Communication primitives (Signal/StreamChannel/RPC) |
| Primitive count | 4 types (bit/float/s32/u32) | 14 types (11 scalars + String + Blob + Array<T>) |
| Thread model | base-thread + servo-thread | Multi-type threads (RT/I/O/event-driven) |
| Discovery mechanism | None (static halcmd configuration) | HalDiscovery (anycast/group/unicast) |
| QoS | None | HalQoS (deadline/liveliness/security_domain) |
| Cross-process communication | Shared memory (local) | FlatBuffers over UDS (multi-language) |
| Multi-machine communication | Machinetalk (WebSocket) | Zenoh (Phase 2) |
| Component creation | comp/instcomp generators | HAL SDK (planned) |
| Debug tools | halshow/halscope/halmeter | Studio IDE debug panel (planned) |

Machinekit's HAL is a **"local real-time control component interconnection"** model, while OpenDIADS's HAL is a **"distributed heterogeneous real-time communication middleware"**. The two have essential differences in abstraction level and application scope, but the simplicity and composability of Machinekit HAL have direct reference value for OpenDIADS.

### 7.5 Lessons from the Project Stagnation

Machinekit went from forking in 2014 to essentially stalling in 2024; its lessons have important reference significance for OpenDIADS:

| Lesson | Machinekit manifestation | OpenDIADS response |
|------|---------------|-------------|
| **High fork cost** | LinuxCNC differs by 20,000+ commits, impossible to merge back | Zero-source-code stage does not depend on a fork, original design |
| **Community split** | Contributors dispersed from 155 people to 3 repositories | D34: hal-core driver in parallel, reduce parallel splitting |
| **Maintainer fatigue** | Last active contributors dropped to single digits | D43: focus on AI-assisted tools to reduce maintenance burden |
| **Platform binding** | Deep BeagleBone binding limited generality | D19: multi-language strategy ensures cross-platform |
| **Documentation aging** | Some documents inconsistent with code | D14: independent detailed design document strategy |
| **Insufficient testing** | Lack of CI test infrastructure | D30: three-layer QA system starting from Phase 0 |

### 7.6 Specific Reference Points for the OpenDIADS HAL Design

1. **Pin type system** — Machinekit has only 4 types (bit/float/s32/u32), OpenDIADS's 14 types cover more but must beware of over-complexity
2. **Thread naming convention** — base-thread/servo-thread clearly express purpose and speed, OpenDIADS can refer to it
3. **Signal naming** — the `<source>.<function>.<name>` pattern makes the signal source and purpose clear
4. **Configuration separation** — the separation design of .ini (system configuration) + .hal (component interconnection) is worth borrowing
5. **Debug visualization** — halshow's tree-shaped status display + halscope's waveform display are the gold standard for HAL debugging

---

> **This document is based on public information as of July 2026. The Machinekit project has essentially stopped development; the last Machinekit-HAL commit was in September 2024. Information marked "to be confirmed" means current public materials are insufficient to determine it; verifying directly from the GitHub repository is recommended.**