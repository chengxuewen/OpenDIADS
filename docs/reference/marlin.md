# Marlin

## 1. Product Image

### 1.1 Product Full Name and Developer

- **Product full name**: Marlin (3D printer firmware)
- **Developer/organization**: Originally created by Erik van der Zalm in 2011 as a fork of Sprinter firmware; now maintained by the Marlin community (MarlinFirmware organization), core maintainers include Scott Lahteine (@thinkyhead), Bob Kuhn, Chris Pepper, etc.
- **First release year**: 2011 (Marlin v1.0), forked from Sprinter/grbl
- **Current versions**:
  - Marlin 2.1.x (2024-2026 stable branch) — 32-bit version based on the Arduino framework
  - Marlin 2.0.x (feature updates stopped, security fixes only)
  - Marlin 1.1.x (no longer maintained, classic AVR version)
  - Development branch: Marlin 2.2.x (bugfix-2.1.x branch, under continuous development)
- **Repository address**:
  - Marlin main repository: https://github.com/MarlinFirmware/Marlin
  - Marlin configuration examples: https://github.com/MarlinFirmware/Configurations
  - Marlin documentation: https://marlinfw.org/
- **License**: GNU General Public License v3.0 (GPL-3.0)

### 1.2 Product Positioning and Core Value Proposition

Marlin is positioned as the **most widely deployed open-source 3D printer firmware**, and its core value propositions are:

1. **Extremely broad hardware compatibility** — from 8-bit AVR (Arduino Mega 2560) to 32-bit ARM (STM32, LPC176x, GD32, etc.), covering hundreds of 3D printer mainboards
2. **Mature and stable** — over 14 years of continuous development, validated by hundreds of thousands of real deployments, the de facto standard firmware of the RepRap community
3. **Rich features** — complete G-code support, multi-axis kinematics, auto bed leveling, heated bed control, SD card printing, LCD display, safety protection
4. **Single-chip monolithic architecture** — all computation (G-code parsing, motion planning, temperature control, LCD display, SD card reading) is done on the same MCU
5. **Arduino ecosystem** — based on the Arduino framework, easy to compile, modify and customize

### 1.3 Target User Groups

| User type | Typical scenario | Requirement characteristics |
|---------|---------|---------|
| 3D printing beginners | Entry-level printers (Ender 3, Anycubic, etc.) | Works out of the box, strong community support |
| Intermediate hobbyists | Modifying/upgrading existing printers | Rich configuration options, supports multiple sensors |
| Advanced DIY players | Self-built CoreXY/Delta printers | Flexible kinematics choices, advanced features |
| Printer OEMs | Commercial 3D printer factory firmware | Stable and reliable, customization capability |
| Educational institutions | 3D printing teaching, STEM courses | Complete documentation, easy to get started |
| Industrial users | Low-volume manufacturing, rapid prototyping | Reliability and repeatability |

### 1.4 License Model

- **License**: GNU General Public License v3.0 (GPL-3.0)
- **Business model**: Fully open source and free, community-driven development
- **Closed components**: None — fully open source
- **OEM considerations**: GPL-3.0 requires derivative works to be open source as well; commercial 3D printer vendors integrating Marlin must pay attention to license compliance

---

## 2. Technical Characteristics

### 2.1 Core Architecture

Marlin adopts a **Single-Chip Monolithic Architecture** — all functions are completed on the same MCU:

```
+--------------------------------------------------------------+
|                    Marlin system architecture                |
|                    8-bit/32-bit MCU single chip              |
+--------------------------------------------------------------+
|  Arduino framework layer (HAL abstraction layer)            |
|  +--------------------------------------------------------+  |
|  | Marlin core modules                                    |  |
|  |                                                        |  |
|  |  +------------------+  +------------------+            |  |
|  |  | G-code parser    |  | motion planner   |            |  |
|  |  | (Marlin/gcode)   |  | (planner.cpp)    |            |  |
|  |  +------------------+  +--------+---------+            |  |
|  |                                |                       |  |
|  |  +------------------+  +------+---------+              |  |
|  |  | temperature ctrl |  | step control  |              |  |
|  |  | (temperature.cpp)|  | (stepper.cpp) |              |  |
|  |  +------------------+  +------------------+            |  |
|  |                                                        |  |
|  |  +------------------+  +------------------+            |  |
|  |  | LCD/display      |  | SD card mgmt     |            |  |
|  |  +------------------+  +------------------+            |  |
|  |                                                        |  |
|  |  +------------------+  +------------------+            |  |
|  |  | endstop/probe    |  | fan/heating      |            |  |
|  |  +------------------+  +------------------+            |  |
|  +--------------------------------------------------------+  |
|  | hardware abstraction layer (HAL)                       |  |
|  |  +--------+ +--------+ +--------+ +--------+          |  |
|  |  | AVR    | | STM32  | | LPC176x| | Teensy |          |  |
|  |  +--------+ +--------+ +--------+ +--------+          |  |
|  +--------------------------------------------------------+  |
|  | physical hardware layer                                |  |
|  |  +---------+ +---------+ +---------+ +---------+       |  |
|  |  | GPIO    | | Timer   | | ADC     | | UART/SPI|       |  |
|  |  +---------+ +---------+ +---------+ +---------+       |  |
|  +--------------------------------------------------------+  |
+--------------------------------------------------------------+
```

