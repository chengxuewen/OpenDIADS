# Klipper

## 1. Product Profile

### 1.1 Full product name and developer

- **Full name**: Klipper (3D printer firmware)
- **Developer/organization**: Created and maintained by Kevin O'Connor, who is also a co-author of the well-known x86 emulator Bochs
- **First release year**: 2016 (first published on GitHub); Klipper v0.1.0 released in March 2016
- **Current version**:
  - Klipper main branch: continuous rolling release, no traditional semantic version number
  - Moonraker API Server: v0.9.x (early 2026)
  - Mainsail Web UI: v2.14.x (early 2026)
  - Fluidd Web UI: v1.30.x (early 2026)
- **Repository URLs**:
  - Klipper (Core): https://github.com/Klipper3d/klipper
  - Moonraker: https://github.com/Arksine/moonraker
  - Mainsail: https://github.com/mainsail-crew/mainsail
  - Fluidd: https://github.com/fluidd-core/fluidd
  - KlipperScreen: https://github.com/KlipperScreen/KlipperScreen
- **Documentation**: https://www.klipper3d.org/ — official documentation + Klipper Discourse forum

### 1.2 Product positioning and core value proposition

Klipper is positioned as **high-performance, low-cost, distributed-architecture 3D printer firmware**. Its core value propositions are:

1. **Distributed architecture** — move complex motion-planning computation from the MCU to the host computer (Raspberry Pi); the MCU only performs timing-accurate execution
2. **Extremely high step precision** — step-event scheduling precision at the 25-microsecond level, far beyond traditional Marlin firmware
3. **Excellent performance on cheap hardware** — even on 8-bit AVR platforms, Klipper achieves motion smoothness far beyond traditional firmware
4. **Pure Python development** — most Klipper host code is written in Python, lowering the development and configuration barrier
5. **Input Shaping** — remove resonance ripples from prints in software, with no extra hardware (other than an accelerometer)
6. **No-compile configuration (printer.cfg)** — a plain-text configuration file, so no MCU recompile-and-flash cycle for every parameter change

### 1.3 Target user groups

| User type | Typical scenario | Needs |
|---------|---------|---------|
| 3D printing hobbyists/makers | FDM/FFF printing, pursuing print quality and speed | Higher print quality, vibration suppression |
| Voron/HevORT/DoomCube high-speed printing users | CoreXY high-speed printing (300–2000 mm/s) | Input Shaping, Pressure Advance, CAN bus |
| Advanced modders | Multi-MCU printers, Delta/SCARA non-Cartesian kinematics | Kinematics flexibility, Python macro programming |
| Manufacturing/prototyping engineers | Lightweight manufacturing, functional prototypes | Reliability and quality stability |
| 3D printing community (Discord/Reddit) | Community help, configuration sharing | Active community, good documentation |
| Printer OEMs | RatRig, LDO, Siboor, FLSUN and other frame vendors | Pre-configuration, lower user configuration burden |
| Open-source developers | 3D printing software stack research, feature customization | Full source access, C/Python development |

### 1.4 License model

- **License**: GNU General Public License v3.0 (GPL-3.0)
- **Business model**: fully open-source and free, with no commercial operating entity
- **Closed components**: Moonraker API Server is also GPL-3.0; Mainsail/Fluidd Web UI are AGPL-3.0
- **OEM considerations**: GPL-3.0 requires derivative works to be open-source as well; commercial 3D printer integrations of Klipper must pay attention to license compliance

---

## 2. Technical Characteristics

### 2.1 Core architecture

Klipper's core innovation is its **Three-Tier Architecture**:

```
+------------------------------------------------------------------+
|                    Klipper system architecture                   |
+------------------------------------------------------------------+
|  Tier 1: Host Software (Linux / Raspberry Pi)                    |
|  Python runtime                                                   |
|                                                                   |
|  +----------------------------------------------+                |
|  | klippy.py (Klipper Master Process)            |                |
|  |  - G-code parser (gcode.py)                   |                |
|  |  - Motion planning toolhead.py + chelper/C    |                |
|  |  - Kinematics kin_cartesian.py                |                |
|  |  - Input shaper input_shaper.py               |                |
|  |  - Pressure Advance algorithm                 |                |
|  |  - Macro system (gcode_macro.py)              |                |
|  +----------------------------------------------+                |
|  +----------------------------------------------+                |
|  | C Helper Library (chelper/)                   |                |
|  |  - itersolve.c (step time solver)             |                |
|  |  - stepcompress.c (step compression)          |                |
|  |  - trapq.c (trapezoid velocity queue)         |                |
|  |  - steppersync.c (multi-MCU sync)             |                |
|  |  - kin_*.c (kinematics acceleration)          |                |
|  +----------------------------------------------+                |
+--------------------------+---------------------------------------+
                           | Klipper MCU Protocol
                           | (USB/Serial/CAN/SPI)
+--------------------------+---------------------------------------+
|  Tier 2: MCU Firmware (C, 8/32-bit MCU)                          |
|                                                                   |
|  +----------------------------------------------+                |
|  | command dispatch (command.c) + timing (sched.c)|               |
|  |  - Stepper driver (stepper.c)                 |                |
|  |  - Digital/analog IO (gpioc.c, adcc.c)        |                |
|  |  - Temperature sensors (thermistor.c)         |                |
|  |  - SPI/I2C bus (spic.c, i2cc.c)               |                |
|  |  - PWM generation (pwm.c)                     |                |
|  |  - Endstop handling (endstop.c)               |                |
|  |  - Hardware abstraction (arch-specific)       |                |
|  +----------------------------------------------+                |
|  Supported MCU architectures:                                    |
|  +------+ +--------+ +---------+ +--------+                      |
|  | AVR  | | STM32  | | RP2040  | | LPC    |                      |
|  +------+ +--------+ +---------+ +--------+                      |
|  +------+ +--------+ +---------+ +--------+                      |
|  |ESP32 | |SAM3X   | |SAM4S    | |Linux   |                      |
|  +------+ +--------+ +---------+ +--------+                      |
+------------------------------------------------------------------+
|  Tier 3: Klipper ecosystem layer (optional tools)                |
|                                                                   |
|  +----------------------------------------------+                |
|  | Moonraker API Server (Python)                 |                |
|  |  - JSON-RPC over WebSocket/UDS                |                |
|  |  - File management                            |                |
|  |  - Printer database                           |                |
|  |  - Web plugin system                          |                |
|  +----------------------------------------------+                |
|  +------------------+ +-------------------------+                |
|  | Mainsail Web UI  | | Fluidd Web UI           |                |
|  | (Vue.js)         | | (React)                 |                |
|  +------------------+ +-------------------------+                |
|  +------------------+ +-------------------------+                |
|  | OctoPrint (Legacy)| | KlipperScreen (UI)     |                |
|  +------------------+ +-------------------------+                |
+------------------------------------------------------------------+
```

#### Tier 1: Klipper Host Software (Python + C helpers)

Klipper host software runs on a Linux host (usually a Raspberry Pi) and manages all the complex computation:

- **G-code parsing**: `klippy/gcode.py` — parses the G-code file stream, handling M-commands and G-commands
- **Motion planning (ToolHead)**: `klippy/toolhead.py` — look-ahead queue, trapezoid velocity planning
- **Kinematics**: `klippy/kinematics/` — Cartesian, CoreXY, Delta, SCARA, Polar and other kinematic models
- **C Helper library**: `klippy/chelper/` — performance-critical code written in C and bound through Python C-Extension

