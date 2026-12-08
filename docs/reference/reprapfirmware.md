# RepRapFirmware (RRF)

## 1. Product Portrait

### 1.1 Product Full Name and Developer

- **Product Full Name**: RepRapFirmware (abbreviated RRF)
- **Developer/Organization**: Initially developed by **Adrian Bowyer** at RepRapPro Ltd, later maintained by the **Duet3D** community (core developers include dc42, Chrishamm, David Newell). The current main repository is maintained by the **Duet3D** organization
- **First Release Year**: 2013 (first deployed on the Duet 0.6 electronics board), formally open-sourced in 2014
- **Current Version**:
  - RRF 3.6.3 (March 2026) — latest stable version
  - RRF 3.6.2 (February 2026)
  - RRF 3.6.0 (2025, important feature update)
  - RRF 3.5.x series — under maintenance
- **Repository URL**: https://github.com/Duet3D/RepRapFirmware (default branch: 3.6-dev)
- **License**: GNU General Public License v3.0 (GPL-3.0)
- **Community/Documentation**: https://docs.duet3d.com/

### 1.2 Product Positioning and Core Value Proposition

RepRapFirmware is positioned as **comprehensive motion control firmware for modern 32-bit processors**, mainly applied to 3D printers, and also supporting laser engraving/cutting and CNC. Its core value proposition is:

1. **32-bit dedicated** — designed only for modern ARM Cortex-M processors, fully leveraging 32-bit computing capability
2. **No compilation configuration** — users do not need to compile or install development tools; all configuration is done through readable files on the SD card
3. **Object Model driven** — RRF 3.x introduces a complete object model (Object Model), realizing a global mirror of printer state and programmable access
4. **Macro system + conditional programming** — G-code supports conditional statements, loops, and parameters, enabling powerful automation control
5. **Distributed control** — the Duet 3 platform realizes multi-board distributed control via the CAN bus
6. **Innovation leader** — the first to introduce multiple advanced technologies in 3D printing firmware (model-driven heater control, input shaping, S-curve acceleration, etc.)

### 1.3 Target User Groups

| User Type | Typical Scenario | Requirement Characteristics |
|---------|---------|---------|
| 3D printing hobbyist | Daily use of Duet series 3D printers | No compilation, Web interface configuration, macro automation |
| Professional 3D printing user | Multi-color printing, IDEX system, industrial-grade printing | Advanced kinematics, multi-motion system, input shaping |
| CNC/laser cutting user | Desktop CNC, laser engraving | 32-bit processor, high-precision step control |
| Firmware developer | Duet 3 platform firmware development | Modular architecture, CoreNG HAL layer |
| Automation developer | Industrial control applications based on RRF | CAN bus distributed, object model API |
| Education and research | CNC technology teaching, motion control experiments | Code readability, modular design |

### 1.4 License Model

- **License**: GNU General Public License v3.0 (GPL-3.0)
- **Business Model**: Open-source and free, revenue obtained through Duet hardware sales and Duet Web Control software
- **Closed Components**: None — fully open source
- **OEM Consideration**: GPL-3.0 requires derivative works to also be open source; commercial embedded scenarios need attention to license compliance. Part of the CoreNG HAL layer code comes from the Atmel Software Framework, with additional license restrictions

---

## 2. Technical Characteristics

### 2.1 Core Architecture

RRF adopts an **object-oriented C++ architecture**, driving each subsystem through a modular Spin() loop. RRF 1.x/2.x used a bare-metal super loop (Superloop), and RRF 3.x introduced a multi-tasking architecture based on RTOS (ChibiOS).

```
+----------------------------------------------------------+
|              RepRapFirmware Core                         |
|  RepRap::Spin() - main loop, calls Spin() of each module in turn |
+----------------------------------------------------------+

  +------------------+  +-------------------+
  | Platform         |  | RepRap core       |
  | - Hardware abstraction layer |  | - Object model        |
  | - Serial/USB/Network |  | - Module management        |
  | - Hardware abstraction (HAL) |  | - Configuration management |
  +------------------+  +-------------------+

  +------------------+  +-------------------+
  | Motion control   |  | Heater control    |
  | GCodes           |  | Heat              |
  | Move (Planner)   |  | TemperatureSensor |
  | StepTimer        |  | FilamentMonitor   |
  | Endstops/ZProbe  |  +-------------------+
  +------------------+

  +------------------+  +-------------------+
  | Network & storage |  | Tools & extensions |
  | Network (HTTP)   |  | Tools/Tool        |
  | HTTP/DWControl   |  | FansManager       |
  | FTP/Telnet       |  | Spindles          |
  | FileWriteBuffer  |  | Scanner           |
  +------------------+  +-------------------+
```