#### Main Loop Architecture

Marlin's main loop is a **Polling Loop**, executed in the following order:

```
void loop() {
  // 1. Manage buffer
  // 2. Get G-code command (from serial/SD card/LCD)
  // 3. Parse G-code
  // 4. Execute G-code
  // 5. Manage hotend heating
  // 6. Manage heated bed heating
  // 7. Manage fan
  // 8. Manage LCD updates
  // 9. Manage host communication
  // 10. Manage safety checks (thermal runaway protection, etc.)
}
```

#### ISR-Driven Architecture

Marlin's step control is driven entirely by the **Timer Interrupt**:

```
Timer interrupt (TIMER0_COMPA_vect or similar step timer interrupt)
  |
  +-> stepper.cpp ISR:
  |     1. Compute the step pulse for the current interrupt
  |     2. Use Bresenham DDA to select the next axis to step
  |     3. Toggle step pin HIGH
  |     4. Schedule the next interrupt time
  |     5. Toggle step pin LOW
  |     6. Update position counter
  |
  +-> temperature ADC interrupt:
  |     1. Read ADC value
  |     2. Update temperature array
  |     3. Compute PID output
  |
  +-> LCD update interrupt (optional):
        1. Poll LCD buttons
        2. Update LCD display
```

### 2.2 Step Control Algorithm

#### Bresenham DDA Algorithm

Marlin's step control is based on the **Bresenham Digital Differential Analyzer (DDA)** algorithm, sharing the same origin as grbl:

```
// Simplified pseudo-code of Bresenham DDA step selection logic
for (int i = 0; i < num_steps; i++) {
    // For each axis, accumulate that axis's "error" term
    for (int axis = X_AXIS; axis <= E_AXIS; axis++) {
        counter[axis] += counter_increment[axis];
        if (counter[axis] >= 0) {
            // This axis needs to step
            step_pin_high(axis);
            counter[axis] -= counter_max[axis];
            // Schedule step pulse width
            step_pin_low(axis);
            position[axis] += direction[axis];
        }
    }
    // Schedule the interrupt time of the next step event
    set_next_step_interrupt(next_interval);
}
```

**Bresenham algorithm characteristics**:
- Small computational load (integer arithmetic, no floating point)
- Suits the computing capability of 8-bit MCUs
- Step pulses distributed evenly, reducing mechanical vibration
- Good multi-axis synchronization performance

#### Trapezoid Speed Profile

Marlin uses a **trapezoid speed profile** in the Move look-ahead queue:

```
  speed
   ^
   |    /----------\        <- cruise segment (cruise)
   |   /            \
   |  /              \     <- deceleration segment (deceleration)
   | /                \
   +-----------------------> time
   acceleration      deceleration
   segment(cruise)   segment
```

Marlin's `planner.cpp` maintains a **Look-ahead Queue**:

```cpp
// Simplified Marlin look-ahead queue logic
class Planner {
    block_t block_buffer[BLOCK_BUFFER_SIZE];  // ring buffer
    uint8_t block_buffer_head, block_buffer_tail;

    // Add a Move block to the queue
    void buffer_line(const float(&pos)[XYZE], float feedrate) {
        // Compute max entry speed
        // Compute max exit speed
        // Generate trapezoid parameters
        // Push into queue
    }

    // Look-ahead optimization — check adjacent blocks, adjust junction velocity
    void recalculate() {
        // Starting from the tail of the queue, adjust junction velocity backward
        // Ensure all Moves can transition smoothly
    }
};
```

### 2.3 Kinematics System

Kinematics types supported by Marlin:

| Kinematics type | Macro definition | Axis count | Notes |
|-----------|--------|------|------|
| Cartesian | default | 3+2 (XYZE) | Standard Cartesian, X/Y/Z independent axes |
| CoreXY | `COREXY` | 3+2 | CoreXY diagonal synchronous belt |
| CoreXZ | `COREXZ` | 3+2 | CoreXZ variant |
| Delta | `DELTA` | 3+2 | Delta parallel kinematics |
| SCARA | `SCARA` | 3+2 | SCARA arm kinematics |
| Polar | custom | 3+2 | Polar coordinate kinematics |
| MarkForged | `MARKFORGED` | 3+2 | MarkForged type |

**Cartesian kinematics** (default):