#### Tier 2: MCU Firmware (C, running on the microcontroller)

The MCU firmware's design principle is **minimal and precise** — it only executes precisely timestamped commands issued by the host:

- **Command dispatch**: `src/command.c` — command handlers declared with the DECL_COMMAND() macro
- **Timing scheduler**: `src/sched.c` — scheduled tasks on a waketime priority queue
- **Stepper control**: `src/stepper.c` — hardware control that generates step/direction pulses
- **Hardware abstraction**: `src/stm32/`, `src/avr/`, `src/rp2040/`, `src/esp32/` and other architecture-specific layers

#### Tier 3: Ecosystem tools

- **Moonraker**: Python JSON-RPC API server, communicating with the Klipper host over a Unix domain socket
- **Mainsail/Fluidd**: web-based 3D printer control front-end UIs (Vue.js / React)
- **KlipperScreen**: embedded UI designed for touchscreens (Python/PyQt)

### 2.2 MCU protocol architecture (Klipper Messaging Protocol)

The Klipper MCU protocol is the core technology of Klipper's distributed architecture; it defines real-time communication between the host Linux and the MCU:

#### Protocol design goals

```
Low latency (< 100 us) + low bandwidth + low complexity for MCU
```

Klipper's host-MCU protocol is essentially a **lightweight RPC (Remote Procedure Call) mechanism**:

- The MCU declares commands the host can invoke (`DECL_COMMAND()` C macro)
- The MCU declares response messages it can generate (`sendf()` C macro)
- The host encodes/sends/parses using commands declared by the MCU

#### Command declaration example

```c
// DECL_COMMAND() macro example - MCU declares a command
DECL_COMMAND(command_set_digital_out, "set_digital_out pin=%u value=%c");

void command_set_digital_out(uint32_t *args) {
    uint8_t pin = args[0];       // pin parameter
    uint8_t value = args[1];     // value parameter
    gpio_out_set(pin, value);
}
```

#### Response declaration example

```c
// sendf() macro example - MCU generates a response
sendf("status clock=%u status=%u", sched_read_clock(), sched_status());
```

#### Binary message block format

```
+----------+---------+-----------+-----------+----------+
| Header   | Sequence| Content   | CRC16     | Sync     |
| (2 bytes)| (1 byte)| (0-58  B) | (2 bytes) | 0x7e     |
+----------+---------+-----------+-----------+----------+
| len:total| seq: 4b | VLQ-enc.  | CCITT CRC | frame    |
| length(5-| + 0x10  | command/  | over head+| sync     |
| 64 B)    | resv:4b | resp. seq | content   | marker   |
|          |         |           | (w/o tail)|          |
+----------+---------+-----------+-----------+----------+
```

- **Header**: total packet length (5–64 bytes)
- **Sequence**: 4-bit sequence number + 0x10 reserved bits
- **Content**: VLQ (Variable Length Quantity) coded command ID + parameters
- **CRC16**: CCITT CRC (covering header and content)
- **Sync**: 0x7e frame sync byte

#### Data Dictionary mechanism

One of the protocol's core innovations is the **dynamic data dictionary**, which provides runtime type descriptions declared by the MCU:

```
At MCU build time:
  DECL_COMMAND() + sendf() macros -> auto-collected -> data dictionary generated
  -> zlib compressed -> JSON string -> stored in the MCU flash text section

At host connection:
  send identify command (ID=1, hard-coded) -> MCU responds with identify_response
  -> download compressed dictionary in chunks -> host reassembles -> decompress -> parse
  -> use the dictionary to encode all subsequent commands
```

- The MCU stores a compressed JSON data dictionary (typically 1–4 KB after compression)
- The host downloads the dictionary in chunks via the `identify` command (hard-coded ID=1)
- At build time the MCU automatically assigns unique integer IDs to commands and responses
- The host uses the dynamic data dictionary to encode commands and parse responses

#### Message flow

**Host -> MCU direction (reliable transport)**:
- The MCU checks CRC and sequence number to ensure commands are accurate and ordered
- The MCU always processes message blocks in order
- The host implements automatic retransmission: wait for ack after sending, retransmit on timeout
- The Nak mechanism supports fast retransmission (the MCU sends nak on corruption/out-of-order)
- Windowed transmission allows multiple outstanding message blocks in flight

**MCU -> Host direction (best-effort transport)**:
- No automatic retransmission — the MCU side stays simple
- The sequence-number field means different things in the two directions
- Higher-level code handles lost responses by re-requesting or periodic scheduling

#### Stepper control protocol

The core command `queue_step` — the essence of Klipper's step compression:

```c
queue_step oid=%c interval=%u count=%hu add=%hi
```

- **oid**: stepper motor object ID
- **interval**: step pulse interval (clock ticks)
- **count**: number of steps
- **add**: incremental adjustment of the interval per step (implements acceleration/deceleration)

Processing on the MCU side:

```
queue_step -> per-stepper move queue (FIFO)
  -> sched.c timer waketime
  -> stepper_event(): gpio_out_toggle_noirq()
  -> update next_waketime = cur_waketime + interval + add_accumulator
  -> count--, until count=0
  -> stepper_load_next() pops the next stepper_move from the move_queue
```

### 2.3 Motion planning and look-ahead system

Klipper performs motion planning on the host (Python), using a **look-ahead queue** for optimal velocity planning:

```
Move 1 -> Move 2 -> Move 3 -> ... -> Move N
|                    |
|+--- Junction ----+|
|  (v_max junction) |
```

**Trapezoid velocity profile**:

```
                  +-- cruise --+
                 /              \
   acceleration /                \ deceleration
               /                  \
  +----------+                    +----------+
   Move 1     <- Junction ->       Move 2
               (optimal v_junction)
```

**Mathematical basis of Klipper's look-ahead algorithm**:

```python
# Simplified look-ahead adjustment logic (concept from toolhead.py)
class Move:
    def __init__(self, start_pos, end_pos, max_cruise_v, accel):
        self.max_start_v = 0          # max starting velocity
        self.max_cruise_v = max_cruise_v  # max cruise velocity
        self.max_end_v = 0            # max ending velocity
        self.accel = accel            # acceleration

    # Junction calculation: max entry velocity between two adjacent Moves
    def calc_junction(self, prev_move):
        # computed from prev_move's actual end velocity
        # considering prev_move's velocity direction and this move's velocity direction
        v = (prev_move.max_end_v ** 2 + self.max_cruise_v ** 2) ** 0.5
        self.max_start_v = min(v, 50.0)  # mm/sec, clamped at 50mm/s
```

**C Helper queue flow**:

```
trapq.c                     itersolve.c                 stepcompress.c
+---------------+           +---------------+           +------------------+
| trapq_append  | ------>   | solve_step    | ------>   | compress_add     |
| (add to move  |           | (step time    |           | (interval/       |
|  queue)       |           |  solve)       |           | count/add pack)  |
+---------------+           +---------------+           +--------+---------+
                                                                    |
+-------------------------------------------------------------------+
|
v
steppersync.c -> serialhdl.py -> MCU serial -> sched.c -> stepper.c
```

