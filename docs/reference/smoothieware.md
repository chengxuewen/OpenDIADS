# Smoothieware

## 1. Product Profile

### 1.1 Full product name and developer

- **Full product name**: Smoothieware (Smoothie for short)
- **Developer/organization**: Community-driven development, initiated by **Arthur Wolf** (founder of SmoothieProject); core contributors include **Jim Morris** (wolfmanjm, main V2 developer), **Michael Moon** (triffid) and other volunteers
- **First release year**: 2011 (initially a G-code interpreter for the LPC1768 platform), officially open-sourced in 2012
- **Current versions**:
  - Smoothieware V1: stable release (edge branch), last active commit around 2021, now in maintenance mode
  - Smoothieware V2: under development, based on STM32H745 (first shipments in 2023), continuously updated (still in active development in 2026)
- **Repository addresses**:
  - V1 (classic): https://github.com/Smoothieware/Smoothieware (edge branch, ~4,363 commits)
  - V2: https://github.com/Smoothieware/SmoothieV2 (STM32H745 rewrite)
  - SmoothieBoard hardware: https://github.com/Smoothieware/SmoothieBoard
- **License**: GNU General Public License v3.0 (GPL-3.0)
- **Community**: https://smoothieware.org/, https://forum.makerforums.info/c/smoothie

### 1.2 Positioning and core value proposition

Smoothieware positions itself as **modular, high-performance, open-source CNC controller firmware**; its core value proposition is:

1. **Modular design** — an event-driven module system extends functionality without modifying core code
2. **Configure without compiling** — the config.txt file configures nearly all parameters with no firmware rebuild
3. **High-performance 32-bit motion control** — high-precision stepper control on LPC1769 (120MHz Cortex-M3) or STM32H745 (480MHz Cortex-M7)
4. **Hardware platform independence** — supports multiple LPC17xx and STM32H7 hardware platforms
5. **Multi-purpose** — supports 3D printing, CNC milling, laser cutting, plasma cutting and other numerical control applications

### 1.3 Target user groups

| User type | Typical scenario | Requirement characteristics |
|---------|---------|---------|
| 3D printing hobbyists | FDM printer control, multi-color printing, auto leveling | No-compile configuration, plenty of community config examples |
| CNC makers | Desktop milling machines, engravers, laser cutters | High-precision stepper control, Spindle/Laser modules |
| Open hardware developers | Custom numerical control systems based on SmoothieBoard | Modular extension, event API |
| Educational institutions | CNC technology teaching, motion control experiments | Code readability, documentation completeness |
| Small manufacturers | Small-batch production, rapid prototyping | Stable and reliable, multi-axis support |
| Firmware developers | Custom module development, feature extension | Module API, event system |

### 1.4 License model

- **License**: GNU General Public License v3.0 (GPL-3.0)
- **Commercial model**: Open source and free; revenue comes from SmoothieBoard hardware sales
- **Closed components**: None — fully open source
- **OEM considerations**: GPL-3.0 requires derivative works to be open source as well; commercial embedded scenarios must watch license compliance

---

## 2. Technical Characteristics

### 2.1 Core architecture

Smoothieware adopts a **Modular Event-Driven Architecture**; the Kernel centrally manages module registration and event dispatch:

```
+------------------------------------------------------------+
|                   Smoothieware Kernel                      |
|  (libs/Kernel.h) - central scheduler, manages module       |
|  lifecycle and the event bus                               |
+------------------------------------------------------------+
|                                                            |
|  +------------------+  +-------------------+               |
|  | Communication    |  | Motion control    |               |
|  | SerialConsole    |  | Robot             |               |
|  | GcodeDispatch    |  | Planner           |               |
|  | Network          |  | Conveyor          |               |
|  | Player (SD card) |  | Stepper           |               |
|  +------------------+  +-------------------+               |
|                                                            |
|  +------------------+  +-------------------+               |
|  | Tool modules     |  | Auxiliary modules |               |
|  | Extruder         |  | Endstops          |               |
|  | TemperatureCtrl  |  | ZProbe            |               |
|  | Laser            |  | Switch            |               |
|  | Spindle          |  | Panel (LCD)       |               |
|  +------------------+  +-------------------+               |
|                                                            |
+------------------------------------------------------------+
```

#### V1 architecture (LPC1769, bare-metal event-driven)

V1 uses a **bare-metal superloop** architecture whose core is the event bus:

```
+G-code input stream (USB/Serial/SD) -> SerialConsole
  | triggers the on_console_line_received event
  v
GcodeDispatch module
  | parses G-code into Gcode objects
  | triggers the on_gcode_received event
  v
Robot module
  | converts the target position into a line segment
  | applies inverse kinematics (Arm Solution)
  | calls append_milestone()
  v
Planner module
  | creates Block objects (with speed, direction, acceleration data)
  | recomputes the acceleration profile of all Blocks in the queue (look-ahead)
  | adds the Block to the queue
  v
Conveyor module
  | manages FIFO execution of the Block queue
  | triggers the on_gcode_execute event when a Block actually executes
  v
Stepper module
  | acceleration loop: adjusts speed along the trapezoidal profile
  | stepping loop: generates step/direction signals
  | Timer ISR drives the stepper motors
  v
Physical stepper motor drivers (A5984/TMC2660)
```

#### V2 architecture (STM32H745, FreeRTOS multitasking)

V2 switched to a **FreeRTOS multitasking architecture**; modules look each other up and communicate through a Module Registry:

```
+--------------------------------------------------------+
|  FreeRTOS Kernel                                       |
|  multitask scheduling + hardware timer interrupts      |
+--------------------------------------------------------+
|                                                        |
|  +------------------+  +------------------+            |
|  | ConfigReader     |  | Module Registry  |            |
|  | INI config parse |  | module lookup    |            |
|  +------------------+  +------------------+            |
|                                                        |
|  +------------------+  +------------------+            |
|  | StepTicker       |  | SlowTicker       |            |
|  | step timer(200kHz)| | slow timer (1kHz)|            |
|  +------------------+  +------------------+            |
|                                                        |
|  +------------------+  +------------------+            |
|  | Dispatcher       |  | Conveyor         |            |
|  | M-code dispatch  |  | motion queue mgmt|            |
|  +------------------+  +------------------+            |
+--------------------------------------------------------+
```

**Key V2 differences**:
- Modules register with the `REGISTER_MODULE` macro and are found via `Module::lookup()`
- Continuous operations (such as laser power control) use SlowTicker/FastTicker callbacks instead of event broadcast
- M-codes register type-safe handlers via `THEDISPATCHER->add_handler()`
- Modules can read the current motion block directly via `StepTicker::getInstance()->get_current_block()`

### 2.2 Kernel and event system (V1)

The Kernel is the central scheduler of Smoothieware V1 and is responsible for:

1. **Module management**: adding modules, calling each module's `on_module_loaded()` method
2. **Event dispatch**: maintaining the event bus and broadcasting events to all registered modules
3. **Configuration management**: reading and caching config.txt through the Config module
4. **Timer management**: SlowTicker (1Hz ~ 1kHz), StepTicker (stepping timer)

```cpp
// Core initialization flow in the Kernel constructor
Kernel::Kernel() {
    // 1. Initialize the serial port (for debug output)
    this->serial = new SerialConsole(USBTX, USBRX, DEFAULT_SERIAL_BAUD_RATE);
    
    // 2. Load the configuration cache
    this->config = new Config();
    this->config->config_cache_load();
    
    // 3. Configure the serial port (according to settings in config.txt)
    this->serial = new SerialConsole(USBTX, USBRX, 
        this->config->value(uart0_checksum, baud_rate_setting_checksum)
            ->by_default(DEFAULT_SERIAL_BAUD_RATE)->as_number());
    
    // 4. Add core modules
    this->add_module(this->slow_ticker = new SlowTicker());
    this->step_ticker = new StepTicker();
    this->adc = new Adc();
    
    // 5. Configure interrupt priorities (LPC17xx specific)
    NVIC_SetPriority(TIMER0_IRQn, 2);  // step timer - highest priority
    NVIC_SetPriority(TIMER1_IRQn, 1);  // acceleration timer - highest priority
    NVIC_SetPriority(TIMER2_IRQn, 4);
    NVIC_SetPriority(PendSV_IRQn, 3);
    
    // 6. Add core motion control modules
    this->add_module(this->conveyor = new Conveyor());
    this->add_module(this->gcode_dispatch = new GcodeDispatch());
    this->add_module(this->robot = new Robot());
    this->add_module(this->simpleshell = new SimpleShell());
    this->planner = new Planner();
}
```

**V1 event enumeration** (defined in `libs/Module.h`):

| Event name | Trigger timing | Parameter | Purpose |
|---------|---------|------|------|
| `ON_IDLE` | When the main loop is idle | none | Low-priority periodic tasks |
| `ON_GCODE_RECEIVED` | When G-code is received from the serial port | `Gcode*` | Parse and handle G-code commands |
| `ON_GCODE_EXECUTE` | When a Block is about to execute | `Gcode*` | Execute G-code at the correct timing |
| `ON_SPEED_CHANGE` | When the stepping speed changes | `Stepper*` | Proportional laser power control |
| `ON_BLOCK_BEGIN` | When a Block starts executing | `Block*` | Motion block start |
| `ON_BLOCK_END` | When a Block completes execution | `Block*` | Motion block end |
| `ON_HALT` | On emergency stop | `void*` | Safely shut down the device |
| `ON_ENABLE` | Enable/disable stepper motors | `uint32_t` | Motor driver control |
| `ON_SECOND_TICK` | Once per second | none | Low-frequency status checks |
| `ON_PLAY` | Resume execution | none | Continue motion |
| `ON_PAUSE` | Pause execution | none | Pause motion |

### 2.3 Modular design

Smoothieware's module system is its most central architectural feature. V1 and V2 use different module communication models:

#### V1 module model: event broadcast

V1 modules inherit from the `Module` base class and register event handlers via `register_for_event()`:

```cpp
class Laser : public Module {
public:
    Laser() : laser_pin(P2_0) {
        laser_pin.period_us(10);  // 100kHz PWM
    }

    void on_module_loaded() {
        // Register event handlers
        this->register_for_event(ON_GCODE_EXECUTE);
        this->register_for_event(ON_SPEED_CHANGE);
    }

    void on_gcode_execute(void* argument) {
        Gcode* gcode = static_cast<Gcode*>(argument);
        if (gcode->has_letter('G')) {
            int code = gcode->get_value('G');
            if (code == 0) {           // G0 = rapid move
                this->laser_pin = 0;    // turn the laser off
                this->laser_on = false;
            } else if (code > 0 && code < 4) {  // G1/G2/G3 = cutting move
                this->laser_on = true;
            }
        }
    }

    void on_speed_change(void* argument) {
        Stepper* stepper = static_cast<Stepper*>(argument);
        if (this->laser_on) {
            // Adjust laser power according to the current speed ratio
            this->laser_pin = double(stepper->trapezoid_adjusted_rate)
                / double(stepper->current_block->nominal_rate);
        }
    }

private:
    PwmOut laser_pin;
    bool laser_on;
};
```

#### V2 module model: configuration-driven + direct communication

V2 modules register with the `REGISTER_MODULE` macro and are instantiated under configuration control:

```cpp
// V2 module structure
class Laser : public Module {
public:
    Laser() {}

    // Configuration-driven method
    bool configure(ConfigReader& cr) {
        ConfigReader::section_map_t m;
        if (!cr.get_section("laser", m)) return false;
        if (!cr.get_bool(m, "enable", false)) return false;

        // Read configuration
        pwm_pin = new Pwm(cr.get_string(m, "pwm_pin", "nc"));
        laser_maximum_power = cr.get_float(m, "maximum_power", 1.0f);

        // Register the M-code handler
        THEDISPATCHER->add_handler(Dispatcher::MCODE_HANDLER, 221,
            std::bind(&Laser::handle_M221, this, _1, _2));

        // Register the timer callback (proportional power control)
        SlowTicker::getInstance()->attach(1000,
            std::bind(&Laser::set_proportional_power, this));

        return true;
    }

    // Timer-driven proportional power control
    void set_proportional_power() {
        const Block* block = StepTicker::getInstance()->get_current_block();
        if (block != nullptr && block->is_ready && block->is_g123) {
            float requested_power = block->s_value / laser_maximum_s_value;
            float ratio = current_speed_ratio(block);
            set_laser_power(requested_power * ratio * scale);
        }
    }

private:
    Pwm* pwm_pin;
    float laser_maximum_power;
    float laser_minimum_power;
    float scale;
};

// Register the module in a special linker section
REGISTER_MODULE(Laser)
```

The V2 module registry uses the `REGISTER_MODULE` macro to place module factory function pointers in a special linker section; at firmware startup the pointers are traversed and called automatically:

```cpp
// Traverse registered modules at startup
extern uint32_t __registered_modules_start;
extern uint32_t __registered_modules_end;
uint32_t* g_pfnModules = &__registered_modules_start;

while (g_pfnModules < &__registered_modules_end) {
    bool (*pfnModule)(ConfigReader&) = (bool (*)(ConfigReader&))*g_pfnModules;
    pfnModule(cr);  // call the module factory function
    g_pfnModules++;
}
```

### 2.4 Motion control pipeline

Smoothieware's motion control pipeline was ported from GRBL and evolved; it has four core stages:

#### Stage 1: Robot — G-code to line segment