```cpp
// Simplified Cartesian inverse kinematics
void cartesian_to_steppers(const float(&target)[XYZE]) {
    stepper_counts[X_AXIS] = lround(target[X_AXIS] * steps_per_mm[X_AXIS]);
    stepper_counts[Y_AXIS] = lround(target[Y_AXIS] * steps_per_mm[Y_AXIS]);
    stepper_counts[Z_AXIS] = lround(target[Z_AXIS] * steps_per_mm[Z_AXIS]);
    stepper_counts[E_AXIS] = lround(target[E_AXIS] * steps_per_mm[E_AXIS]);
}
```

**CoreXY kinematics**:

```cpp
// Simplified CoreXY inverse kinematics
void corexy_to_steppers(const float(&target)[XYZE]) {
    // CoreXY: motor_A = X + Y, motor_B = X - Y
    float motor_A = target[X_AXIS] + target[Y_AXIS];
    float motor_B = target[X_AXIS] - target[Y_AXIS];
    stepper_counts[A_MOTOR] = lround(motor_A * steps_per_mm[X_AXIS]);
    stepper_counts[B_MOTOR] = lround(motor_B * steps_per_mm[Y_AXIS]);
    stepper_counts[Z_AXIS] = lround(target[Z_AXIS] * steps_per_mm[Z_AXIS]);
    stepper_counts[E_AXIS] = lround(target[E_AXIS] * steps_per_mm[E_AXIS]);
}
```

**Delta kinematics**:

```cpp
// Simplified Delta inverse kinematics
void delta_to_steppers(const float(&target)[XYZE]) {
    // Compute the Z height of each tower
    for (int i = 0; i < 3; i++) {
        float dx = target[X_AXIS] - tower_x[i];
        float dy = target[Y_AXIS] - tower_y[i];
        float distance = sqrt(dx*dx + dy*dy);
        float z = target[Z_AXIS] + sqrt(delta_arm_length * delta_arm_length - distance * distance);
        stepper_counts[i] = lround(z * steps_per_mm[Z_AXIS]);
    }
    stepper_counts[E_AXIS] = lround(target[E_AXIS] * steps_per_mm[E_AXIS]);
}
```

### 2.4 G-code Parser

Marlin contains a **complete G-code parser**, supporting a subset of the G-code standard (RS-274D/NGC):

```cpp
// Simplified structure of G-code parsing
void process_parsed_command() {
    switch (parser.command_letter) {
        case 'G':
            switch (parser.codenum) {
                case 0:  // G0: rapid move
                case 1:  // G1: linear move
                    prepare_move_to_destination();
                    break;
                case 28: // G28: home
                    home_all_axes();
                    break;
                case 29: // G29: auto bed leveling
                    bed_leveling();
                    break;
                // ... more G-code
            }
            break;
        case 'M':
            switch (parser.codenum) {
                case 104: // M104: set extruder temperature
                    set_target_hotend(parser.floatval('S'));
                    break;
                case 109: // M109: wait for extruder temperature
                    set_target_hotend(parser.floatval('S'));
                    wait_for_hotend();
                    break;
                // ... more M-code
            }
            break;
    }
}
```

Number of supported G-code commands: over 400 (including G-code, M-code, T-code and custom commands).

### 2.5 Temperature Control System

Marlin's temperature control uses a **PID (Proportional-Integral-Derivative)** controller:

```cpp
// Marlin PID temperature control (simplified)
class Temperature {
    // PID parameters
    float Kp, Ki, Kd;  // proportional, integral, derivative coefficients

    // PID calculation (triggered on every ADC reading)
    void update_PID(const int heater_id) {
        float input = current_temperature[heater_id];  // current temperature
        float setpoint = target_temperature[heater_id];  // target temperature

        float error = setpoint - input;
        float pid_output = Kp * error
                         + Ki * (iTerm[heater_id] += error)
                         + Kd * (error - last_error[heater_id]);

        // Clamp to PWM range
        pid_output = constrain(pid_output, 0, PID_MAX);

        // Set PWM output
        set_heater_pwm(heater_id, pid_output);
        last_error[heater_id] = error;
    }
};
```

**PID auto-tuning** — Marlin supports the `M303` command to auto-tune PID parameters:

```
M303 E0 S200 C8  ; extruder 0 target 200°C, 8 cycles
```

Uses the Ziegler-Nichols method to automatically compute Kp, Ki, Kd values.

**Thermal Runaway Protection** — Marlin has built-in multi-layer safety protection:

```
- Heating rate detection: if the temperature rise rate is abnormal, enter protection state
- Temperature drop detection: if temperature drops while heating, cut off heating
- Max temperature limit: MAX_TEMP hard limit, prevents hardware failure
- Min temperature limit: MIN_TEMP prevents false detection from sensor disconnection
```

### 2.6 Configuration System

Marlin uses a **C macro configuration system** — all configuration is defined at compile time via `Configuration.h` and `Configuration_adv.h`:

```cpp
// Configuration.h example
#ifndef CONFIGURATION_H
#define CONFIGURATION_H

// Printer information
#define STRING_CONFIG_H_AUTHOR "(Your Name, Ender 3)"
#define CUSTOM_MACHINE_NAME "Ender 3"

// Kinematics type
#define COREXY  // Uncomment to enable CoreXY
//#define DELTA  // Uncomment to enable Delta

// Stepper motor parameters
#define X_DRIVER_TYPE  TMC2209
#define Y_DRIVER_TYPE  TMC2209
#define Z_DRIVER_TYPE  TMC2209

#define X_STEPS_PER_MM 80.0
#define Y_STEPS_PER_MM 80.0
#define Z_STEPS_PER_MM 400.0
#define E_STEPS_PER_MM 93.0

#define X_MAX_POS 235
#define Y_MAX_POS 235
#define Z_MAX_POS 250

// Speed limits
#define DEFAULT_MAX_FEEDRATE { 500, 500, 10, 25 }
#define DEFAULT_MAX_ACCELERATION { 500, 500, 100, 1000 }
#define DEFAULT_ACCELERATION 500

// Temperature sensors
#define TEMP_SENSOR_0 1
#define TEMP_SENSOR_BED 1

// PID parameters
#define DEFAULT_Kp 22.80
#define DEFAULT_Ki 1.41
#define DEFAULT_Kd 90.68

// Auto bed leveling
#define AUTO_BED_LEVELING_BILINEAR
//#define AUTO_BED_LEVELING_UBL  // Unified Bed Leveling

// Display
#define REPRAP_DISCOUNT_FULL_GRAPHIC_SMART_CONTROLLER

#endif
```

```cpp
// Configuration_adv.h example (advanced configuration)
#define FILAMENT_RUNOUT_SENSOR    // filament runout detection
#define POWER_LOSS_RECOVERY       // power-loss recovery
#define ADVANCED_OK               // verbose status reporting
#define EMERGENCY_PARSER          // emergency stop (M112) real-time response
#define HOST_ACTION_COMMANDS      // host action commands
#define SDSUPPORT                 // SD card support
#define FAN_SOFT_PWM              // fan soft PWM
#define BLINKM                    // RGB LED
#define NEOPIXEL_LED              // addressable LED
```

**Design characteristics of the configuration system**:

- **Compile-time configuration** — all parameters are fixed at compile time and cannot be changed at runtime
- **Macro switch** — use `#define` / `#undef` to control feature enable/disable
- **Conditional compilation** — heavy use of `#ifdef` / `#ifndef` to select code paths at compile time
- **Configuration complexity** — `Configuration.h` + `Configuration_adv.h` together have about 2000+ configurable options

### 2.7 Hardware Abstraction Layer (HAL)

Marlin 2.0+ introduced the **Hardware Abstraction Layer (HAL)** to support multiple platforms:

```
Marlin HAL architecture:

            Marlin core code
                 |
            +----+----+
            | HAL API |
            +----+----+
                 |
    +--------+---+---+--------+
    |        |       |        |
   AVR     STM32  LPC176x  Teensy
    |        |       |        |
 Arduino  STM32Duino LPC176  Teensyduino
```

**Interfaces provided by HAL**:

```cpp
// HAL interface example (HAL.h)
namespace hal {
    // Timer
    void timer_set(const uint16_t cycles);
    void timer_start(const uint8_t channel);
    void timer_stop(const uint8_t channel);

    // GPIO
    void gpio_set(const pin_t pin, const uint8_t value);
    uint8_t gpio_read(const pin_t pin);

    // ADC
    uint16_t adc_read(const pin_t pin);

    // Serial
    void serial_init(const uint16_t baud);
    void serial_write(const uint8_t c);
    uint8_t serial_read();

    // Delay
    void delay_us(const uint16_t us);
    void delay_ms(const uint16_t ms);

    // Reset
    void reset();
}
```

### 2.8 Auto Bed Leveling System

Marlin supports multiple auto bed leveling (ABL) methods:

| Leveling method | Macro definition | Principle | Accuracy |
|---------|--------|------|------|
| Bilinear | `AUTO_BED_LEVELING_BILINEAR` | Rectangular grid interpolation | High |
| Unified (UBL) | `AUTO_BED_LEVELING_UBL` | 3x3 to 15x15 configurable grid | Very high |
| Linear | `AUTO_BED_LEVELING_LINEAR` | 3-point plane fit | Medium |
| 3-Point | `AUTO_BED_LEVELING_3POINT` | 3-point plane fit | Medium |
| Mesh | `MESH_BED_LEVELING` | Manual mesh leveling | Medium |

**Unified Bed Leveling (UBL)** is the most powerful leveling system introduced in Marlin 2.0:

```
UBL workflow:
1. User selects grid density (3x3 to 15x15)
2. Sensor probes each grid point
3. Store the measured offsets as a Z correction matrix
4. Superimpose Z correction on G-code coordinates during printing
5. Supports manual editing and fine-tuning of grid points
```

### 2.9 Linear Advance

Marlin's Linear Advance (LA) is the predecessor of Klipper's Pressure Advance, implemented by Marlin developers:

```cpp
// Simplified implementation of Linear Advance
void planner::apply_linear_advance(block_t *block) {
    // K = linear_advance_k factor (user-tunable parameter)
    float k = planner_settings.linear_advance_k;

    // Compute extrusion compensation
    float e_compensation = k * (block->acceleration_e - block->acceleration);

    // Adjust extrusion step amount
    block->steps[E_AXIS] += lround(e_compensation * block->step_event_count);
}
```

Core difference between Linear Advance and Klipper's Pressure Advance:
- Marlin LA: extrusion compensation based on current acceleration
- Klipper PA: extrusion compensation based on current velocity

### 2.10 Display and Interaction

Marlin supports multiple LCD display and interaction methods:

| Display type | Interface | Features |
|---------|------|------|
| Character LCD (2004/1602) | HD44780 parallel | Classic 4-line/2-line text display |
| Graphical LCD (12864) | ST7920 serial/parallel | Dot-matrix graphic display, with icons |
| TFT touch screen | FSMC/SPI | Color touch screen (Marlin 2.0+) |
| Nextion HMI | serial | Smart serial screen |
| DWIN LCD | custom | Used by Creality and other OEMs |
| U8G/U8G2 | various | Universal graphics library |

---

## 3. Feature Overview

### 3.1 Main Functional Modules

| Module | File | Responsibility |
|------|------|------|
| G-code parsing | `Marlin/gcode/` | Execution of 400+ G/M-code commands |
| Motion planning | `Marlin/planner.cpp` | Look-ahead queue, trapezoid speed profile |
| Step control | `Marlin/stepper.cpp` | Step pulse ISR generation |
| Temperature control | `Marlin/temperature.cpp` | PID temperature control, thermal runaway protection |
| Endpoint management | `Marlin/endstops.cpp` | Homing, endstop switches |
| Kinematics | `Marlin/motion/` | Various kinematics inverse solutions |
| Auto bed leveling | `Marlin/feature/bedlevel/` | ABL/UBL bed leveling |
| SD card | `Marlin/sd/` | SD card reading and printing |
| LCD display | `Marlin/lcd/` | Various LCD drivers |
| Host communication | `Marlin/host/)` | Serial/USB communication |
| Advanced features | `Marlin/feature/` | Filament runout detection, power-loss recovery, Wi-Fi, etc. |

### 3.2 Key Workflows

#### Workflow: Marlin Compilation and Deployment

1. **Download source** — Download Marlin source from GitHub or use the PlatformIO project template
2. **Configure** — Edit `Configuration.h` and `Configuration_adv.h`
3. **Select mainboard** — Select the target mainboard model in `pins.h`
4. **Compile** — Compile using PlatformIO or the Arduino IDE
5. **Flash** — Flash firmware via USB or SD card
6. **Calibrate** — Run G-code calibration: PID auto-tuning, auto bed leveling, e-steps calibration
7. **Print** — Upload G-code for printing via SD card or USB host

#### Workflow: Motion Planning and Execution

```
1. Serial/SD card receives G-code:
   G1 X100 Y100 E10 F6000

2. G-code parsing (GcodeParser):
   -> Parse the G1 command
   -> Extract X/Y/Z/E/F parameters
   -> Call plan_buffer_line()

3. Motion planning (planner.cpp):
   -> Compute Move distance and speed
   -> Generate trapezoid speed profile
   -> Add to look-ahead queue (block_t)

4. Look-ahead optimization (recalculate()):
   -> Check junction velocity of adjacent blocks
   -> Adjust acceleration/deceleration parameters

5. Step ISR (stepper.cpp):
   -> Timer interrupt triggered
   -> Bresenham DDA selects the step axis
   -> Toggle step pin
   -> Schedule the next interrupt time

6. Position update:
   -> Update current position counter
   -> Check whether this block is finished
   -> Load the next block when finished
```

### 3.3 Safety Features

Marlin has built-in extensive safety protection mechanisms:

| Safety feature | Trigger condition | Response |
|---------|---------|------|
| Thermal runaway protection | Temperature rises too fast or drops | Cut heating and alarm |
| Max temperature protection | Temperature exceeds MAX_TEMP | Cut heating and alarm |
| Min temperature protection | Sensor open circuit or short circuit | Cut heating and alarm |
| Software endstop | Beyond soft endstop range | Stop motion and alarm |
| Hardware endstop | Endstop switch triggered | Immediately stop motion |
| Watchdog timer | Program stuck in dead loop | MCU hardware reset |
| Emergency stop M112 | Serial command or LCD operation | Immediately stop all output |
| Power-loss detection | Supply voltage drop | Save print state |

### 3.4 Extension Mechanisms

Marlin's extensions are mainly implemented in the following ways:

1. **Compile-time configuration** — Enable/disable features via `#define` macros
2. **Conditional compilation** — Select compilation paths using `#ifdef`
3. **HAL layer** — Support new hardware platforms via the HAL interface
4. **LCD menu** — Extensible LCD menu system
5. **G-code customization** — Add custom G-code via `Marlin/gcode/`
6. **Plugin system** — No native plugin system (high implementation complexity, MCU resource limits)