#### RRF 1.x/2.x Architecture (bare-metal Superloop)

RRF 1.x's architecture is based on the **bare-metal super loop (Bare-metal Superloop)** pattern:

```
while (true) {
    Platform::Spin();    // hardware layer polling (serial, USB, network, SD card)
    GCodes::Spin();      // G-code command queue processing
    Move::Spin();        // motion planning (Planner)
    Heat::Spin();        // heater control (PID regulation)
    // ... other modules
}
```

Each module's Spin() method is non-blocking — it performs a quick check, then returns immediately, without occupying the CPU for a long time.

#### RRF 3.x Architecture (RTOS + CAN distributed)

RRF 3.x introduces a multi-tasking architecture based on **ChibiOS RTOS**, and implements **CAN bus distributed control** on the Duet 3 platform:

```
+-------------------------------------------------------+
|  ChibiOS RTOS                                         |
+-------------------------------------------------------+

  +------------------+  +-------------------+
  | Task: Spin       |  | Task: StepTimer   |
  | Main loop            |  | Step timer (500kHz)|
  +------------------+  +-------------------+

  +------------------+  +-------------------+
  | Task: Network    |  | Task: Heat        |
  | HTTP/TCP/FTP     |  | Heater control task      |
  +------------------+  +-------------------+

  +------------------+  +-------------------+
  | Task: CAN        |  | Task: GCodes      |
  | CAN bus communication      |  | G-code parsing task   |
  +------------------+  +-------------------+

           Expansion board on the CAN bus
  +------------------+  +-------------------+
  | Duet 3 Expansion |  | Duet 3 Mini 2XD  |
  +------------------+  +-------------------+
```

**RRF 3.x core initialization flow** (from RepRap.cpp):

```
void RepRap::Init() noexcept {
    OutputBuffer::Init();
    platform = new Platform();

    network = new Network(*platform);
    gCodes = new GCodes(*platform);
    move = new Move();
    heat = new Heat();
    printMonitor = new PrintMonitor(*platform, *gCodes);
    fansManager = new FansManager;

    platform->Init();
    network->Init();
    gCodes->Init();

    #if SUPPORT_CAN_EXPANSION
    CanInterface::Init();  // CAN bus initialization
    #endif

    move->Init();
    heat->Init();
    fansManager->Init();
    printMonitor->Init();
    FilamentMonitor::InitStatic();
}
```

### 2.2 Object Model

RRF 3.x's core innovation is the **Object Model (OM)** — a complete mirror of printer status, exposed via JSON format to the Web interface, macro system, and external applications.

```
/ (root)
├── boards[]              List of connected control boards
├── heat[]                Heating system (heaters + sensors)
├── move                  Motion control (kinematics, axes, extruders, queue)
├── job                   Print job (file, progress, status)
├── sensors               Sensors (limit switches, probes, filament monitoring)
├── state                 System state (message box, buzzer)
├── tools[]               Tools (extruder configuration)
├── inputs[]              Input channel state
├── volumes[]             Storage volume list
├── network               Network configuration (hostname, IP, etc.)
├── fans[]                Fan configuration
├── spindles[]            Spindle configuration
├── ledStrips[]           LED strips
├── scanners[]            Scanners
├── message[]             Message queue
├── global                Global variables
├── limits                System limits
└── seqs                  Per-module sequence numbers (version control)
```

**Object Model query methods:**

| Method | Command/Method | Description |
|------|---------|------|
| HTTP request | rr_model | Query the entire object model over the network |
| M-code | M409 | Query the object model over serial |
| Macro system | $OM.<path> | Direct access within G-code macros |
| Web interface | DWC plugin | Duet Web Control's object model browser |

**Using the object model in macros:**

```
; Use object model fields to judge conditions in macros
if $OM.heat.heaters[0].temp < 200
  M109 S200 ; wait for heating to 200
endif

; Read kinematics configuration
echo Current kinematics: $OM.move.kinematics
```

**RRF 3.6.0+ custom object model keys:**

```
; Embed custom object model keys in a G-code file
;OM job.myCustom
; Automatically created in the object model after printing starts
```

### 2.3 G-code Macro System and Conditional Programming

RRF 3.01 introduces G-code's conditional programming capability:

#### Conditional statements