```cpp
// Robot::append_milestone() — converts a G-code target position into a line segment
bool Robot::append_milestone(const float target[], float rate_mm_s) {
    float transformed_target[n_motors];

    // Apply the bed compensation transform
    if (compensationTransform) {
        compensationTransform(transformed_target);
    }

    // Compute the displacement of each axis
    for (size_t i = 0; i < n_motors; i++) {
        deltas[i] = transformed_target[i] - last_machine_position[i];
    }

    // Inverse kinematics: Cartesian coordinates -> actuator coordinates
    ActuatorCoordinates actuator_pos;
    arm_solution->cartesian_to_actuator(transformed_target, actuator_pos);

    // Pass the line segment to the Planner
    return THEKERNEL->planner->append_block(
        actuator_pos, n_motors, rate_mm_s, distance, unit_vec, acceleration, s_value, g123);
}
```

**Kinematics support**: the Robot module supports multiple kinematic models through the `ArmSolution` abstraction layer:

| Kinematic model | Class name | Applicable machines |
|-----------|------|---------|
| Cartesian | `CartesianSolution` | Standard 3-axis CNC/3D printers |
| Parallel arm (Delta) | `DeltaSolution` | Delta 3D printers |
| Articulated arm (Arm) | `ArmSolution` | Robot arms |
| SCARA | `SCARASolution` | Planar articulated robots |
| Linear Delta (LinearDelta) | `LinearDeltaSolution` | Linear Delta printers |
| CoreXY/H-Bot | `CoreXY/HSolution` | CoreXY motion systems |

#### Stage 2: Planner — line segments to Blocks + acceleration look-ahead

The Planner implements the heart of the GRBL algorithm — acceleration look-ahead:

```cpp
// Planner::append_block() — creates a Block and recomputes the acceleration profile
bool Planner::append_block(ActuatorCoordinates& actuator_pos, ...) {
    Block* block = THECONVEYOR->queue.head_ref();

    // Compute the step count of each axis
    for (size_t i = 0; i < n_motors; i++) {
        int32_t steps = THEROBOT->actuators[i]->steps_to_target(actuator_pos[i]);
        block->direction_bits[i] = (steps < 0) ? 1 : 0;
        block->steps[i] = labs(steps);
    }

    // Compute the nominal speed
    block->nominal_rate = block->steps_event_count * rate_mm_s / distance;

    // Compute the junction speed (corner speed limit)
    float cos_theta = -prev_unit_vec[X] * unit_vec[X]
                     - prev_unit_vec[Y] * unit_vec[Y]
                     - prev_unit_vec[Z] * unit_vec[Z];
    float sin_half_theta = sqrtf(0.5F * (1.0F - cos_theta));
    float vmax_junction = min(prev_nominal_speed, nominal_speed);
    vmax_junction = min(vmax_junction, sqrtf(acceleration * junction_deviation * sin_half_theta));

    return true;
}
```

**Look-ahead algorithm flow**:
1. When a Block is added, traverse backwards from the queue tail and compute the maximum entry speed of each Block (reverse_pass)
2. Then traverse forwards from the queue head and compute the maximum exit speed of each Block (forward_pass)
3. Compute the trapezoidal acceleration profile from the entry/exit speeds (calculate_trapezoid)
4. Repeat until the acceleration profiles of all Blocks converge

#### Stage 3: Conveyor — Block queue management

The Conveyor manages the FIFO queue of Blocks and ensures G-code executes at the right time:

```cpp
// The Conveyor does two things:
// 1. Attach the G-code string to the most recent Block
// 2. Trigger the on_gcode_execute event when a Block is popped from the queue
//
// This way an M-code in the G-code stream (such as M106 fan on) is triggered
// when the corresponding motion is about to execute, not when it is received
```

**Key design**: G-code reception and execution are separated. `on_gcode_received` fires at reception time (for preparation); `on_gcode_execute` fires when the Block actually executes (for the real operation).

#### Stage 4: Stepper — step signal generation

The Stepper module is the most critical real-time part of Smoothieware and contains two loops:

1. **Acceleration loop** — runs at a fixed rate (`ACCELERATION_TICKS_PER_SECOND`) and adjusts the stepping speed:

```cpp
void Stepper::trapezoid_generator_tick(void) {
    if (this->current_block && !this->paused && this->main_stepper->moving) {
        uint32_t current_steps = this->main_stepper->stepped;

        if (current_steps <= this->current_block->accelerate_until) {
            // acceleration phase
            this->trapezoid_adjusted_rate += this->current_block->rate_delta;
        } else if (current_steps > this->current_block->decelerate_after) {
            // deceleration phase
            this->trapezoid_adjusted_rate -= this->current_block->rate_delta;
        } else if (trapezoid_adjusted_rate != current_block->nominal_rate) {
            // constant speed phase
            this->trapezoid_adjusted_rate = this->current_block->nominal_rate;
        }
    }
}
```

2. **Stepping loop** — driven by hardware timer interrupts, actually generating the step/direction signals:

```
Stepping loop pseudocode:
while (a Block is executing) {
    for (each motion axis) {
        if (this axis needs to step) {
            set step pin = HIGH
            wait for a microsecond-scale pulse width
            set step pin = LOW
        }
    }
    wait for the next stepping timer interrupt
}
```

### 2.5 Configuration system

One of Smoothieware's most innovative features is its **no-compile configuration system**:

#### V1 configuration format (config.txt)

```
# Motion control module
default_feed_rate                             4000     # default feed rate (mm/min)
default_seek_rate                             4000     # default rapid move speed (mm/min)
acceleration                                  3000     # acceleration (mm/s²)
junction_deviation                            0.05     # corner speed limit parameter

# Stepper motor configuration
alpha_steps_per_mm                            80       # X axis steps/mm
beta_steps_per_mm                             80       # Y axis steps/mm
gamma_steps_per_mm                            2560     # Z axis steps/mm
alpha_max_rate                                30000    # X axis maximum speed (mm/min)

# Extruder configuration
extruder.hotend.enable                        true
extruder.hotend.steps_per_mm                  140
extruder.hotend.default_feed_rate             600

# Temperature control configuration
temperature_control.hotend.enable             true
temperature_control.hotend.thermistor_pin     0.23
temperature_control.hotend.heater_pin         2.7
temperature_control.hotend.set               185       # target temperature 185°C

# Endstop configuration
endstops_enable                               true
alpha_homing_direction                        home_to_min
beta_homing_direction                         home_to_min
gamma_homing_direction                        home_to_min

# Network configuration
network.enable                                true
network.ip                                    dhcp       # obtain IP automatically
```

#### V2 configuration format (config.ini, INI format)

```
[general]
machine_name = My 3D Printer

[system]
baud_rate = 115200

[motion control]
default_feed_rate = 4000
default_acceleration = 1000.0

[actuator]
alpha.steps_per_mm = 80
beta.steps_per_mm = 80
gamma.steps_per_mm = 2560

[tmc2660]
cs = 0.7
microsteps = 32

[laser]
enable = true
pwm_pin = 2.0
maximum_power = 1.0
```