#### Itersolve — iterative step-time solving

`itersolve.c` implements the **Secant Method** to find the step times of the stepper motor within a move segment:

```c
// Simplified itersolve step-crossing search
double itersolve_calc(struct stepper_kinematics *sk, struct move *m,
                      double move_time) {
    // call the kinematic callback to get the coordinate position
    double pos = sk->calc_position(sk, m, move_time);
    return pos;  // used to search for the step threshold crossing
}
```

#### Step Compression

`stepcompress.c` compresses a continuous step-time series into the **(interval, count, add)** three-parameter form:

```c
#define QUADRATIC_DEV 4  // quadratic fit deviation limit

struct stepcompress {
    struct steppersync *ss;
    int max_error;
    uint32_t cur_interval;
    uint16_t cur_count;
    int32_t cur_add;
};
```

**The value of step compression**: one `queue_step` command can encode hundreds of step pulses (typically count=1000+ in a new Move), greatly reducing host-MCU communication bandwidth. An uncompressed step-event stream requires roughly 20–50 KB/s of raw step data bandwidth; after compression this drops to about 2–5 KB/s.

### 2.4 Kinematics system

Klipper supports **multiple kinematic models**, each with both Python and C implementations:

#### The 7 supported kinematics types

| Module | Path | Axis type | Typical printer |
|------|------|--------|-----------|
| Cartesian | `kin_cartesian.py` | Independent X/Y/Z axes | Prusa, Ultimaker |
| CoreXY | `kin_corexy.py` | CoreXY diagonal-belt | Voron 2.4, RatRig V-Minion |
| CoreXZ | `kin_corexz.py` | CoreXZ variant | CoreXZ frames |
| Delta | `kin_delta.py` | Delta parallel kinematics | FLSUN QQ-S Pro |
| Polar | `kin_polar.py` | Polar kinematics | Polar 3D printers |
| Rotary | `kin_rotary.py` | Rotary-axis kinematics | SCARA arm |
| None (custom) | — | User-defined kinematics | Special mechanisms |

#### CoreXY kinematics (the most common Klipper axis type)

```
CoreXY forward kinematics:
  X = (motor_A + motor_B) / 2
  Y = (motor_A - motor_B) / 2

CoreXY inverse kinematics:
  motor_A = (X + Y) / 2
  motor_B = (X - Y) / 2
```

**Klipper's CoreXY C implementation** (`chelper/kin_corexy.c`):

```c
double kin_corexy_calc_pos(struct stepper_kinematics *sk, struct move *m,
                           double move_time) {
    struct trapq *tq = m->tq;
    double pos[MAX_AXIS];
    trapq_get_pos(tq, move_time, pos);

    // CoreXY: X = (A + B) / 2, Y = (A - B) / 2
    double a = sk->get_axis(pos, 0);  // motor_A (axis_0)
    double b = sk->get_axis(pos, 1);  // motor_B (axis_1)

    // return this stepper's position for the step time search
    return sk->axis == 0 ? (a + b) / 2 : (a - b) / 2;
}
```

#### Delta kinematics

Delta kinematics is another core Klipper advantage in 3D printing. Klipper solves Delta forward/inverse kinematics efficiently with the `kin_delta.c` C implementation:

```
// Simplified Delta inverse kinematics
A = atan2(Y, X) + arm_angle       # Tower A angle
B = atan2(Y, X) + 120 + arm_angle  # Tower B
C = atan2(Y, X) + 240 + arm_angle  # Tower C

Z_tower = Z_base + sqrt(R_arm^2 - (R_tower - R_carriage)^2)
```

### 2.5 Input Shaping

Klipper's Input Shaping is its most distinctive technical feature: it removes ringing artifacts from prints by **superimposing an anti-resonance filter on the motion commands**:

#### How it works

Input Shaping is an **open-loop control** technique:

```
original motion command
  v(t)
  |\            /|
  | \          / |
  |  \________/  |
  |              |
  +--------+----+---> time

     |  convolve  |
     v            v
     +            +

  impulse sequence (A_i, T_i)
  |         |      |    |
  | A_1    | A_2  |    | ... A_n
  +--------+------+----+----> time

     |  convolve  |
     v            v

  shaped motion command
   ___/    \___
  /              \
 /                \
/                  \
+--------------------+---> time
```

Input Shaper types supported by Klipper:

| Shaper type | Duration | 5% tolerance range | 10% tolerance range | Smoothing |
|------------|---------|-------------|-------------|-----------|
| `ZV` | 0.5 / shaper_freq | N/A | ± 5% | low |
| `MZV` (default) | 0.75 / shaper_freq | ± 4% | -10%...+15% | medium-low |
| `ZVD` | 1 / shaper_freq | ± 15% | ± 22% | medium |
| `EI` | 1 / shaper_freq | ± 20% | ± 25% | medium-high |
| `2HUMP_EI` | 1.5 / shaper_freq | -40...+45% | -45...+50% | high |
| `3HUMP_EI` | 2 / shaper_freq | -50...+60% | -55%...+65% | very high |

#### Klipper's unique MZV (Modified Zero Vibration) shaper

MZV is a **custom Input Shaper** designed by Klipper developer `@dmbutyugin`, striking a balance between ZV (low smoothing) and ZVD (high robustness):

- Default parameters: `n=3, t=0.75 * Td` (Td = damped period of oscillation)
- Provides a wider frequency-suppression range than ZV
- Provides less smoothing than ZVD
- Suited to typical 3D printer mechanics (30–70 Hz resonance frequency)

#### Resonance measurement method

Klipper supports automatic resonance measurement with an **accelerometer (ADXL345/LIS2DW/MPU9250)**:

```
1. Mount the accelerometer (USB/SPI/I2C through rpi_mcu)
2. Run TEST_RESONANCES AXIS=X
   -> host drives toolhead through a frequency sweep (5-133 Hz)
   -> accelerometer records the vibration response
   -> FFT analysis -> identify resonance peaks
3. Run SHAPER_CALIBRATE
   -> automatically compute the best shaper_type + shaper_freq
```

### 2.6 Pressure Advance

Pressure Advance is Klipper's algorithm for handling extrusion pressure, keeping the melt pressure at the nozzle tip constant:

```
PA implementation principle:

Traditional Marlin:
  E = E_distance * extruder_ratio
  (no PA: extrusion not compensated during accel/decel)

Klipper PA:
  pressure_advance = K * velocity_change
  E_corrected = E_distance * extruder_ratio + pressure_advance
  (K = pressure_advance factor, tuned by the user)
```

```python
# concept from klippy/extras/pressure_advance.py
class PressureAdvance:
    def __init__(self, config):
        self.pa_value = config.getfloat('pressure_advance', 0.0, minval=0.0)
        self.smooth_time = config.getfloat(
            'pressure_advance_smooth_time', 0.040, minval=0.010)

    def update_extrude(self, time, e_pos, e_velocity):
        # PA compensation = derivative form, K * dE/dt
        pa_correction = self.pa_value * e_velocity
        return pa_correction
```

Pressure Advance tuning workflow:
1. Print a PA test tower (with the PA value increasing along the Z axis)
2. Observe over-/under-extrusion at the corners of each layer
3. Pick the best PA value and write it into printer.cfg
4. Optional: use the `TUNING_TOWER` command to test automatically

