# FluidNC — ESP32 CNC Motion Control Firmware

> **Generated**: 2026-07-14
> **References**: GitHub (bdring/FluidNC, GPLv3), wiki.fluidnc.com, DeepWiki, config.yaml examples
> **Current version**: v3.x (continuous releases)

## I. Product Profile

FluidNC is a CNC motion control firmware for the ESP32 platform, developed and maintained by Bart Dring (the creator of Grbl_ESP32). It is the next generation of Grbl_ESP32 — migrated from the C-based single-file Grbl architecture to a C++ object-oriented design, while keeping 100% Grbl G-code compatibility.

### 1.1 Project Background

FluidNC was born from the architectural limits of the original Grbl (the Arduino AVR platform CNC control firmware developed by Sungeon 'Sonny' Jeon). Grbl is a C single-file implementation running on an extremely resource-constrained AVR MCU (8-bit, 2KB RAM, 16MHz), and it hits a ceiling in feature expansion and hardware adaptation.

Bart Dring first created Grbl_ESP32 to port Grbl to the ESP32, then realized a thorough architecture rewrite was needed to fully exploit the ESP32's resources (dual-core 240MHz, 520KB SRAM, WiFi/Bluetooth, rich peripherals). FluidNC was thus born, with a C++ object-oriented design, YAML configuration-file driven operation, WebUI network interface, and a pluggable kinematics system as its core features.

### 1.2 License

FluidNC uses the GPLv3 license (GNU General Public License v3), inherited from Grbl's GPLv3 licensing terms. This means any derivative product using FluidNC must be open source. For commercial embedded applications this is a compliance question that needs a lawyer's assessment. By contrast, SimpleFOC's MIT license is far more permissive.

### 1.3 Target Users

- **CNC hobbyists and makers**: DIY engravers, laser cutters, plasma cutters
- **Small manufacturing businesses**: desktop CNC equipment, prototype validation
- **Educational institutions**: CNC machining teaching platforms, competition equipment
- **Equipment manufacturers**: custom CNC equipment built on FluidNC, offering WebUI and remote-control capability

### 1.4 Positioning Comparison

| Firmware | Platform | License | Architecture | Networking | Kinematics | Axes |
|------|------|--------|------|----------|--------|------|
| FluidNC | ESP32 | GPLv3 | C++ OO + YAML config | WiFi/Bluetooth/WebUI | Pluggable (5 types) | 6 axes, 12 motors |
| Grbl | AVR/STM32 | GPLv3 | C single file | None | Cartesian only | 3 axes |
| GrblHAL | Multi-platform | GPLv3 | C + HAL layer | No native | Pluggable | 6 axes |
| grblHAL-ESP32 | ESP32 | GPLv3 | C + HAL layer | Limited | Pluggable | 6 axes |
| LinuxCNC | x86/ARM | GPLv2 | Linux RTOS | Full | Full | 9 axes |

## II. Technical Features

### 2.1 System Architecture

FluidNC uses an object-oriented layered architecture; the main layers are:

```
┌──────────────────────────────────────┐
│          WebUI (ESP3D WebUI)         │  Browser/phone control
├──────────────────────────────────────┤
│          G-Code Parser               │  RS274/NGC standard parsing
├──────────────────────────────────────┤
│          Motion Control              │  mc_linear/mc_arc/mc_probe
├──────────────────────────────────────┤
│          Kinematics Transform        │  Cartesian/CoreXY/Delta/WallPlotter
├──────────────────────────────────────┤
│          Trajectory Planner          │  jerk/velocity/acceleration planning
├──────────────────────────────────────┤
│          Stepping Engine             │  RMT/Timed/I2S_STATIC/I2S_STREAM
├──────────────────────────────────────┤
│          Motor Drivers               │  StepStick/TMC2209/TMC2130, etc.
├──────────────────────────────────────┤
│          Hardware Abstraction Layer  │  ESP32 GPIO/Timer/RMT/I2S
└──────────────────────────────────────┘
```

Each layer is cleanly isolated by C++ class boundaries, and the implementation can be switched in the YAML configuration file.

### 2.2 Configuration-File Driven Design

FluidNC's most essential innovation is the move from "compile-time configuration" to "runtime configuration". Traditional Grbl requires editing config.h and recompiling, whereas FluidNC uses a YAML configuration file to describe the whole machine:

```yaml
name: "My CNC Machine"
board: "ESP32 Dev Controller V4"

stepping:
  engine: RMT
  idle_ms: 250
  pulse_us: 2
  dir_delay_us: 1

axes:
  shared_stepper_disable_pin: gpio.13:low
  x:
    steps_per_mm: 800
    max_rate_mm_per_min: 2000
    acceleration_mm_per_sec2: 25
    max_travel_mm: 1000
    homing:
      cycle: 2
      mpos_mm: 10
    motor0:
      limit_all_pin: gpio.17:low:pu
      stepstick:
        direction_pin: gpio.14
        step_pin: gpio.12

  y: ...
  z: ...
```

The configuration file is uploaded to the ESP32 Flash via USB/Serial or WiFi, with no firmware recompilation needed. This design lets FluidNC be released precompiled: the user only writes a configuration file to adapt any machine.

### 2.3 Kinematics System

FluidNC supports a pluggable kinematics transform system. The `KinematicSystem` virtual base class defines the standard interface, and the concrete implementations include:

- **Cartesian**: standard XYZ orthogonal coordinates, each axis driven independently
- **CoreXY**: two motors drive the XY plane; diagonal motion needs the two motors to coordinate
- **CoreXZ**: the XZ-plane variant of CoreXY
- **Delta**: parallel-arm kinematics (3 axes or more), complex nonlinear transforms
- **WallPlotter**: wall plotter kinematics (two motors positioned via cords)

The kinematics transform happens at the mapping stage from Cartesian coordinates to motor coordinates. The `kinematics->cartesian_to_motors()` function performs the transform at execution time, while motion trajectory planning (Planner) works in a unified planning layer that is unaware of the specific kinematics type.