**How the configuration system works**: V1 uses a checksum mechanism (CRC32 checksums of configuration key names computed at compile time) so that configuration values can be looked up quickly at run time without string comparison:

```cpp
// The Config module looks up configuration values quickly via checksums
// A checksum is the CRC32 of a configuration key name, computed at compile time
// At run time only 32-bit integers are compared; no string parsing is needed
float steps_per_mm = THEKERNEL->config->value(
    alpha_steps_per_mm_checksum  // CRC32 computed at compile time
)->by_default(80.0f)->as_number();
```

### 2.6 Supported hardware/platforms

#### Main control chip

| Version | Main control chip | Architecture | Frequency | Flash | RAM | Status |
|------|---------|------|------|-------|-----|------|
| V1 | NXP LPC1769 | ARM Cortex-M3 | 120MHz | 512KB | 64KB | ✅ Stable |
| V1 | NXP LPC1768 | ARM Cortex-M3 | 96MHz | 512KB | 64KB | ✅ Compatible |
| V2 | STM32H745 | Dual Cortex-M7+M4 | 480MHz+240MHz | 2MB | 1MB | ✅ Active development |
| V2 (cancelled) | LPC4330 | Cortex-M4+M0 | 204MHz | 8MB | 264KB | ❌ Cancelled due to chip shortage |

#### Stepper motor drivers

| Driver chip | Version | Maximum microstep | Features |
|---------|------|---------|------|
| A5984 | V1 | 1/32 | Mature and reliable, low cost |
| TMC2660 | V2 | 1/256 | High precision, low noise |
| TMC2590 | V2 | 1/256 | Same as TMC2660, alternate option |
| Heroic | V2-mini (cancelled) | 1/128 | Cancelled |

#### Hardware platforms

| Platform | Version | Characteristics | Status |
|------|------|------|------|
| SmoothieBoard V1 (3X/4X/5X) | V1 | LPC1769, 3-5 axis drivers, A5984 | ✅ In production |
| SmoothieBoard V2 Prime | V2 | STM32H745, 4 axis drivers, TMC2660, Ethernet | ✅ Shipped in 2023 |
| SmoothieBoard V2 Mini | V2 (cancelled) | LPC4330, low cost | ❌ Cancelled |
| SmoothieBoard V2 Pro | V2 (cancelled) | LPC4330+FPGA, high end | ❌ Cancelled |
| mBed LPC1768 | V1 | Development board, prototyping | ✅ Compatible |
| LPCXpresso | V1 | NXP development board | ✅ Compatible |
| Custom LPC17xx board | V1 | User-built hardware | ✅ Compatible |

#### V2 Prime detailed specifications

| Specification | V1 (3X) | V1 (4X) | V1 (5X) | V2 Prime |
|------|---------|---------|---------|----------|
| MCU | LPC1769 | LPC1769 | LPC1769 | STM32H745 |
| Clock | 120MHz | 120MHz | 120MHz | 480+240MHz |
| Flash | 512KB | 512KB | 512KB | 2MB |
| RAM | 64KB | 64KB | 64KB | 1MB |
| Stepper drivers | 3 × A5984 | 4 × A5984 | 5 × A5984 | 4 × TMC2660/2590 |
| Maximum microstep | 1/32 | 1/32 | 1/32 | 1/256 |
| Silent operation | No | No | No | Yes (StealthChop2) |
| Ethernet | Yes | Yes | Yes | Yes (Fast Ethernet) |
| USB | 1 × USB-B | 1 × USB-B | 1 × USB-B | 2 × (USB-B + USB-A) |
| SD card | SPI | SPI | SPI | SDIO (high speed) |
| Expansion ports | Standard header | Standard header | Standard header | 8 × Gadgeteer |

### 2.7 Communication and interfaces

| Interface | Protocol | Purpose |
|------|------|------|
| USB | Composite device (Serial + Mass Storage) | G-code transmission + SD card file access |
| Ethernet (V1) | TCP/IP | Network interface, web interface |
| Ethernet (V2) | Fast Ethernet + TCP/IP | Web interface, FTP, Telnet, WebSocket |
| SD card | SPI (V1) / SDIO (V2) | Configuration storage, G-code file execution |
| GPIO | Digital I/O | Endstops, probes, relays |
| ADC | Analog input | Thermistors, voltage monitoring |
| PWM | Pulse-width modulation | Heaters, laser, spindle control |
| SPI | Serial peripheral interface | TMC driver communication, SD card (V1) |
| I2C | Serial bus (to be confirmed) | Expansion peripherals |
| UART | Serial port | Debugging, external LCD panels |

---

## 3. Feature Overview

### 3.1 Main functional modules

#### Core motion control modules

| Module | File | Responsibility |
|------|------|------|
| Robot | `src/modules/robot/Robot.cpp` | G-code parsing, kinematics computation, line segment generation |
| Planner | `src/modules/robot/Planner.cpp` | Block queue management, acceleration look-ahead computation |
| Conveyor | `src/modules/robot/Conveyor.cpp` | FIFO execution of the motion queue, G-code timing control |
| Stepper | `src/modules/robot/Stepper.cpp` | Step signal generation, trapezoidal acceleration profile control |
| StepTicker | `src/libs/StepTicker.cpp` | High-frequency stepping timer (100kHz default) |
| SlowTicker | `src/libs/SlowTicker.cpp` | Low-frequency timer services (1Hz ~ 1kHz) |

#### Communication modules

| Module | File | Responsibility |
|------|------|------|
| SerialConsole | `src/modules/communication/SerialConsole.cpp` | USB/serial communication |
| GcodeDispatch | `src/modules/communication/GcodeDispatch.cpp` | G-code parsing and dispatch |
| Network | `src/modules/communication/Network.cpp` | Ethernet communication (V2: FTP/WebSocket/Telnet) |
| Player | `src/modules/communication/Player.cpp` | SD card G-code file playback |

#### Tool modules

| Module | File | Responsibility |
|------|------|------|
| Extruder | `src/modules/tools/extruder/Extruder.cpp` | 3D printing extruder control |
| TemperatureControl | `src/modules/tools/temperaturecontrol/` | Heater PID control, thermistor reading |
| Laser | `src/modules/tools/laser/Laser.cpp` | Proportional laser power control |
| Spindle | `src/modules/tools/spindle/Spindle.cpp` | CNC spindle speed control |
| Switch | `src/modules/tools/switch/Switch.cpp` | General-purpose I/O switches (fans, coolant, etc.) |
| Endstops | `src/modules/tools/endstops/Endstops.cpp` | Endstops and homing |
| ZProbe | `src/modules/tools/zprobe/ZProbe.cpp` | Auto-leveling probe |
| Scanner | `src/modules/tools/scanner/` | 3D scanning support (to be confirmed) |

#### Auxiliary modules