### 2.7 G-code macro system

Klipper provides a rich **G-code Macro System** — macros are written directly in G-code commands inside `printer.cfg`:

#### Macro definition example

```gcode
[gcode_macro PRINT_START]
gcode:
    # print start sequence
    G28        ; home
    M104 S{params.BED_TEMP|default(60)}  ; set bed temperature
    M109 S{params.EXTRUDER_TEMP|default(200)}  ; wait for extruder temperature
    G32        ; auto bed leveling
    G0 Z5      ; lift
```

**Jinja2 template engine** — Klipper's macro system supports Jinja2 template syntax, providing powerful variable and conditional control:

```gcode
[gcode_macro CANCEL_PRINT]
description: Cancel the ongoing print
gcode:
    SAVE_GCODE_STATE  ; save current state
    {% if printer.cancel_object %}
        CANCEL_OBJECT
    {% endif %}
    {% if printer.heater_fan %}
        M106 S0    ; turn off fan
    {% endif %}
    TURN_OFF_HEATERS
    M84           ; turn off motors
```

### 2.8 Supported communication protocols

| Protocol | Role | Purpose | Typical bandwidth |
|------|------|------|---------|
| UART/serial | Host <-> MCU | Low-speed 3D printers (250000 baud) | < 25 KB/s |
| USB CDC | Host <-> MCU | Standard connection method | 1-12 Mbps |
| CANBus / CAN-FD | Host <-> MCU | Recommended for multi-MCU printers | 1-8 Mbps |
| SPI | Host <-> MCU | Special cases (e.g. RP2040 SPI slave) | 10-50 Mbps |
| Unix Domain Socket (UDS) | Klipper <-> Moonraker | API-layer IPC | high speed |
| JSON-RPC (WS) | Moonraker <-> Web UI | Front-end control interface | real time |
| USB (KlipperScreen) | Touchscreen <-> Klipper | Embedded UI | real time |

### 2.9 Multi-MCU architecture

Klipper supports **connecting several MCUs at once** (one CAN-FD bus or several USB devices):

```
+-------------------+
| Klipper Host      |
| (Raspberry Pi)    |
+--------+----------+
         |
    +----+----+----------+
    |         |          |
 USB    CAN-FD     USB/Serial
    |         |          |
+---+---+ +--+---+ +---+---+
| MCU 1 | |MCU 2 | | MCU 3 |
| main  | | extru-| | temp  |
| step- | | der   | | ctrl  |
| per   | |       | |       |
+-------+ +------+ +-------+
```

**Clock synchronization** — a multi-MCU architecture needs clock drift correction:

```python
# concept from klippy/clocksync.py
class ClockSync:
    def __init__(self):
        self.clock_est = None
        # linear model: host_clock = offset + mcu_clock * freq_ratio

    def update(self, mcu_clock, host_clock):
        # every 1 second request get_clock from MCU -> clock response
        # build a linear regression of host_clock vs mcu_clock
        self.clock_est = linear_estimate(mcu_clock, host_clock)

    def mcu_to_host(self, mcu_clock):
        # convert an MCU timestamp to host time
        return self.clock_est.predict(mcu_clock)
```

**steppersync.c** — the multi-MCU stepper synchronization mechanism aligns step pulses across MCUs at precise points in time:
- All MCUs' step events are coordinated onto the same time axis on the host side
- Clock sync converts each MCU's local clock into the unified host clock
- The final step events are issued to each MCU simultaneously or in sequence

### 2.10 Configuration system

Klipper adopts a **plain-text configuration file + no compilation** philosophy:

```ini
# printer.cfg - Klipper configuration example
[mcu]
serial: /dev/ttyACM0
baud: 250000

[printer]
kinematics: corexy
max_velocity: 500
max_accel: 20000
square_corner_velocity: 5.0

[stepper_x]
step_pin: PE2
dir_pin: PE1
enable_pin: !PE0
microsteps: 16
rotation_distance: 40
endstop_pin: ^PD0
position_endstop: 0
position_max: 250

[stepper_y]
step_pin: PE6
dir_pin: PE5
enable_pin: !PE4
microsteps: 16
rotation_distance: 40
endstop_pin: ^PD1
position_max: 250

[stepper_z]
step_pin: PE10
dir_pin: PE9
enable_pin: !PE8
microsteps: 16
rotation_distance: 8
endstop_pin: ^!PD2
position_max: 250

[extruder]
step_pin: PE14
dir_pin: PE13
enable_pin: !PE12
microsteps: 16
rotation_distance: 33.2
nozzle_diameter: 0.400
filament_diameter: 1.75
heater_pin: PB5
sensor_pin: PA1
sensor_type: EPCOS 100K B57560G104F
control: pid
pid_Kp: 22.801
pid_Ki: 1.456
pid_Kd: 88.932
min_temp: 0
max_temp: 260

[input_shaper]
shaper_freq_x: 50.0
shaper_type_x: mzv
shaper_freq_y: 45.0
shaper_type_y: mzv

[pause_resume]

[gcode_macro PRINT_START]
gcode:
    # macro instructions...
```

Interpretation of the configuration file relies on Klipper's `configfile.py` module; all sections are parsed into Python objects at runtime and injected into the corresponding modules.

---

## 3. Feature Overview

### 3.1 Main functional modules

#### Klipper host core modules

| Module | Path | Responsibility |
|------|------|------|
| G-code parsing | `klippy/gcode.py` | G/M/T-code command parsing and dispatch |
| Motion planning | `klippy/toolhead.py` | Look-ahead, Move queue |
| MCU communication | `klippy/mcu.py` | MCU command wrapping and synchronization |
| Kinematics | `klippy/kinematics/*kin_*.py` | 7 kinematic models |
| Configuration parsing | `klippy/configfile.py` | configfile section-based configuration |
| Heater/thermistor | `klippy/extras/heater.py` | PID temperature control |
| Macro system | `klippy/extras/gcode_macro.py` | Jinja2 macro engine |
| Input Shaping | `klippy/extras/input_shaper.py` | Resonance compensation algorithm |
| Pressure Advance | `klippy/extras/pressure_advance.py` | Extrusion compensation |
| Web connection | `klippy/webhooks.py` | Moonraker JSON-RPC interface |

#### C Helper library

| Module | Path | Responsibility |
|------|------|------|
| Iterative Solver | `klippy/chelper/itersolve.c` | Step pulse time computation |
| Step Compressor | `klippy/chelper/stepcompress.c` | Step time quadratic compression |
| Trapezoid Queue | `klippy/chelper/trapq.c` | Trapezoid velocity motion queue |
| Stepper Sync | `klippy/chelper/steppersync.c` | Multi-MCU stepper sync |
| Kinematics (CoreXY) | `klippy/chelper/kin_corexy.c` | CoreXY C implementation |
| Kinematics (Delta) | `klippy/chelper/kin_delta.c` | Delta C implementation |
| Kinematics (Cartesian) | `klippy/chelper/kin_cartesian.c` | Cartesian C implementation |
| Serial Queue | `klippy/chelper/serialqueue.c` | High-performance serial queue |

#### MCU firmware modules