```
; Basic conditional judgment
if $param.P > 0
  M106 S255 ; turn on the fan
endif

; else support
if $OM.heat.heaters[0].temp > 250
  echo "Temperature warning"
else
  echo "Normal temperature"
endif
```

#### Loop structures

```
; for loop
for i = 0 to 3
  G1 X{10 * i} F6000
next i

; while loop
while $OM.move.axes[0].target != $OM.move.axes[0].current
  G1 X{+$OM.move.axes[0].target - $OM.move.axes[0].current} F1000
endwhile
```

#### Macro system structure

```
/
├── config.g         main configuration file, executed at boot
├── homex.g          X axis homing
├── homey.g          Y axis homing
├── homez.g          Z axis homing
├── homeall.g        all axes homing
├── bed.g            auto calibration (triggered by G32)
├── pause.g          print pause
├── resume.g         print resume
├── /sys/            system macro directory
│   ├── config.g     main configuration
│   └── bed.g        bed calibration macro
└── /macros/         user-defined macros
    ├── CalibrateBed.g
    └── HomeAndProbe.g
```

**Macro invocation:**

```
; Invoke a macro
M98 P"bed" ; execute bed.g

; Macro parameter passing
M98 P"TestAxis" A1 B50
; Access via $param.A and $param.B within the macro
```

### 2.4 Step Control and Real-Time Performance

RRF's step control is the core real-time path:

- **StepTimer**: based on a hardware timer, frequency up to 500kHz (Duet 3)
- **Precise Timing**: precisely controls the step pulse timing even during acceleration
- **Watchdog**: built-in 2-3 internal watchdogs, preventing firmware crashes from causing heater runaway
- **Step Events**: generates step/direction pulses within the step interrupt, all-integer computation

```
Step control data flow:
Planner (motion planning)
  -> Block queue
    -> StepTimer (500kHz timer interrupt)
      -> Step Events (step pulse generation)
        -> Step driver (TMC2209/TMC2660)
```

### 2.5 Heater Control and Modeling

RRF's heater control is its hallmark innovation:

1. **Model-driven control** (since RRF 1.15): establishes a first-order transfer function model for each heater
2. **Two-stage PID**: one set for minimizing overshoot (preheating), another for quickly responding to load changes
3. **Heater feed-forward** (since RRF 3.4): predicts required power based on extrusion rate changes
4. **Voltage compensation**: automatically adjusts heater power based on supply voltage changes
5. **Fault detection**: detects dangerous faults by comparing model predictions with actual measurements

```
Heater control loop:
Target temperature
  -> PID calculation
    -> PWM output -> heater -> thermistor (temperature feedback)
      -> model verification -> fault detection -> feedback to PID
```

### 2.6 Network and Web Services

RRF's embedded network services are among its core competitiveness:

| Protocol | Port | Purpose |
|------|------|------|
| HTTP | 80 | Duet Web Control (DWC) main interface |
| HTTPS | 443 (optional) | Encrypted HTTP |
| FTP | 21 | File transfer (G-code upload/download) |
| Telnet | 23 (disabled by default) | Remote serial control |
| WebSocket | automatic upgrade | DWC real-time communication |

**Duet Web Control (DWC)** provides:
- Real-time printer status monitoring (synchronized via the object model)
- Macro management (create, edit, run G-code macros)
- Print job management (upload G-code, view progress)
- File management (SD card file browsing)
- Configuration management (online editing of config.g)
- Real-time control console (send G-code commands)
- Plugin system (extensible functionality)

### 2.7 Supported Kinematics Models

| Kinematics Model | Description | Applicable Machine |
|-----------|------|---------|
| Cartesian | Cartesian coordinate system | Standard 3-axis printers/CNC |
| CoreXY | XY coupled via synchronous belt | CoreXY printers |
| CoreXZ | CoreXY variant | CoreXZ configuration |
| Linear Delta | Linear Delta | Delta printers |
| Rotary Delta | Rotary Delta | Delta printers |
| IDEX | Dual extruder independent drive | IDEX multi-color printing |
| Markforged | Markforged dedicated | Markforged |
| SCARA | Planar articulated robot | SCARA printers |
| Five-bar SCARA | Five-bar parallel SCARA | High-precision SCARA |
| Hangprinter | Suspended printing | Hangprinter |
| Polar | Polar coordinates | Polar coordinate printers |
| Custom Matrix | Custom matrix | Arbitrary linear combination kinematics |

### 2.8 Supported Hardware Platforms