| Module | File | Responsibility |
|------|------|------|
| Panel | `src/modules/tools/panel/Panel.cpp` | LCD panels and rotary encoders |
| CurrentControl | `src/modules/tools/currentcontrol/` | Digital stepper motor current control |
| KillButton | `src/modules/tools/killbutton/` | Software emergency stop |
| SimpleShell | `src/modules/utils/SimpleShell.cpp` | Command-line debug shell |

### 3.2 Key workflows

#### Workflow: G-code execution pipeline

```
1. A G-code line is received on the serial port
   SerialConsole triggers the on_console_line_received event

2. GcodeDispatch parses it
   Parses G/M/T/S codes and creates a Gcode object
   Triggers the on_gcode_received event

3. Robot processing
   If it is a motion command (G0/G1/G2/G3):
     computes the target position
     applies inverse kinematics (Cartesian -> Actuator)
     calls append_milestone() to pass it to the Planner
   If it is a non-motion command (M106/M104, etc.):
     attaches it to the most recent motion Block

4. Planner creates a Block
   Creates a Block object, sets steps/direction
   Computes the acceleration profile
   Recomputes the acceleration of all Blocks in the queue (look-ahead)
   Adds the Block to the queue

5. Conveyor executes
   Pops a Block from the queue head
   Triggers the on_gcode_execute event (executes the attached G-code)
   Notifies the Stepper to start executing

6. Stepper steps
   Acceleration loop: adjusts speed along the trapezoidal profile
   Stepping loop: generates step/direction pulses
   Releases the Block after all steps are done

7. Completion
   Triggers the on_gcode_execute event (cleanup operations)
   Returns OK to the host computer
```

#### Workflow: auto leveling (Z-Probe)

```
1. The host computer sends a G29 or G30 command
2. GcodeDispatch receives it and triggers the on_gcode_received event
3. The ZProbe module receives the G29/G30 command
4. ZProbe tells Robot to move to the probing point
5. ZProbe moves toward the bed until the probe signal triggers
6. Records the Z coordinate at trigger time
7. Lifts the probe and moves to the next probing point
8. After all points are probed, computes the bed compensation matrix
9. Sets the Robot's compensationTransform callback
10. During subsequent printing, every segment's XYZ coordinates pass through the compensation transform automatically
```

#### Workflow: timer-driven modules (V2 laser example)

```
1. When configuration loads, the Laser module registers a SlowTicker callback (1kHz)
2. Each time a G1/G2/G3 command executes, s_value (the power value) is stored in the Block
3. SlowTicker calls Laser::set_proportional_power() every 1ms
4. That function obtains the currently executing Block through StepTicker
5. Reads s_value and the current speed ratio from the Block
6. Computes actual power = requested power × speed ratio × scale factor
7. Sets the PWM pulse width to the actual power value
8. This way laser power drops automatically during acceleration and recovers at constant speed
```

### 3.3 G-code event execution timing

Smoothieware's G-code timing model is key to understanding its behavior:

```
Timeline →
  |
  | G1 X100 F600 (move to X100 at 600mm/min)
  | G4 P1000 (dwell 1 second)
  | M106 S128 (set fan speed to 50%)
  |
  v

Reception moment:
  |-- G1 X100 --> enters the Planner queue
  |-- G4 P1000 --> attached to Block 1
  |-- M106 S128 --> attached to Block 2 (the queue only frees up after G4)

Execution moment:
  |-- Block 1 starts executing
  |     |-- Stepper starts stepping the X axis
  |     |-- G4's on_gcode_execute triggers -> dwell 1 second
  |     |-- Stepper continues stepping
  |     |-- Block 1 completes
  |-- Block 2 starts executing
  |     |-- no motion (pure M-code)
  |     |-- M106's on_gcode_execute triggers -> sets PWM
  |     |-- Block 2 completes
```

**G-code queue reordering optimization**: non-motion G-code (such as M104 setting temperature) can execute early without waiting for the Block queue to drain. This is done with the `append_gcode()` method:

```cpp
// In GcodeDispatch
if (gcode->has_m && (gcode->m == 104 || gcode->m == 140)) {
    // Temperature setting - execute immediately, do not wait for the queue
    THEKERNEL->call_event(ON_GCODE_RECEIVED, gcode);
} else {
    // Other G-code - attach to the last Block
    THEKERNEL->conveyor->append_gcode(gcode);
}
```

### 3.4 Extension mechanisms

Smoothieware extension works mainly in three ways:

#### 1. Writing a new module (V1)

1. Inherit the Module base class
2. Register event handlers in the constructor
3. Implement the event callback methods
4. Add the module to the build list in `src/makefile`

```cpp
// Steps 1-3: create the module class
class MyModule : public Module {
public:
    MyModule() {}
    void on_module_loaded() {
        this->register_for_event(ON_GCODE_RECEIVED);
        this->register_for_event(ON_IDLE);
    }
    void on_gcode_received(void* argument) {
        Gcode* gcode = static_cast<Gcode*>(argument);
        // handle custom G-code
    }
    void on_idle(void* argument) {
        // periodic tasks
    }
};
```

#### 2. Writing a new module (V2)

1. Inherit the Module base class
2. Implement the `configure(ConfigReader&)` method
3. Register with the `REGISTER_MODULE` macro
4. Add the corresponding configuration section in config.ini

```cpp
// Module auto-registration example
REGISTER_MODULE(MyCustomModule)
```

#### 3. Excluding/including modules at compile time

The `EXCLUDE_MODULES` variable in the makefile controls which modules are compiled in:

```makefile
# Build for a 3D printer (includes extruder, temperature control)
EXCLUDE_MODULES =

# Build for a CNC milling machine (excludes extruder, temperature control)
EXCLUDE_MODULES = tools/temperaturecontrol tools/extruder

# Build for a laser cutter (includes laser, excludes extruder)
EXCLUDE_MODULES = tools/temperaturecontrol tools/extruder

# Build commands
make AXIS=4 CNC=1  # CNC mode, 4 axes
make AXIS=3        # 3D printer mode, 3 axes
```

---

## 4. Current Status and Ecosystem

### 4.1 Current versions and activity

| Metric | Data |
|------|------|
| V1 GitHub Stars | ~1,400 |
| V2 GitHub Stars | ~40 |
| V1 Forks | ~1,000 |
| V1 Commits | ~4,363 |
| Main development language | C++ (V1 and V2) |
| V1 last active commit | Around 2021 (edge branch) |
| V2 status | Active development (updates still in 2026) |
| V2 hardware status | SmoothieBoard V2 Prime shipped in 2023 |

### 4.2 Community size/user base

- **Forum**: https://forum.makerforums.info/c/smoothie (the Smoothie section of Maker Forums)
- **Documentation site**: http://smoothieware.org/ (wiki style, documentation for both V1 and V2)
- **Hardware sales**: SmoothieBoard is sold through several distributors (such as robosprout.com)
- **User base**: Several thousand active users (estimated from SmoothieBoard sales and community discussion volume)
- **Typical users**: 3D printing hobbyists, CNC makers, laser cutting users