| Module | Path | Responsibility |
|------|------|------|
| Command dispatch | `src/command.c` | Command parsing and dispatch |
| Timer | `src/sched.c` | Priority waketime task scheduling |
| Stepper | `src/stepper.c` | Precise step pulse generation |
| ADC | `src/adcc.c` | Analog/digital conversion |
| Temperature ADC | `src/temperature.c` | Temperature measurement |
| GPIO | `src/gpioc.c` | Digital GPIO |
| PWM | `src/pwm.c` | PWM generation |
| SPI | `src/spic.c` | SPI bus |
| I2C | `src/i2cc.c` | I2C bus |
| LPC176x | `src/lpc176x/` | LPC176x architecture code |
| STM32 | `src/stm32/` | STM32 F0/F1/F4/G0 |
| AVR | `src/avr/` | Atmega 8/16/32/128 |
| RP2040 | `src/rp2040/` | Raspberry Pi Pico |
| ESP32 | `src/esp32/` | ESP32 WiFi + BLE |

### 3.2 Key workflows

#### Workflow: Klipper installation and configuration

1. **Install host software** — one-step install of Klipper + Moonraker + Mainsail/Fluidd on the Raspberry Pi with the `kiauh` script (Klipper Installer and Update Helper)
2. **Build the MCU firmware** — `cd klipper && make menuconfig` to choose the MCU type and communication interface (USB/Serial/CAN)
3. **Flash the MCU** — `make flash` or write via DFU/STM32 bootloader
4. **Configure printer.cfg** — write the configuration file defining MCU pins, motor parameters, extruder parameters
5. **Verify connection** — `RESTART` -> `FIRMWARE_RESTART` -> `STATUS` to confirm Klippy connects normally
6. **Calibrate** — PID autotune, Pressure Advance, Input Shaper
7. **Print** — upload G-code through Moonraker/Mainsail/OctoPrint

#### Workflow: motion planning and execution

```
1. G-code parsing (gcode.py -> toolhead.py)
   G1 X100 Y100 E10 F6000
   -> parsed into a Move object
   -> added to the look-ahead queue

2. Look-ahead optimization (toolhead.py)
   -> compute junction velocity
   -> generate trapezoid speed profile
   -> split into trapq entries (C helper)

3. Step time solving (itersolve.c)
   -> call the kinematic callback for each stepper
   -> search for step threshold crossing times
   -> generate step pulse events (stepper_move_t)

4. Step compression (stepcompress.c)
   -> compress the step time series into (interval, count, add)
   -> send queue_step commands to the MCU via serialqueue

5. MCU execution (stepper.c)
   -> parse the queue_step command
   -> add to the per-stepper move queue
   -> sched.c timer triggers stepper_event()
   -> gpio_out_toggle_noirq() precisely toggles the step pin
   -> automatic deceleration handling via the add accumulator
```

### 3.3 Bed leveling system

Klipper provides several bed leveling methods:

| Leveling method | Sensor | Precision | Applicable scenario |
|---------|--------|------|---------|
| Manual Bed Leveling | none | low | entry-level printers |
| BLTouch/BLTouch | electromagnetic probe | high | CoreXY/Cartesian |
| Klicky/Omron | micro limit switch | high | Voron community |
| Eddy/Proximity | eddy-current sensor | medium | PEI/glass beds |
| Adaptive Mesh | adaptive mesh | high | warped beds |

**Adaptive Mesh** — Klipper's unique intelligent leveling algorithm:

```
Adaptive Mesh:
  1. Generate a mesh grid within the print area of the G-code
  2. Calibrate Z height only inside the print area
  3. Adaptive mesh density: finer in complex regions
  4. Greatly reduces mesh generation time
```

#### Bed Mesh configuration example

```ini
[bed_mesh]
speed: 120
horizontal_move_z: 5
mesh_min: 10, 10
mesh_max: 190, 190
probe_count: 5, 3
algorithm: bicubic
fade_start: 1
fade_end: 10
fade_target: 0
```

### 3.4 Temperature control system

Klipper's temperature control supports both PID control and Bang-Bang control modes:

```ini
# PID configuration example
[heater_bed]
heater_pin: PB6
sensor_pin: PA2
sensor_type: NTC 100K B57560G104F
control: pid
pid_Kp: 58.1
pid_Ki: 2.4
pid_Kd: 352.7
min_temp: 0
max_temp: 120

[temperature_fan chamber_fan]
pin: PD12
sensor_type: NTC 100K B57560G104F
sensor_pin: PA3
max_power: 1.0
control: pid
pid_Kp: 4.0
pid_Ki: 0.04
pid_Kd: 40.0
target_temp: 45
```

### 3.5 Moonraker API server

Moonraker is the core API component of the Klipper ecosystem, providing JSON-RPC over WebSocket / Unix Domain Socket:

```
+------------------+    JSON-RPC/WebSocket    +------------------+
| Mainsail/Fluidd  | -----------------------> |  Moonraker       |
| Web UI           |   REST File Upload       |  /tmp/moonraker  |
| (Vue.js/React)   |   WebSocket Updates      |  .sock (UDS)     |
+------------------+                          |                  |
                                              |  +------------+  |
+------------------+                          |  | History    |  |
| Klipper Host     |     Unix Domain Socket   |  | DB         |  |
| (klippy.py)      | -----------------------> |  +------------+  |
| /tmp/klippy_uds  |   JSON-RPC/v0.2          |  | File       |  |
+------------------+                          |  | Manager   |  |
                                              |  +------------+  |
                                              |  | Machine    |  |
                                              |  | Stats      |  |
                                              |  +------------+  |
                                              |  | Power      |  |
                                              |  | Manager    |  |
                                              |  +------------+  |
                                              +------------------+
```

Main API groups provided by Moonraker:
- **Printer API**: printer status, G-code sending, print control
- **File API**: file upload/download/delete/list
- **Machine API**: system information, service management, MCU firmware update
- **Plugin API**: plugin installation and management
- **Authorization API**: API key authentication
- **DB API**: persistent parameter storage

### 3.6 Probing and auto-leveling

Klipper supports a rich set of auto-leveling functions — BLTouch / Klicky / Voron Tap / Eddy sensors

```ini
# BLTouch configuration example
[bltouch]
sensor_pin: ^PD3
control_pin: PD4
x_offset: -25
y_offset: -15

[screws_tilt_adjust]
screw1: 5, 5
screw1_name: front_left
screw2: 245, 5
screw2_name: front_right
screw3: 245, 245
screw3_name: rear_right
screw4: 5, 245
screw4_name: rear_left
```

**Screw Tilt Adjust** — manual leveling by adjusting the four bed-corner screws; Klipper automatically computes the adjustment for each corner.

### 3.7 Web control interfaces

| Web UI | Tech stack | GitHub Stars | Characteristics |
|--------|--------|-------------|------|
| Mainsail | Vue.js + Vite | ~2,500 | modern UI, best Klipper experience |
| Fluidd | React + Webpack | ~1,500 | lightweight, low resource usage |
| OctoPrint | Python/Flask | ~9,000 | traditional/mature, rich plugin ecosystem |
| KlipperScreen | Python/PyQt | ~1,800 | touchscreen UI |

### 3.8 Extension mechanisms

Klipper's ecosystem extensibility is achieved mainly through these mechanisms:

1. **Moonraker Plugins**: Python plugins attached to the Moonraker API server
2. **Klippy Extras**: Python extension modules under `klippy/extras/`
3. **G-code Macro**: written directly in `printer.cfg` with Jinja2 + G-code
4. **Klippy Hooks**: subscribe to system events via `register_event_handler`
5. **MCU addition**: add an extra MCU by adding an `[mcu extruder]` section to `printer.cfg`

---

## 4. Current State and Ecosystem

### 4.1 Current versions and activity

| Metric | Data |
|------|------|
| Klipper GitHub Stars | ~12,000 |
| Moonraker GitHub Stars | ~2,500 |
| Mainsail GitHub Stars | ~2,500 |
| Fluidd GitHub Stars | ~1,500 |
| KlipperScreen GitHub Stars | ~1,800 |
| Klipper total Forks | ~4,500 |
| Klipper contributors | ~700+ (across the main repo and ecosystem) |
| Main development languages | Python (host) + C (MCU) |
| Release model | Rolling Release |

### 4.2 Community size

- **Discord community**: Klipper Discord (discord.klipper3d.org) — 20,000+ members
- **Klipper Discourse forum**: active.klipper3d.org — heavily used, containing documentation and discussion
- **Reddit**: r/klippers — 100,000+ subscribers
- **GitHub Issues**: extremely active; Kevin O'Connor personally handles community issues
- **Klipper variants/ecosystem**: many derivative projects (KlipperAdaptiveMeshing, KlipperTimelapse, LEDEffects)

### 4.3 Ecosystem

| Ecosystem component | Description |
|---------|------|
| **Klipper (Core)** | 3D printer firmware — host + MCU |
| **Moonraker** | JSON-RPC API server — the bridge between Klipper and the UI |
| **Mainsail** | Vue.js web UI — modern Klipper console |
| **Fluidd** | React web UI — lightweight Klipper console |
| **KlipperScreen** | PyQt touchscreen UI — SKR TFT35/BTT PiTFT etc. |
| **OctoPrint** | Python traditional UI — bridged via the OctoKlipper plugin |
| **MainsailOS** | Raspberry Pi OS image built with buildroot |
| **KlipperAdaptiveMeshing** | Community G-code macro — adaptive bed leveling |
| **Klipper Timelapse** | Moonraker plugin — timelapse recording |
| **ShakeTune** | Moonraker plugin — Input Shaper auto-tuning |

### 4.4 Hardware compatibility

| MCU architecture | Specific chips | Communication |
|---------|---------|---------|
| AVR (8-bit) | ATmega328P, ATmega2560, AT90USB1286 | UART/USB |
| STM32 | STM32F103, STM32F407, STM32G0B1, STM32H743 | USB/CAN/SPI |
| RP2040 | Raspberry Pi Pico | USB/CAN |
| LPC176x | LPC1768, LPC1769 | USB/CAN |
| SAM3X | SAM3X8E (Arduino Due) | USB |
| SAM4S | SAM4S8C, SAM4SA16 | USB |
| ESP32 | ESP32, ESP32-S3 | WiFi/UART/USB |
| Linux | Raspberry Pi GPIO (as MCU) | pseudo-tty |

**Existing supported boards**: more than 200 board configuration files in the `config/` directory of the Klipper repository, covering the full range of common 3D printer boards from 8-bit AVR to 32-bit ARM Cortex.

### 4.5 Latest development trends

1. **CAN-FD bus support** — CAN adapters such as FCAN / GigaCAN are growing rapidly in high-performance 3D printers
2. **Vendor pre-installed Klipper** — RatRig, LDO, Siboor, FLSUN and others are shipping Klipper pre-installed from the factory
3. **ESP32 ESP3D-CAN** — running Klipper MCU firmware on ESP32 with WiFi support
4. **Accelerometer ADXL345 standardization** — high-end 3D printers ship with a resonance-measurement mount as standard
5. **Multi-MCU and CAN** — high-end printers use separate MCUs for stepper drive, hotend control and chamber environment
6. **Macro ecosystem explosion** — a large number of Klipper macro projects in the Voron community
7. **Toolchanger support** — Klipper's ERCF/MMU multi-color multi-material printing support is maturing

### 4.6 Security assessment

Klipper's security properties are weak, for these reasons:
- **Moonraker API has no built-in authentication**: it trusts the LAN by default; exposing it to the WAN is unsafe
- **UDS protection**: `/tmp/klippy_uds` only allows localhost access
- **Mainsail/Fluidd have no TLS**: LAN deployment is the common case
- **CANBus physical access**: physical access to a CAN node allows direct MCU control
- **Remote access**: use nginx reverse proxy + HTTPS + API key for remote access

---

## 5. Market Positioning

### 5.1 Main application scenarios and users

| Scenario | Hardware | Typical user |
|------|------|---------|
| CoreXY high-speed printing (Voron, RatRig) | RPi + SKR 1.4/Octopus | advanced DIY enthusiasts |
| Bed-slinger Cartesian high-speed conversion | RPi + Einsy RAMBo | printing hobbyists |
| Delta printers | RPi + FLSUN Delta board | Delta enthusiasts |
| Modded Marlin printers | RPi + original Marlin board | upgrading users |
| Large-format printers | RPi + SKR Pro/Spider | large-part printing |
| IDEX dual-head printing | RPi + dual MCU | advanced multi-material printing |
| Tool changing (Toolchanger) | RPi + multiple MCUs | multi-tool printing |

### 5.2 Competitor comparison

| Dimension | Klipper | Marlin | RepRapFirmware | Smoothieware |
|------|---------|--------|----------------|-------------|
| Architecture | host + MCU distributed | single-chip MCU | single-chip MCU | single-chip MCU |
| Programming language | Python + C | C++ (Arduino) | C++ | C++ |
| Step precision | ~25 us | Bresenham ISR | limited | limited |
| Input Shaping | native (multiple shapers) | limited IS | none | none |
| Pressure Advance | native | limited LA | yes | none |
| Kinematics | 7 + custom | Cartesian, Delta | Cartesian, CoreXY, Delta | Cartesian, CoreXY, Delta |
| Macro system | Jinja2 + G-code | basic | G-code macros | limited |
| Web control | Moonraker + Mainsail/Fluidd | OctoPrint (add-on) | DuetWebControl (built-in) | none |
| Multi-MCU | native | none | Duet expansion (single board) | none |
| Config language | printer.cfg (no compile) | Configuration.h (compile) | config.g (no compile) | config.txt (compile) |
| Real-time behavior | Python + C helper (soft real-time) | ISR interrupts | ISR interrupts | ISR interrupts |
| Community | fastest growing | largest | medium | essentially stopped |
| Open source | GPL-3.0 | GPL-3.0 | GPL-3.0 | GPL-3.0 |
| Minimum hardware | RPi Zero + AVR MCU | 8-bit AVR | 32-bit ARM (Duet) | LPC176x |

### 5.3 Klipper's unique market position

Klipper's unique position in the 3D printer firmware market is **"distributed firmware"** — all its competitors run the full computation on a single MCU, while Klipper migrates compute tasks to a Linux host:

1. **Ample compute resources** — a Raspberry Pi's 4-core ARM Cortex + 512 MB/1 GB RAM satisfies real-time kinematics + Input Shaper + macro computation
2. **MCU stays lightweight** — the MCU needs only 1–2 KB RAM to handle step/direction/time
3. **Highest performance ceiling** — neither Marlin nor Smoothieware can run Input Shaper computation on an 8-bit AVR
4. **Extremely fast configuration turnaround** — from Marlin's Configuration.h + compile + flash 30-minute cycle down to printer.cfg + restart in 30 seconds

