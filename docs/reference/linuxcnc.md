# LinuxCNC

## 1. Product Profile

### 1.1 Product Full Name and Historical Evolution

- **Product full name**: LinuxCNC (Linux Computer Numerical Control)
- **Former names**: EMC (Enhanced Machine Controller, 1990s-2003), EMC2 (2003-2011)
- **Developer/Organization**: originally created by the US National Institute of Standards and Technology (NIST); maintained by the open source community after 2003
- **Project affiliation**: LinuxCNC organization (https://linuxcnc.org)
- **First release year**:
  - 1990s: NIST's EMC (Enhanced Machine Controller) started as a government project
  - 2003: EMC2 was born -- a community-driven open source branch, and the HAL concept was proposed
  - 2011: officially renamed to LinuxCNC
  - 2022: the 2.9 series released (the first version based on PREEMPT_RT)
  - 2026-07: the latest version v2.9.10
- **Current version**: v2.9.10 (2026-07-03); the development branch (master) is preparing 2.10.0
- **Repository URL**: https://github.com/LinuxCNC/linuxcnc

**Historical milestones**:

| Year | Event |
|------|------|
| 1990s | NIST created EMC (Enhanced Machine Controller) as a motion control standard test platform |
| 1990s | General Motors (GM) funded early versions, using PMAC intelligent control board + Windows NT real-time system |
| 1990s | Matt Shaver discovered EMC and contacted NIST's Fred Proctor, introducing the Linux real-time extension |
| 2003 | The EMC user community held its first public meeting, the HAL concept was born, and the EMC2 refactor began |
| 2003 | Paul Corner's BDI (Brain Dead Install) CD simplified installation |
| 2006 | First exhibited at the NAMES show; the community grew rapidly |
| 2011 | The project was officially renamed to LinuxCNC |
| 2014 | The Machinekit branch split from LinuxCNC |
| 2022 | LinuxCNC 2.9 released, supporting PREEMPT_RT, with Mesa card enhancements |
| 2026 | v2.9.10 released, under continuous maintenance |

### 1.2 Product Positioning and Core Value Proposition

LinuxCNC positions itself as an **open source, real-time, full-featured computer numerical control (CNC) system**, with the following core value proposition:

1. **Turn a general-purpose computer into a high-performance CNC controller** -- no need for expensive dedicated motion control hardware
2. **Fully open source and transparent** -- based on the GPL license, all source code is public
3. **Hardware independence** -- supports multiple hardware interfaces (parallel port, Mesa card, EtherCAT, etc.) through the HAL abstraction layer
4. **Extreme flexibility and customizability** -- from a simple 3-axis milling machine to a 6-axis parallel robot arm, everything is configurable

### 1.3 Target User Groups

| User Type | Typical Scenario | Requirement Characteristics |
|---------|---------|---------|
| Machine tool retrofitters | Upgrading old CNC machine tool control systems | Replace old/discontinued control systems, cost-effectiveness |
| DIY/makers | Self-made CNC engraving machines, 3D printers | Low cost, community support, flexible configuration |
| Small manufacturing enterprises | Milling machines, lathes, plasma cutting | High performance, no license fees |
| Robot researchers | SCARA robots, hexapod robots | Customizable kinematics modules, open source |
| Educational institutions | CNC technology teaching, automation courses | Open source and learnable, low cost |
| System integrators | Special automation equipment (laser, waterjet, grinder) | Flexible programmability, broad hardware support |

### 1.4 Open Source License

- **License**: GNU General Public License v2 (GPL-2.0); some code derives from NIST public domain works
- **Commercial model**: fully open source, no commercial version
- **OEM consideration**: due to its GPL license and hardware specificity, LinuxCNC is generally not used for large-volume commercial products, but is very suitable for customized machine tool retrofit

---

## 2. Technical Characteristics

### 2.1 Core Architecture

LinuxCNC's software architecture consists of four core control layers:

```
+------------------------------------------------------------------+
|                          GUI layer                                 |
|  Axis (Tcl/Tk) | Gmoccapy (GTK) | QtVCP | Touchy | halui        |
+------------------------------------------------------------------+
|                        TASK controller                             |
|  EMCTASK - task coordinator, G-code interpreter (RS274NGC)         |
|  Receives NML messages, coordinates Motion and IO controllers      |
+------------------------------------------------------------------+
|  +---------------------------+  +-------------------------------+ |
|  |    Motion controller (EMCMOT) |  |  IO controller (EMCIO)     | |
|  |    real-time motion control   |  |  discrete I/O control       | |
|  |    trajectory planning, PID, kinematics |  |  spindle, coolant, auxiliary functions | |
|  |    RT thread (SCHED_FIFO)     |  |  user space (non-real-time) | |
|  +-------------+-------------+  +---------------+--------------+ |
|                |                                |                |
+----------------+--------------------------------+----------------+
|                v                                v                 |
|  +----------------------------------------------------------------+
|  |               HAL hardware abstraction layer                     |
|  |  Pins + Signals + Components + Functions + Threads              |
|  |  shared memory communication, real-time data exchange           |
|  +----------------------------------------------------------------+
|                |                                |
|  +-------------+-------------+  +---------------+--------------+ |
|  |   hardware driver layer   |  |  external interfaces          | |
|  |   parport | Mesa |        |  |   Modbus | EtherCAT |        | |
|  |   servotogo | Pico Sys   |  |   ClassicLadder |           | |
|  +---------------------------+  +-------------------------------+ |
+------------------------------------------------------------------+
```

#### Four Core Components

| Component | Name | Real-time Capability | Responsibility |
|------|------|--------|------|
| **EMCTASK** | Task Controller | non-real-time | G-code interpreter (RS274NGC), coordinates Motion and IO |
| **EMCMOT** | Motion Controller | real-time | trajectory planning, PID closed loop, kinematics calculation |
| **EMCIO** | I/O Controller | non-real-time | spindle, coolant, tool change, auxiliary I/O control |
| **GUI** | user interface | non-real-time | multiple GUI options (Axis, Gmoccapy, QtVCP, etc.) |

#### Communication Mechanism

- **NML (Neutral Message Language)**: message passing between non-real-time parts (GUI, TASK, IO), using shared memory IPC
- **HAL (Hardware Abstraction Layer)**: data exchange between the real-time part (Motion) and hardware drivers, completed through shared memory
- **HAL signal (Signal)**: connects pins (Pin) of HAL components, passing real-time data

### 2.2 Detailed Internal Architecture of HAL

The core implementation of the HAL library resides in `src/hal/hal.h` and `src/hal/hal_lib.c`. Its key data structures include:

```
// HAL pin data structure (pseudocode)
typedef struct {
    hal_type_t type;          // data type (BIT/FLOAT/S32/U32)
    hal_pin_dir_t dir;        // direction (IN/OUT/IO)
    void *d_ptr;              // pointer to signal data
    char name[HAL_NAME_LEN];
    struct hal_pin_t *next;   // linked list pointer
} hal_pin_t;

// HAL signal data structure
typedef struct {
    hal_type_t type;
    void *data;               // actual data storage
    int readers;              // reader count
    char name[HAL_NAME_LEN];
} hal_signal_t;
```

**RTAPI/ULAPI dual-mode compilation**:

The HAL library supports two modes through conditional compilation:

- **RTAPI mode** (`#define RTAPI`): compiled as a real-time library, used to load into real-time kernel space or link to real-time processes
- **ULAPI mode** (`#define ULAPI`): compiled as a user-space library, used for non-real-time programs (GUI, halcmd, etc.)

Both modes share the same `hal_lib.c` source code, but use different memory allocation strategies and mutual exclusion mechanisms. All variable lists and connection information are stored in a single shared memory block, protected by a mutex, so that both real-time components and non-real-time programs can access it safely.

**Shared memory layout**:

```
+---------------------------------------------------+
|  HAL shared memory area (SHM)                     |
|                                                   |
|  +-----------+  +----------+  +---------+         |
|  | Pin Table |  | Signal   |  | Function|         |
|  | (linked)  |  | Table    |  | Table   |         |
|  +-----------+  +----------+  +---------+         |
|                                                   |
|  +-----------+  +----------+  +---------+         |
|  | Component |  | Thread   |  | Param   |         |
|  | Table     |  | Table    |  | Table   |         |
|  +-----------+  +----------+  +---------+         |
|                                                   |
|  Mutex: protects concurrent access to all tables  |
+---------------------------------------------------+
```

HAL objects are queried by name and support the following operations:

- `hal_init()`: initialize the HAL library, allocate shared memory
- `hal_pin_new()`: create a new pin
- `hal_signal_new()`: create a new signal
- `hal_link()`: connect a pin to a signal
- `hal_export_funct()`: export a function to a thread
- `hal_ready()`: mark component initialization complete
- `hal_malloc()`: allocate space in real-time memory

### 2.3 Key Technical Capabilities

#### Real-time Motion Control

The core of LinuxCNC is real-time motion control, supporting the following key capabilities:

- **Trajectory Planning**: a real-time motion planning system with look-ahead
- **PID closed-loop control**: software PID servo loop, completing the feedback closed loop within the computer
- **Multi-axis coordinated motion**: supports 3-9 axis synchronized motion
- **Cutter radius/length compensation**: supports cutter radius and length compensation
- **Path deviation limit**: can specify path deviation within the tolerance range
- **Thread turning**: thread turning function synchronized with the spindle encoder
- **Adaptive feedrate**: Adaptive Feedrate and operator feed override
- **Constant velocity control**: Constant Velocity mode

#### G-code Interpreter

- **Standard**: RS274NGC (based on the NIST standard)
- Supports function codes G0-G99 and auxiliary function codes M0-M99
- Custom M-codes: extended via Python or HAL scripts
- **Remap**: advanced feature, customize the behavior of G/M codes

#### Kinematics System

LinuxCNC's unique kinematics architecture supports multiple machine topologies:

| Topology Type | Kinematics Module | Description |
|---------|-----------|------|
| Cartesian coordinates | trivkins | simple 3-axis (XYZ), default kinematics |
| CoreXY | corexykins | CoreXY mechanism |
| Hexapod parallel | genhexkins | Stewart Platform (6-DOF parallel platform) |
| General serial | genserkins | general serial robot kinematics |
| SCARA | scarakins | SCARA-type robot |
| PUMA | pumakins | PUMA-type industrial robot |
| 5-axis milling machine | xyzac-trt-kins, xyzbc-trt-kins | table rotation/tilting 5-axis |
| 5-axis bridge type | 5axiskins | 5-axis bridge-type milling machine |
| Delta parallel | lineardeltakins | linear Delta parallel mechanism |
| Rotary Delta | rotarydeltakins | rotary Delta parallel mechanism |
| Pentapod parallel | pentakins | Pentapod parallel mechanism |
| Rose engine | rosekins | rose engine lathe |
| Tripod | tripodkins | tripod parallel mechanism |
| Rotary | rotatekins | rotary axis kinematics |

**Kinematics module interface**:

Each kinematics module must implement the following functions:

```
int kinematicsInverse(const EmcPose *world, double *joints,
                      const KINEMATICS_INVERSE_FLAGS *iflags,
                      KINEMATICS_FORWARD_FLAGS *fflags);
int kinematicsForward(const double *joints, EmcPose *pose,
                      const KINEMATICS_FORWARD_FLAGS *fflags,
                      KINEMATICS_INVERSE_FLAGS *iflags);
KINEMATICS_TYPE kinematicsType(void);
```

- **Inverse Kinematics**: given world coordinates (Cartesian), compute joint values
- **Forward Kinematics**: given joint values, compute world coordinate position
- **Switchable Kinematics**: via the `switchkins` module, supports switching among up to 3 kinematics modes at runtime

### 2.4 Supported Hardware/Platforms

#### Real-time Platforms

| Real-time Solution | Status | Description |
|---------|------|------|
| PREEMPT_RT (kernel preemption) | main force (v2.9+) | real-time patch for the standard Linux mainline kernel |
| RTAI (Real-Time Application Interface) | traditional support | main real-time solution of early versions |
| Xenomai (dual kernel) | limited support | partial configuration support, not the primary direction |

#### Hardware Interfaces

| Hardware Type | Supported Drivers | Description |
|---------|-----------|------|
| Parallel port (LPT) | hal_parport | the most basic interface, direct step-direction drive |
| Mesa electronic card | multiple (7i96, 7i97, 7i76, 5i20 etc.) | the current most mainstream hardware interface, FPGA implementation |
| Servo-To-Go | hal_stg | classic servo interface card |
| Pico Systems | hal_ppmc | PPMC, USC, UPC series |
| Axiom AX5241H | hal_ax5214h | digital I/O board |
| Vigilant Technologies | hal_vti | PCI ENCDAC-4 controller |
| MOTENC-100 | hal_motenc | Vital Systems motion control card |
| Modbus | Modbus HAL component | connect external I/O via Modbus RTU/TCP |
| EtherCAT | limited support | integrated via third-party tools (such as the SOEM library) |

#### Supported Operating Systems

- **Recommended**: Debian (Buster/Bullseye/Bookworm/Trixie), Ubuntu (LTS versions)
- **Official packaging**: the official Debian repository already includes the linuxcnc-uspace package
- **Architecture**: x86 (primary), ARM (Raspberry Pi, etc., community supported)

### 2.5 Programming Languages and Development Toolchain

| Layer | Language | Purpose |
|------|------|------|
| Control logic | G-code (RS274NGC) | machining paths and operation instructions |
| HAL configuration | HAL language (.hal files) | component connection, real-time configuration |
| System configuration | INI files | system parameters, axis configuration |
| Core code | C | motion control, HAL library, drivers |
| Custom components | C, Python | HAL component development |
| User interface | Tcl/Tk, Python/GTK, C++/Qt | multiple GUI support |
| Kinematics | C | custom kinematics modules |

**Development tools**:

- `halcompile`: compile and install HAL components
- `halcmd`: command-line HAL configuration tool
- `halrmt`: remote HAL access
- `classicladder`: PLC functions (based on HAL)
- `halui`: HAL interface for external knobs/buttons

---

## 3. Feature Overview

### 3.1 Main Function Modules

#### HAL Component System

HAL is the cornerstone of the entire LinuxCNC, and its core concepts include:

| Concept | Description | Analogy |
|------|------|------|
| Component | a software module with well-defined inputs, outputs and behavior | integrated circuit chip |
| Pin | the input/output port of a component, carrying data | chip pin |
| Signal | a data path connecting one output pin to multiple input pins | wire |
| Parameter | a runtime-adjustable parameter | potentiometer |
| Function | a code block within a component that can be called by a thread | chip function |
| Thread | a real-time task that executes a series of functions sequentially at a specific interval | clock signal |

Data types supported by HAL:

| Type | C Type | Description |
|------|--------|------|
| HAL_BIT | bool | boolean value (on/off) |
| HAL_FLOAT | double | floating point number |
| HAL_S32 | int32_t | 32-bit signed integer |
| HAL_U32 | uint32_t | 32-bit unsigned integer |
| hal_port | byte stream | byte stream port (newer) |
| hal_stream | shared memory | complex data structure (less commonly used) |

#### Standard HAL Components

LinuxCNC includes over 150 built-in HAL components, covering the following categories:

| Category | Example Components | Purpose |
|------|---------|------|
| Motion control | stepgen, pwmgen, encoder, pid | stepper/servo control |
| Signal processing | lowpass, limit2, deadzone, scale | signal filtering and conversion |
| Logic operations | and2, or2, not, xor, mux, flipflop | digital logic |
| Mathematical operations | abs, sum, mult, integ, deriv | mathematical calculation |
| Counters | counter, freqgen, timedelay | counting and timing |
| Hardware drivers | hal_parport, mesa_*, hal_stg | physical hardware interfaces |
| Communication | modbus, can | industrial bus |
| PLC | classicladder_rt | ladder diagram PLC |
| User interface | halui, pyvcp | human-machine interaction |
| Tools | halmeter, halscope, halshow | measurement and debugging |

#### Thread Scheduling Model

LinuxCNC's real-time threads are one of its core designs:

| Thread | Typical Period | Purpose | Priority |
|------|---------|------|--------|
| **base-thread** | 25-50us (typical) | high-frequency hardware operations: stepper pulse generation, encoder reading | highest |
| **servo-thread** | 500-1000us (typical) | servo control: PID calculation, trajectory planning, kinematics | medium |
| user space | non-real-time | user interface, I/O control, file operations | normal |

**Relationship between base-thread and servo-thread**:

```
base-thread (25-50us):
  - stepper motor pulse generation (StepGen's function)
  - parallel port output (parport's write function)
  - encoder input reading

servo-thread (500-1000us):
  - motion-command-handler (NML command handling)
  - trajectory planning (TP calculation)
  - PID servo loop
  - kinematics forward/inverse solving
  - IO control signals
```

### 3.2 Key Workflows/Usage Scenarios

#### Workflow: Machine Tool Configuration and Startup

1. Create the INI configuration file (define axis count, velocity, acceleration, kinematics)
2. Write the HAL configuration file (load components, connect signals, set up threads)
3. Start LinuxCNC (`linuxcnc <config.ini>`)
4. HAL script execution, load real-time modules, create threads
5. Start GUI, enter operation mode
6. Homing -- each axis returns to the machine origin
7. Load the G-code file, begin machining

#### Workflow: HAL Signal Connection (Example)

```
# Load stepper motor driver
loadrt stepgen step_type=0,0,0

# Create threads
loadrt threads name1=base-thread period1=50000 name2=servo-thread period2=1000000

# Add functions to threads
addf stepgen.0.make-pulses base-thread
addf stepgen.0.update-freq servo-thread

# Connect signals
net X-pos-cmd  motion.0.pos-cmd.0  => stepgen.0.position-cmd
net X-step      stepgen.0.step       => parport.0.pin-02-out
net X-dir       stepgen.0.dir        => parport.0.pin-03-out
```

#### Workflow: Tool Change (Tool Changer)

LinuxCNC supports two tool change modes:

- **Non-random (Nonrandom)**: each tool returns to its "home pocket"
- **Random (Random)**: tools can be placed in any pocket

The tool change process is controlled via HAL pins:

```
Txxx command -> tool-prep-pocket/pin set -> tool-prepared wait
M6 command -> tool-change set -> tool-changed wait -> load complete
```

### 3.3 Extension Mechanisms

#### 1. Custom HAL Components

Via the `halcompile` tool, custom HAL components can be created in C.

#### 2. Custom Kinematics

Create custom kinematics via the `userkins.comp` template or the `src/emc/kinematics/userkfuncs.c` template:

```
int kinematicsForward(const double *joints, EmcPose *pos,
                      const KINEMATICS_FORWARD_FLAGS *fflags,
                      KINEMATICS_INVERSE_FLAGS *iflags) {
    // custom forward kinematics calculation
    return 0;
}
```

#### 3. G/M Code Remapping (Remap)

Remap the behavior of standard G/M code via Python scripts or custom C code.

#### 4. Custom GUI

LinuxCNC supports multiple GUI development frameworks: Axis (Tcl/Tk), Gmoccapy (GTK+Python), QtVCP (Qt), Touchy (touch screen), halui (external hardware).

### 3.4 HAL Tools and Debugging

LinuxCNC HAL provides a powerful set of diagnostic and debugging tools, unique in the field of CNC control:

#### halcmd (command-line tool)

`halcmd` is the HAL command-line configuration and diagnostic tool, supporting the following commands:

| Command | Purpose | Example |
|------|------|------|
| `show` | display HAL objects | `halcmd show pin` lists all pins |
| `set` | set pin or parameter values | `halcmd set stepgen.0.position-cmd 10.0` |
| `get` | read value | `halcmd get pid.0.output` |
| `link` | connect pin to signal | `halcmd link X-pos-cmd signal` |
| `loadrt` | load real-time module | `halcmd loadrt stepgen` |
| `loadusr` | load user space program | `halcmd loadusr halui` |
| `addf` | add function to thread | `halcmd addf stepgen.0.update-freq servo-thread` |
| `unload` | unload module | `halcmd unload hal_parport` |
| `source` | execute HAL script | `halcmd source stepper.hal` |

#### halmeter (multimeter)

Similar to an electronic multimeter, it displays the value of any HAL signal or pin in real time. It supports four data types: BIT, FLOAT, S32, U32, and can open multiple instances simultaneously.

#### halscope (oscilloscope)

Similar to a digital storage oscilloscope, used to observe signal changes over time:

- Can display up to 16 channels simultaneously
- Configurable sampling rate (based on thread period)
- Supports triggering (rising edge, falling edge, level)
- Supports zooming and measurement cursors
- Can export waveforms to data files
- Extremely useful for debugging PID loops, mechanical vibration, etc.

#### halshow (browser)

A tree browser that displays the complete hierarchical structure of all HAL objects (components, pins, signals, parameters, threads).

### 3.5 G-code Language Support Details

#### G-code (Preparatory Functions)

| Code | Function | Code | Function |
|------|------|------|------|
| G0 | rapid positioning | G1 | linear interpolation |
| G2/G3 | circular interpolation (CW/CCW) | G4 | pause (Dwell) |
| G10 | coordinate system data setting | G17/G18/G19 | plane selection (XY/ZX/YZ) |
| G20/G21 | inch/metric switching | G28 | return to reference point |
| G30 | return to second reference point | G33 | thread cutting |
| G40 | cancel cutter radius compensation | G41/G42 | cutter radius compensation (left/right) |
| G43/G49 | cutter length compensation/cancel | G50/G51 | scaling ratio |
| G53 | machine coordinate system motion | G54-G59.3 | workpiece coordinate system (1-9) |
| G61 | exact path mode | G64 | continuous path mode |
| G73 | peck drilling (high-speed deep hole drilling) | G80 | cancel fixed cycle |
| G81-G89 | drilling fixed cycle | G90/G91 | absolute/incremental coordinates |
| G92 | coordinate system offset | G98/G99 | return to plane |

#### M-code (Auxiliary Functions)

| Code | Function | Code | Function |
|------|------|------|------|
| M0/M1 | program pause/conditional pause | M2/M30 | program end |
| M3/M4/M5 | spindle forward/reverse/stop | M6 | tool change |
| M7/M8/M9 | coolant (mist/flood/off) | M50 | feedrate override switching |
| M61 | set current tool number | M62-M65 | digital output control |
| M66 | wait for input | M67 | analog output |
| M68 | analog output (normalized) | M100-M199 | user-defined M-code |

#### Advanced Language Features

- **Parametric programming**: supports #1-#5999 parameter variables
- **Mathematical operations**: trigonometric functions, logarithms, square roots, etc.
- **Conditional branching**: IF/ELSE/ENDIF
- **Loops**: WHILE/DO/ENDWHILE
- **Subprograms**: O-code subprogram calls
- **Macro calls**: extended via custom M-codes or remap

### 3.6 Homing Sequence

LinuxCNC supports flexible homing sequence configuration, a key function of CNC controllers:

| Homing Parameter | Description |
|---------|------|
| HOME_SEQUENCE | sequential homing (0=not participating, 1=later stage, 2=later stage) |
| HOME_IS_SHARED | multi-axis shared limit switch |
| HOME_USE_INDEX | use encoder index pulse for precise positioning |
| HOME_IGNORE_LIMITS | ignore limit during homing |
| HOME_SEARCH_VEL | search velocity (moving toward limit) |
| HOME_LATCH_VEL | latch velocity (leaving limit to find index) |
| HOME_FINAL_VEL | final homing velocity |
| HOME_OFFSET | coordinate offset after homing |

Homing steps:
1. Move toward the limit switch direction at HOME_SEARCH_VEL
2. Stop after triggering the limit
3. Move in the opposite direction at HOME_LATCH_VEL
4. Detect the encoder index pulse (if configured)
5. Move to the final position (HOME_OFFSET)
6. Set the coordinate value

---

## 4. Current Status and Ecosystem

### 4.1 Current Version and Activity

| Metric | Data |
|------|------|
| GitHub Stars | ~2,000 |
| Latest stable version | v2.9.10 (2026-07-03) |
| Development branch | master (preparing 2.10.0-pre0) |
| Main development languages | C (core), Python, Tcl/Tk, C++ (Qt) |
| Contributors | dozens of active developers |
| Release frequency | 2-3 times/year (bugfix versions) |
| First release | 2.9.0 (2022-11), 2.9.10 (2026-07) |
| Existing versions | 2.9.0 to 2.9.10, 10 versions in total |
| Official repository | https://github.com/LinuxCNC/linuxcnc |
| Official documentation | http://linuxcnc.org/docs/ |

### 4.2 Community Scale/User Base

- **Forum**: http://forum.linuxcnc.org -- very active community support
- **Mailing list**: emc-users@lists.sourceforge.net -- developer discussion
- **User group**: tens of thousands of users worldwide, from home workshops to professional machining shops
- **Application cases**: milling machines, lathes, 3D printers, laser cutting machines, plasma cutting machines, waterjets, hexapod robots, SCARA robots
- **Documentation**: extremely detailed official documentation (HTML format, hundreds of pages), crowd-sourced translated via Weblate

### 4.3 Ecosystem

#### Machinekit Branch

Machinekit is an important branch of LinuxCNC, forked in 2014 due to divergence in development philosophy:

| Dimension | LinuxCNC | Machinekit |
|------|---------|------------|
| Current status | actively under development | branch activity relatively low |
| Architecture | single large repository | divided into Machinekit-HAL + Machinekit-CNC |
| Multi-core support | limited | relatively strong (hal_create_xthread supports CPU binding) |
| Real-time solution | RTAI + PREEMPT_RT | Xenomai + PREEMPT_RT |
| Remote HAL | limited | native support for remote HAL access |
| Hardware platform | primarily x86 | broader (BeagleBone Black, etc.) |
| Community activity | high (active forum, regular releases) | low (original developers left, slow updates) |
| Documentation | detailed, continuously updated | less frequently updated |

#### Related Ecosystem Projects

| Project | Description |
|------|------|
| Machinekit-HAL | HAL layer forked from LinuxCNC (~123 stars) |
| Machinekit-CNC | CNC layer forked from LinuxCNC (~68 stars) |
| QtQuickVcp | Machinekit's QML remote control panel |
| Mesa 7i96 etc. | mainstream FPGA stepper/servo control cards |
| Remora | LinuxCNC implementation on Raspberry Pi |
| PNCconf | configuration wizard tool |
| StepConf | stepper motor configuration wizard |

### 4.4 Major Changes in Version 2.9 Series

| Version | Date | Major Changes |
|------|------|---------|
| 2.9.0 | 2022-11 | first 2.9 official release, PREEMPT_RT as the main real-time solution |
| 2.9.1 | 2023-10 | Mesa 7I97T, 7I76EU card support |
| 2.9.2 | 2023-12 | PWMGen dither option, bugfix |
| 2.9.3 | 2024-03 | Gmoccapy fixes, GTK3 compatibility |
| 2.9.4 | 2025-03 | multiple bugfixes and driver updates |
| 2.9.7 | 2025-10 | bugfix and security updates |
| 2.9.8 | 2026-01 | bugfix |
| 2.9.9 | 2026-06 | bugfix |
| 2.9.10 | 2026-07 | security patch + bugfix |
| master(2.10) | under development | new feature branch open |

Several key improvements in the 2.9 series:

1. **Joint/Axis Separation (JA branch integration)**: decoupling of joints and axes, supports more flexible kinematics configuration
2. **PREEMPT_RT became the main real-time solution**: no longer depends on the RTAI non-mainline kernel
3. **Mesa card support greatly expanded**: 7i96D, 7i97T, 7i76EU and many other new cards
4. **Wayland support**: OpenGL Wayland workaround for the GTK and Qt backends
5. **IPv6 support**: preliminary network protocol IPv6 support
6. **Debian official packaging**: LinuxCNC entered the official Debian repository

### 4.5 Main Contributors

| Contributor | Main Contribution Areas |
|--------|-------------|
| Andy Pugh | core maintainer, 2.9 series release management, Mesa drivers |
| CMorley | GUI development (Gmoccapy, QtVCP) |
| Steffen Moeller | Debian packaging, documentation internationalization |
| Hans Unzner | QtVCP, documentation |
| Bertho Stultiens | HAL components |
| Sebastian Kuzminsky | core developer (historical) |
| Jeff Epler | core developer, Axis GUI (historical) |
| Chris Radek | core maintainer (historical) |

---

## 5. Market Positioning

### 5.1 Main Application Industries and Scenarios

| Industry | Typical Application | Precision Requirement |
|------|---------|---------|
| Metal processing | CNC milling machine, lathe retrofit | 0.001-0.01mm |
| Woodworking | CNC engraving machine, cutting machine | 0.1-1mm |
| Advertising production | large CNC plasma cutting machine | 0.5-2mm |
| 3D printing | FDM/SLA printers | 0.05-0.2mm |
| Laser processing | laser cutting, engraving | 0.1-1mm |
| Waterjet cutting | high-pressure waterjet cutting system | 0.1-0.5mm |
| Robotics | SCARA robot, hexapod platform | 0.1-1mm |
| Education | CNC teaching, robot competitions | teaching-grade precision |
| Scientific research | customized experimental equipment | depends on application |
| Special processing | grinder, glass processing, stone cutting | depends on application |

### 5.2 Competitor Comparison

| Dimension | LinuxCNC | Mach3/Mach4 | GRBL | Commercial CNC (Fanuc/Siemens/Heidenhain) |
|------|---------|-----------|------|-------------------------------------|
| Open source | fully open source (GPL-2.0) | commercial | open source (GPL-3.0) | commercial closed source |
| License fee | zero | $200-600 | zero | $5,000-50,000+ |
| Real-time capability | hard real-time (PREEMPT_RT) | soft real-time (Windows) | hard real-time (MCU) | hard real-time (dedicated hardware) |
| Axis count | 3-9 axes | 3-6 axes | 3-6 axes | 3-12+ axes |
| Kinematics | extremely rich (15+ modules, customizable) | limited | none | vendor-specific |
| Look-ahead | yes | yes | yes | yes |
| 5-axis coordinated motion | supported | supported | limited | supported |
| Hardware interfaces | extremely broad (parallel port/Mesa/STG etc.) | limited | extremely broad (MCU GPIO) | vendor-specific |
| Community | active open source community | commercial support | extremely active Maker community | vendor technical support |
| Documentation | extremely detailed | medium | medium | professional training |
| Reliability | depends on configuration | medium | high | extremely high |
| Typical cost | $0-500 (hardware + PC) | $200-2,000 | $50-500 | $10,000-200,000+ |

### 5.3 In-depth Comparison with Commercial CNC

| Dimension | LinuxCNC (advantages) | Commercial CNC (advantages) |
|------|----------------|----------------|
| Cost | extremely low (zero license + general-purpose hardware) | high (but includes complete service and support) |
| Flexibility | extremely high (customizable at every layer) | low (closed system) |
| Feature updates | community-driven, medium speed | vendor-driven, slow speed |
| Debugging tools | extremely strong (halmeter/halscope) | limited |
| Non-standard geometry | extremely strong (custom kinematics) | weak (standard 3-5 axes) |
| Multi-axis | 3-9 axes | 3-12+ axes |
| Tool management | relatively weak (limited tool table functions) | complete (tool life management etc.) |
| High-speed machining | relatively weak (trajectory planner limitations) | strong (NURBS, spline interpolation etc.) |
| 5-axis coordinated motion | usable, but precision depends on configuration | strong (point cloud RTCP etc.) |
| Reliability | depends on configuration quality | high (enterprise-grade QA) |
| Technical support | community forum | phone/on-site service |
| Safety certification | none | CE/UL/SIL certifications |
| Documentation | extremely detailed, but massive | professional training |

### 5.4 Typical User Profiles

#### Machine Tool Retrofit Users (40%+)

- An old CNC machine tool (Fadal, Bridgeport, Matsuura) with control system failure
- The original factory control system has been discontinued or is extremely expensive to repair
- Replace the original control system with LinuxCNC + Mesa card
- Cost 1,000-3,000 USD, far less than replacing the machine tool (>50,000 USD)

#### Self-built Machine Tool Makers (25%+)

- Design and manufacture special-purpose machine tools themselves
- Typical projects: laser cutting machine, plasma cutting machine, 3D printer
- Use LinuxCNC's flexibility to implement functions that commercial controllers cannot provide

#### Robot/Special Machinery Developers (15%)

- SCARA robot, hexapod robot, Delta parallel mechanism
- Need custom kinematics modules
- Typical scenarios: research laboratories, university robotics courses

#### Education/Training Users (10%)

- CNC technology courses in vocational schools
- University mechanical engineering experiments
- Use LinuxCNC's open source features to deeply understand CNC principles

#### Small Production Enterprises (10%)

- Directly use LinuxCNC for production
- Generally multiple machine tools, batch production
- Require high reliability (requires professional system integrator deployment)

---

## 6. Product Features

### 6.1 Design Philosophy of the HAL Hardware Abstraction Layer

LinuxCNC's HAL design philosophy can be summarized as **"hardware design methods enter the software world"**:

1. **Circuit analogy**: treat the software system as an electronic circuit; components = chips, pins = physical pins, signals = wires
2. **Composability**: over 150 standard components can be combined like building blocks
3. **Replaceability**: driver components can be swapped without affecting upper-layer logic
4. **Observability**: observe any signal in real time via tools such as halmeter, halscope
5. **Runtime configurability**: signal connections can be reconnected while the machine is running

Core design principles of HAL:

- **Pins are pointers, not data values** -- when a pin is connected to a signal, the pointer points to the signal's data space, achieving zero-copy
- **Unconnected pins point to a virtual location** -- components do not need to handle NULL pointers
- **Functions are execution units** -- component code is exposed as functions and scheduled by threads
- **Threads are execution containers** -- a list of functions executed periodically

### 6.2 Real-time Performance Characteristics

LinuxCNC's real-time performance is its core advantage:

- **base-thread period**: 25-50us (typical), can reach 10-20us (high-performance hardware)
- **servo-thread period**: 500-1000us (typical)
- **latency jitter**: +/- 5-15us (PREEMPT_RT, optimized hardware)
- **position precision**: can reach 0.001mm (depends on encoder and mechanical system)
- **maximum pulse frequency**: exceeds 1MHz (via hardware counters or FPGA)

Key factors of real-time performance:

1. **Real-time kernel selection**: PREEMPT_RT (2.9 main force) vs RTAI (traditional)
2. **Hardware selection**: Intel i5/i7 or AMD processors, avoid GPU and complex power management
3. **BIOS settings**: disable C-States, SpeedStep, Turbo Boost
4. **Isolate cores**: use the `isolcpus` kernel parameter to isolate one core for real-time threads

### 6.3 Successful Application Cases

- **Machine tool retrofit**: the most widespread application scenario, replacing old or damaged CNC controllers with LinuxCNC
- **Fadal retrofit**: there are many Fadal VMC retrofit cases in the community, restoring high performance
- **5-axis milling machine**: realize 5-axis coordinated motion via xyzac-trt-kins or xyzbc-trt-kins
- **SCARA robot**: the scarakins module enables LinuxCNC to control SCARA-type robots
- **Stewart platform**: the genhexkins module is used for a 6-DOF parallel platform
- **3D printing**: there are already cases in the community of using LinuxCNC as a 3D printer controller
- **Laser cutting**: control laser power via PWM; LinuxCNC's trajectory planning is suitable for laser processing
- **Plasma cutting**: THC (Torch Height Control) implemented via HAL components

### 6.4 Community Culture and Governance

LinuxCNC's governance structure has influenced its technical direction and stability:

**Governance model**:

- **BDFL style**: core maintainers have the final say on code merges
- **Conservative merge strategy**: new features require sufficient discussion and testing before being merged to master
- **Long stable period**: the 2.7 version was maintained for 5+ years, 2.8 for 3+ years, and 2.9 is currently in an active maintenance period
- **Clear release process**: gradual release from pre-release to release candidate to official release

**Community communication channels**:

- emc-users mailing list (the most active technical discussion channel)
- GitHub Issues (bug tracking and feature requests)
- Forum (user support and configuration discussion)
- Weblate (multi-language documentation crowd-sourced translation)
- IRC/Matrix (real-time developer discussion)

**Integration with the upstream Linux ecosystem**:

- The 2.9 series began using Debian infrastructure for packaging and release
- Documentation uses Weblate for crowd-sourced translation
- Migrating from RTAI to PREEMPT_RT keeps LinuxCNC consistent with the mainline Linux kernel

### 6.5 Typical Configuration Examples

#### 3-Axis Stepper Motor Milling Machine (Entry Level)

```
Hardware: PC + parallel port + 3 stepper drivers + limit switches
Real-time: PREEMPT_RT
Kinematics: trivkins (Cartesian coordinates)
Threads: base-thread 50us + servo-thread 1ms
GUI: Axis or Gmoccapy
INI configuration: 3 axes (X, Y, Z), stepper motor mode
```

#### 5-Axis Servo Milling Machine (Advanced)

```
Hardware: PC + Mesa 7i96 + 5 servo drivers + encoders
Real-time: PREEMPT_RT
Kinematics: xyzac-trt-kins (table rotation/tilting)
Threads: base-thread 25us + servo-thread 500us
GUI: QtVCP
INI configuration: 5 axes (X, Y, Z, A, C), PID servo closed loop
```

#### 6-Axis Stewart Platform (Scientific Research)

```
Hardware: PC + Mesa 5i20 + 6 servo drivers
Real-time: PREEMPT_RT
Kinematics: genhexkins (hexapod parallel)
Threads: base-thread 50us + servo-thread 1ms
GUI: Axis + halui
INI configuration: 6 joints, Stewart platform parameters
```

#### SCARA Robot (Education/Light Industry)

```
Hardware: PC + Mesa 7i96 + 4 servo drivers
Real-time: PREEMPT_RT
Kinematics: scarakins (SCARA robot)
Threads: base-thread 50us + servo-thread 1ms
GUI: Axis (Vismach SCARA interface)
INI configuration: 6 joints (SCARA parameters D1-D6)
```

---

## 7. Reference Value for OpenDIADS

### 7.1 Architecture Comparison between LinuxCNC HAL and OpenDIADS HAL

| Dimension | LinuxCNC HAL | OpenDIADS HAL (design) |
|------|------------|-------------------|
| Design goal | hardware abstraction for real-time motion control | distributed real-time communication middleware |
| Communication model | shared memory pointers (Pin -> Signal) | three primitives (Signal/StreamChannel/RPC) |
| Data flow | one-way signal transfer (one output -> multiple inputs) | three modes: one-way + bidirectional + streaming |
| Type system | 4 basic types + 2 extensions | 14 types (11 scalars + String + Blob + Array<T>) |
| Thread model | two-level base-thread (50us) + servo-thread (1ms) | multiple types (RT/I/O/event-driven) |
| Component model | real-time components based on shared libraries, registered via HAL library API | components based on amw traits, with replaceable transport/discovery/QoS |
| Configuration method | .hal file scripts + INI configuration | Config Barrier + LockLevel |
| Discovery mechanism | none (static loading and connection) | three addressing modes (anycast/group/unicast) |
| Multi-language | C (core) + Python (extensions) | Rust (core) + C++ + 15 languages (layered) |
| Serialization | direct memory access (shared memory) | FlatBuffers (cross-language interoperable) |
| Extensibility | users can write HAL components and kinematics modules | amw transport implementation is replaceable |

### 7.2 Borrowable Thread Scheduling/Real-time Control Models

#### Two-level Thread Model

LinuxCNC's **base-thread + servo-thread two-level thread model** is a design validated over 20 years in industry:

- **base-thread (high-frequency short-period)**: suitable for operations extremely sensitive to latency such as stepper pulse generation and encoder reading
- **servo-thread (low-frequency long-period)**: suitable for operations requiring more computation time such as PID calculation, trajectory planning, and kinematics

**OpenDIADS reference**: OpenDIADS's three-layer latency model (< 1us / ~10us / ~100us) can be mapped to similar thread layers:

```
Layer 1 (< 1us): Rust exclusive, no GC/no JIT, similar to base-thread
Layer 2 (~10us): Rust + C++ FlatBuffers over UDS, similar to servo-thread
Layer 3 (~100us): 15 languages, FlatBuffers over Zenoh, similar to user space
```

#### Function-driven Thread Scheduling

In LinuxCNC's thread scheduling model, **functions are the basic unit of scheduling**:

```
# Add multiple functions to the same thread in order
addf stepgen.0.make-pulses base-thread
addf encoder.0.read base-thread
addf parport.0.write base-thread

# Add different functions in servo-thread
addf motion-command-handler servo-thread
addf motion-controller servo-thread
addf pid.0.do-pid-calcs servo-thread
```

This design allows system integrators to precisely control which thread each function runs in and at what frequency.

**OpenDIADS reference**: in OpenDIADS's Runtime, execution of different functions can also be grouped into different threads/tasks:

- Hard real-time tasks (similar to base-thread): I/O reading, state updates
- Control tasks (similar to servo-thread): control algorithms, scheduling
- Non-real-time tasks: logging, diagnostics, network communication

### 7.3 Reference on Componentized Design Philosophy

#### 1. "Integrated Circuit" Design Paradigm

LinuxCNC analogizes software system design to hardware circuit design; this philosophy is worth OpenDIADS drawing on:

- **Standardized interfaces**: all HAL components are exposed through the same Pin/Signal/Function interfaces
- **Composability**: standard components can be combined into complex systems like building blocks
- **Testability**: each component can be tested independently, and signals can be observed in real time

#### 2. Runtime Configuration and Observation

- **halmeter**: display the value of any HAL signal in real time (similar to a digital multimeter)
- **halscope**: real-time oscilloscope, displays signal waveforms
- **halshow**: browse all HAL objects

These tools make system integration and debugging intuitive, similar to hardware engineers' tools.

#### 3. Progressive Complexity Management

- Simple systems: use the StepConf wizard, can be configured in minutes
- Medium systems: manually edit HAL and INI files
- Complex systems: write custom HAL components, kinematics modules, GUI

This progressive complexity management enables LinuxCNC to serve both beginners and experts.

### 7.4 Concrete Suggestions for OpenDIADS Design

1. **HAL signal naming convention**:
   LinuxCNC uses the `component.instance.pin` naming convention (e.g., `motion.0.pos-cmd.0`); OpenDIADS's `component.interface.name` naming convention is conceptually consistent with it, and its hierarchical structure can be borrowed

2. **Separation of threads and functions**:
   LinuxCNC separates "function definition" (Function) and "execution scheduling" (Thread), allowing system integrators to combine freely. OpenDIADS's Runtime scheduler can also adopt a similar design

3. **The importance of observation tools**:
   LinuxCNC's halmeter/halscope is one of the key factors for its success. OpenDIADS's Industrial Debug Bridge should provide similar real-time observation capabilities

4. **Separation of configuration and code**:
   LinuxCNC separates configuration from code via INI + HAL files, allowing users to modify system behavior without compiling code. OpenDIADS's Config Barrier design also reflects this philosophy

5. **Kinematics pluggability**:
   LinuxCNC's kinematics modules are pluggable through standard C function interfaces. OpenDIADS's Simulator module can also adopt a similar pluggable kinematics architecture

### 7.5 Development Lessons of LinuxCNC

#### Lesson 1: The choice of real-time solution affects the entire ecosystem

LinuxCNC was bound to RTAI for a long time, which led to:

- Users had to use a non-mainline Linux kernel (RTAI patch)
- Installation and configuration were extremely complex (BDI CD became necessary)
- Limited hardware platforms (RTAI only supports x86)
- Led to the emergence of the Machinekit branch (due to divergence in real-time solutions)

It was not until the 2.9 series that migration to PREEMPT_RT occurred, a process that took several years.

**OpenDIADS lesson**: the real-time solution should choose mainline-supported technology from the start. PREEMPT_RT is already part of the mainline kernel and is more sustainable than RTAI.

#### Lesson 2: The risk of community fragmentation

The emergence of the Machinekit branch (2014) shows:

- Divergence in technical directions can lead to community fragmentation
- Conservative merge strategies can force innovation to leave
- After the split, neither project could fully realize its potential

**OpenDIADS lesson**: maintain an open governance structure and merge community contributions in a timely manner.

#### Lesson 3: Documentation is the product

One of the key factors for LinuxCNC's success is extremely detailed documentation:

- HAL manual of hundreds of pages, from beginner to advanced configuration
- Each HAL component has a complete man page
- Documentation is crowd-sourced translated into multiple languages via Weblate
- The community forum has accumulated massive configuration cases and troubleshooting experience

**OpenDIADS lesson**: invest in documentation early in the project, treating documentation as part of the product rather than an appendage.

#### Lesson 4: Progressive learning curve

LinuxCNC's design intentionally divides the learning curve into multiple levels:

1. **Use wizard (StepConf/PNCconf)**: basic configuration can be completed without understanding HAL
2. **Modify configuration**: edit INI and HAL files to adjust parameters
3. **Write HAL components**: create custom components to extend the system
4. **Write kinematics**: implement custom machine topologies
5. **Modify kernel**: go deep into LinuxCNC core code

**OpenDIADS lesson**: the design of Studio IDE should also follow progressive complexity -- complete 80% of common tasks via GUI, and support the remaining 20% of deep customization via code API.

---

> **This document is compiled based on public information as of July 2026. Some data (such as optimal performance parameters of specific hardware) may vary depending on the specific configuration. Information marked "to be confirmed" indicates that current public materials are insufficient to determine it; it is recommended to verify from official documentation and community forums.**