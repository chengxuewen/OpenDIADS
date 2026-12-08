# GRBL

**📜 Historical Reference** — No updates since 2019. This analysis is retained as a reference for a minimal motion-control architecture.
## 1. Product Profile

### 1.1 Full Product Name and Developer

- **Full product name**: GRBL (Embedded G-code Interpreter and CNC Controller)
- **Developer/organization**: Open-source community, initiated by **Simen Svale Skogsrud** (2009-2011), led by **Sungeun K. Jeon (Sonny)** (2011-2015), later maintained by **gnea** (Douglas Chapman) (2015-present)
- **First release year**: 2009 (the grbl/grbl repository was created on 2009-01-24)
- **Current versions**:
  - Official repository grbl/grbl (original site): historical versions only, archived
  - Official repository gnea/grbl (new site): **v1.1h** (2019-08-25, latest stable release)
  - v1.1 series: v1.1e (2016-10-13 beta) → v1.1f (2017-02-01) → v1.1g (2018-10-01) → v1.1h (2019-08-25)
  - v0.9 series: v0.9g → v0.9h → v0.9i → v0.9j (2016-03-17)
- **Repository locations**:
  - Original official repository (archived): https://github.com/grbl/grbl (6.1K stars, 3.2K forks)
  - Current official repository (v1.1): https://github.com/gnea/grbl
  - Grbl-Mega (Mega2560 support): https://github.com/gnea/grbl-Mega
  - grblHAL (HAL port): https://github.com/grblHAL/grblHAL
- **Project website**: originally https://grbl.org (archived)

### 1.2 Product Positioning and Core Value Proposition

GRBL is positioned as a **low-cost, high-performance, embedded CNC controller**, with the core value proposition being:

1. **Extreme low cost** — requires only an Arduino Uno ($25), replacing parallel-port control systems
2. **Uncompromised performance** — 30kHz jitter-free step pulses on an 8-bit AVR MCU, hard real-time control
3. **Minimal plug-and-play** — flash the firmware and it runs, no complex configuration needed
4. **G-code standard compatibility** — supports a subset of RS274/NGC G-code
5. **Hardware independence** — the CPU mapping system supports porting across platforms

### 1.3 Target User Groups

| User type | Typical scenario | Requirement characteristics |
|---------|---------|---------|
| DIY CNC makers | 3D printers/CNC mills/laser cutters | Low cost, simple deployment, Arduino ecosystem |
| Small manufacturers | Desktop CNC machining | 3-axis motion control, laser/spindle control |
| Education/teaching | CNC and embedded systems teaching | Open source and transparent, analyzable code |
| Prototype developers | Rapid CNC prototype validation | No license fees, community support |
| Laser engraving hobbyists | Laser cutters/engravers | Laser mode, spindle PWM |
| OEM manufacturers | Pre-installed CNC kits | Stability, EEPROM configuration storage |

### 1.4 License Model

- **License**: GNU General Public License v3.0 (GPL-3.0)
- **Commercial model**: fully open source, free to use
- **Closed components**: none — fully open source
- **OEM considerations**: GPL-3.0 requires derivative works to be open source as well; commercial pre-installed CNC kits must consider license compliance
- **Hardware requirements**: firmware is free, hardware (Arduino or a compatible board) must be purchased separately

---

## 2. Technical Characteristics

### 2.1 Core Architecture

GRBL adopts a **layered interrupt-driven architecture**, running on an ATmega328p (Arduino Uno):

```
+-------------------------------------------------------------+
|                GRBL System Architecture                      |
+-------------------------------------------------------------+
|                                                           |
|  Application Layer                                        |
|  +-----------------------------------------------------+  |
|  | G-code interpreter (gcode.c)                        |  |
|  |  - Two-pass Parser                                  |  |
|  |  - Modal Groups                                     |  |
|  |  - Motion modes (G0/G1/G2/G3)                       |  |
|  +-----------------------------------------------------+  |
|                        |                                  |
|  Planner Layer - planner.c                                |
|  +-----------------------------------------------------+  |
|  | Look-ahead Planner                                  |  |
|  |  - Planner Buffer - Ring Buffer                     |  |
|  |  - Speed optimization (Reverse + Forward Pass)      |  |
|  |  - Trapezoidal Profile                              |  |
|  |  - Segment Buffer                                   |  |
|  +-----------------------------------------------------+  |
|                        |                                  |
|  Execution Layer - stepper.c                              |
|  +-----------------------------------------------------+  |
|  | Stepper ISR                                         |  |
|  |  - Bresenham line algorithm                         |  |
|  |  - AMASS adaptive multi-axis smoothing              |  |
|  |  - Trapezoid Generator                              |  |
|  +-----------------------------------------------------+  |
|                        |                                  |
|  Protocol Layer - protocol.c                              |
|  +-----------------------------------------------------+  |
|  | Protocol Handler                                    |  |
|  |  - Serial communication (serial.c)                  |  |
|  |  - Real-time Commands                               |  |
|  |  - State Machine                                    |  |
|  +-----------------------------------------------------+  |
|                        |                                  |
|  Hardware Abstraction - cpu_map.h                         |
|  +-----------------------------------------------------+  |
|  | CPU Mapping                                         |  |
|  |  - ATmega328p (Arduino Uno)                         |  |
|  |  - ATmega2560 (Arduino Mega)                        |  |
|  |  - Custom platform extensions                       |  |
|  +-----------------------------------------------------+  |
|                        |                                  |
|  Hardware Layer                                           |
|  +-----------------------------------------------------+  |
|  | Stepper motor | Limit switch | Spindle | Coolant | Safety door | Probe |  |
|  +-----------------------------------------------------+  |
+-------------------------------------------------------------+
```

#### Architecture Layer Details

GRBL's core design philosophy is **"complete separation of command interpretation and motion execution"**:

| Layer | Component | File | Responsibility |
|------|------|------|------|
| **Application layer** | G-code parser | gcode.c/h | Parse G-code instructions into internal motion commands |
| **Planner layer** | Motion planner | planner.c/h | Compute acceleration profiles, speed optimization, look-ahead buffer |
| **Execution layer** | Stepper module | stepper.c/h | Generate precise step pulses (interrupt-driven) |
| **Protocol layer** | Protocol handler | protocol.c/h | Serial communication, command routing, real-time commands |
| **Hardware layer** | CPU mapping | cpu_map.h | Map hardware pins to logical functions |

#### Interrupt Architecture

GRBL implements hard real-time control entirely on interrupts:

| Interrupt source | Timer/trigger | Priority | Purpose | ISR code |
|--------|------------|--------|------|---------|
| Timer1 COMPA | Compare match interrupt | Highest | Step pulse generation (main stepper ISR) | stepper.c |
| Timer0 OVF | Overflow interrupt | Highest | Step pulse falling-edge reset | stepper.c |
| Serial RX | UART receive | Medium | Serial data reception | serial.c |
| Pin Change | Pin change | Medium | Control pins (reset/feed hold/cycle start) | protocol.c |