---

## 6. Product Characteristics

### 6.1 Unique advantages over comparable products

1. **Distributed architecture (host + MCU separation)**:
   - Compute-intensive motion planning runs on the host Linux
   - The MCU only executes microsecond-precision step pulses
   - Host failure -> printing stops but data is not lost; MCU failure -> print is damaged but the host is unaffected

2. **25 us step precision**:
   - Uses an iterative solver to compute the exact time of every step
   - Does not use Bresenham DDA (Marlin) approximation
   - Step compression packs thousands of steps into one queue_step command

3. **Complete Input Shaper implementation**:
   - 6 shaper types (ZV, MZV, ZVD, EI, 2HUMP, 3HUMP)
   - MZV is a compromise solution invented by a Klipper developer
   - ADXL345 accelerometer enables automatic tuning

4. **Pressure Advance**:
   - Compensates extrusion pressure by velocity, eliminating over-extrusion at corners
   - Z-axis smoothing time filtering reduces noise

5. **Jinja2 macro system**:
   - Full Jinja2 template engine + G-code commands
   - Conditionals and loops based on printer state variables
   - No compilation; changes to the configuration file take effect immediately

6. **No-compile configuration**:
   - printer.cfg is plain-text configuration
   - MCU firmware needs to be compiled only once
   - All parameters can be modified at runtime via printer.cfg or g-code commands

7. **Python extension ecosystem**:
   - The klippy/extras/ directory is the standard Python extension mechanism
   - G-code macros need no Python knowledge — just write G-code
   - Custom kinematics only requires Python + C bindings

8. **Native multi-MCU support**:
   - Multiple MCUs are coordinated through clock synchronization
   - CANBus connection of multiple MCUs reduces wiring complexity
   - The steppersync queue ensures multi-MCU stepper synchronization

### 6.2 Signature features and design philosophy

- **"Host computes, MCU executes"** — Klipper's core philosophy: complex math and algorithms run in Python on the host; the MCU only performs precise execution
- **"Input Shaper as standard"** — nearly all Klipper users enable Input Shaper; it has become a must-have for high-speed 3D printing
- **"No-compile configuration"** — cuts configuration changes from 30 minutes to 30 seconds
- **"Python core + C acceleration"** — Klipper brings Python into real-time control; C helpers are used only on performance-critical paths
- **"Community driven"** — the large G-code macro community (Voron Klipper Macros) is Klipper's extension flashpoint

### 6.3 Innovative design philosophy

#### The "distributed" design philosophy

Klipper's most fundamental design decision is **"where does the computation happen"**:

```
Traditional 3D printer firmware (Marlin / Smoothieware):
  MCU does everything: G-code parsing + step generation + timing + temperature
  -> 8-bit AVR ~16MHz, 2KB SRAM -> compute bottleneck

Klipper:
  Host (1.5GHz ARM Cortex-A53) -> Python motion planning + Input Shaper + macro
  MCU (8-bit / 32-bit) -> timer-based step execution only
  -> host compute resources are effectively unlimited relative to the MCU
```

#### "Step Compression" design

Klipper's step compression algorithm aims to transfer a large number of step events between host and MCU within minimal bandwidth:

```
Host side:
  itersolve.c   ->   step time series (10,000 steps/move)
  stepcompress.c ->   (interval, count, add) compression (>1000 step/command)
  = roughly 10x-50x compression ratio

MCU side:
  queue_step -> per-stepper move queue
  stepper.c  -> timer-based execution
```

---

## 7. Reference Value for OpenDIADS

### 7.1 Distributed architecture for Runtime and HAL design

Klipper's **host (Linux) + MCU (8/32-bit) distributed** architecture offers three direct references for the OpenDIADS Runtime:

#### 1) Host-MCU separation model

Klipper's physical separation of computation and execution maps onto the OpenDIADS Runtime's separation of "control plane" and "real-time plane":

```
OpenDIADS Runtime host-MCU separation concept:

Host Layer (Linux Application)
  +----------------------------------+
  | OpenDIADS Studio IDE / Simulator   |
  | Python / C++ Runtime Logic       |
  |  - Control Logic Execution       |
  |  - Macro / script engine         |
  |  - HMI communication             |
  +----------------------------------+
        | JSON-RPC/FlatBuffers IPC
        |
        v
MCU Layer (Real-time HAL)
  +----------------------------------+
  | OpenDIADS HAL MCU (STM32/ESP32)    |
  |  - Timed I/O                     |
  |  - Precise timer (PWM/GPIO)      |
  |  - Sensor polling                |
  |  - Real-time response (RT thread)|
  +----------------------------------+
```

Klipper's experience shows that separating the real-time control path from the non-real-time management path is feasible, and that deterministic behavior can be achieved on resource-constrained MCUs. The OpenDIADS Runtime can place complex control logic (scripts, configuration, HMI) in the host layer, while placing deterministic I/O scanning and real-time response in the MCU layer.

#### 2) MCU protocol design reference

Klipper's MCU protocol key design decisions are worth referencing for OpenDIADS HAL:

| Klipper MCU Protocol | OpenDIADS HAL reference |
|---------------------|----------------------|
| Lightweight RPC mechanism | HalTransport can choose among RPC + Signal/StreamChannel |
| DECL_COMMAND / sendf macros | OpenDIADS can reference MCU-side HAL API declaration syntax |
| VLQ encoding — minimal bandwidth | FlatBuffers also needs attention to MCU-side minimal footprint |
| Data Dictionary — dynamically generated | HalDiscovery's device-discovery and datatype-description mechanism |
| CRC + sequence number => error-free channel | Reliability strategy for real-time + simulation dual modes |
| Windowed transmission + Ack/Nak | Control-plane reliable transport protocol reference |

#### 3) Layering of communication abstraction

Klipper switches UART/USB/SPI/CAN to implement host-MCU communication without modifying MCU code:

```
MCU <-> Host: Serial => USB => CANBus => SPI => (only the Makefile communication interface config changes)
```

OpenDIADS HAL can likewise implement a unified `HalTransport` communication abstraction, supporting UART / USB / CAN / TCP / UDS and other physical links by switching the Transport Backend, without modifying upper-layer control logic.

### 7.2 Separation of real-time motion planning

Klipper's key technical innovation is **"non-real-time computation done by the host, real-time execution done by the MCU"**. This maps directly onto the core question of OpenDIADS Runtime design — "separation of real-time and simulation modes":

```
Klipper's layering:

| Layer   | Function                | Real-time  | Language |
|---------|------------------------|----------|---------|
| Host    | G-code parsing          | non-RT   | Python  |
| Host    | Look-ahead motion       | near-RT  | Python  |
| Host    | Input Shaper            | near-RT  | C       |
| Host    | Step time solver        | near-RT  | C       |
| MCU     | Step pulse generation   | hard-RT  | C ISR   |
```

**OpenDIADS Runtime layering recommendation**:

```
| Layer         | Function                    | Real-time  |
|---------|------------------------|----------|
| Management    | Configuration, REST    | non-RT   |
| Control       | motion planning, I/O scan      | near-RT  |
| Real-time     | HAL Transport, ASIC    | hard-RT  |
```