### 4.3 Ecosystem

| Ecosystem component | Description |
|---------|------|
| **SmoothieBoard V1** | LPC1769 controller board, 3/4/5 axis versions, A5984 drivers |
| **SmoothieBoard V2 Prime** | STM32H745 controller board, TMC2660 drivers, shipped in 2023 |
| **SmoothieBoard V2 expansion boards** | 6-axis expansion board, bidirectional level shifters and other Gadgeteer expansions |
| **Web interface** | Ethernet web control panel (Smoothie Webif) |
| **Panel module** | Support for many LCD panels (2004 character displays, graphic displays, etc.) |
| **Third-party firmware forks** | Customized versions based on Smoothieware (for example for specific 3D printers) |
| **Configuration example library** | The ConfigSamples directory contains dozens of machine configuration examples |

### 4.4 Historical evolution and maintenance status

Smoothieware's development can be divided into three stages:

#### Stage 1: Emergence (2011-2015)

- 2011: Arthur Wolf starts the project, based on the GRBL motion control algorithm
- 2012-2013: Modular design and event-driven architecture introduced
- 2014: Kickstarter crowdfunding campaign for SmoothieBoard, attracting wide attention
- 2015: SmoothieBoard ships in volume, the community grows quickly

#### Stage 2: Maturity (2016-2020)

- V1 firmware matures, supporting 3D printing, CNC and laser cutting
- The modular architecture matures and many third-party modules appear
- Many community contributors, 4,363 commits accumulated
- No-compile config.txt configuration becomes a signature feature

#### Stage 3: Transition and stagnation (2020-2022)

- **2020 COVID-19 chip crisis**: global shortage of the LPC4330, V2 development forced to stop
- **2020-2021**: V2 redesigned around the STM32H745, development delayed
- **2021-2022**: V1 development largely stalls, last commits clustered in 2021
- **Klipper rises rapidly**: Klipper's distributed architecture (host computer Linux + subordinate MCU) becomes the more popular choice
- **Cause analysis**:
  - The chip shortage delayed V2 hardware by more than 3 years
  - V1's LPC1769 cannot compete in performance with Klipper's Raspberry Pi + MCU combination
  - Centralized architecture (all computation on the MCU) lost to distributed architecture (complex computation on an SBC)
  - Core maintainer burnout (a common problem in community volunteer projects)

#### Stage 4: V2 revival (2023-present)

- May 2023: first shipments of SmoothieBoard V2 Prime
- 2023-2026: continuous V2 firmware development, with Jim Morris (wolfmanjm) as the main developer
- 2026: V2 adds an ELS (electronic lead screw lathe) module, M4 coprocessor support, an NTP client and an FTP server
- The documentation site was rewritten with a V1/V2 version switcher

### 4.5 Analysis of lessons from discontinued maintenance

The maintenance stagnation of Smoothieware V1 offers important lessons for open-source industrial control projects:

#### 1. The performance ceiling of single-chip architecture

```
Smoothieware V1:          Klipper:
+------------------+      +------------------+
| LPC1769 (120MHz) |      | Raspberry Pi 4   |
| all compute on   |      | (1.5GHz, 4 cores)|
| the MCU          |      | complex compute  |
|                  |      | runs on Linux    |
| stepping + kine- |      |                  |
| matics + G-code  |      | MCU only executes|
| parsing + temp   |      | real-time step   |
| control + network|      | signals          |
| = CPU bottleneck |      | = highly scalable|
+------------------+      +------------------+
```

**Lesson**: with limited MCU capability, single-chip architecture eventually hits a performance ceiling. Distributed architecture (complex computation on an SBC, real-time control on a small MCU) offers better scalability.

#### 2. Hardware dependency risk

- Smoothieware is deeply tied to the LPC17xx MCU family
- The chip shortage delayed V2 hardware development by 3 years
- Supply chain issues directly caused the project to stall
- **Lesson**: firmware/software projects should minimize dependence on specific hardware, or design a hardware abstraction layer

#### 3. Sustainability of community volunteer projects

- The core maintainers (Arthur Wolf, Jim Morris) are all volunteers
- Continuous development effort cannot be guaranteed
- No commercial entity supports core development (hardware sales are a revenue source but insufficient for full-time development)
- **Lesson**: open-source industrial control projects need a sustainable business model, otherwise long-term maintenance is difficult

#### 4. Changes in the competitive landscape

| Firmware | Architecture | Performance | Community activity | Maintenance status |
|------|------|------|-----------|---------|
| Smoothieware V1 | Single-chip MCU | Medium | Low | Stalled |
| Marlin | Single-chip MCU | Low-medium | High | Active |
| Klipper | Distributed SBC+MCU | High | Very high | Very active |
| GRBL | Single-chip MCU | Low-medium | Medium | Stable |
| GRBLHAL | HAL-abstracted MCU | Medium | Medium | Active |

#### 5. Lessons for long-term maintenance

1. **Architectural foresight**: design should consider the performance requirements of the next 5-10 years
2. **Hardware abstraction**: reduce dependence on specific hardware through a HAL layer
3. **Community vs commercial**: determine whether the project has lasting commercial backing
4. **Documentation and handover**: when core developers leave, can the project's knowledge and documentation be passed on
5. **Incremental upgrades**: whether smooth migration from old to new versions is supported

---

## 5. Market Positioning

### 5.1 Main application industries and scenarios

| Industry | Typical application | Hardware platform |
|------|---------|---------|
| 3D printing | FDM printer control, multi-color printing, auto leveling | SmoothieBoard V1/V2 |
| CNC milling | Desktop CNC, engravers, small-part machining | SmoothieBoard + external drivers |
| Laser cutting | CO2 laser, diode laser cutting/engraving | SmoothieBoard + Laser module |
| Plasma cutting | Small metal cutting | SmoothieBoard + external driver |
| Education | CNC teaching, motion control experiments | mBed LPC1768 |
| Makers | Custom numerical control systems, robot control | Custom LPC17xx hardware |

### 5.2 Competitor comparison

| Dimension | Smoothieware | Marlin | GRBL | Klipper | LinuxCNC |
|------|-------------|--------|------|---------|----------|
| Architecture | Single-chip MCU | Single-chip MCU | Single-chip MCU | Distributed SBC+MCU | PC real-time Linux |
| Processor | LPC1769/STM32H7 | AVR/STM32 | AVR/STM32 | RPi + MCU | x86 PC |
| Maximum step frequency | 100kHz | ~100kHz | ~30kHz | 500kHz+ | Depends on hardware |
| Configuration | Config file, no compile | Compile-time macros | Compile-time configuration | Config file | Config file |
| Modularity | ✅ Event-driven modularity | ❌ Macro-driven conditional compilation | ❌ Single file | ⚠️ Partial modularity | ✅ HAL modularity |
| Kinematics support | Multiple (6+) | Multiple | Cartesian only | Multiple | Multiple |
| Real-time behavior | Interrupt-driven ISR | Interrupt-driven ISR | Interrupt-driven ISR | Linux real-time + MCU ISR | PREEMPT_RT |
| Network support | Built-in Ethernet | Requires expansion | Usually none | Ethernet (host computer) | Ethernet |
| Community activity | Low (V1 stalled) | High | Medium | Very high | Medium |
| Maintenance status | V1 stalled, V2 in development | Active | Stable | Very active | Stable |