### 2.4 Trajectory Planner (Planner)

FluidNC's Planner inherits Grbl's classic planning algorithm but makes important enhancements. The Planner core logic lives in `PlanBufferer.cpp`, and the flow includes:

**1. Line-segment buffer management**: The Planner maintains a ring buffer (`plan_block_t block_buffer[]`), where each block represents one motion line segment. A block carries step counts, direction bits, acceleration limits, velocity limits and similar information.

**2. Jerk/velocity planning**: The Planner implements a "look-ahead" algorithm that pre-reads several motion segments and computes the maximum permitted corner speed at each junction. The core algorithm is based on a centripetal-acceleration approximation:
- `junction_cos_theta` computes the angle between two motion segments
- 0° angle (straight line): use the minimum junction speed
- 180° angle (reversal): infinite junction speed
- General angle: `Vmax = sqrt(acceleration * junction_deviation * sin(θ/2) / (1 - sin(θ/2)))`

**3. Acceleration/deceleration profile**: `plan_compute_profile_parameters()` computes the acceleration, cruise and deceleration phases of each motion block. Trapezoidal velocity profiles are supported.

**4. Planner Recalculate**: When a new motion block is added to the buffer, the junction speeds of all blocks in the buffer are automatically recomputed. This is the key algorithm of the Grbl lineage — scanning back and forth through the buffer ensures the acceleration constraint is satisfied at every junction.

### 2.5 Stepping Engine

FluidNC provides four switchable stepping engines, each exploiting a different ESP32 hardware peripheral:

**Timed Engine** (simplest):
- Direct GPIO manipulation + spin-loop delay
- No hardware offload, high CPU utilization
- Suitable for: low pulse frequencies (<50kHz)

**RMT Engine** (default, recommended):
- Uses the ESP32's RMT (Remote Control) peripheral to generate precise pulse timing
- RMT channels handle pulse width and spacing in hardware, so the CPU does not need to wait
- Suitable for: most CNC applications (50-200kHz)

**I2S_STATIC Engine** (high performance):
- Uses the I2S peripheral to output in parallel to GPIO
- Fixed-buffer mode, suitable for a stable pulse rate
- Suitable for: applications that need a high pulse rate but no step packets

**I2S_STREAM Engine** (highest performance):
- Uses the I2S peripheral to stream step data packets
- Continuous data-stream mode, highest pulse rate
- Suitable for: high-speed machining (>200kHz)

The stepping system uses a 20MHz hardware timer (`fStepperTimer`); the `Stepping::step()` function receives the axis bitmask and direction bits and generates precise step pulses.

### 2.6 Communication and Networking

FluidNC's communication capability far exceeds traditional Grbl's serial protocol:

**Serial channels (Channel)**:
- USB/Serial channel: traditional serial communication
- WiFi channel: TCP socket connection (port 23, telnet style)
- Bluetooth channel: SPP (Serial Port Profile)
- All channels share the same G-code execution pipeline

**Channels system**: FluidNC introduced the abstract Channel concept, decoupling communication channels from protocol handling. Each Channel has its own input buffer, realtime command handling and output callback. This means whether G-code arrives via serial, WiFi or Bluetooth, the execution path is exactly the same.

**WebUI (ESP3D-WebUI)**:
- A web interface built into the ESP32 Flash
- Accessed via WiFi AP or STA mode
- Features: file upload, G-code sending, position status monitoring, feed/speed override control, manual jogging
- Responsive design, adapting to PC/phone/tablet
- Based on the luc-github/ESP3D-WEBUI project

**SD card support**:
- Stream G-code files directly from the SD card
- Independent SD card access paths for the serial/WiFi channels
- Supports the `M21`/`M22` mount/unmount commands
- `$sd/` directory browsing commands

### 2.7 G-Code Parser

FluidNC implements a complete RS274/NGC G-code standard parser:

**Two-phase execution model**:
1. Parse phase (Phase 1): `collapseGCode()` preprocessing (strip spaces and comments) → word parsing (letter-address format) → modal group validation
2. Execute phase (Phase 2): non-modal commands → modal update → motion → I/O → parameter assignment

**Modal system**: The parser maintains `gc_state` (persistent state) and `gc_block` (temporary block). Modal groups include: motion mode (G0/G1/G2/G3/G38/G80), plane selection (G17/G18/G19), distance mode (G90/G91), feed mode (G93/G94/G95), and so on.

**Coordinate systems**:
- Machine Coordinates: physical axis positions
- Work Coordinates: six work coordinate systems G54-G59
- G92 offset: temporary zero offset
- TLO (Tool Length Offset): tool length compensation

**Parameters and expressions**:
- Supports `#` parameters (system parameters: position, feed rate, tool information)
- Supports `[...]` expressions (arithmetic operations, function calls)
- Deferred assignment: parameters are updated after the motion completes

### 2.8 Main Loop and Execution Flow

The execution order of FluidNC's main loop:

```
1. protocol_auto_cycle_start() —— auto-start motion (when the Planner buffer is non-empty)
2. protocol_execute_realtime() —— handle realtime commands (feed hold, emergency stop, etc.)
3. mc_dwell() —— dwell proxy
4. gc_execute_line() —— parse and execute a G-code line
5. Probe monitoring —— probe trigger detection
6. SD card streaming —— the next line of the SD card file
7. WiFi/Bluetooth channel polling —— data reception on the network channels
```

Key design point: realtime commands are handled via interrupts or a separate timer, and do not depend on the main loop's responsiveness. The `protocol_execute_realtime()` function checks the `sys.realtime_request` bitmap and handles realtime operations such as feed hold, resume, emergency stop and speed override.

### 2.9 Hardware Abstraction and Machine Configuration

FluidNC's hardware configuration is managed by the `MachineConfig` class, covering the following aspects:

**GPIO pin configuration**:
- Step/direction pins
- Limit switches (positive/negative/shared)
- Probe pin
- Coolant control (M8/M9)
- Spindle control (PWM/relay/VFD)
- Enable signal