#### Main Loop

```c
// main.c main loop pseudocode
int main(void) {
    serial_init();              // initialize serial communication
    settings_init();            // load configuration from EEPROM
    st_init();                  // initialize stepper module
    sei();                      // enable interrupts
    memset(&sys, 0, sizeof(sys));
    sys.abort = true;           // trigger initialization
    sys.state = STATE_INIT;     // initial state

    for(;;) {
        if (sys.abort) {
            // system reset: clear buffers, initialize state
            serial_reset_read_buffer();
            plan_init();
            gc_init();
            protocol_init();
            spindle_init();
            limits_init();
            st_reset();
            sys_sync_current_position();
            // ...
        }

        protocol_execute_runtime();  // handle real-time commands
        protocol_process();          // handle serial protocol
    }
}
```

### 2.2 System State Machine

GRBL uses a **9-state state machine** to manage system behavior:

| State | Constant | Description | Allowed operations |
|------|------|------|---------|
| **IDLE** | STATE_IDLE | Idle, waiting for commands | All operations |
| **QUEUED** | STATE_QUEUED | Queued, waiting for cycle start | Cycle start |
| **CYCLE** | STATE_CYCLE | In motion | Real-time commands (feed hold/reset) |
| **HOLD** | STATE_HOLD | Feed holding | Resume/reset |
| **HOMING** | STATE_HOMING | Homing cycle in progress | Real-time commands |
| **ALARM** | STATE_ALARM | Alarm state | Reset, unlock commands only |
| **CHECK MODE** | STATE_CHECK_MODE | G-code check mode (no motion) | G-code processing (no execution) |
| **SAFETY DOOR** | STATE_SAFETY_DOOR | Safety door open | Real-time commands |
| **SLEEP** | STATE_SLEEP | Sleep mode, motors disabled | Reset only |

#### State Transition Diagram

```
STATE_INIT
    |
    v
STATE_IDLE <---> STATE_QUEUED <---> STATE_CYCLE
    |                         |
    |                         v
    |                    STATE_HOLD <---> STATE_CYCLE (after resume)
    |
    v
STATE_HOMING (homing)
    |
    v (homing complete)
STATE_IDLE
    |
    v (error/collision)
STATE_ALARM
    |
    v ($X unlock)
STATE_IDLE

(any state) --> STATE_SAFETY_DOOR (safety door)
(any state) --> STATE_SLEEP (sleep)
```

### 2.3 G-code Parser

GRBL's G-code parser uses a **two-pass parser** design:

#### First Pass: Command Parsing

The first pass parses all G-code commands (G/M/T codes) and updates the modal state:

| Letter | Meaning | Example |
|------|------|------|
| G | G-code command | G0, G1, G2, G3, G17, G20, G90 |
| M | M-code command | M3, M5, M0, M2 |
| T | Tool number | T1, T2 |

#### Second Pass: Parameter Parsing

The second pass parses coordinate parameters (X/Y/Z/I/J/K) and motion parameters (F/S/P):

| Letter | Meaning | Unit |
|------|------|------|
| X/Y/Z | Target coordinates | millimeters/inches (depending on G20/G21) |
| F | Feed rate | millimeters/minute or seconds/motion (G93/G94) |
| S | Spindle speed | RPM |
| P | Dwell time | milliseconds |
| I/J/K | Arc center offsets | millimeters |

#### Modal Groups

Modal groups implemented by GRBL:

| Group | G-code | Function |
|----|--------|------|
| 0 | G10, G28, G30, G92, G92.1, G92.2, G92.3 | Non-modal (executed once per line) |
| 1 | G0, G1, G2, G3, G80 | Motion mode (Seek/Linear/Arc CCW/Arc CW/Cancel) |
| 2 | G17, G18, G19 | Plane selection (XY/XZ/YZ) |
| 3 | G20, G21 | Unit mode (inches/millimeters) |
| 4 | G90, G91 | Distance mode (absolute/incremental) |
| 5 | G93, G94 | Feed mode (inverse time/units per minute) |
| 6 | G53 | Absolute override (machine coordinates) |
| 7 | M3, M4, M5 | Spindle control (CW/CCW/stop) |
| 8 | M7, M8, M9 | Coolant control (mist/flood/stop) |
| 9 | M0, M1, M2, M30, M60 | Program flow (pause/optional pause/end) |
| 10 | M48, M49 | Feed/speed override switch |

#### Unsupported Features

| Feature | Description |
|------|------|
| Canned Cycles | G81-G89 not implemented |
| Tool Radius Compensation | G41/G42 not implemented |
| A/B/C axes | Only X/Y/Z three axes supported |
| Expression evaluation | G-code expressions not supported |
| Variables | G-code variables not supported |
| Multiple coordinate systems | G54-G59 not implemented |
| Multiple homing positions | Only one homing position supported |
| Probing | G38.2-G38.3 (partial support, configuration-dependent) |
| Override control | M48/M49 (partial support, configuration-dependent) |


### 2.4 Motion Planner

GRBL's motion planner is the system's core optimization engine:

#### Look-ahead Planning

```
G-code line -> parser -> planner buffer (Ring Buffer, 16 blocks) -> segment buffer -> stepper ISR
```

The planner buffer is a **16-block ring buffer** that stores multiple motion blocks, allowing the system to look ahead across multiple motions and perform speed optimization.

#### Speed Optimization Algorithm

GRBL uses a **two-pass recalculation** algorithm to optimize speed profiles:

| Pass | Direction | Purpose |
|------|------|------|
| **Reverse Pass** | From last block to first block | Compute each block's maximum entry speed (constrained by exit speed) |
| **Forward Pass** | From first block to last block | Ensure acceleration does not exceed capability (constrained by entry speed) |

#### Trapezoidal Acceleration Profile

```
nominal_rate*entry_factor -->   +
                                 |             + <-- nominal_rate*exit_factor
                                 +-------------+
                                      time -->

                           +--------+   <-- nominal_rate
                          /          \
```

| Parameter | Description | Unit |
|------|------|------|
| `nominal_rate` | Nominal rate (maximum speed within the segment) | steps/min |
| `initial_rate` | Entry speed | steps/min |
| `final_rate` | Exit speed | steps/min |
| `accelerate_steps` | Number of steps in the acceleration phase | steps |
| `decelerate_steps` | Number of steps in the deceleration phase | steps |
| `plateau_steps` | Number of steps in the constant-speed phase | steps |

#### Trapezoid Computation Pseudocode