---

## 4. Current Status and Ecosystem

### 4.1 Current Versions and Activity

| Metric | Data |
|------|------|
| Marlin GitHub Stars | ~16,000 |
| Marlin GitHub Forks | ~19,000+ |
| Marlin contributors | ~600+ |
| Main development language | C++ (Arduino/PlatformIO) |
| Build environment | PlatformIO, Arduino IDE |
| Stable version | Marlin 2.1.2.x (2024-2026) |
| Classic version | Marlin 1.1.9 (no longer maintained) |
| Active branch | bugfix-2.1.x |

### 4.2 Community Scale

- **GitHub**: 16,000+ Stars, 19,000+ Forks — the project with the most Stars among 3D printer firmware
- **Discord/Reddit**: r/3Dprinting, r/MarlinFirmware — hundreds of thousands of users
- **Forum**: Marlin official forum, RepRap forum
- **OEM deployment**: Creality, Anycubic, Artillery and other mainstream 3D printer vendors use Marlin or Marlin forks
- **Configuration repository**: The `MarlinFirmware/Configurations` repository contains pre-configured examples for hundreds of mainboards and printers

### 4.3 Ecosystem

| Ecosystem component | Description |
|---------|------|
| **Marlin main firmware** | 3D printer core firmware |
| **Marlin configuration examples** | Pre-configured examples for 200+ mainboards/printers |
| **PlatformIO environment** | Recommended build toolchain |
| **Auto Build Marlin** | VS Code extension, one-click build |
| **Marlin documentation** | marlinfw.org — complete configuration and usage documentation |
| **OctoPrint** | Popular web print management (connects to Marlin via serial) |
| **Pronterface** | Desktop print control software |
| **Repetier-Host** | Multi-function print management tool |
| **Cura/PrusaSlicer** | Slicer software — generates Marlin-compatible G-code |

### 4.4 Key Differences Between Marlin 2.0 and 1.0

| Dimension | Marlin 1.1.x | Marlin 2.0/2.1.x |
|------|-------------|-----------------|
| Architecture | AVR 8-bit only | AVR + 32-bit ARM + LPC + Teensy |
| Framework | Arduino AVR | Arduino + HAL abstraction layer |
| Step driver | A4988/DRV8825 native | TMC driver support (SILENT/SPREAD) |
| Leveling | Basic ABL | UBL + Bilinear + 3-Point |
| Linear advance | Yes | Yes (improved version) |
| Display | Basic LCD | Multiple LCD + TFT + DWIN + Nextion |
| Mixed printing | None | Supports IDEX dual-carriage |
| Input shaping | None | Limited (experimental) |
| Advanced features | Limited | Filament runout detection, power-loss recovery, Wi-Fi, RGB |

### 4.5 Latest Development Trends

1. **32-bit MCU migration** — Transitioning from 8-bit AVR to STM32/GD32; the HAL layer of Marlin 2.0+ supports 32-bit platforms
2. **TMC driver adoption** — TMC2208/TMC2209/TMC5160 silent drivers become standard, natively supported by Marlin
3. **Klipper competition** — Klipper's rapid growth puts competitive pressure on Marlin, but Marlin still holds the largest share thanks to hardware compatibility
4. **Input Shaper experimental support** — Marlin 2.1.x began experimentally integrating Input Shaper
5. **Marlin continues toward modularization** — More flexible configuration through separated feature modules
6. **OEM customization** — Vendors such as Creality continue to release customized firmware forks based on Marlin

---

## 5. Market Positioning

### 5.1 Main Application Scenarios

| Scenario | Hardware | Typical users |
|------|------|---------|
| Entry-level 3D printing | Ender 3, Ender 5, Anycubic Mega | Beginners, hobbyists |
| Mid-range DIY printing | Voron modifications, self-assembly | Intermediate hobbyists |
| High-end Delta printing | FLSUN, Anycubic Kobra | Delta enthusiasts |
| Industrial prototyping | Small-batch manufacturing, rapid prototyping | Engineers |
| Education | School/university 3D printing labs | Educators |
| Commercial OEM | Printer vendor factory firmware | OEM vendors |

### 5.2 Competitor Comparison