Klipper's "host + MCU" design + C Helper library + Python management = an architecture the OpenDIADS Runtime can borrow, either as **layering on the same CPU** (SCHED_OTHER + SCHED_FIFO) **or as separation across CPUs** (host + MCU).

### 7.3 Input Shaper as a reference for HAL design

Input Shaper is implemented in `klippy/chelper/input_shaper.c`, bridged Python <-> C through ffi:

If OpenDIADS HAL needs motion planning/control/response across multiple nodes, it can adopt a **Filter Chain design** — chaining filters between each Motion Generator → Actuator:

```
OpenDIADS HAL Filter Chain design:

Sensor Input -> Kinematic -> Filter 1 (Input Shaper)
                             -> Filter 2 (Low-pass)
                             -> Filter 3 (Dead-band)
                                -> Actuator Output
```

This also matches Klipper's "Kinematics + Input Shaper" pattern: first solve kinematics, then pass through the Input Shaper filter. If OpenDIADS HAL handles motion-control tasks, it can borrow this chained filtering architecture.

### 7.4 Python extension ecosystem

Klipper proves the feasibility of **Python at the host layer of a real-time control system**:

```python
# Klipper's extras/ architecture - any Python script can extend the system
class MyModule:
    def __init__(self, config):
        self.printer = config.get_printer()
        # Klipper's event handler system
        self.printer.register_event_handler(
            "klippy:connect", self._handle_connect
        )

    def _handle_connect(self):
        # extension logic
        pass
```

**OpenDIADS reference**: the OpenDIADS Studio IDE / Simulator can use Python as a scripting/extension language:

- Klipper's extras/ — Python scripts dynamically loadable into the runtime
- Moonraker's plugins/ — JSON-RPC API extensions
- Mainsail + Fluidd — Vue.js/React web UI front ends

```
OpenDIADS Python extension architecture concept:

  Base Runtime (C++/Rust)
    |
    +-- Python extensions:
    |     - Control scripts (control logic)
    |     - I/O Handler (Modbus, GPIO)
    |     - Custom logic (custom rule engine)
    |
    +-- HMI front end:
    |     (Web UI for dashboard)
    |
    +-- Studio extensions:
          (plugin-based IDE extensions)
```

### 7.5 G-code macro system as a reference for the OpenDIADS script engine

Klipper's `[gcode_macro]` + Jinja2 template engine provides a powerful, no-compile scripting system that is a direct reference for the OpenDIADS Studio IDE's script-engine design:

**OpenDIADS reference**: the OpenDIADS Studio IDE can design a similar macro/script system for writing control logic sequences:

```jinja2
# Possible OpenDIADS macro syntax (referencing Klipper's Jinja2 pattern)
[macro START_CYCLE]
type: motor_control
description: start the control cycle
script:
    {% if state.machine_running %}
        {% call rollback() %}
            # fault rollback logic
            {% if sensor.temperature > limits.max_temp %}
                emergency_stop(reason="temperature exceeded")
            {% endif %}
        {% endcall %}
    {% endif %}
```

The OpenDIADS script system does not need full Python; like Klipper it can use a lightweight template language + predefined control commands to compose logic. This is lighter and easier to learn than IEC 61131-3's full language coverage.

### 7.6 Detailed comparison of Klipper MCU protocol and OpenDIADS HAL

| Dimension | Klipper MCU Protocol | OpenDIADS HAL (design) |
|------|---------------------|-------------------|
| Communication goal | Host <-> MCU real-time stepper control | real-time data exchange between distributed nodes |
| Primitives | step/endstop/pwm/temperature | Signal + StreamChannel + RPC three primitives |
| Interface declaration | DECL_COMMAND + sendf C macros | HalTransport trait (Rust) |
| Type description | Data Dictionary (JSON) | FlatBuffers Schema (.fbs) |
| Serialization | zlib + binary + VLQ | FlatBuffers (zero-copy) |
| Real-time guarantee | Step Queue precise timing | HalQoS deadline + liveliness |
| Discovery mechanism | clock sync / timer | HalDiscovery (anycast/group/unicast) |
| Reliability | CRC + Seq + Ack/Nak | determined by the amw transport layer |

The essence of the Klipper MCU Protocol is **"simple and reliable"**: every message block is 5–64 bytes, VLQ-coded, CRC-checked, sequence-number acknowledged. This forms an interesting contrast with Signal (single-writer multi-reader latest-value) and StreamChannel (multi-writer multi-reader buffered queue) in the OpenDIADS HAL design:

- Klipper's protocol is RPC-style (command-response) in nature
- OpenDIADS HAL provides a richer primitive set (Signal + StreamChannel + RPC)
- Klipper proves it is feasible to implement a minimal protocol stack on the MCU side
- OpenDIADS HAL's FlatBuffers + HalDiscovery provides stronger heterogeneous interoperability

### 7.7 Mapping the distributed architecture into industrial control

| Dimension | Klipper | OpenDIADS |
|------|---------|---------|
| Architecture pattern | host + MCU (distributed + embedded) | host + HAL (distributed + real-time layer) |
| Target domain | 3D printing motion control | industrial control system simulation/execution |
| Display/UI | Mainsail FFF (Vue.js) | Studio IDE (Tauri + React) |
| Tech stack | Python + C | Rust + C++ + Python (layered) |
| Extensibility | Python extras + Moonraker plugins | dynamic loading + script engine (planned) |
| Real-time layer | 25 us step precision MCU | HalTransport + RT thread (planned) |
| License | GPL-3.0 | Apache 2.0 (planned) |
| Release | Rolling Release | semantic versioning (planned) |
| Hardware requirement | Raspberry Pi + any MCU | industrial PC / embedded gateway (planned) |

### 7.8 Summary of core reference value

Klipper provides four levels of reference value for OpenDIADS:

1. **Architecture design**: the distributed host-MCU separation model maps directly onto the OpenDIADS Runtime's management + control layered design. Klipper proves the feasibility of placing compute-intensive tasks (motion planning, script engine) in the host layer and precise real-time execution in the MCU layer.

2. **Communication protocol**: the Klipper MCU Protocol's minimal RPC design (5–64 B message blocks, VLQ encoding, CRC checking, Data Dictionary dynamic type description) provides a "minimum-bytes principle" reference for OpenDIADS HAL's MCU-side communication. OpenDIADS HAL's HalTransport must manage both RPC (control commands) and Signal/StreamChannel (data streams); Klipper demonstrates the importance of keeping the protocol stack lean on the MCU side.

3. **Python extension ecosystem**: Klipper's extras/ architecture proves that Python as a host scripting/extension language is entirely feasible. The OpenDIADS Studio IDE and Simulator can follow this pattern, using Python as the extension interface language (non-real-time path) to reduce the flexibility and barrier of control-logic development.

4. **Input Shaper's Filter Chain**: Klipper's chained Input Shaper architecture (kinematics -> shaper -> stepgen) can be generalized into OpenDIADS HAL's generic Filter Chain design, for preprocessing such as filtering, compensation and limiting of signals.

---

> **This document is based on public information as of July 2026. Some data (such as GitHub Stars and version numbers) may change as Klipper versions iterate. Information marked "to be confirmed" means current public material is insufficient to determine it; verify directly with the official repository.**