```c
// planner.c - trapezoid parameter computation
static void calculate_trapezoid_for_block(block_t *block, float entry_factor, float exit_factor) {
    block->initial_rate = ceil(block->nominal_rate * entry_factor);
    block->final_rate = ceil(block->nominal_rate * exit_factor);
    int32_t accel_per_min = block->rate_delta * ACCELERATION_TICKS_PER_SECOND * 60.0;
    int32_t accelerate_steps = ceil(estimate_acceleration_distance(
        block->initial_rate, block->nominal_rate, accel_per_min));
    int32_t decelerate_steps = floor(estimate_acceleration_distance(
        block->nominal_rate, block->final_rate, -accel_per_min));
    int32_t plateau_steps = block->step_event_count - accelerate_steps - decelerate_steps;
    if (plateau_steps < 0) {
        accelerate_steps = ceil(intersection_distance(
            block->initial_rate, block->final_rate, accel_per_min, block->step_event_count));
        plateau_steps = 0;
    }
    block->accelerate_until = accelerate_steps;
    block->decelerate_after = accelerate_steps + plateau_steps;
}
```

### 2.5 Stepper Control

#### Bresenham Line Algorithm

GRBL uses the **Bresenham line algorithm** to achieve multi-axis synchronized stepping rather than DDA (digital differential analyzer):

| Advantage | Description |
|------|------|
| Accuracy | The Bresenham algorithm uses integer counters, with no floating-point rounding error |
| Low overhead | Requires only addition/subtraction, no multiplication or division |
| Multi-axis synchronization | All axes are computed synchronously within the same ISR cycle |

#### Stepper ISR Data Structure

```c
// stepper.c - stepper ISR data structure
typedef struct {
    uint32_t counter_x,       // Bresenham counter - X axis
             counter_y,       // Bresenham counter - Y axis
             counter_z;       // Bresenham counter - Z axis
    uint32_t step_count;      // remaining steps within the segment
    uint8_t execute_step;     // execute-step flag
    uint8_t step_outbits;     // next step output bits
    uint8_t dir_outbits;      // direction output bits
    st_block_t *exec_block;   // current execution block
    segment_t *exec_segment;  // current execution segment
} stepper_t;
```

#### AMASS (Adaptive Multi-Axis Step Smoothing)

AMASS is GRBL's innovative algorithm that solves Bresenham's **multi-axis aliasing** effect at low frequencies:

| AMASS level | Bit shift | ISR frequency multiplier | Non-dominant axis step resolution |
|-----------|--------|------------|---------------|
| Level 0 (no AMASS) | 0 | x1 | Non-primary axes step only when the primary axis steps |
| Level 1 | 1 bit | x2 | Non-dominant axes can step within 2 ISR cycles |
| Level 2 | 2 bits | x4 | Non-dominant axes can step within 4 ISR cycles |
| Level 3 | 3 bits | x8 | Non-dominant axes can step within 8 ISR cycles |

AMASS increases Bresenham resolution through **bit-shift** operations rather than multiplication, eliminating multi-axis aliasing while retaining Bresenham's accuracy:

```
Level 1: Bresenham step_count << 1 (x2), ISR frequency x2
Level 2: Bresenham step_count << 2 (x4), ISR frequency x4
Level 3: Bresenham step_count << 3 (x8), ISR frequency x8
```

The AMASS adaptive level depends on the step frequency:
- High frequency (> 20kHz): AMASS usually not needed
- Medium frequency (5-20kHz): Level 1
- Low frequency (0-5kHz): Level 2-3

### 2.6 Real-time Command System

GRBL's real-time command system responds at any moment during runtime without waiting for the current motion to finish:

#### Real-time Command Characters

| Command | ASCII | Function | Description |
|------|-------|------|------|
| `~` | 0x7E | Reset | Immediately stop all motion, reset the system |
| `!` | 0x21 | Feed Hold | Decelerate to a stop of the current motion |
| `?` | 0x3F | Status Report | Return the current state (position/mode/error) |
| `*` | 0x2A | Real-time override command | Real-time feed/spindle speed override (v1.1) |
| `$` | 0x24 | System command (Settings) | Configure/query system settings |

#### Real-time Execution Flags

```c
// system real-time execution flag bits (8 bits, one command per bit)
typedef struct {
    uint8_t abort;                 // system reset flag
    uint8_t state;                 // system state
    volatile uint8_t execute;      // real-time command execution flags (global volatile)
    // bit definitions of execute:
    //   EXEC_CYCLE_START  (bit 0)
    //   EXEC_CYCLE_STOP   (bit 1)
    //   EXEC_FEED_HOLD    (bit 2)
    //   EXEC_RESET        (bit 3)
    //   EXEC_SAFETY_DOOR  (bit 4)
    //   EXEC_HOMING_CYCLE (bit 5)
    //   EXEC_MOTOR_ENABLE (bit 6)
    //   EXEC_MOTOR_DISABLE(bit 7)
} system_t;
```

Real-time command priority: Reset > Safety Door > Feed Hold > Cycle Start

### 2.7 Hardware Abstraction Layer (CPU Mapping)

GRBL's **CPU mapping system** provides hardware independence:

#### Supported CPU Platforms

| Platform | CPU | Flash | RAM | Pin count | Notes |
|------|-----|-------|-----|--------|------|
| ATmega328p | 8-bit AVR | 32KB | 2KB | 28 | Arduino Uno (officially supported) |
| ATmega2560 | 8-bit AVR | 256KB | 8KB | 54 | Arduino Mega (community supported) |

#### CPU Mapping File Structure

```c
// cpu_map_atmega328p.h - example fragment
#define GRBL_PLATFORM "Atmega328p"

// stepper pin definitions
#define STEPPING_DDR        DDRD
#define STEPPING_PORT       PORTD
#define STEPPING_BIT        2     // Pin D2

#define DIRECTION_DDR       DDRD
#define DIRECTION_PORT      PORTD
#define DIRECTION_BIT       5     // Pin D5

#define STEP_ENABLE_DDR     DDRB
#define STEP_ENABLE_PORT    PORTB
#define STEP_ENABLE_BIT     4     // Pin D10

// limit switch pins
#define LIMIT_DDR           DDRB
#define LIMIT_PIN           PINB
#define LIMIT_PORT          PORTB
#define LIMIT_MASK          0x07  // Pins D8-D10
```

### 2.8 EEPROM Configuration Storage

GRBL uses **EEPROM** to store runtime configuration, providing retention across power loss:

#### Core Configuration Parameters