### 5.3 Assessment of historical standing

Smoothieware holds a unique place in the history of open-source numerical control firmware:

1. **The first mainstream 32-bit open-source firmware**: while Marlin and GRBL were still mainly on 8-bit AVR, Smoothieware was the first to adopt a 32-bit ARM Cortex-M3 processor
2. **A pioneer of modular design**: Smoothieware's event-driven modular architecture was ahead of comparable projects in 2012
3. **The popularizer of no-compile configuration**: the config.txt concept (changing firmware behavior without recompiling) was later borrowed by Marlin's `MarlinUI` and by Klipper's configuration files
4. **Hardware+software integrated ecosystem**: the SmoothieBoard hardware + Smoothieware firmware model is one of the more successful commercialization attempts in open-source numerical control hardware
5. **A bridge to 32-bit**: Smoothieware proved the feasibility of 32-bit MCUs in numerical control and paved the way for more complex later systems such as Klipper

---

## 6. Product Highlights

### 6.1 Unique advantages over comparable products

1. **Genuinely event-driven modular architecture**:
   - Modules are coupled through the event bus; new features need no core code changes
   - Event handlers can be registered/deregistered dynamically
   - Modules are fully decoupled and communicate only through the Kernel event bus

2. **No-compile configuration system**:
   - All configuration parameters are set in the config.txt file
   - Hot modification supported (some parameters need no restart)
   - A configuration checksum mechanism enables efficient run-time lookup
   - Extremely user-friendly — just edit the configuration file, no development environment needed

3. **32-bit high-performance motion control**:
   - 120MHz Cortex-M3 (V1) / 480MHz Cortex-M7 (V2)
   - 100kHz step frequency (V1) / 200kHz step frequency (V2)
   - Floating-point acceleration (the V2 FPU)

4. **Multiple kinematics support**:
   - A single firmware supports 6+ kinematic models
   - Through the ArmSolution abstraction layer, each kinematic model is an independent module
   - Users can switch kinematic type without modifying core code

5. **Composite USB device**:
   - Provides Serial and Mass Storage simultaneously
   - Appears as a serial device and a USB drive when plugged into a computer
   - Firmware can be flashed by dragging and dropping a file (Drag and Drop flashing)

6. **Built-in Ethernet**:
   - Ethernet has been built in since V1 (rare among contemporaries)
   - Web interface for remote control
   - Supports network file transfer

### 6.2 Signature features or design philosophy

- **"Modular, not monolithic"** — functional decoupling through an event-driven module system
- **"Configuration as code"** — all functionality is configured without compiling
- **"An event bus, not function calls"** — modules communicate through events rather than direct calls
- **"From GRBL to Smoothie"** — proves that 32-bit MCUs are the future direction of numerical control firmware
- **"Open hardware + open software"** — provides both open hardware design files and open firmware

### 6.3 Innovative design philosophy

#### The "events as API" idea

Smoothieware V1's event system is essentially a **publish-subscribe (Pub-Sub) architecture**. A module does not need to know that other modules exist; it only registers events, handles events and triggers events:

```
Event bus model:
+----------------+     +----------------------+     +-----------------+
| SerialConsole  |---->| on_console_line_     |---->| GcodeDispatch   |
| ZProbe         |<----| received             |<----| Robot           |
| Laser          |<----| on_idle              |<----| Conveyor        |
|                |     | on_gcode_execute     |     |                 |
+----------------+     +----------------------+     +-----------------+
                       EVENTS
```

This design means:
- New modules integrate quickly by registering for existing events
- Removing a module does not affect other modules (just deregister it)
- Modules can be tested independently (by simulating event input)

#### "Compile-time exclusion" module selection

V1 trims modules at compile time using the `EXCLUDE_MODULES` makefile variable:

```makefile
# This design allows:
# 1. Generating a minimal firmware image for each machine type
# 2. Reducing Flash usage (512KB is a hard constraint on V1)
# 3. Avoiding CPU cycles consumed by unused modules
# 4. Users to customize the firmware as needed

# 3D printer version: keep all modules
# make

# CNC version: drop extruder/temperature control, add spindle
# make CNC=1 EXCLUDE_MODULES=tools/temperaturecontrol tools/extruder

# Laser version: keep laser, drop extruder
# make LASER=1 EXCLUDE_MODULES=tools/temperaturecontrol tools/extruder
```

#### "C++ objectification of the GRBL algorithm" porting strategy

Smoothieware's motion control algorithm originates from GRBL (a C implementation) but was refactored into C++ objects:

```cpp
// GRBL's C style (global variables + functions)
// static uint32_t st_go_position[N_AXIS];
// static uint32_t st_exit_position[N_AXIS];
// void st_prep_buffer() { ... }

// Smoothieware's C++ style (wrapped in objects)
class StepperMotor {
public:
    void set_speed(float speed);
    void move(int direction, uint32_t steps);
    bool is_moving();
private:
    uint32_t stepped;
    uint32_t target;
    float steps_per_second;
};
```

This C→C++ porting strategy:
- Improves code readability and maintainability
- Supports multiple instances (such as several stepper motor objects)
- Makes unit testing easier (hardware interfaces replaced by mock objects)

---

## 7. Reference Value for OpenDIADS

### 7.1 Architectural designs/ideas worth borrowing

#### 1. Modular architecture legacy

Smoothieware's modular architecture is among the most mature in open-source numerical control firmware. Its core design ideas directly inform the design of the OpenDIADS module system:

**Event-driven module communication (V1)**:
- Modules communicate through the event bus without knowing that other modules exist
- New features only register event handlers; the core needs no changes
- This loosely coupled design makes the system easy to extend and maintain

**Configuration-driven module loading (V2)**:
- Modules register automatically through the `REGISTER_MODULE` macro
- The configuration file controls which modules are enabled/disabled
- Modules are instantiated dynamically at startup according to the configuration

**OpenDIADS reference**: the OpenDIADS Runtime and HAL module systems can borrow:

| Smoothieware feature | Corresponding OpenDIADS design | Reference value |
|-------------------|-----------------|---------|
| Event bus (V1) | HAL communication primitives (Signal/StreamChannel/RPC) | Direct — the event bus resembles Signal's single-writer multiple-reader pattern |
| REGISTER_MODULE (V2) | HalTransport trait registration mechanism | High — an auto-registration mechanism can reduce configuration code |
| Configuration-driven loading | Config Barrier + module configuration | Medium — the trade-off between configuration-driven and code-driven |
| Module lifecycle management | Runtime module manager | High — start/stop/hot reload |