| Platform | Main Control Chip | Architecture | Frequency | Flash | RAM | Network | Status |
|------|---------|------|------|-------|-----|------|------|
| Duet 0.6 | ATSAM3X8E | Cortex-M3 | 84MHz | 512KB | 96KB | USB | Historical |
| Duet 0.8.5 | ATSAM3X8E | Cortex-M3 | 84MHz | 512KB | 96KB | USB | Historical |
| Duet 2 WiFi | ATSAM4E8E | Cortex-M4 | 120MHz | 512KB | 128KB | WiFi+Ethernet | Mature |
| Duet 2 Ethernet | ATSAM4E8E | Cortex-M4 | 120MHz | 512KB | 128KB | Ethernet | Mature |
| Duet 2 Maestro | ATSAM4S8C | Cortex-M4 | 120MHz | 512KB | 128KB | USB | Mature |
| Duet 3 MB6HC | SAME70Q20 | Cortex-M7 | 300MHz | 2MB | 384KB | Ethernet+CAN | Current flagship |
| Duet 3 Mini | SAME5x | Cortex-M4 | 120MHz | 1MB | 256KB | USB+CAN | Active |
| Duet 3 Mini 2XD | SAME5x | Cortex-M4 | 120MHz | 1MB | 256KB | CAN | Expansion board |

---

## 3. Feature Overview

### 3.1 Main Function Modules

#### Core modules

| Module | File | Responsibility |
|------|------|------|
| RepRap | src/Platform/RepRap.cpp | Core scheduler, object model management |
| Platform | src/Platform/Platform.cpp | Hardware abstraction layer (HAL) |
| GCodes | src/GCodes/GCodes.cpp | G-code parsing, conditional programming, macro execution |
| Move | src/Movement/Move.cpp | Motion planning (Planner) |
| Heat | src/Heating/Heat.cpp | Heater control, model-driven PID |
| StepTimer | src/Movement/StepTimer.cpp | High-precision step timer |
| Network | src/Networking/Network.cpp | HTTP/FTP/Telnet service |
| PrintMonitor | src/PrintMonitor/ | Print job monitoring |

#### Extension modules

| Module | File | Responsibility |
|------|------|------|
| Endstops | src/Endstops/ | Limit switches, homing |
| ZProbe | src/Endstops/ZProbe.cpp | Auto-leveling probe |
| FansManager | src/Fans/ | Fan management |
| FilamentMonitor | src/FilamentMonitors/ | Filament monitoring |
| Tool | src/Tools/Tool.cpp | Tool (extruder) management |
| Scanner | src/Scanner/Scanner.cpp | 3D scanning support |
| Spindles | src/Tools/Spindles/ | CNC spindle control |
| CanInterface | src/CAN/ | CAN bus distributed communication |

### 3.2 Configuration Workflow

RRF's configuration is entirely done through G-code files on the SD card:

```
1. Download the RRF firmware binary file (pre-compiled)
2. Copy firmware.bin and the configuration folder to the SD card
3. Edit the /sys/config.g configuration file
4. Insert the SD card into the Duet circuit board
5. Power on -> firmware auto-loads -> executes config.g
6. Connect via Duet Web Control (enter IP address in browser)
7. Adjust parameters in real time in the Web interface (via G-code commands)

No need to:
  - Install a compiler, IDE, or cross toolchain
  - Modify source code
  - Rebuild the firmware
```

### 3.3 config.g Configuration File Example

```
; Basic configuration
M111 S0                            ; Debug level
M550 P"My 3D Printer"              ; Machine name

; Network configuration
M552 S1                            ; Enable networking (DHCP)
M586 P0 S1                         ; Enable HTTP
M586 P1 S0                         ; Disable FTP

; Kinematics configuration
M569 P0 S0                         ; Driver 0 direction
M584 X0 Y1 Z2 E3                   ; Axis mapping
M92 X80 Y80 Z2560 E140             ; Steps/mm
M566 X600 Y600 Z60 E300            ; Maximum instantaneous speed change
M203 X30000 Y30000 Z2000 E7200     ; Maximum speed (mm/min)
M201 X3000 Y3000 Z200 E5000        ; Acceleration (mm/s^2)

; Temperature sensor configuration
M308 S0 P"e0temp" Y"thermistor" A"Bed"
M950 H0 C"e0heat" Q200 T0          ; Heater 0
M307 H0 B0 R1.5 C100 D0.2 S1.0     ; PID parameters

; Tool configuration
M563 P0 D0 H1                      ; Tool 0
G10 P0 X0 Y0 Z0                   ; Tool offset
```