**Limit switches and homing**:
- Supports positive, negative or dual-end limits
- limit_all_pin: shared pin for dual-end limits (saves pins, but the triggered end cannot be determined)
- Separate limit_pos_pin/limit_neg_pin: distinguishes the positive and negative triggered ends
- Multi-axis same-cycle homing (axes with the same cycle number move at the same time)
- Supports two-stage homing: seek first, then slow feed to the exact position

**Spindle control**:
- PWM control (output via gpio.pwm)
- VFD (variable frequency drive) control (via the RS485 Modbus protocol)
- Speed synchronization supported

**Coolant and auxiliary I/O**:
- Coolant pump (M8 on/M9 off)
- Relay output
- Custom M-code mapping



### 2.10 Realtime Command Handling

FluidNC's realtime command system is the key guarantee of CNC firmware safety. Like traditional Grbl, FluidNC uses specific ASCII characters to transmit realtime commands out-of-band within the G-code stream:

| Character | Function | Priority |
|------|------|--------|
| `~` (0x7E) | Cycle Start / Resume | High |
| `!` (0x21) | Feed Hold | High |
| Ctrl+X (0x24) | Emergency stop (Kill / Reset) | Highest |
| Ctrl+C (0x03) | Reset | Highest |
| `?` (0x3F) | Status query | Low |

Realtime commands bypass the G-code parser; they are extracted directly from the serial buffer and handled by `protocol_execute_realtime()`. Feed Hold and Cycle Start share one mutually exclusive state machine: in Feed Hold the Planner decelerates to a stop but does not clear the buffer (resumable); on Kill it stops immediately and clears all buffers (not resumable).

### 2.11 Feed Rate Control

FluidNC supports several feed rate modes, meeting different machining-strategy needs:

**G93 (Inverse Time Mode)**: inverse time mode, where the feed rate is defined as the reciprocal time to complete the whole motion segment (a fraction of a minute). In multi-axis coordinated motion this mode must ensure all axes reach the endpoint simultaneously.

**G94 (Units per Minute Mode)**: feed per minute (default). The F value is in mm/min or inches/min. This is the most common feed rate mode.

**G95 (Units per Revolution Mode)**: feed per revolution. The F value is in mm/rev, and the feed rate is tied to the spindle speed. Suitable for lathe machining.

**Feed override**: the feed rate override can be adjusted in real time within 1%-200% via the WebUI or serial commands. The hardware timer realizes the override by adjusting the time parameters in the Planner blocks, with no trajectory recomputation needed.

### 2.12 Spindle Synchronization and Speed Control

Spindle control is one of FluidNC's core capabilities:

**PWM spindle control**: outputs a PWM signal via GPIO to the spindle drive interface. PWM frequency, duty cycle and linearization curve are configurable. M3 starts (clockwise), M4 starts (counter-clockwise), M5 stops.

**VFD control**: controls the variable frequency drive via the RS485 interface using the Modbus RTU protocol. baud rate, Modbus ID and register addresses are configurable. Speed synchronization is implemented — when M3 S10000 sets 10000rpm, FluidNC sends the setpoint to the VFD over RS485.

**Laser power control**: in laser mode, spindle speed control is remapped to laser power control. M4 implements "dynamic power mode" in lasers — laser power automatically adjusts with the feed speed, keeping a constant energy density. This mode is essential for laser engraving and cutting.

**Speed override**: like the feed rate, the spindle speed also supports realtime override adjustment. The WebUI provides slider control, adjustable within 50%-200%.

### 2.13 SD Card File Streaming

FluidNC's SD card handling is a carefully designed data-stream system:

**File reading flow**:
1. `$sd/` command family (file list, select, status)
2. `M21` mounts the SD card, `M22` unmounts it
3. `~` (Cycle Start) begins executing the current file on the SD card
4. The file is read line by line and parsed and executed line by line
5. Execution stops on emergency stop or at end of file