#### 2. Configuration system design

Smoothieware's config.txt configuration system is a model of the "configure without compiling" philosophy:

```
# Smoothieware's configuration philosophy:
# The user does not need to know how to compile, only how to edit a text file
# All parameters live in one file, organized by module
# Comments explain the purpose and units of each parameter

# Equivalent to Marlin's Configuration.h macros
# Marlin users must install the Arduino IDE, modify macros, recompile, reflash
# Smoothieware users only edit config.txt and restart
```

**OpenDIADS reference**: the OpenDIADS configuration strategy (D24: YAML for development + FlatBuffers at run time) can borrow:

- Smoothieware proved the feasibility of plain-text configuration in industrial control (user friendliness)
- Modular organization of configuration (sections per module) is good practice
- But plain-text configuration is slower at run time than binary formats (the advantage of FlatBuffers)
- **Suggestion**: OpenDIADS can keep the friendliness of YAML for development while generating FlatBuffers binaries through a compile step

#### 3. Motion control pipeline

Smoothieware's G-code → Robot → Planner → Conveyor → Stepper pipeline is a mature reference for industrial motion control:

```
G-code input
  → Robot (kinematics + line segment segmentation)
  → Planner (acceleration look-ahead + Block queue)
  → Conveyor (timing control + G-code execution timing)
  → Stepper (step signal generation)
```

**OpenDIADS reference**: the motion control modules of OpenDIADS Runtime:

- If G-code motion control support is needed, this pipeline can be referenced directly
- The responsibility split between pipeline stages is clear, which eases modular implementation
- The acceleration look-ahead algorithm (GRBL's look-ahead) is the core algorithm of motion control

### 7.2 Portable/adaptable technical modules

| Technical module | Description | Porting value |
|---------|------|---------|
| **Event-driven module system** | Module communication based on an event bus (V1) or a registry (V2) | High — can directly inform the OpenDIADS Runtime module system |
| **ArmSolution kinematics abstraction** | Interface layer supporting 6+ kinematic models | Medium — if kinematics support is needed |
| **Config checksum mechanism** | CRC32 computed at compile time, fast lookup at run time | Medium — of reference value for embedded environments |
| **Trapezoidal acceleration profile** | Acceleration control algorithm based on GRBL | Medium — a standard motion control algorithm |
| **G-code parser** | Complete G-code lexical/syntactic parsing | Medium — if G-code support is needed |
| **PID temperature control** | Heater PID regulation algorithm | Medium — a standard control algorithm |
| **Composite USB device** | Serial + Mass Storage simultaneously | Low — depends on the OpenDIADS hardware form factor |

### 7.3 Differences from and complementarity with OpenDIADS positioning

| Dimension | Smoothieware | OpenDIADS |
|------|-------------|---------|
| Core positioning | 3D printing/CNC numerical control firmware | Industrial control system simulation platform |
| Target users | Makers, 3D printing hobbyists, CNC users | Control engineers, system integrators, developers |
| Runtime environment | Embedded MCU (LPC1769/STM32H7) | Multiple platforms (simulation + physical Runtime) |
| Programming model | G-code input | Multiple languages + visual development (planned) |
| Real-time behavior | Interrupt-driven ISR | Hard real-time + simulation dual mode (planned) |
| Communication interfaces | USB/Serial/Ethernet | JSON-RPC/REST + HAL (planned) |
| HAL design | No explicit HAL layer (direct Pin operations) | Complete communication primitives (Signal/StreamChannel/RPC) |
| Hardware support | LPC17xx/STM32H7 specific | Simulation first + physical HAL interface (planned) |
| Safety certification | None | None (a simulation platform does not require SIL) |

**Complementary relationship**:
- Smoothieware's **motion control pipeline** can serve as a reference implementation for OpenDIADS Runtime motion control
- Smoothieware's **event-driven module system** is conceptually complementary to the OpenDIADS HAL communication primitives
- The OpenDIADS **HAL design** is more complete than Smoothieware's hardware abstraction (Smoothieware drives GPIO/Pins directly, with no intermediate abstraction layer)
- Smoothieware's **maintenance lessons** are important reference material for OpenDIADS' long-term development strategy

### 7.4 Detailed comparison: modular architecture

| Dimension | Smoothieware V1 | Smoothieware V2 | OpenDIADS (design) |
|------|----------------|----------------|----------------|
| Module communication | Event bus broadcast | Registry lookup + direct calls | HAL primitives (Signal/StreamChannel/RPC) |
| Module registration | Constructor registration | REGISTER_MODULE macro | HalTransport trait implementation |
| Configuration | config.txt (key-value pairs) | config.ini (INI format) | YAML (development) + FlatBuffers (runtime) |
| Real-time behavior | Interrupt ISR | FreeRTOS tasks + ISR | SCHED_FIFO threads (layered design) |
| Hardware abstraction | Direct Pin operations | Pwm/Pin class wrappers | HalTransport + HalDiscovery + HalQoS |
| Type system | Basic types (int/float/bool) | Basic types | 14 types (11 scalars + String + Blob + Array<T>) |
| Extension model | Inherit Module + register events | REGISTER_MODULE + configuration | Implement a trait + register with amw |

### 7.5 Summary of maintenance lessons

Smoothieware's maintenance stagnation offers OpenDIADS the following key insights:

#### 1. Architecture design must consider long-term extensibility

- Smoothieware V1's LPC1769 (64KB RAM) was powerful enough in 2012 but seriously insufficient by 2020
- **OpenDIADS insight**: HAL and Runtime architecture design should consider the performance requirements of the next 5-10 years and adopt a layered, extensible design

#### 2. Reduce hardware dependency

- Smoothieware is deeply tied to the LPC17xx family; the chip shortage delayed V2 by 3 years
- **OpenDIADS insight**: the `HalTransport` abstraction layer in the HAL design ensures transport implementations are replaceable and not tied to specific hardware

#### 3. Sustainable community governance

- Smoothieware's volunteer model led the project to stall after core contributors burned out
- **OpenDIADS insight**: consider building a sustainable governance model, possibly a combination of a commercial entity and an open-source community

#### 4. Incremental upgrade path

- The huge architectural difference between Smoothieware V1 → V2 (bare metal → FreeRTOS, event bus → registry) made user upgrades difficult
- **OpenDIADS insight**: D22's staged compiler strategy (RuSTy → HAL IR → in-house) is the right direction and keeps interfaces stable

#### 5. Competitive awareness

- Klipper's distributed architecture rapidly displaced Smoothieware's market position in 2018-2020
- **OpenDIADS insight**: continuously watch competitors' architectural evolution, especially in the distributed real-time control direction

---