### 3.4 Event System

RRF 3.x introduces an event-based response system:

| Event | Trigger Condition | Handling Method |
|------|---------|---------|
| config.g | Boot startup | Execute system macro |
| homeall.g | G28 command | Home all axes |
| bed.g | G32 command | Auto calibration |
| pause.g | M25/M1 pause | Pause printing |
| resume.g | M24 resume | Resume printing |
| start.g | Print start | Preparation actions such as preheating |
| stop.g | Print termination | Cool down, turn off heaters |
| daemon | Timer trigger | Periodic tasks |

### 3.5 Distributed Control (Duet 3 + CAN Bus)

The Duet 3 platform realizes distributed control via the CAN bus:

```
+-----------------------------------------+
|  Duet 3 Main Board (main control board) |
|  SAME70 @ 300MHz                        |
|  RRF main instance running              |
|  CAN bus master control                 |
+-----------------------------------------+

         | TMC CAN bus
         v

Expansion board list:
  - EXP1XD: 2-axis expansion step driver
  - EXP3HC: 3-axis expansion step driver
  - TOOL1RR: rotary tool board (Revo Roto)
  - SZP: scanning Z probe
  - M23CL: closed-loop motor driver
  - Duet 3 Mini 2XD: 2-axis mini expansion board
```

### 3.6 Safety Features

| Feature | Description |
|------|------|
| Dual watchdog | 2-3 independent watchdog timers |
| Heater fault detection | Model-based heater detachment detection |
| Emergency stop | EmergencyStop() immediately stops all output |
| Temperature limit | Configurable maximum allowed temperature |
| Power failure recovery | Detects voltage drop and safely stops |
| Sensor fault detection | Thermistor short/open detection |
| Filament runout detection | Optional filament monitoring sensor |

---

## 4. Current State and Ecosystem

### 4.1 Current Version and Activity

| Metric | Data |
|------|------|
| GitHub Stars | ~1,043 |
| Forks | ~583 |
| Open Issues | ~267 |
| Main development language | C++ (C++17) |
| Latest stable version | RRF 3.6.3 (March 2026) |
| Default development branch | 3.6-dev (active development) |
| Core developers | dc42, Chrishamm, David Newell |
| License | GPL-3.0 |

### 4.2 Community Scale/User Base

- **GitHub**: 1,000+ stars, 580+ forks
- **Documentation website**: https://docs.duet3d.com/ — comprehensive wiki-style documentation
- **Duet forum**: https://forum.duet3d.com/ — active community forum
- **User base**: thousands of active users (estimated based on Duet hardware sales and community forum activity)
- **Hardware sales**: Duet 3D sells Duet circuit boards through global distributors
- **Application areas**: 3D printing (primary), laser cutting, CNC milling

### 4.3 Ecosystem

| Ecosystem Component | Description |
|---------|------|
| **Duet Web Control (DWC)** | Web-based printer control interface |
| **Duet Software Framework (DSF)** | SBC-mode back-end framework (running on Raspberry Pi) |
| **PanelDue** | STM32-based color touch screen panel |
| **Duet 2** | WiFi/Ethernet/Maestro three controller boards |
| **Duet 3** | MB6HC main control board + various expansion boards |
| **Duet 3 Mini** | Compact Duet 3 controller |
| **CoreNG** | Hardware abstraction layer (Atmel SAM MCU) |
| **Third-party extensions** | Various compatible expansion boards |

### 4.4 Historical Evolution

RRF's development has gone through three main stages:

#### Stage 1: Birth of RRF 1.x (2013-2015)

- Adrian Bowyer (founder of the RepRap project) began writing RRF
- Initially designed for Duet 0.6 (ATSAM3X8E)
- Drew on the experience of Marlin and FiveD Firmware
- Introduced multiple innovations: model-driven heater control, Delta auto calibration, extruder pressure advance

#### Stage 2: Maturation of RRF 2.x (2016-2019)

- dc42 became the main maintainer, Duet 2 WiFi/Ethernet hardware released
- Motion control algorithms greatly improved
- CoreNG HAL layer established, supporting multi-processor platforms
- Network functionality improved, Web interface matured

#### Stage 3: Refactoring of RRF 3.x (2020-present)

- Redesigned based on ChibiOS RTOS
- Introduced the Object Model
- Introduced G-code conditional programming and loops
- Duet 3 platform released (SAME70 + CAN bus distributed architecture)
- Introduced Input Shaping, S-curve acceleration
- Continuous iteration: 3.6.0 (2025) + 3.6.2/3.6.3 (2026)