**Handling concurrent SD card and network access**: FluidNC handled the SD card access conflict problem — race conditions could occur when the WebUI and the Pendant (handwheel panel) accessed the SD card at the same time. Mitch Bradley fixed this (#1676), using a mutex to ensure only one accessor at a time.

**Buffer flow control**: while an SD card file is executing, if the Planner buffer is full, the system waits for free space before continuing to read. This back-pressure mechanism prevents buffer overflow.

### 2.14 Multi-Axis Coordinated Motion and Interpolation

FluidNC's interpolation algorithms support:

**Linear interpolation (G0/G1)**: multi-axis synchronized linear motion. The Planner computes the steps each axis requires, and the stepping engine ensures all axes reach the target position simultaneously.

**Arc interpolation (G2/G3)**: circles and helices are approximated by micro line segments. Arcs are performed in the XY, XZ and YZ planes, and radius interpolation is based on center coordinates (IJK) or radius (R).

**Exact stop and continuous path**:
- G61 (Exact Stop): stops exactly at the end of each motion segment, suitable for sharp corners
- G61.1 (Exact Path): runs along the exact path without cutting corners
- G64 (Continuous Mode): allows smooth transitions at corners, closer to the programmed path but possibly rounding sharp corners

### 2.15 Hardware Timers and Interrupt System

FluidNC's timer system is the core of its realtime performance:

**Step timer**: a 20MHz hardware timer; each tick drives the stepping state machine. The timer period is dynamically adjusted according to the required step rate. The `Stepping::step()` function runs as an ISR in the timer context.

**Interrupt priorities**:
1. Step timer ISR (highest priority, microsecond-level period)
2. Realtime command handling (characters from the serial port are flagged in the interrupt)
3. Probe input ISR (triggered immediately on pin level changes)
4. Main loop (lowest priority, handling G-code parsing and other non-realtime tasks)

**Hardware timing management of the RMT peripheral**: the RMT engine uses the ESP32's RMT peripheral to generate high-speed pulse trains. RMT channels have dedicated clocks and counters, and can produce precise pulse widths and spacings without occupying the CPU.

### 2.16 POSIX Build Target

A notable technical feature is FluidNC's POSIX build target (`build posix`), which allows FluidNC to be compiled and run in a standard Linux environment. This target was implemented by @MitchBradley (#1664), primarily for integration testing and development debugging.

The significance of the POSIX build target:
- Core logic such as G-code parsing, Planner algorithms and configuration loading can be tested without ESP32 hardware
- FluidNC's unit tests can be integrated into CI/CD
- It provides a direct reference for the design of the OpenDIADS Simulator — running the same control logic in simulation mode

## III. Feature Overview


### 3.1 Installation and Configuration Flow

FluidNC's deployment flow is extremely simple: the user does not need to compile firmware, only two steps:

**Step one: install the firmware**. Use the FluidNC install script (install.sh/install.bat) to upload the precompiled binary to the ESP32 via USB/Serial. The firmware precompiles all features, with no per-machine custom compilation needed.

**Step two: write the configuration file**. Create a YAML configuration file (such as `machine.yaml`) describing the machine's hardware topology — axis count, step/direction pins, limit switches, spindle type, travel range, acceleration parameters, etc. Upload the configuration file to the ESP32 Flash via the USB serial port or WiFi.

**Configuration validation**: FluidNC parses the YAML configuration at startup. If the configuration is wrong, it outputs detailed error information identifying the problem.

### 3.2 WebUI Remote Control

FluidNC's WebUI is one of its most competitive features:

- **WiFi AP mode**: the ESP32 creates a WiFi hotspot that a phone/computer connects to directly
- **WiFi STA mode**: the ESP32 connects to an existing network and is accessed via IP address
- **Web interface features**: G-code sending panel, realtime position monitoring, feed/spindle override control, manual jogging, file manager (upload/download/delete), configuration file editor
- **Security**: configurable WiFi password and WebUI access password

### 3.3 Probe Cycle

FluidNC implements the G38.x probing cycle for automatically measuring workpiece positions:

1. Synchronization: wait for the Planner buffer to empty
2. Initial state check: ensure the probe is not triggered
3. Motion queue: add the probing motion to the Planner via `mc_linear()`
4. Monitoring: the `probing` flag continuously monitors the probe input during the motion
5. Trigger stop: when the probe is triggered, motion stops immediately and the position is recorded
6. Optional offset: the triggered coordinates are offset to the specified work coordinate system

The probe interrupt is handled by the stepping ISR, ensuring a realtime response. The `probe_steps[]` array holds the exact position at the trigger instant.

### 3.4 Arc Interpolation

Arc (G2/G3) and helical interpolation are implemented by the `mc_arc()` function:

- The arc is decomposed into tiny straight segments (micro-segment approximation)
- The micro segments are trajectory-planned by the standard Planner
- XY/XZ/YZ plane selection is supported (G17/G18/G19)
- Both arc definition methods are supported: IJK (center coordinates) and R (radius)

### 3.5 Jog Mode

Jogging is used for manual control:

- Triggered via WebUI buttons or the serial `$J=` command
- Supports continuous jogging (continuous motion) and incremental jogging (fixed distance)
- The jog motion queue shares the Planner buffer with G-code motion
- Jog cancel: stops immediately on a new command or when the button is released

### 3.6 Homing Cycle

Homing is the safety prerequisite of CNC machining:

- Supports single-axis homing (`$HX` homes the X axis) and multi-axis same-cycle homing (`$H`)
- Two-stage homing: first seek the limit switch at high speed, then feed to the exact position at low speed
- The `pulloff_mm` parameter controls the pull-off distance after contacting the switch
- The `mpos_mm` parameter sets the machine coordinate position after homing
- Travel search limit = `seek_scaler * max_travel_mm`
- Any motion command is forbidden before homing (sends Alarm: Unhomed)

### 3.7 Tool and Spindle Management

FluidNC supports tool management from simple to complex:

- Single spindle: PWM or relay control, supporting M3/M4/M5
- Multiple tools: tool changing via the M6 command, supporting a tool magazine
- VFD: RS485 control, supporting speed synchronization
- Laser mode: laser power automatically adjusts with speed (M4 dynamic power mode)
- Mixed tool types: one machine can be configured with a laser cutting head and a spindle at the same time

### 3.8 Macros and Custom M Codes

FluidNC supports defining custom M codes through the configuration file:

```yaml
macros:
  m100: "G90 G0 X0 Y0"        # Custom M100: return to origin
  m101: "M3 S10000 G4 P2000"  # Custom M101: start spindle for 10 seconds
```

Custom macros can extend machine functionality without modifying the firmware, such as automatic tool-change sequences, table swapping, probe measurement sequences, etc.

### 3.9 File System

- Internal Flash file system (SPIFFS): stores configuration files and WebUI files
- SD card file system: stores G-code files
- Supports file listing ($sd/list), upload, download, delete
- Supports streaming G-code files directly from the SD card
- Auto-completion for serial commands (Tab key)

## IV. Current Status and Ecosystem

### 4.1 Project Activity

FluidNC is led by Bart Dring, with core contributors including Mitch Bradley (many bug fixes and POSIX build support). The GitHub repository `bdring/FluidNC` has over 5k stars and continuously releases new versions.

Key contribution areas:
- @MitchBradley: WebUI load problem fixes, SD card access conflict fix, exception decoding, POSIX build target, JSON encoding fix, serial auto-completion feature, VFD speed sync fix
- Discord community: active development and user discussion

### 4.2 Hardware Ecosystem

FluidNC supports a variety of ESP32 development boards and CNC control boards:

**Official reference hardware**:
- ESP32 Dev Controller V4: the reference control board designed by Bart Dring
- 6-pack: 6-axis control board
- S3 series: ESP32-S3 support (USB Host functionality)

**Supported drivers**:
- StepStick (classic A4988/DRV8825)
- TMC2209/TMC2130 (silent drivers, with StallGuard support)
- Trinamic series (TMC5160 and other high-performance drivers)

**Supported ESP32 variants**:
- ESP32 (standard): WiFi+Bluetooth
- ESP32-S2: USB OTG
- ESP32-S3: USB OTG + higher performance + native USB Host

### 4.3 Documentation and Community

- Official Wiki: wiki.fluidnc.com (detailed configuration reference and guides)
- Configuration file examples: bdring/fluidnc-config-files repository (official and community-contributed configuration templates)
- Discord server: development and user communication
- G-code sender compatibility: compatible with standard Grbl senders such as Candle, UGS and LaserGRBL

### 4.4 License and Commercial Use

The GPLv3 license restricts closed-source commercial use. If a company develops a product based on FluidNC, the derivative firmware must be open source. This contrasts with the MIT-licensed SimpleFOC. But for CNC equipment manufacturers, GPLv3 is usually acceptable — open-sourcing the control firmware does not affect the machine design patents and brand value.

### 4.5 Comparison with Competitors

| Feature | FluidNC | Grbl | GrblHAL | LinuxCNC | MotionController (RMC) |
|------|---------|------|---------|----------|----------------------|
| Platform | ESP32 | AVR/STM32 | Multi-platform | x86/ARM | Pi+FPGA |
| Axes | 6 axes, 12 motors | 3 axes | 6 axes | 9 axes | 4 axes |
| Networking | WiFi/Bluetooth/WebUI | None | No native | Full | Ethernet |
| Configuration | YAML at runtime | Compile time | Compile time | HAL/RTL | FPGA firmware |
| Kinematics | 5 types (pluggable) | Cartesian | Pluggable | Full | Cartesian |
| Stepping engine | RMT/I2S/timer | Timer | Timer | N/A (servo) | FPGA |
| Real-time | Bare-metal priority | Bare-metal AVR | Bare metal | RT-PREEMPT | Hardware real-time |
| Community | 5k+ stars | 15k+ stars | 2k+ stars | Long-established | Niche |
| License | GPLv3 | GPLv3 | GPLv3 | GPLv2 | Closed source (to be confirmed) |
| Deployment | Script install + config | Compile and flash | Compile and flash | Full Linux | Pi image |



### 4.6 Community Contributions and Core Developers

FluidNC's core development team:

**Bart Dring** (project founder): creator of Grbl_ESP32 and FluidNC, with a hardware engineering background; designed the ESP32 Dev Controller V4 reference board. Responsible for core architecture design and the hardware reference platform.

**Mitch Bradley**: FluidNC's most important community contributor, dedicated to bug fixes and feature enhancements. His contribution scope includes: WebUI load problem fixes, SD card access conflict fix, exception decoding feature, POSIX build target, JSON encoding problem fix, VFD speed sync fix, serial Tab auto-completion feature. Mitch's contribution style is "fix the root cause, not the symptom" — each fix solves a class of problems rather than a single bug.

### 4.7 Hardware Compatibility Matrix

FluidNC has been validated on a broad range of hardware configurations:

**ESP32 development boards**:
- Espressif ESP32-DevKitC (standard development board)
- ESP32-S3-DevKitC (USB Host functionality)
- ESP32-Saola-1 (ESP32-S2 evaluation board)

**CNC control boards**:
- ESP32 Dev Controller V4 (designed by Bart Dring)
- ESP32 6-pack (6-axis control board)
- Various custom boards designed by the community

**Stepping drivers**:
- Standard StepStick (A4988/DRV8825 etc.)
- TMC2209/TMC2225 (UART mode, silent drivers)
- TMC2130/TMC5160 (SPI mode, StallGuard stall detection)
- Trinamic series: supporting various Trinamic driver chips

**Spindle types**:
- PWM DC spindle (MOSFET drive)
- VFD spindle (RS485 Modbus protocol)
- Laser module (PWM power control)
- Relay switching (three-phase/single-phase)

**Limit/probe**:
- Mechanical limit switch (NC/NO configuration)
- Hall-effect sensor
- Optical proximity switch
- Contact probe (Z-axis tool setting/workpiece alignment)

### 4.8 Typical Application Cases

**Case 1: Desktop engraver (3 axes, NEMA17 stepper motors)**
- Configuration: ESP32 Dev Controller + 3 StepStick A4988 + 3 NEMA17 motors
- Features: WiFi WebUI control, SD card offline machining
- Characteristics: simple YAML configuration (~50 lines), no compilation needed

**Case 2: Laser cutter (2 axes, CoreXY kinematics)**
- Configuration: ESP32-S3 + TMC2209 silent drivers + 40W CO2 laser tube
- Features: WebUI control of laser power, dynamic power mode
- Characteristics: CoreXY kinematics configuration, laser PWM frequency optimization

**Case 3: Plasma cutter (3 axes, THC height control)**
- Configuration: ESP32 + TMC5160 high-current drivers + plasma power supply
- Features: arc-voltage height control, kerf compensation
- Characteristics: needs an additional analog input channel

**Case 4: Multi-tool combined machine (laser + spindle + rotary axis)**
- Configuration: ESP32 + 6pack control board + 1500W spindle + laser module + rotary axis
- Features: automatic tool-change macros, M6 tool-change sequence
- Characteristics: multi-tool macro management, configuration file ~200 lines
## V. Market Positioning

### 5.1 Target Market

- **Education/maker CNC**: desktop engravers, laser cutters, 3D printers (the most mainstream market)
- **Small manufacturing**: prototype machining, small-batch production, signage making
- **IoT CNC**: remote monitoring and operation using WiFi/WebUI
- **Professional equipment OEM**: laser cutter brands, plasma cutter manufacturers

### 5.2 Competitive Advantages

- **Extremely simple deployment**: precompiled firmware + YAML configuration file, no compilation toolchain needed. From zero to machining in only 15 minutes
- **Network native**: WiFi and WebUI are the biggest differentiators between FluidNC and all traditional Grbl firmware
- **Flexible configuration**: the YAML configuration file lets the same firmware adapt to different machines
- **Architectural extensibility**: the C++ object-oriented design makes it easy to add new kinematics, stepping engines and hardware drivers
- **Grbl compatibility**: maintains 100% Grbl G-code protocol compatibility; all G-code senders work plug-and-play
- **Performance advantage**: the ESP32's dual-core 240MHz provides far more compute than AVR and STM32F1

### 5.3 Limitations

- **Real-time ceiling**: the ESP32 has no hardware real-time unit; step output precision is affected by interrupt latency
- **GPIO count limit**: the ESP32's GPIO pin count limits applications needing large numbers of I/O
- **Power limit**: weak direct drive capability; external stepper drivers are required
- **No closed-loop control**: servo closed loop is not supported; not suitable for high-precision applications
- **GPLv3 restriction**: commercial closed-source use is restricted
- **Limited kinematics count**: compared with LinuxCNC (full 9-axis support and various parallel/serial kinematics), FluidNC's kinematics choices are limited

## VI. Product Characteristics

### 6.1 Configuration-File Driven — the "No Compilation" Philosophy

FluidNC moved CNC firmware configuration from "compile time" to "runtime", a direct response to the biggest pain point of the Grbl era. Users no longer need to install the Arduino IDE, set up a build environment, edit config.h and re-flash. Upload the firmware once, then describe the machine characteristics through a YAML file. This design pattern drastically lowers the barrier to using CNC firmware.

### 6.2 Native WebUI — Machine as a Service

FluidNC embeds a web server in the ESP32, making every FluidNC machine essentially a networked device with a WebUI. Users can control the machine from a phone, tablet or computer browser, with no dedicated G-code sender software needed. This "Machine as a Service" model is becoming widespread in industry (such as Siemens Sinumerik ONE); FluidNC brought it to the desktop-level market.

### 6.3 Pluggable Stepping Engines

The four-stepping-engine design shows FluidNC's deep exploitation of ESP32 hardware peripherals. From simple GPIO spinning (Timed) to RMT hardware offload to I2S high-speed streaming, users can pick the engine best suited to the motor's step frequency requirement. This hardware-acceleration design is worth learning from in embedded firmware.

### 6.4 Kinematics System Abstraction

Through the `KinematicSystem` virtual base class, FluidNC separates coordinate transformation from trajectory planning. This design means adding a new kinematics type (such as SCARA or five-axis coordinated motion) only requires inheriting the interface and implementing the `cartesian_to_motors()` function. The 5 kinematics currently supported cover most desktop-level CNC applications, but the architecture design supports unlimited extension.

### 6.5 Channels — Unified Communication Abstraction

FluidNC's Channel system wraps serial/WiFi/Bluetooth/SD card as unified input sources. This design goes beyond the communication architectures of traditional Grbl (serial only) and LinuxCNC (serial + network via middleware). Each Channel independently handles input, realtime commands and the output stream, while the G-code execution pipeline is fully transparent.

### 6.6 Probe ISR Synchronization

Probe events are detected directly by the stepping ISR (interrupt service routine), not by main-loop polling. This guarantees low latency (microsecond level) for probe triggering, which is critical for high-precision probing operations (such as workpiece alignment and tool length measurement). The probe position is recorded precisely at the trigger instant, unaffected by main-loop latency.

## VII. Reference Value for OpenDIADS

### 7.1 Lessons from the Configuration-File Driven Design

FluidNC's YAML configuration-driven design provides a direct reference for OpenDIADS's configuration-format decision (D24: develop with YAML + FlatBuffers at runtime):

- **Runtime configuration feasibility proven**: FluidNC proved that parsing YAML configuration at runtime on a resource-constrained MCU like the ESP32 is entirely feasible
- **Configuration hot update**: FluidNC supports updating the configuration file via WiFi — OpenDIADS's Config Barrier (D17) can reference this pattern
- **Error feedback**: FluidNC outputs detailed error information on a configuration parse error, which is a useful reference for OpenDIADS's YAML→FlatBuffers compilation error handling

Configuration design principles OpenDIADS can borrow:
1. The configuration file is a "machine description", not "code configuration"
2. Separate the user interface from implementation details (YAML configuration is user-friendly, FlatBuffers is runtime-friendly)
3. Configuration validation runs at load time, with errors exposed immediately

### 7.2 Reference for the Communication Architecture

FluidNC's Channel system provides a reference for the design of OpenDIADS's HAL communication primitives (Signal/StreamChannel/RPC):

- **Unified abstraction**: FluidNC unifies serial, WiFi, Bluetooth and SD card as Channels — exactly the design goal of OpenDIADS's amw middleware (D11)
- **Multiple input sources active at the same time**: FluidNC supports all Channels working simultaneously — OpenDIADS's StreamChannel should support similar multi-source writing
- **Realtime command channel**: FluidNC handles realtime commands via interrupts rather than main-loop polling — OpenDIADS's RT data plane (D16) needs similar priority separation

### 7.3 Hardware Acceleration Patterns of the Stepping Engines

FluidNC's four stepping engines demonstrate the "hardware abstraction + replaceable implementation" design pattern, which is exactly the core idea of OpenDIADS's HAL design:

- **RMT engine = hardware offload mode**: a dedicated peripheral handles precise timing, freeing the CPU to focus on compute tasks — similar to OpenDIADS's amw transport-layer abstraction
- **I2S_STREAM engine = high-performance mode**: uses a high-speed peripheral for streaming output — corresponds to OpenDIADS's amw_zenoh high-performance implementation
- **Timed engine = compatibility mode**: pure GPIO implementation, no special hardware needed — corresponds to OpenDIADS's amw_inproc simple implementation

OpenDIADS's HAL can draw design ideas from this "multiple implementations, unified interface" pattern.

### 7.4 Real-Time Behavior and Motion Control

FluidNC achieves hard-realtime-responsive step output under a hybrid main-loop+ISR mode, which provides a reference for OpenDIADS's RT scheduling (D13):

- **ISR handles time-critical operations**: time-critical operations such as step pulses and probe triggering are handled in the ISR
- **Main loop handles non-critical operations**: G-code parsing, configuration management, etc. run at background priority
- **Realtime command bitmap**: fast global state communication via the `sys.realtime_request` bitmap

OpenDIADS's RT scheduling can borrow this priority-separation pattern, but needs to be strengthened to SCHED_FIFO level (D37) to meet hard-realtime requirements.

### 7.5 Reference for the Trajectory Planning Algorithm

FluidNC's Planner algorithm has direct reference value for OpenDIADS Runtime's motion control module:

- **Look-ahead algorithm**: computes the optimal corner speed by pre-reading several motion segments — OpenDIADS's RT motion control needs a similar algorithm
- **Centripetal acceleration approximation**: implements complex jerk control with a simple mathematical formula — under realtime constraints, simple algorithms are more reliable than complex ones
- **Planner recalculation**: automatically recomputes all junctions when a new segment is added — ensures global constraint consistency

OpenDIADS's Runtime motion control module can port FluidNC's Planner algorithm as a reference implementation.

### 7.6 Architectural Lessons from the Kinematics System

FluidNC's `KinematicSystem` abstraction provides a reference for OpenDIADS's machine-model design:

- **Separation of coordinate transformation and motion planning**: kinematics is only responsible for coordinate transformation and does not participate in trajectory planning — a low-coupling design
- **Kinematics selected via the configuration file**: no compile-time configuration needed — OpenDIADS's Config Barrier can consider a similar design
- **Simple interface**: a single interface `cartesian_to_motors()` covers all kinematics types

OpenDIADS's HAL Device Object model can reference this "define a small set of standard interfaces, support diverse implementations" design pattern.

### 7.7 Reference of the WebUI for OpenDIADS Studio

FluidNC's WebUI implementation provides a reference for OpenDIADS Studio (D21: Tauri + React + TypeScript):

- **Embedded web server**: the ESP32 runs a web server providing the machine control interface — OpenDIADS's Studio can communicate with the Runtime via WebSocket
- **Realtime status update**: the WebUI uses AJAX/WebSocket for realtime updates of position and status
- **Responsive design**: one UI adapts to PC/phone/tablet

OpenDIADS Studio's early prototype may not need a full desktop application — FluidNC's pattern proves that a web interface is enough to provide 90% of the functionality.

### 7.8 Reference for the OpenDIADS Simulator

FluidNC's POSIX build target (contributed by Mitch Bradley) supports running FluidNC on Linux for integration testing — providing a direct reference for the OpenDIADS Simulator:

- **Simulator architecture**: FluidNC's POSIX target can run the planner and G-code parser without hardware
- **OpenDIADS Simulator can**: run the same HAL protocol stack in simulation mode, validating control logic without real hardware
- **G-code simulation**: FluidNC's `$C` G-code check mode validates G-code correctness without executing motion

### 7.9 Limitations and Warnings

1. **ESP32 platform limitation**: FluidNC is tied to the ESP32 platform and cannot migrate to other MCUs/MPUs. OpenDIADS's HAL must stay platform-independent.

2. **No safety**: FluidNC has no functional-safety features. OpenDIADS must consider IEC 61508 compatibility from the start of design.

3. **GPLv3 vs MIT**: FluidNC's GPLv3 restricts the commercial ecosystem. OpenDIADS's licensing strategy needs to balance openness and commercialization.

4. **No closed-loop control**: FluidNC supports only open-loop stepper control. OpenDIADS must support both open-loop steppers and closed-loop servos.

5. **Multi-language support**: FluidNC is entirely within the C++/ESP-IDF/Arduino ecosystem. OpenDIADS must support multiple languages (D19).



### 7.10 Summary: FluidNC's Overall Value to OpenDIADS

FluidNC represents the evolution of CNC control firmware from Grbl's "compile-time configuration" to "runtime configuration". Its most core contribution is proving that, on a resource-constrained embedded platform, an object-oriented architecture, YAML configuration, a web interface and pluggable hardware abstraction can all be achieved at the same time without sacrificing realtime performance.

For OpenDIADS, FluidNC's core reference value lies in:
1. The configuration-file driven design pattern — consistent with OpenDIADS's D24 decision direction
2. Unified communication abstraction (Channels) — consistent with OpenDIADS's amw middleware design idea
3. Pluggable stepping engines — consistent with OpenDIADS's HAL multiple-implementation strategy
4. Kinematics abstraction — provides a reference for OpenDIADS's machine-model design
5. Trajectory planning algorithm — can be ported directly to OpenDIADS Runtime
6. WebUI pattern — provides a reference for OpenDIADS Studio's early prototype


### 7.11 Detailed Mapping from FluidNC to the OpenDIADS HAL

Mapping FluidNC's constituent subsystems onto OpenDIADS's HAL conceptual system makes the reference value clearer:

| FluidNC subsystem | FluidNC function | OpenDIADS counterpart | Mapping reference |
|---------------|-------------|-------------|----------|
| Stepping Engine | RMT/Timed/I2S step pulse generation | amw transport layer (D11) | hardware offload + software fallback multi-implementation strategy |
| MotionControl mc_linear() | Cartesian linear motion | HAL RPC Action | RPC interface of the motion control channel |
| Planner plan_buffer_line() | trajectory planning and look-ahead | RT-Scheduler (D13) | realtime scheduling + constraint satisfaction |
| Kinematics cartesian_to_motors() | coordinate transformation | HAL Signal | sensor data transformation chain |
| GCode Parser gc_execute_line() | G-code parse and execute | ST Compiler (D22) | IEC 61131-3 ST language parsing |
| Channel communication abstraction | unified input/output source | HAL StreamChannel | multi-source data input |
| Machine Config YAML | machine description configuration file | Config YAML (D24) | development-phase configuration format |
| WebUI ESP3D | browser control interface | Studio IDE (D21) | Tauri+React debug panel |
| Channel realtime commands | out-of-band realtime command handling | RPC realtime plane (D16) | priority-tiered communication plane |

This mapping table can serve as a cross-reference index for the OpenDIADS reference documentation.

### 7.12 Reference for the OpenDIADS Runtime Motion Control Module

The OpenDIADS Runtime motion control module is one of the core components of Phase 1 (D34: hal-core driven parallelism). FluidNC's Planner algorithm can be reused directly:

**Planner porting points**:
1. Rust port of the `plan_buffer_line()` algorithm — the look-ahead algorithm and jerk planning can be translated directly to Rust
2. `planner_recalculate()` recalculation mechanism — the Rust version can reuse the same "backward scan + forward scan" strategy
3. `junction_speed` algorithm — corner speed computation based on centripetal acceleration

**Differences to consider**:
- FluidNC's Planner is optimized for open-loop stepper motors; OpenDIADS Runtime needs to support both steppers and servos
- FluidNC uses floating point; OpenDIADS's RT path may need to consider fixed point (CORDIC or MCUs without an FPU)
- FluidNC's ring-buffer design needs rewriting in Rust as a safe-Rust ring buffer implementation

### 7.13 Reference for the OpenDIADS Configuration Design

FluidNC's YAML configuration system design has several reference points for OpenDIADS's configuration format (D24):

**Successful practices (OpenDIADS can borrow)**:
1. YAML configuration describes the machine topology (axes/motors/drivers/sensors)
2. Configuration errors are reported immediately at load time, with line numbers and error descriptions
3. Configuration files carry a version number and support backward compatibility
4. Configuration file templates (see the fluidnc-config-files repository) lower the learning curve

**Practices to improve (OpenDIADS should avoid)**:
1. FluidNC parses YAML at runtime (on the MCU) — this is not best practice; the parsing overhead affects startup time. OpenDIADS's D24 decision (YAML → FlatBuffers compilation) is more suitable for RT scenarios.
2. FluidNC configuration updates require a restart — OpenDIADS's Config Barrier (D17) supports runtime configuration changes without a restart.
3. FluidNC lacks configuration version management — OpenDIADS should embed the schema version in the YAML configuration and support automatic upgrades.

### 7.14 Reference for the OpenDIADS Communication Architecture

FluidNC's Channel system and realtime command handling have reference value for OpenDIADS's communication plane (data/control/configuration three-plane model):

**The three-plane communication model from the FluidNC viewpoint**:
- **Data Plane**: G-code motion commands → OpenDIADS Signal (sensor data) + StreamChannel (motion command stream)
- **Control Plane**: realtime commands (Feed Hold/Cycle Start/Kill) → OpenDIADS RPC (control channel) + HalQoS Liveliness (D16)
- **Configuration Plane**: YAML configuration file → OpenDIADS Config Barrier (D17) + HalQoS Security Domain (D27)

FluidNC demonstrates how these communication planes coexist on an embedded platform — the three planes share the same physical channel (serial/WiFi), separated by the protocol layer (realtime commands travel out-of-band within the G-code stream). OpenDIADS's amw middleware should go further on this basis, using logical channels to separate the three communication planes.

### 7.15 Detailed Reference for the OpenDIADS Simulator

FluidNC's POSIX build target provides a direct architectural reference for the OpenDIADS Simulator:

**Simulator architecture comparison**:

| Layer | FluidNC POSIX target | OpenDIADS Simulator |
|------|-------------------|-------------------|
| Control logic | same Planner+GCode processing | same HAL API calls |
| Hardware interface | none (POSIX stub) | virtual devices (simulator) |
| Test capability | integration tests, CI/CD | full simulation (including realtime scheduling) |
| External connection | standard I/O redirection | FlatBuffers over TCP/IP |

**Simulator implementation path**:
1. Phase 1: like FluidNC POSIX, run the core control logic in hardware-free mode
2. Phase 2: add virtual device simulators (simulate motors, sensors, I/O behavior)
3. Phase 3: add a regression test suite, run automatically in CI

FluidNC's POSIX build achieves hardware-free test capability in under 200 lines of code — the OpenDIADS Simulator can follow the same "lightweight implementation" path in Phase 1.

### 7.16 Web Architecture Reference for OpenDIADS Studio

FluidNC's WebUI is simple though it is (ESPN3D-WebUI is a single-page HTML+JS), it validates the feasibility of "embedded device + web interface" as a remote control means. For OpenDIADS Studio (D21: Tauri + React + TypeScript):

**Function mapping from WebUI to Tauri**:
- WebUI jog control → Tauri's Tauri Command call to the Rust backend, sending a Dot Control command
- WebUI position monitoring → Tauri's Event system receiving Runtime status updates
- WebUI file upload → Tauri's filesystem API
- WebUI configuration editing → Tauri's code editor component

**Where OpenDIADS Studio can surpass the FluidNC WebUI**:
1. A full G-code editor (syntax highlighting, line numbers, auto-completion)
2. 2D/3D machining path preview (Three.js or a dedicated renderer)
3. Multi-machine management (one Studio instance managing multiple FluidNC/OpenDIADS devices)
4. Plugin system (custom panels and extensions)

### 7.17 Summary: FluidNC's Place in the OpenDIADS Reference Documentation System

FluidNC fills the "desktop-level CNC firmware" gap in the OpenDIADS reference documentation system. Together with LinuxCNC (a full industrial-grade CNC system) and SimpleFOC (an MCU-level FOC motor control library), it covers the complete motion control spectrum from industrial level to desktop level to chip level.

FluidNC's core lessons:
1. **Configuration-file driven design**: YAML lets the firmware adapt to any machine — this pattern has been adopted by OpenDIADS as D24
2. **Network-native access**: WiFi and WebUI are FluIne NC's strongest differentiator — OpenDIADS Studio should at least offer a web access option
3. **Pluggable architecture**: a multiple-implementation strategy for stepping engines and kinematics — OpenDIADS HAL's amw triple implementation (D11) is the same pattern
4. **Realtime behavior and flexibility coexist**: C++ OO + ISR realtime handling — OpenDIADS's RT thread (D13) should reference this design
5. **POSIX simulation testing**: hardware-free test mode — the architectural template for OpenDIADS Simulator Phase 1