| Setting | EEPROM address | Description | Unit | Default value |
|------|-----------|------|------|--------|
| `$0` | Step pulse time | Step pulse width | μs | 4.0 |
| `$1` | Step idle delay | Delay from step pulse to direction | ms | 0 |
| `$2` | Step baud rate | Serial communication baud rate | bps | 115200 |
| `$3` | Step baud rate | Serial communication baud rate | bps | 115200 |
| `$10` | X-axis steps/mm | X-axis resolution | steps/mm | 200.0 |
| `$11` | Y-axis steps/mm | Y-axis resolution | steps/mm | 200.0 |
| `$12` | Z-axis steps/mm | Z-axis resolution | steps/mm | 2500.0 |
| `$20` | X-axis max speed | X-axis maximum speed | mm/min | 1000.0 |
| `$21` | Y-axis max speed | Y-axis maximum speed | mm/min | 1000.0 |
| `$22` | Z-axis max speed | Z-axis maximum speed | mm/min | 1000.0 |
| `$23` | X-axis acceleration | X-axis acceleration | mm/s² | 500.0 |
| `$24` | Y-axis acceleration | Y-axis acceleration | mm/s² | 500.0 |
| `$25` | Z-axis acceleration | Z-axis acceleration | mm/s² | 500.0 |
| `$26` | Feed rate | Default feed rate | mm/min | 2500.0 |
| `$27` | Rapid rate | Default rapid traverse rate | mm/min | 5000.0 |
| `$28` | Step idle delay | Stepper motor disable delay | ms | 25 |
| `$29` | Status report enable | Status report format | bit | 10 |
| `$30` | Homing enable | Power-up homing enable | bit | 0 |
| `$31` | Homing offset | Homing offset amount | mm | 0.0 |
| `$32` | Soft limit enable | Soft limit protection enable | bit | 0 |
| `$33` | Homing direction mask | Homing direction mask | bit | 0 |
| `$34` | Homing rapid rate | Homing rapid rate | mm/min | 8000.0 |
| `$35` | Homing feed rate | Homing slow rate | mm/min | 500.0 |
| `$36` | Homing delay | Delay after homing trigger | ms | 250 |
| `$37` | Homing offset | Offset after homing | mm | 5.0 |

#### System Command Interface

| Command | Function |
|------|------|
| `$` | List all settings |
| `$N` | Set the default value of N |
| `$Nx=value` | Set N to value |
| `$G` | View G-code modal state |
| `$I` | View machine ID |
| `$C` | Load default configuration |
| `$X` | Unlock alarm state |
| `$H` | Execute homing cycle |
| `$J=X...Y...Z...F...` | Manual move |


### 2.9 Serial Communication Protocol

GRBL uses **asynchronous serial communication** (UART) to communicate with the host:

#### Communication Parameters

| Parameter | Value |
|------|-----|
| Baud rate | 115200 bps (default, since v0.9h) |
| Data bits | 8 |
| Stop bits | 1 |
| Parity | None |

#### Flow Control Protocol

GRBL uses a **line-buffered protocol**:

```
host sends -> [G-code line or $ command] -> terminated by CR/LF
            GRBL processes -> responds "ok" or "error:..."
```

| Response type | Format | Meaning |
|---------|------|------|
| `ok` | Single line | Command successfully received |
| `error:` | `error: <message>` | Command execution error |
| `ALARM:` | `ALARM: <message>` | System alarm |
| `<Idle>...` | Status report | Current system state |
| `[MSG:...` | `[MSG: <message>]` | Informational message |

#### Status Report Format (v1.1)

```
<Idle|MPos:10.000,20.000,30.000|WPos:10.000,20.000,30.000|Bf:16,128|Ov:100,100,100|F:2500.000|Pn:---|Fs:0.0>
```

| Field | Meaning |
|------|------|
| `MPos` | Machine coordinate position (mm) |
| `WPos` | Work coordinate position (mm) |
| `Bf` | Buffer usage (planner/serial) |
| `Ov` | Real-time overrides (feed/spindle/feed rate) |
| `F` | Current feed rate (mm/min) |
| `Pn` | Probe state (--- or x/y/z) |
| `Fs` | Current state (0=Idle, 1=Cycle, 2=Hold) |

### 2.10 Spindle and Coolant Control

#### Spindle Control Interface

GRBL v1.1 supports a **variable spindle speed**:

| Mode | Control method | Pin |
|------|---------|------|
| PWM (default) | Spindle speed controlled via PWM | D11 (S pin) |
| Digital (on/off) | Start/stop control only | D11 (S pin) |
| Analog (DAC) | Controlled via an analog signal | Configuration-dependent |

| M-code | Function |
|--------|------|
| M3 | Spindle forward (CW) |
| M4 | Spindle reverse (CCW) |
| M5 | Spindle stop |

#### Coolant Control Interface

| M-code | Function |
|--------|------|
| M7 | Mist coolant on |
| M8 | Flood coolant on |
| M9 | Coolant off |

#### Laser Mode

GRBL v1.1 introduces **laser mode**, enabled via configuration:

| Characteristic | Description |
|------|------|
| Laser enable | Define `ENABLE_LASER` in config.h |
| Spindle speed control | Laser power controlled via S code |
| Laser output | Spindle PWM output controls laser power |
| Speed synchronization | Laser power synchronized with feed rate (laser mode) |

---

## 3. Functionality Overview

### 3.1 Main Functional Modules

| Module | File | Responsibility |
|------|------|------|
| G-code parser | gcode.c/h | RS274/NGC G-code parsing, two-pass parsing |
| Motion planner | planner.c/h | Look-ahead planning, speed optimization, trapezoid profiles |
| Stepper module | stepper.c/h | Bresenham step generation, AMASS smoothing |
| Protocol handler | protocol.c/h | Serial communication, real-time commands, state machine |
| Settings management | settings.c/h | EEPROM configuration storage/loading |
| Reporting system | report.c/h | Status reports, error messages |
| Spindle control | spindle_control.c/h | Spindle start/stop, PWM control |
| Coolant control | coolant_control.c/h | Coolant on/off control |
| Limit system | limits.c/h | Hard limits, soft limits, homing |
| Probe system | probe.c/h | Probe detection |
| System control | system.c/h | System state management, alarms |
| CPU mapping | cpu_map.h | Hardware pin mapping |
| Main loop | main.c | Initialization, main loop, system reset |

### 3.2 Configuration Parameters (Settings)

#### Stepper Parameters

| Setting | Description | Range | Unit |
|------|------|------|------|
| `$0` | Step pulse time | 4-500 | μs |
| `$1` | Step-to-direction delay | 0-500 | ms |
| `$2` | Step enable inversion interval | 0-255 | ms |

#### Axis Parameters

| Setting | Description | Range | Unit |
|------|------|------|------|
| `$10`-`$12` | Steps/mm | >0 | steps/mm |
| `$20`-`$22` | Maximum speed | >0 | mm/min |
| `$23`-`$25` | Acceleration | >0 | mm/s² |

#### System Parameters

| Setting | Description | Range | Unit |
|------|------|------|------|
| `$26` | Default feed rate | >0 | mm/min |
| `$27` | Default rapid rate | >0 | mm/min |
| `$28` | Step idle delay | 0-1000 | ms |
| `$29` | Status report format | bit | bit |
| `$30` | Homing enable | bit | bit |
| `$31` | Homing mode | bit | bit |
| `$32` | Soft limits | bit | bit |

### 3.3 Real-time Command Reference

| Command | Function | Timing |
|------|------|------|
| `~` | System reset | Any state |
| `!` | Feed hold | In motion (STATE_CYCLE) |
| `?` | Status query | Any state |
| `$` | Settings query | IDLE state |
| `$N` | Set default value | IDLE state |
| `$H` | Homing cycle | IDLE state |
| `$X` | Unlock alarm | ALARM state |