### 4.5 Competitor Comparison

| Dimension | RepRapFirmware | Marlin | Klipper | Smoothieware |
|------|---------------|--------|---------|-------------|
| Processor | 32-bit ARM dedicated | 8/32-bit general | Host computer SBC + MCU | LPC1769/STM32H7 |
| Architecture | RTOS + Superloop | Superloop | Distributed Linux + MCU | Event-driven modules |
| Configuration method | G-code macro files | Compile-time macros | Klipper config files | config.txt |
| Configuration without compilation | ✅ Yes | ❌ Requires compilation | ✅ Yes | ✅ Yes |
| Object model | ✅ Complete OM | ❌ None | ❌ Partial | ❌ None |
| Conditional G-code | ✅ Complete programming | ❌ None | ✅ Partial | ❌ None |
| Input shaping | ✅ Supported | ❌ Not supported | ✅ Supported | ❌ Not supported |
| Web interface | ✅ DWC built-in | ⚠️ Requires OctoPrint | ⚠️ Mainsail/Fluidd | ⚠️ Webif |
| Distributed control | ✅ CAN bus | ❌ None | ✅ Multi MCU | ❌ None |
| Heater model | ✅ First-order model PID | ❌ Standard PID | ✅ PID | ❌ Standard PID |
| Community activity | Medium-high | High | Very high | Low |
| Commercial support | Duet3D hardware | None | None | SmoothieBoard |

---

## 5. Market Positioning

### 5.1 Main Application Industries and Scenarios

| Industry | Typical Application | Advantage |
|------|---------|------|
| 3D printing | High-end FDM printers, multi-color/IDEX systems | Most comprehensive kinematics support |
| Laser cutting | CO2/diode laser engraving | 32-bit high-precision step control |
| CNC milling | Desktop CNC engraving machines | Spindle control |
| Education | CNC technology teaching, motion control experiments | Comprehensive documentation, active community |
| Professional manufacturing | Small-batch production, prototype validation | Input shaping, S-curve acceleration |

### 5.2 Architecture Comparison with Other Firmware

**Philosophical differences between RRF and Marlin:**

```
Marlin philosophy:
  "Users should understand hardware details to configure correctly"
  - All parameters defined via compile-time macros
  - Modify parameters = recompile = reflash
  - Users can fully control

RRF philosophy:
  "Users should focus on printing, not compiling"
  - All parameters configured via runtime G-code macros
  - Modify parameters = edit text file = restart
  - No development environment needed
```

**Architectural differences between RRF and Klipper:**

```
Klipper:
  Host computer (RPi Linux) + lower computer (MCU)
  - Complex computation runs on Linux
  - MCU only executes real-time stepping
  - Depends on external Web interface

RRF:
  Single MCU + optional SBC mode
  - All computation on the MCU
  - Built-in Web server
  - Runs independently, does not depend on SBC
  - SBC mode optional (via DSF)
```

### 5.3 Market Position Assessment

RepRapFirmware occupies a unique position in open-source 3D printing firmware:

1. **Technology innovation leader**: first to introduce model-driven heater control, input shaping, conditional G-code, object model, etc.
2. **Preferred by professional users**: Duet hardware + RRF firmware is a common choice for high-end 3D printing users
3. **Most complete kinematics support**: 12 kinematics models, including industrial-grade IDEX and multi-motion systems
4. **Built-in Web control**: Duet Web Control provides the most complete firmware-side Web interface
5. **Hardware+software integration**: Duet3D provides a complete hardware+software solution

---

## 6. Product Features

### 6.1 Unique Advantages over Similar Products

1. **Object Model driven state management**:
   - Complete state mirror, exposed via JSON API
   - Macro system can directly read and operate the object model
   - Web interface achieves real-time synchronization via the object model
   - External applications can access via HTTP API

2. **G-code conditional programming language**:
   - if/else/endif conditional branches
   - for/next and while/endwhile loops
   - Mathematical expressions and variables
   - Object model fields directly usable as expression operands
   - Macro parameter passing

3. **Model-driven heater control**:
   - First-order transfer function modeling
   - Two-stage PID (preheating + load response)
   - Heater feed-forward (extrusion rate/fan change compensation)
   - Supply voltage compensation
   - Model-based fault detection

4. **Configuration system without compilation**:
   - Pre-compiled binary firmware
   - G-code macro files on the SD card
   - Online editing via the Web interface