| Dimension | Marlin | Klipper | RepRapFirmware | Smoothieware |
|------|--------|---------|----------------|-------------|
| Architecture | Single-chip MCU | Host + MCU distributed | Single-chip MCU | Single-chip MCU |
| Hardware requirement | Arduino-compatible mainboard | RPi + any MCU | Duet mainboard | LPC176x mainboard |
| Real-time capability | ISR interrupt (hard real-time) | Python + C (soft real-time) | ISR interrupt | ISR interrupt |
| Step precision | Bresenham DDA | 25us itersolve | Limited | Limited |
| Configuration method | Compile-time macros | Runtime cfg file | Runtime config.g | Compile-time configuration |
| Leveling method | ABL/UBL/3P/Mesh | BLTouch/Adaptive Mesh | Multiple | Limited |
| Input shaping | Experimental | Native (6 kinds of shaper) | None | None |
| Macro system | Limited (G-code) | Jinja2 powerful | Limited | Limited |
| Web control | OctoPrint external | Moonraker + UI | Duet built-in | None |
| Community | Largest (16k Stars) | Fastest growing (12k Stars) | Medium | Basically stopped |
| Installation complexity | Low (compile and flash) | Medium (needs RPi setup) | Low (Duet dedicated board) | Low |
| Maintenance status | Active | Very active | Active | Stopped |

### 5.3 Marlin's Unique Market Position

Marlin's core advantages are **"simplest, least worry, most widespread"**:

1. **Simplest** — Only need to compile and flash a single MCU, no extra hardware (Raspberry Pi)
2. **Least worry** — Stability and reliability accumulated over 14 years, rich community experience
3. **Most widespread** — Supports hundreds of mainboards, covering almost all common 3D printers
4. **Lowest cost** — An 8-bit AVR board plus Arduino wiring is enough to run, total cost as low as 20 USD

---

## 6. Product Features

### 6.1 Unique Advantages Over Similar Products

1. **Broadest hardware compatibility**:
   - From 8-bit AVR to 32-bit ARM Cortex, supporting 200+ mainboards
   - Vendors usually use Marlin directly as factory firmware
   - Updating to a new mainboard only requires adding a `pins.h` configuration file

2. **Mature and stable codebase**:
   - 14 years of continuous development, hundreds of thousands of real deployments
   - Well-developed safety mechanisms such as thermal runaway protection, watchdog, soft endstops
   - Feedback and testing from a large number of users

3. **Rich configuration options**:
   - 2000+ configurable options
   - Covers almost all 3D printer requirements
   - Flexible conditional compilation system

4. **Arduino ecosystem compatibility**:
   - Based on the Arduino framework, low learning cost
   - Uses the familiar Arduino IDE or PlatformIO
   - Easy to modify and customize

5. **Largest community support**:
   - 16,000+ Stars, 19,000+ Forks
   - Large amounts of tutorials, videos, configuration examples
   - Official configuration repository covers 200+ printers

### 6.2 Signature Features and Design Philosophy

- **"single chip does everything" design philosophy** — all features integrated on the same MCU, minimizing hardware cost
- **"Configuration.h" compiler configuration** — configure via macro definitions, configuration is code
- **"Bresenham step algorithm"** — the classic integer DDA algorithm inherited from grbl
- **"Marlin thermal runaway protection"** — has become the de facto standard for 3D printer safety
- **"Unified Bed Leveling"** — Marlin's mesh leveling system

### 6.3 Design Limitations and Lessons

1. **Compile-time configuration** — every parameter change requires recompiling and reflashing, long iteration cycles
2. **Single-chip performance bottleneck** — the 16MHz clock and 2KB SRAM of the 8-bit AVR limit many advanced features
3. **No native plugin system** — extending features requires modifying the core code
4. **Interrupt load** — the step ISR and temperature ADC interrupt compete for CPU time
5. **Input Shaper absence** — compared with Klipper, Marlin's vibration suppression capability is limited

---

## 7. Reference Value for OpenDIADS

### 7.1 Reference for Single-Chip Monolithic Architecture

Marlin's single-chip monolithic architecture is **a benchmark case for extremely simple embedded control systems**:

```
Marlin's single-chip architecture (8-bit AVR):
  1 MCU: ATmega2560 (16MHz, 256KB Flash, 8KB SRAM)
  -> G-code parsing + motion planning + step control + temperature control + LCD display + SD card reading
  -> All completed within 8KB SRAM
  -> 2011-2020 occupied 90%+ market share of 3D printer firmware
```

**OpenDIADS reference**: The design of OpenDIADS HAL on the embedded MCU side can refer to Marlin's ultra-simple mode:

- On resource-constrained MCUs, use interrupt ISR to achieve precise timing control
- Use integer arithmetic (Bresenham DDA) instead of floating-point arithmetic to reduce computational demand
- Keep the MCU firmware flat design, avoid excessive abstraction

### 7.2 Stepper Motor ISR Interrupt-Driven Design

Marlin's step control and ISR architecture have direct reference value for the real-time layer design of OpenDIADS HAL:

```
Marlin ISR structure:
  Timer Interrupt (TIMER0_COMPA_vect)
    -> stepper.cpp ISR handler
      -> Bresenham DDA algorithm selects step axis
      -> step pin toggle
      -> Schedule the next interrupt time
      -> Position update

OpenDIADS HAL real-time layer reference:
  RT Timer Interrupt
    -> HalTransport data sampling
    -> Signal latest value update
    -> Cycle deadline check
    -> Schedule the next cycle
```

**Key reference points**:

1. **ISR simplicity** — Marlin's step ISR is very lean, execution time < 5us
2. **Timer cascade** — Use multiple timers to implement interrupts with different priorities
3. **Interrupt priority** — Step ISR has the highest priority, temperature ADC second, LCD update lowest
4. **No blocking** — No blocking operations allowed within the ISR

### 7.3 PID Temperature Control

Marlin's PID temperature control is the best reference implementation of the `temperature` module of OpenDIADS HAL:

```cpp
// Marlin PID -> OpenDIADS HAL temperature control module reference
// PID temperature controller design of OpenDIADS HAL
pub struct PIDController {
    kp: f32,
    ki: f32,
    kd: f32,
    i_term: f32,
    last_error: f32,
    output_min: f32,
    output_max: f32,
}

impl PIDController {
    pub fn update(&mut self, setpoint: f32, input: f32) -> f32 {
        let error = setpoint - input;
        self.i_term += error;
        // Integral clamping (anti-windup)
        self.i_term = self.i_term.clamp(self.output_min, self.output_max);

        let output = self.kp * error
                   + self.ki * self.i_term
                   + self.kd * (error - self.last_error);

        self.last_error = error;
        output.clamp(self.output_min, self.output_max)
    }
}
```

**Key design characteristics of Marlin PID**:
- Integral clamping (Integral Anti-windup)
- Output clamped to PWM range
- Multiple parallel PIDs (hotend + heated bed)
- Timer-triggered ADC sampling (50-100Hz)

### 7.4 Configuration.h Macro Configuration System

Marlin's `Configuration.h` compile-time configuration system has reference value for OpenDIADS's configuration design:

| Marlin configuration approach | Pros | Cons | OpenDIADS reference |
|----------------|------|------|-------------|
| Compile-time macro #define | Zero runtime overhead | Must compile on every change | Core parameters (such as pin mapping) can be fixed at compile time |
| Conditional compilation #ifdef | Code trimming | High configuration complexity | Modular compilation can selectively include features |
| 2000+ configuration options | Extremely flexible | Difficult for beginners | Design sensible defaults + optional advanced configuration |

**OpenDIADS reference**: OpenDIADS's configuration system can draw on Marlin's "compile-time trimming + runtime parameters" layering:

- **Compile-time layer**: HAL pin mapping, RT parameters, hardware configuration (zero overhead)
- **Runtime layer**: control logic parameters, communication parameters, HMI parameters (Flexible)

### 7.5 Detailed Comparison of Marlin and OpenDIADS HAL

| Dimension | Marlin | OpenDIADS HAL (design) |
|------|--------|-------------------|
| Architecture | Single-chip MCU monolithic | Distributed Host + HAL MCU |
| Goal | 3D printer motion control | Industrial control system communication/simulation |
| Step control | Bresenham DDA ISR | Step/signal primitives via HalTransport |
| Temperature control | PID interrupt control | Via the temperature module of HAL |
| Kinematics | 6 types (Cartesian/CoreXY/Delta/SCARA) | Not directly provided (implemented by upper-layer Runtime) |
| Configuration method | Configuration.h compile-time macros | YAML (development) + FlatBuffers (runtime) |
| Hardware abstraction | HAL layer (AVR/STM32/LPC/Teensy) | HalTransport + HalDiscovery + HalQoS |
| Real-time capability | Hardware ISR interrupt, hard real-time | Layered latency (< 1ms / ~10us / ~100us) |
| Extensibility | Modify core code | Dynamic loading + script engine |
| Multi-language | C++ (Arduino) | Rust + C++ + 15 languages (layered) |
| Communication | Serial G-code protocol | FlatBuffers over UDS/Zenoh |

### 7.6 Summary of Core Reference Value

Marlin provides three levels of reference value for OpenDIADS:

1. **An ultra-simple paradigm for embedded real-time control**: Marlin implemented a complete 3D printer control system on an 8-bit AVR (8KB SRAM), proving that deterministic real-time control is feasible on resource-constrained MCUs. The MCU-side design of OpenDIADS HAL should refer to Marlin's ISR-driven architecture and keep the core code simple and deterministic.

2. **A reference implementation of PID temperature control**: Marlin's PID temperature controller has been validated by hundreds of thousands of real deployments; its designs such as integral clamping, thermal runaway protection, and multiple parallel PIDs can serve directly as a reference for the OpenDIADS HAL temperature module.

3. **Lessons from the configuration system**: Marlin's `Configuration.h` configuration system, though flexible, has 2000+ configuration options and compile-time modification complexity that is the main pain point for beginners. OpenDIADS should adopt a layered design of "compile-time core trimming + runtime flexible configuration" to avoid Marlin's configuration complexity problem.

---

> **This document is based on public information as of July 2026. Some data (such as GitHub Stars and version numbers) may change as Marlin versions iterate. Information marked "to be confirmed" indicates that current public sources are insufficient to determine it; verifying directly from the official repository is recommended.**