### 3.4 Compile-time Configuration Options (config.h)

GRBL enables/disables features through **compile-time configuration** (config.h):

| Option | Default | Function |
|------|------|------|
| `N_AXIS` | 3 | Number of supported axes (3 or 4) |
| `REPORT_REALTIME_STATUS` | Enabled | Real-time status reporting |
| `REPORT_INTERPRETER_STATE` | Enabled | G-code parsing state |
| `REPORT_BUFFER_STATUS` | Enabled | Buffer status reporting |
| `REPORT_OVERRIDES` | Enabled | Real-time override reporting |
| `REPORT_BUILD_INFO` | Disabled | Version information reporting |
| `REPORT_CONFIG_VALUES` | Disabled | Compile-time configuration reporting |
| `ENABLE_LASER` | Disabled | Laser mode |
| `REPORT_SPINDLE_RPM` | Disabled | Spindle RPM reporting |
| `ENABLE_PARKING_MOTION` | Disabled | Parking motion |
| `ENABLE_SOFTWARE_DEBOUNCE` | Disabled | Software debounce |
| `ENABLE_CONTROL_MEMORY` | Disabled | Control memory enable |
| `ENABLE_SAFETY_DOOR_INPUT` | Disabled | Safety door input |
| `ENABLE_PROBE_INPUT` | Enabled | Probe input |
| `N_LIMIT_PINS` | 3 | Number of limit pins |
| `N_CONTROL_PINS` | 1 | Number of control pins |
| `CONTROL_INVERT_MASK` | 0 | Control pin invert mask |


---

## 4. Current State and Ecosystem

### 4.1 Current Version and Activity

| Metric | Data |
|------|------|
| Original repository grbl/grbl Stars | ~6,100 |
| Original repository grbl/grbl Forks | ~3,200 |
| Current repository gnea/grbl Stars | ~1,400 |
| Current repository gnea/grbl Forks | ~1,100 |
| Last commit | 2019-08-25 (v1.1h release) |
| Latest version | v1.1h (2019-08-25) |
| Repository language | C (98%+) |
| Open-source license | GPL-3.0 |

#### Version Evolution

| Version | Release date | Key features | Status |
|------|---------|---------|------|
| v0.5 | 2011 | Basic CNC controller | Archived |
| v0.6 | 2012 | Basic feed control | Archived |
| v0.7 | 2013 | Multi-axis support | Archived |
| v0.8 | 2013 | Homing function, serial communication | Archived |
| v0.9 | 2014-2016 | Stable version (v0.9j final, 2016-03-17) | Stable |
| v1.0 | 2016 | Preview version (testing new features) | Deprecated |
| v1.1 | 2016-2019 | Real-time overrides, laser mode, CoreXY | Stable (v1.1h final, 2019-08-25) |

### 4.2 Community Size/User Base

#### Usage Statistics (LaserGRBL telemetry, 2019-12)

Version distribution based on ~75,000 independent installations:

| Version | Installations | Share | Release year |
|------|--------|------|---------|
| v1.1f | 34,485 | 45.63% | 2017 |
| v0.9j | 15,013 | 19.87% | 2016 |
| v0.9i | 9,177 | 12.14% | 2015 |
| v1.1g | 4,952 | 6.55% | 2018 |
| v1.1h | 3,598 | 4.76% | 2019 |
| v1.1e | 2,702 | 3.58% | 2016 |
| v0.8c | 2,512 | 3.32% | 2013 |
| Other | ~1,500 | ~2.0% | - |

#### OEM Usage Data

| Manufacturer | Device count | Main versions | Notes |
|--------|--------|---------|------|
| An OEM manufacturer | 10,000+ | 1.0c (~8000), 0.9g (~2000) | Custom PCB |
| Various CNC kits | estimated 100,000+ | 0.9j, 1.1f | Pre-installed firmware |

### 4.3 Ecosystem