5. **Built-in Web control (DWC)**:
   - Runs entirely on the firmware side (no external software required)
   - Real-time status updates (via the object model)
   - Macro management, file management, job management
   - Control console, configuration editing, plugin system

6. **CAN bus distributed control**:
   - Duet 3 main control + expansion boards
   - Supports various expansion boards (step drivers, tools, probes)
   - Hot-swap (to be confirmed)

7. **Multi-motion system and input shaping**:
   - Same firmware simultaneously controls multiple independent motion systems
   - Input shaping (similar to Klipper's algorithm)
   - S-curve three-stage motion (3rd-order motion)

### 6.2 Hallmark Features or Design Philosophy

- **"Configuration as G-code"** — all configuration is done via G-code commands in text files
- **"Object Model as API"** — firmware exposes complete state via the object model
- **"Safety first"** — multi-level watchdog + model-driven fault detection
- **"32-bit dedicated to 32-bit"** — only targets modern ARM Cortex-M processors

### 6.3 Innovative Design Philosophy

#### "Firmware as a Web Server"

RRF is one of the earliest 3D printing firmware to embed a complete Web server on the firmware side. Among similar products, Marlin requires OctoPrint (external software), Klipper requires Mainsail/Fluidd (external application), while RRF runs the HTTP service directly within the firmware:

```
RRF standalone mode:
  3D printer <-HTTP-> browser
  No intermediate machine needed

Klipper mode:
  3D printer <-serial-> RPi (running Klipper) <-HTTP-> browser

Marlin mode:
  3D printer <-USB-> RPi (running OctoPrint) <-HTTP-> browser
```

This design makes RRF one of the most beginner-friendly firmware — no additional Raspberry Pi or computer needed.

#### "Versioned Design of the Object Model"

The seqs field (sequence number) in the object model enables:

```
- On each state update, the sequence number of the changed module is incremented
- The Web interface can query only the changed parts (incremental update)
- External applications can efficiently synchronize state
- Supported protocols:
  M409 F"f"  -- returns only non-live fields
  rr_model    -- HTTP query for the complete OM
```

#### "Commercialization Path from RepRap to Duet"

RRF demonstrates a typical case of an open-source community project evolving into a commercial product:

- 2013: Adrian Bowyer develops firmware for the RepRap project
- 2014: Duet 0.6 hardware + RRF 1.x
- 2016: dc42 branch takes over maintenance
- 2018: Duet 2 WiFi/Ethernet + RRF 2.x
- 2020: Duet 3 SAME70 + RRF 3.x RTOS refactoring
- 2023: Duet 3 Mini + CAN distributed
- 2026: RRF 3.6.x, input shaping + S-curve

---

## 7. Reference Value for OpenDIADS

### 7.1 Borrowable Architecture Design/Philosophy

#### 1. Built-in Web Server (Duet Web Control)

RRF runs the Web server directly on the MCU side, providing a complete machine control interface without external intermediary components:

**OpenDIADS reference**:

OpenDIADS Studio IDE can borrow from RRF's DWC design:

| RRF DWC Feature | OpenDIADS Studio Counterpart | Reference Value |
|-------------|-------------------|---------|
| Real-time status monitoring (object model) | Runtime state manager | High |
| Macro management system | Script panel | High |
| Online G-code control console | Studio Console | High |
| File management | Project file browser | Medium |
| Plugin system | Studio extension mechanism | High |
| WebSocket real-time updates | Real-time data channel | High |

**Key insight**: RRF proves that running a Web server and achieving a complex control interface on a resource-constrained MCU is feasible. OpenDIADS's Studio (Tauri + React) runs on a more powerful platform and can achieve richer functionality.

#### 2. Object Model

RRF 3.x's object model is an excellent reference for firmware state management:

**OpenDIADS reference**:

OpenDIADS Runtime can consider a similar design:
- Runtime state model (similar to RRF OM)
- Expose state via JSON-RPC
- Macros/scripts can query and modify state
- Studio synchronizes in real time via the object model

```
Possible design:
+--------------------------+
|  OpenDIADS Runtime       |
|  - Object model (host/lower computer state) |
|  - JSON-RPC interface          |
|  - Event notification               |
+--------------------------+
          | JSON-RPC
          v
+--------------------------+
|  OpenDIADS Studio        |
| - Synchronize via object model        |
| - Real-time UI updates           |
| - Configuration editing               |
+--------------------------+
```

#### 3. G-code Macro System

RRF's macro system is an excellent reference for industrial control automation:

**OpenDIADS reference**:

OpenDIADS's script/macro strategy (D26) can borrow:
- Phase 1 YAML configuration + ST programming
- Macro file-driven automation workflows
- Conditional execution and loop structures

#### 4. Hardware Abstraction Layer (CoreNG)

RRF's CoreNG provides cross-platform hardware abstraction:

**OpenDIADS reference**:

The HalTransport abstraction layer in the OpenDIADS HAL design can reference CoreNG's pattern:
- Unified hardware interface
- Replaceable implementations (different MCU platforms)
- Compile-time selection and optimization

### 7.2 Portability/Adaptability of Technical Modules

| Technical Module | Description | Portability Value |
|---------|------|---------|
| **Object model** | Complete firmware state mirror and API | High — can directly reference OpenDIADS Runtime state management |
| **G-code macro system** | G-code file-driven configuration automation | High — OpenDIADS script system reference |
| **Model-driven heater control** | First-order transfer function heater model | Medium — standard industrial control algorithm |
| **Input shaping** | Filtering algorithm to suppress print resonance | Medium — if motion control is needed |
| **S-curve acceleration** | Three-stage motion trajectory planning | Medium — high-standard motion control |
| **CoreNG HAL layer** | MCU hardware abstraction layer | Medium — OpenDIADS HAL reference |

### 7.3 Differences and Complementarity with OpenDIADS Positioning

| Dimension | RepRapFirmware | OpenDIADS |
|------|---------------|---------|
| Core positioning | 3D printer motion control firmware | Industrial control system simulation platform |
| Target users | 3D printing hobbyists, professional printing users | Control engineers, system integrators, developers |
| Runtime environment | ARM Cortex-M MCU (Duet board) | Multi-platform (simulation + physical Runtime) |
| Programming method | G-code input + macro automation | Multiple languages + visual development (planned) |
| Real-time performance | Interrupt-driven + RTOS | Hard real-time + simulation dual-mode (planned) |
| Web interface | Firmware-side DWC | Provided by Studio IDE |
| Distributed | CAN bus expansion boards | JSON-RPC/REST + HAL (planned) |
| HAL design | CoreNG (Atmel-specific) | Complete communication protocol (Signal/StreamChannel/RPC) |

**Complementary relationship**:
- RRF's **Web control + macro system** has direct reference value for OpenDIADS Studio IDE's front-end design
- RRF's **object model** has important reference value for OpenDIADS Runtime state management
- RRF's **model-driven heater control** can serve as a reference implementation for OpenDIADS standard control algorithms
- OpenDIADS's **HAL design** (3 protocols + amw) far surpasses RRF's CoreNG in the abstraction level

### 7.4 Detailed Comparative Analysis: Configuration and User Interface

| Dimension | RRF | OpenDIADS (design) |
|------|-----|----------------|
| Configuration form | G-code macro files (config.g) | YAML (development) + FlatBuffers (runtime) |
| User interface | DWC Web interface (runs on firmware side) | Studio IDE desktop app (Tauri+React) |
| State query | Object model (JSON API) | JSON-RPC/REST API |
| Automation | Macro system (conditions/loops/parameters) | Script extension (WASM + Python, Phase 2) |
| Real-time data | WebSocket incremental update | To be designed |
| Plugin system | DWC plugins | Studio extensions (Phase 2) |

### 7.5 Reference for Long-Term Maintenance and Commercialization

RRF demonstrates a sustainable open-source industrial control project model:

1. **Open-source core + commercial hardware**: RRF firmware is fully open source, Duet3D company earns revenue through hardware sales
2. **Transition from community maintainer to enterprise support**: from Adrian Bowyer (academic/community) to dc42 (community), then to Duet3D (enterprise)
3. **Version management**: 3.x major versions have clear roadmaps and changelog
4. **Comprehensive documentation**: docs.duet3d.com provides professional-grade technical documentation
5. **Backward compatibility**: RRF 2 -> 3 migration provides a detailed migration guide

**OpenDIADS insight**: OpenDIADS's long-term governance model can learn from RRF's experience — clear open-source strategy, high-quality hardware/software combination, comprehensive documentation, and migration paths.

---

> **This document is based on public information as of July 2026. Some feature descriptions are based on RRF 3.6.x versions and may change with version iterations. Information marked "to be confirmed" indicates that current public materials are insufficient to confirm, and it is recommended to verify directly from the official repository or docs.duet3d.com.**