| Ecosystem component | Description |
|---------|------|
| **GRBL v0.9** | Classic stable version, still widely used |
| **GRBL v1.1** | Latest version, real-time overrides/laser/CoreXY |
| **Grbl-Mega** | Mega2560 platform port (community maintained) |
| **grblHAL** | GRBL refactoring based on HAL architecture (grblHAL project) |
| **GRBL-Panel** | Cross-platform GUI (C#/.NET) |
| **Universal Gcode Sender (UGS)** | Java cross-platform G-code sender |
| **bCNC** | Python/Tkinter G-code sender |
| **LaserGRBL** | Laser-specific GUI (Java) |
| **PicSender** | Laser engraving-specific software |
| **CNCjs** | Modern Web-based G-code sender |
| **OpenBuilds** | CNC kits and accessories |
| **Smoothieware** | Modern firmware inspired by GRBL |
| **Marlin** | 3D printing firmware inspired by GRBL |

### 4.4 Latest Development Trends

#### v1.1 Series Development (2016-2019)

| Time | Event |
|------|------|
| 2016-10 | v1.1 Public Beta released, real-time override feature first appeared |
| 2016-12 | v1.1e officially released to master |
| 2017-02 | v1.1f released |
| 2018-10 | v1.1g released |
| 2019-08 | v1.1h released (final stable version) |

#### Key v1.1 New Features

1. **Real-time Overrides** — adjust feed/spindle speed/feed rate in real time during motion, with millisecond-level response
2. **Laser Mode** — supports laser cutting/engraving, with power synchronized to feed rate
3. **CoreXY Support** — supports CoreXY kinematics (Delta printers etc.)
4. **Safety Door Support** — safety door input and action
5. **Configuration Flexibility** — more compile-time configuration options
6. **Status Report Improvements** — more information, more compact status report format

#### Current State (2024+)

- **Official repositories archived** — grbl/grbl is archived, gnea/grbl is the current official repository
- **Community maintained** — core development activity has decreased, mainly community maintained
- **grblHAL project** — refactors GRBL into a HAL architecture (similar to LinuxCNC's HAL), supporting multiple platforms (STM32/ESP32)
- **Grbl-Mega** — Mega2560 port, but the core algorithms are the same as GRBL
- **Successor projects** — Smoothieware, Marlin, Klipper and other projects inspired by GRBL

### 4.5 Security Assessment

#### Known Security Considerations

- **No built-in network security** — the traditional design assumes the control system is physically isolated
- **Serial communication** — UART communication is unencrypted, assuming physical security
- **EEPROM configuration** — sensitive configuration is stored in EEPROM without encryption protection
- **No access control** — no user authentication/authorization mechanism
- **No log auditing** — no operation log recording
- **Real-time control risk** — a wrong G-code can cause a physical collision

#### Security Comparison with Machinekit/LinuxCNC

| Security dimension | GRBL | Machinekit | OpenDIADS reference |
|---------|------|------------|-------------|
| Network security | None | Yes (Machinetalk WebSocket) | Planned (JSON-RPC) |
| Access control | None | None | Planned (LockLevel) |
| Configuration encryption | None (EEPROM plaintext) | None | Planned |
| Physical safety | None (serial) | None (Machinetalk) | Planned |
| Error recovery | Yes (reset/alarm) | Yes (HAL state machine) | Yes (Signal/StreamChannel) |


---

## 5. Market Positioning

### 5.1 Main Application Industries and Scenarios

| Industry | Typical application | Recommended configuration |
|------|---------|---------|
| DIY makers | 3D printers, CNC mills, laser cutters | Arduino Uno + GRBL v1.1 |
| Small manufacturing | Desktop CNC machining, PCB mills | Arduino Uno + GRBL v1.1 |
| Laser engraving | Laser cutters/engravers | Arduino Uno + GRBL v1.1 (laser mode) |
| Education and training | CNC/embedded systems teaching | Arduino Uno + GRBL v0.9 |
| Prototype development | Rapid CNC prototype validation | Arduino Uno + GRBL v1.1 |
| OEM kits | Pre-installed CNC kits, laser kits | Arduino Uno + GRBL custom firmware |
| Robotics | Delta robots, CoreXY printers | Arduino Uno + GRBL v1.1 (CoreXY) |

### 5.2 Competitor Comparison

| Dimension | GRBL | Marlin | Klipper | LinuxCNC | Machinekit | Smoothieware |
|------|------|--------|---------|----------|------------|-------------|
| Target platform | AVR 8-bit (328p) | AVR/ARM | ARM + Linux + MCU | x86 mainly | ARM + x86 | ARM Cortex-M |
| Memory footprint | ~32KB Flash | ~128KB+ | ~1MB+ | hundreds of MB | tens of MB | ~1MB |
| Real-time capability | Hard real-time (interrupt) | Hard real-time (interrupt) | Linux + MCU separation | RT-PREEMPT | RT-PREEMPT/Xenomai | RTOS (ChibiOS) |
| Step accuracy | 30kHz (Bresenham) | ~30kHz (DDA) | 25μs (MCU) | ~1kHz (HAL) | ~1kHz (HAL) | ~20kHz |
| Axes | 3-4 axes | 3-6+ axes | 6+ axes | 9 axes (theoretical) | 9 axes (theoretical) | 3-6+ axes |
| Kinematics | Cartesian/arc | Cartesian/arc/Delta | Cartesian/arc/Delta/SCARA | Cartesian/arc/5-axis | Cartesian/arc/5-axis | Cartesian/arc/Delta |
| Closed-loop support | None (open loop) | Limited | None (open loop) | Yes (PID + encoder) | Yes (PID + encoder) | Yes |
| Configuration method | EEPROM ($ commands) | config.h + EEPROM | printer.cfg | HAL scripts | HAL scripts | config.ini |
| Learning cost | Very low | Low | Medium | High | High | Low |
| Community activity | Low (archived) | Very high | Very high | Medium | Very low | Medium |
| License | GPL-3.0 | GPL-3.0 | GPL-3.0 | GPL-2.0 | GPL-2.0 | GPL-3.0 |
| Cost | ~$25 (Arduino) | ~$25 (Arduino) | ~$200+ (Pi + MCU) | ~$200+ (PC) | ~$200+ (BeagleBone) | ~$25 (STM32) |

### 5.3 Detailed Comparison with Other Embedded Firmware

#### GRBL vs Marlin

| Dimension | GRBL | Marlin |
|------|------|--------|
| Main use | CNC mill/laser | 3D printer |
| Algorithm | Bresenham | DDA |
| Temperature control | None | Yes (PID heated bed/hotend) |
| 3D printing features | None | Yes (retraction, extrusion, layering) |
| Hardware abstraction | CPU mapping | Pin mapping + board definitions |
| Configuration method | EEPROM + config.h | config.h + menus |
| Extensibility | Limited | High (LCD/SD/touch) |

#### GRBL vs Klipper

| Dimension | GRBL | Klipper |
|------|------|---------|
| Architecture | Single MCU | Linux host + separate MCU |
| Compute resources | 32KB Flash / 2KB RAM | Host: hundreds of MB / MCU: 8KB+ |
| Step accuracy | 30kHz (Bresenham) | 25μs (MCU) |
| Input shaping | None | Yes (Input Shaping) |
| Multi-axis synchronization | 3-4 axes | 6+ axes |
| Learning curve | Very low | Medium |
| Extensibility | Limited (EEPROM) | High (Python plugins) |
| Hardware requirements | Arduino Uno ($25) | Pi + MCU ($200+) |

### 5.4 Cost Analysis

#### GRBL Typical Hardware Cost

| Component | Price | Notes |
|------|------|------|
| Arduino Uno | $25-35 | Official or compatible board |
| Stepper motor driver board | $20-50 | A4988/TMC2208 etc. |
| Stepper motor | $30-80/each | 42 or 57 stepper motor |
| Limit switch | $5-10/each | Mechanical or optical |
| Spindle/laser | $100-500 | Depends on the application |
| **Total (3 axes)** | **$200-500** | Entry-level CNC system |

#### Cost Comparison with Machinekit/LinuxCNC

| Platform | Hardware cost | Learning cost | Suitable scenario |
|------|---------|---------|---------|
| GRBL | $200-500 | Very low | Desktop CNC/laser |
| Marlin | $200-500 | Low | 3D printing |
| Klipper | $400-800 | Medium | High-end 3D printing/CNC |
| Machinekit | $400-1000 | High | Embedded CNC |
| LinuxCNC | $500-2000+ | High | Industrial CNC |

### 5.5 Commercial Application Cases

GRBL has been widely pre-installed in CNC kits by many OEM manufacturers:

| Manufacturer/kit | Application | Version used |
|-----------|------|---------|
| Various desktop CNC kits | 3-axis CNC mills | v0.9j, v1.1f |
| Laser cutter kits | Desktop laser cutting | v1.1 (laser mode) |
| 3D printer kits | CoreXY/Delta 3D printing | v1.1 (CoreXY) |
| PCB mill kits | PCB milling | v0.9j |
| An OEM manufacturer (10,000+ devices) | Customized PCB | v1.0c (custom firmware) |


---

## 6. Product Highlights

### 6.1 Unique Advantages over Similar Products

1. **Extreme resource utilization** — implements a complete 3-axis CNC controller on an ATmega328p (32KB Flash, 2KB RAM)
   - Total code size < 32KB, making full use of MCU resources
   - Interrupt-driven hard real-time control, no RTOS needed
   - Minimal memory model, no stack overflow risk

2. **Bresenham algorithm** — uses integer arithmetic for accurate multi-axis synchronization, with no floating-point error
   - Compared with the DDA algorithm (used by Marlin), Bresenham is more efficient on an 8-bit MCU
   - AMASS adaptive smoothing solves Bresenham's low-frequency multi-axis aliasing problem

3. **Zero-configuration deployment** — flash the firmware and it runs, no configuration file needed
   - EEPROM stores all runtime configuration; changing parameters requires no re-flashing
   - All parameters can be configured via serial `$` commands

4. **Real-time overrides** — millisecond-level real-time parameter adjustment introduced in v1.1
   - Adjust feed/spindle speed in real time during motion
   - Compared with traditional approaches (waiting for the current motion to finish), the response speed is orders of magnitude faster

5. **Minimal G-code implementation** — supports the most commonly used G-code subset
   - Two-pass parsing design, compact and efficient code
   - Modal group design conforms to the RS274/NGC standard

6. **Open ecosystem** — a large number of third-party GUI tools and hardware extensions
   - UGS, CNCjs, bCNC and other cross-platform GUIs
   - LaserGRBL, PicSender and other professional laser tools

### 6.2 Signature Features or Design Philosophy

#### "30kHz jitter-free step pulses"

GRBL achieves **30kHz stable, jitter-free step pulses** on an ATmega328p, which is its core performance metric:

| Parameter | Value |
|------|-----|
| Step frequency upper limit | 30,000 Hz |
| ISR execution time | ~5μs (typical), ~25μs (maximum) |
| ISR period | 33.3μs @ 30kHz |
| Step pulse width | 4μs (default, adjustable) |

#### "Bresenham beats DDA"

GRBL's choice of the Bresenham line algorithm over DDA (digital differential analyzer) is based on the realities of an 8-bit MCU:

| Algorithm | Advantages | Disadvantages | Reason for GRBL's choice |
|------|------|------|-------------|
| **Bresenham** | Integer arithmetic, accurate, low overhead | Multi-axis low-frequency aliasing | The 8-bit MCU has no hardware floating-point unit |
| **DDA** | Smooth, no aliasing | Requires floating-point arithmetic, high resource consumption | ATmega328p has no FPU |

The AMASS algorithm compensates for Bresenham's shortcomings at low frequencies, enabling GRBL to achieve smooth motion while retaining low overhead.

#### "Interrupts are everything"

GRBL's entire real-time control is interrupt-based; the main loop only handles protocol and initialization:

| Component | Execution mode | Real-time requirement |
|------|---------|---------|
| Step pulse generation | Timer1 COMPA interrupt | Hard real-time (33.3μs @ 30kHz) |
| Step pulse falling edge | Timer0 OVF interrupt | Hard real-time (~5μs) |
| Serial data reception | Serial RX interrupt | Medium real-time (115200 bps) |
| Control pin input | Pin Change interrupt | High real-time (immediate response) |
| Motion planning | Main loop | Soft real-time |
| G-code parsing | Main loop | Non-real-time |

#### "Separation of command interpretation and execution"

GRBL's architecture separates command interpretation (main loop) from motion execution (interrupt):

```
G-code line → parser → planner buffer → segment buffer → stepper ISR (interrupt)
    ^                              |
    |                              v
main loop (non-real-time)     interrupt (hard real-time)
```

This separation allows GRBL to:
- Avoid affecting the accuracy of step pulses during motion planning
- Avoid affecting the motion in progress when G-code parsing fails
- Respond to real-time commands at any time during motion

### 6.3 Innovative Design Philosophy

#### "Implementing a CNC controller in 32KB"

GRBL's design philosophy is **"implementing usable CNC control under extremely constrained resources"**:

```
32KB total Flash space
|
+-- about 30KB: core code (parser/planner/stepper/protocol)
|   |-- gcode.c: about 5KB
|   |-- planner.c: about 4KB
|   |-- stepper.c: about 5KB
|   |-- protocol.c: about 4KB
|   |-- settings.c: about 2KB
|   |-- main.c: about 1KB
|   |-- other (spindle/limits/report): about 9KB
|
+-- about 2KB: startup code, interrupt vectors, EEPROM configuration
```

#### "Interrupt-priority real-time model"

GRBL's real-time model is entirely based on priority interrupts:

```
Priority: Reset > Safety Door > Feed Hold > Cycle Start > stepper ISR
```

- All high-priority commands are passed through volatile flag bits
- The main loop periodically checks the flag bits and executes them
- The stepper ISR is not affected by the main loop's state

#### "EEPROM is configuration"

GRBL stores all runtime configuration in EEPROM, requiring no re-flashing:

- Settings persistence (retained across power loss)
- Modified via serial `$` commands
- Supports default configuration restoration (`$C`)
- Supports settings backup/restore


---

## 7. Reference Value for OpenDIADS

### 7.1 Borrowable Architecture Design/Philosophy

#### 1. Interrupt-driven real-time control model

GRBL's **interrupt-driven model** is a model for real-time control on resource-constrained embedded systems:

```
main loop (protocol/parsing)  <->  interrupt (step pulse generation)
     non-real-time                      hard real-time
```

**OpenDIADS reference**:
- The OpenDIADS HAL's **RT data plane** (< 1μs) can reference GRBL's pure interrupt-driven mode
- Resource-constrained scenarios (e.g., embedded MCU running HAL components) can borrow GRBL's memory-minimization design
- OpenDIADS's **AMW abstraction layer** can provide an interrupt scheduling interface similar to GRBL on an MCU

#### 2. Bresenham step algorithm

GRBL's decision to choose Bresenham over DDA is based on hardware constraints and is of reference significance for OpenDIADS's stepper control:

| Scenario | Algorithm choice | Reason |
|------|---------|------|
| 8-bit MCU (no FPU) | Bresenham | Integer arithmetic, low overhead |
| 32-bit MCU (with FPU) | DDA | Floating-point arithmetic, better smoothness |
| Resources not limited | DDA + feed-forward | Highest accuracy and smoothness |

**OpenDIADS reference**: the OpenDIADS HAL component library can provide multiple step algorithm options, automatically selecting the optimal algorithm based on the target platform.

#### 3. Separation of motion planning and execution

GRBL's **planner buffer + segment buffer** two-level buffer design:

```
G-code line → parser → planner buffer (16 blocks) → segment buffer → stepper ISR
```

- Planner buffer: stores multiple motion blocks, allowing look-ahead optimization
- Segment buffer: decomposes motion blocks into constant-speed segments for the stepper ISR to execute

**OpenDIADS reference**:
- The OpenDIADS **StreamChannel** primitive can reference this layered buffer model
- The RT data plane (step execution) is separated from the I/O communication plane (planning), lowering real-time requirements
- OpenDIADS **amw**'s **HalTransport** abstraction layer can reference GRBL's **stepper module** design

#### 4. Minimal configuration storage (EEPROM)

GRBL uses **EEPROM** to store configuration, modified via serial `$` commands:

**OpenDIADS reference**:
- The **static configuration** of OpenDIADS HAL components can reference GRBL's EEPROM model
- Component parameters are persisted through the HalConfig interface
- Runtime configuration changes require no recompilation/re-flashing

#### 5. Real-time command system

GRBL's **real-time commands** are passed through volatile flag bits and can be responded to in any state at any time:

**OpenDIADS reference**:
- The OpenDIADS **RPC** primitive can reference GRBL's real-time command system
- Control commands (such as reset/stop) can be designed as a low-latency channel
- Status queries are implemented through the **Signal** primitive

### 7.2 Porting/Adaptation-Capable Technology Modules

| Technology module | Description | Porting value |
|---------|------|---------|
| **G-code parser** | Two-pass parsing, modal group implementation | High, OpenDIADS can integrate a G-code parser as a HAL component |
| **Motion planner** | Look-ahead planning, trapezoid profiles, speed optimization | High, OpenDIADS StreamChannel can integrate this planner |
| **Bresenham stepping** | Integer arithmetic, multi-axis synchronization | Medium, the OpenDIADS HAL component library can include this algorithm |
| **AMASS smoothing** | Adaptive multi-axis smoothing algorithm | Medium, a reference implementation for low-frequency step smoothing |
| **CPU mapping system** | Hardware-independent pin mapping | High, OpenDIADS HAL drivers can reference this pattern |
| **EEPROM configuration** | Configuration storage with power-loss retention | Medium, a reference for persisting OpenDIADS component configuration |
| **Real-time commands** | Real-time command system via volatile flag bits | Medium, a reference for OpenDIADS RPC control commands |
| **Serial protocol** | Line-buffered serial communication protocol | Low, OpenDIADS has the JSON-RPC protocol |

### 7.3 Differences and Complementarity with OpenDIADS Positioning

| Dimension | GRBL | OpenDIADS |
|------|------|------|
| Core positioning | Embedded CNC controller | Industrial control system simulation platform |
| Target platforms | 8-bit AVR MCU (32KB Flash) | Multi-platform (Linux/MCU/FPGA) |
| Real-time capability | Hard real-time (interrupt, 30kHz) | Hard real-time (amw, <1μs) + soft real-time (I/O, ~10μs) |
| Motion control | 3-4 axes (Cartesian/arc/CoreXY) | Planned: multi-axis (HAL components) |
| Communication protocol | Serial UART (115200 bps) | JSON-RPC/REST + HAL primitives |
| Closed-loop support | None (open-loop stepping) | Yes (HAL encoder/PID components) |
| Programmability | EEPROM settings + config.h | Programmable HAL components + Studio IDE |
| Security mechanisms | None (physical isolation assumed) | LockLevel + Config Barrier |

**Complementary relationship**:

- GRBL's **minimal design** provides OpenDIADS with a reference pattern for a **"lightweight embedded controller"**
- OpenDIADS's **HAL abstraction layer** can encapsulate GRBL's motion planning algorithms as HAL components
- GRBL's **Bresenham + AMASS** algorithms can serve as reference implementations for the OpenDIADS HAL component library
- OpenDIADS's **Simulator** capability can include GRBL-style CNC scenario simulation

### 7.4 Detailed Comparative Analysis: OpenDIADS HAL vs GRBL Motion Control

| Dimension | GRBL motion control | OpenDIADS HAL (design) |
|------|-------------|-------------------|
| Control model | Interrupt-driven (ISR) | Layered scheduling (RT/I/O/control planes) |
| Step algorithm | Bresenham + AMASS | To be implemented (componentized) |
| Planner buffer | 16-block ring buffer | StreamChannel buffer |
| Speed optimization | Two-pass recalculation (Reverse + Forward) | To be implemented |
| Kinematics | Cartesian/arc/CoreXY | Componentized (Kinematics component) |
| Axes | 3-4 axes | Unlimited (componentized extension) |
| Axis abstraction | Hard-coded X/Y/Z | HAL-componentized (multi-axis instances) |
| Configuration method | EEPROM + $ commands | HalConfig (FlatBuffers) |
| Real-time accuracy | 30kHz (Bresenham) | < 1μs (RT data plane) |
| Extensibility | Low (EEPROM limits) | High (HAL component system) |

### 7.5 Embedded Real-time Control Design Lessons

GRBL's experience of implementing real-time control under **extremely constrained resources** (32KB Flash, 2KB RAM) has direct reference value for OpenDIADS:

#### Minimizing Memory Footprint

```c
// GRBL memory model
// global variables: < 2KB RAM
// main loop variables: < 1KB
// ISR variables: < 1KB
// no heap allocation, no malloc/free
```

**OpenDIADS reference**:
- OpenDIADS HAL components running on an MCU should prefer static memory allocation
- Avoid dynamic memory allocation to reduce heap fragmentation and stack overflow risk
- Component configuration uses the **HalConfig** interface rather than runtime heap allocation

#### Interrupt Priority Model

```c
// GRBL interrupt priorities
// 1. Timer1 COMPA (stepper ISR) - highest
// 2. Timer0 OVF (step falling edge) - high
// 3. Serial RX - medium
// 4. Pin Change - medium
```

**OpenDIADS reference**:
- OpenDIADS's **RT thread** should use the highest-priority interrupt on an MCU
- The I/O communication thread uses a medium priority
- Control plane operations use a low priority or the main loop

#### Deterministic Execution Time

| Component | Execution time (GRBL) | OpenDIADS counterpart |
|------|----------------|------------|
| Stepper ISR | ~5-25μs | < 1μs (RT data plane) |
| Planner computation | Main loop, no time requirement | ~10μs (I/O communication plane) |
| G-code parsing | Main loop, no time requirement | ~100μs (control plane) |
| Status reporting | Main loop, no time requirement | ~100μs (control plane) |

### 7.6 Specific Reference Points for OpenDIADS HAL Design

1. **Stepper component design** — GRBL's Bresenham + AMASS can serve as a reference implementation for the OpenDIADS HAL stepper component
2. **Planner component design** — GRBL's two-pass recalculation algorithm can serve as a reference for the OpenDIADS HAL motion planning component
3. **CPU mapping pattern** — GRBL's cpu_map.h pattern can serve as a reference for OpenDIADS HAL driver platform adaptation
4. **EEPROM configuration** — GRBL's configuration storage pattern can serve as a reference for persisting OpenDIADS HAL component configuration
5. **Real-time command pattern** — GRBL's volatile flag-bit pattern can serve as a reference for OpenDIADS HAL real-time control
6. **G-code parser** — GRBL's parser can serve as a reference implementation for the OpenDIADS HAL G-code component

### 7.7 GRBL Project Lessons and OpenDIADS Takeaways

| GRBL lesson | OpenDIADS takeaway |
|-----------|----------------|
| **Development stagnation** (no new versions after 2019) | Avoid single-maintainer dependency; establish a community contribution mechanism |
| **EEPROM limits** (only $ command configuration) | OpenDIADS HAL configuration is richer (FlatBuffers + HalConfig) |
| **No network security** (physical isolation assumed) | OpenDIADS considers network security from the outset (Security Domain) |
| **No closed-loop support** (open-loop stepping) | OpenDIADS HAL supports encoder/PID closed-loop components |
| **No remote architecture** (serial only) | OpenDIADS has JSON-RPC + HalTransport remote architecture |
| **Limited configuration flexibility** | OpenDIADS HAL components can be dynamically created/configured (instcomp pattern) |

---