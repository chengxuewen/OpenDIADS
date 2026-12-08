# grblHAL

## 1. Product Portrait

### 1.1 Product Full Name and Developer

- **Product full name**: grblHAL (grbl Hardware Abstraction Layer)
- **Developer/Organization**: an open source project created and continuously maintained by **Terje Io** (io-engineering) since 2018
- **First release year**: 2018 (entered active development phase in 2018-2019)
- **Current version**: the core code iterates continuously; the Driver version is marked in `YYMMDD` format, e.g. `driver_version = "250419"` (April 19, 2025)
- **Repository addresses**:
  - Core code (Core): https://github.com/grblHAL/core
  - Hardware driver repository (Drivers): https://github.com/grblHAL/drivers
  - Plugin repository (Plugins): https://github.com/grblHAL/plugins
  - ESP32 driver: https://github.com/grblHAL/ESP32
  - Project official website: https://www.grbl.org
  - Web Builder online build tool: http://svn.io-engineering.com:8080

### 1.2 Product Positioning and Core Value Proposition

grblHAL is positioned as a **no-compromise, high-performance, low-cost CNC motion controller firmware**, and is a modernized port and greatly enhanced version of the classic [grbl](https://github.com/gnea/grbl) (Arduino version). Its core value proposition is:

1. **Hardware Abstraction Layer (HAL) driver architecture** — the core firmware code is completely decoupled from the hardware drivers; the same core code can run on 15+ different processor platforms, and new hardware support can be extended by implementing the HAL interface
2. **Extremely high motion control performance** — achieves up to 300 kHz stable, jitter-free step pulse output on 32-bit processors such as the ARM Cortex-M series, far exceeding grbl (Arduino version ~30 kHz)
3. **Zero-intrusion plugin extension** — user-written plugins can add new functions without modifying the core source code, including new M codes, additional outputs, ATC systems, Web UI, etc.
4. **Complete G-Code compatibility** — supports all G-Code of the grbl 1.1f specification, while extending macro functions, variables, automatic tool change (ATC) and other functions

### 1.3 Target User Groups

| User type | Typical scenario | Requirement characteristics |
|---------|---------|---------|
| CNC makers/hobbyists | Controller firmware for DIY CNC milling machines, engravers, laser cutters | Low-cost hardware (ESP32, STM32, RP2040), easy deployment, rich features |
| 3D printing developers | CoreXY printer, Delta robot control | High-performance multi-axis control, motion planning |
| Small manufacturers | Replacement controller for production-grade CNC milling machines | Reliable multi-axis control, automatic tool change, G-Code compatibility |
| Robot developers | Wall drawing robots, polar coordinate robots | Multi-kinematics model support (CoreXY, Polar, Wall Plotter) |
| Educators | CNC teaching, motion control research | Open source, customizable, multi-platform support |
| Industrial equipment integrators | Customized CNC controller development | Hardware abstraction, plugin mechanism, multi-platform deployment |

### 1.4 License Model

- **License**: GNU General Public License v3.0 (GPL-3.0)
- **Commercial model**: fully open source, no commercial restrictions
- **Closed components**: none — the core firmware, all drivers, and all plugins are open source
- **OEM consideration**: GPL-3.0 requires derivative works to also be open source; commercial embedded scenarios need to pay attention to license compliance

---

## 2. Technical Characteristics

### 2.1 Core Architecture

grblHAL adopts a **Core-Driver Separation** architecture, achieving complete decoupling between the core firmware and hardware platforms through the Hardware Abstraction Layer (HAL).

```
+------------------------------------------------------------------+
|                      grblHAL Core                                 |
|                                                                  |
|  +-------------------+  +------------------+  +---------------+  |
|  |   G-Code Parser   |  |  Motion Planner  |  | Tool Change   |  |
|  |   (gcode.c)       |  |  (planner.c)     |  | (tool_change.c)|  |
|  +-------------------+  +------------------+  +---------------+  |
|  +-------------------+  +------------------+  +---------------+  |
|  |  Protocol Handler |  |  Task Manager    |  | Kinematics    |  |
|  |  (protocol.c)     |  |  (task.c)        |  | (kinematics.c)|  |
|  +-------------------+  +------------------+  +---------------+  |
|                                                                  |
|  +-------------------+  +------------------+  +---------------+  |
|  |  Plugin Framework |  |  System Settings |  | Spindle Control|  |
|  |  (plugin API)     |  |  (settings.c)    |  | (spindle.c)   |  |
|  +-------------------+  +------------------+  +---------------+  |
|                                                                  |
|                          HAL Interface (hal_t)                   |
|  +--------------------------------------------------------------+  |
|  | stepper | limits | control | coolant | spindle | probe | port |  |
|  | stream  | timer  | nvs     | tool    | rgb     | periph | ... |  |
|  +--------------------------------------------------------------+  |
+------------------------------------------------------------------+
|                     Hardware Driver (Platform-Specific)          |
|  ESP32 / STM32F7xx / STM32H7xx / RP2040 / iMXRT1062 / ...        |
+------------------------------------------------------------------+
```

**Core components**:

- **grbl_t (grbl)** — core event processing structure, containing a large number of function pointers (callbacks), used for event dispatch
- **system_t (sys)** — system state structure, containing position, status flags, runtime flags
- **hal_t (hal)** — hardware abstraction layer structure, containing all hardware-related function pointers

### 2.2 Hardware Abstraction Layer (HAL) Design

The HAL is the most central architectural innovation of grblHAL. It defines a complete `hal_t` structure (located in `hal.h`), containing function pointers for all the functions that the core firmware needs to access the hardware. Driver developers only need to implement these function pointers to deploy grblHAL to a new hardware platform.

**Core structure definition (`hal.h`)**:

```c
typedef struct {
    uint32_t version;              // HAL version
    char *info;                    // driver/platform info string
    char *driver_version;          // driver version date string (YYMMDD format)
    char *board;                   // optional board name
    uint32_t f_step_timer;         // main step timer frequency (Hz)
    uint32_t f_mcu;                // MCU main frequency (MHz)
    uint32_t rx_buffer_size;       // input stream buffer size (bytes)

    // Driver initialization
    driver_setup_ptr driver_setup; // driver setup function

    // Core subsystem handling functions
    limits_ptrs_t limits;          // limit switch handling function
    homing_ptrs_t homing;          // homing handling function
    control_signals_ptrs_t control;// control signal handling function
    coolant_ptrs_t coolant;        // coolant control function
    spindle_data_ptrs_t spindle_data;// spindle data handling function
    stepper_ptrs_t stepper;        // stepper motor control function
    io_stream_t stream;            // stream I/O handling function
    io_port_t port;                // I/O port handling function

    // Utility functions
    void (*delay_ms)(uint32_t ms, delay_callback_ptr callback);
    void (*set_bits_atomic)(volatile uint_fast16_t *value, uint_fast16_t bits);
    uint_fast16_t (*clear_bits_atomic)(volatile uint_fast16_t *value, uint_fast16_t v);

    // Optional components
    probe_ptrs_t probe;            // probe input handling (optional)
    tool_ptrs_t tool;              // tool change handling (optional)
    timer_ptrs_t timer;            // timer handling (optional)
    nvs_io_t nvs;                  // non-volatile storage (optional)
    // ... more optional function pointers
} hal_t;
```

**Stepper motor subsystem interface (`stepper_ptrs_t`)**:

```c
typedef struct {
    stepper_wake_up_ptr wake_up;                    // enable motor and step interrupt
    stepper_go_idle_ptr go_idle;                    // disable step interrupt
    stepper_enable_ptr enable;                      // enable/disable stepper motor
    stepper_cycles_per_tick_ptr cycles_per_tick;    // set step pulse timing
    stepper_pulse_start_ptr pulse_start;            // output step pulse
    stepper_interrupt_callback_ptr interrupt_callback; // next step callback
    stepper_get_ganged_ptr get_ganged;              // get ganged axis
    stepper_claim_motor_ptr claim_motor;            // claim motor
    stepper_output_step_ptr output_step;            // output single step
    stepper_status_ptr status;                      // get/reset step status
} stepper_ptrs_t;
```

**Driver capability declaration (`driver_cap_t`)**:

```c
typedef union {
    uint32_t value;
    struct {
        uint32_t software_debounce         :1,  // supports software debounce
                 step_pulse_delay          :1,  // supports step pulse delay
                 limits_pull_up            :1,  // limit input supports pull-up resistor
                 control_pull_up           :1,  // control input supports pull-up resistor
                 probe_pull_up             :1,  // probe input supports pull-up resistor
                 spindle_encoder           :1,  // supports spindle encoder
                 spindle_sync              :1,  // supports spindle synchronized motion
                 sd_card                   :1,  // supports SD card
                 bluetooth                 :1,  // supports Bluetooth
                 wifi                      :1,  // supports Wi-Fi
                 spindle_pid               :1,  // supports spindle PID control
                 mpg_mode                  :1,  // supports handwheel mode
                 laser_ppi_mode            :1,  // supports laser PPI mode
                 atc                       :1,  // supports automatic tool change
                 odometers                 :1,  // supports odometers
                 pwm_spindle               :1,  // supports PWM spindle
                 probe_latch               :1,  // supports probe latching
    };
} driver_cap_t;
```

**Driver initialization example (ESP32 driver `driver.c`)**:

```c
bool driver_init(void) {
    serialInit();

    hal.info = "ESP32";
    hal.driver_version = "210423";
    hal.driver_setup = driver_setup;
    hal.f_step_timer = rtc_clk_apb_freq_get() / STEPPER_DRIVER_PRESCALER;
    hal.delay_ms = driver_delay_ms;
    hal.settings_changed = settings_changed;

    hal.stepper.wake_up = stepperWakeUp;
    hal.stepper.go_idle = stepperGoIdle;
    hal.stepper.enable = stepperEnable;
    hal.stepper.cycles_per_tick = stepperCyclesPerTick;
    hal.stepper.pulse_start = stepperPulseStart;

    hal.limits.enable = limitsEnable;
    hal.limits.get_state = limitsGetState;
    hal.coolant.set_state = coolantSetState;
    hal.spindle.set_state = spindleSetState;

    hal.driver_cap.software_debounce = On;
    hal.driver_cap.step_pulse_delay = On;
    hal.driver_cap.spindle_encoder = On;
    hal.driver_cap.wifi = On;

    return true;
}
```

**HAL initialization flow**:

1. `driver_init()` — driver initialization, setting all function pointers of the `hal_t` structure
2. `grbl_enter()` — core entry function, initializing system state
3. The core loads settings from NVS (non-volatile storage)
4. Call `hal.driver_setup(settings)` — driver configures MCU peripherals
5. The core enters the main loop; all hardware access goes through HAL function pointers

### 2.3 System Architecture in Detail

**Key data structures**:

- **`system_t sys`** — system state, containing current position, status flags, runtime flags
- **`grbl_t grbl`** — core event processing, containing a large number of event callback function pointers
- **`hal_t hal`** — hardware abstraction layer, the entry point for all hardware access

**Task management system**:

grblHAL implements a foreground/background task scheduling system:
- **Realtime task** — executed in the highest-priority interrupt, handling step pulses, limit detection, etc.
- **Foreground task** — executed in the protocol handling thread, handling G-Code parsing, status reporting, etc.
- **Delayed tasks** — registered via `task_add_delayed()`, executed at the next tick

**Event-driven architecture**:

grblHAL adopts an event-driven architecture; core components interact through callback functions. The `grbl_t` structure contains a large number of event handler function pointers, with extremely strong extensibility:

```c
typedef struct {
    on_execute_realtime_ptr on_execute_realtime;  // realtime event execution
    on_report_options_ptr on_report_options;       // status report
    on_probe_toolsetter_ptr on_probe_toolsetter;   // tool calibration probe
    on_toolchange_ack_ptr on_toolchange_ack;       // tool change confirmation
    on_homing_completed_ptr on_homing_completed;   // homing completion
} grbl_t;
```

### 2.4 Supported Hardware Platforms

grblHAL currently supports more than 15 different processors/processor families, and all platforms share the same core code:

| Processor | Development board | MCU main frequency | FPU | Axes | Compiler/IDE | Features |
|--------|--------|---------|-----|------|-----------|---------|
| i.MXRT1062 | Teensy 4.x | 600 MHz | yes | up to 5 axes | Arduino IDE | highest performance, NVS flash |
| STM32F7xx | Nucleo-F756ZG | 216 MHz | yes | up to 8 axes | STMCubeIDE | multi-axis, WebUI |
| STM32H7xx | Nucleo-H743ZI | 450 MHz | yes | up to 8 axes | STMCubeIDE | high speed, multi-axis |
| ESP32 | ESP32 dev board | 2×240 MHz | yes | 3 axes | ESP IDF | Wi-Fi, FreeRTOS, I2C |
| RP2040 | Pi Pico | 125 MHz | no | up to 6 axes | VS Code | low cost, multi-axis |
| RP2350 | Pi Pico2 | 150 MHz | yes | up to 6 axes | VS Code | new architecture, multi-axis |
| MSP432E401Y | LaunchPad | 150 MHz | yes | up to 6 axes | CCS | low power |
| TM4C1294 | LaunchPad | 120 MHz | yes | up to 6 axes | CCS | industrial grade |
| STM32F4xx | Blackpill | 84/100/180 MHz | yes | up to 6 axes | STMCubeIDE | mainstream choice |
| STM32F3xx | BlackPill | 72 MHz | no | up to 6 axes | STMCubeIDE | low cost |

**ESP32 driver features**:
- Supports Wi-Fi and Bluetooth (ESP-IDF)
- Can run as a FreeRTOS task
- Supports I2C keyboard and I2C I/O expander
- Supports ESP3D-WEBUI (Web UI)
- Supports RMT (Remote Control Peripheral) step pulse output
- Supports I2S audio output as step signal source

**Build methods**:
- **Local build**: each driver has its own build system (ESP-IDF, STM32CubeIDE, VS Code, etc.)
- **Docker build**: `docker run -it --rm -v $(pwd):/grbl espressif/idf:release-v4.3 idf.py build`
- **Web Builder**: online web build tool (http://svn.io-engineering.com:8080), no toolchain installation required

### 2.5 Motion Control System

**Motion Planner**:
- Supports **Look Ahead** acceleration management; the controller looks ahead at upcoming motion and plans the velocity curve, achieving smooth acceleration and no-shock jitter-free cornering
- Maximum step pulse frequency: 300 kHz (stable, jitter-free)
- Supports linear interpolation (G0/G1), arc interpolation (G2/G3), helical interpolation (G2/G3 with Z-axis motion)
- Supports exact stop mode (G61) and continuous motion mode

**Look-ahead acceleration management**:

The grblHAL motion planner looks ahead and optimizes the velocity curve in the motion queue. When the planner detects a change in motion direction, it automatically decelerates to minimize corner jerk; on straight segments it accelerates to the maximum allowed speed.

**Multi-axis control**:
- Supports up to 8 axes (depending on driver implementation)
- Supports ganged axes (Ganged Axes) — multiple motors drive the same axis
- Supports auto squaring — ganged axes automatically align
- Supports ABC axis mapping (mappable to UVW gantry mode)

### 2.6 Kinematics Subsystem

grblHAL supports multiple kinematics models, suitable for non-Cartesian coordinate machines:

**Supported Kinematics models**:

| Model | Applicable machine | Transformation mechanism |
|------|---------|---------|
| CoreXY | CoreXY structure printer/milling machine | Dual-motor coordinated control of X/Y motion |
| Wall Plotter | Wall drawing robot (V-plotter) | Triangular relationship transformation of two belts/ropes |
| Polar Robot | Polar coordinate robot | Radius and angle coordinates (R, θ) |
| Cartesian | Standard Cartesian coordinate CNC | 1:1 mapping (default) |

**Kinematics API**:

```c
// Core transformation functions
void transform_from_cartesian(float *cartesian, float *motor);  // XYZ -> motor coordinates
void transform_steps_to_cartesian(int32_t *steps, float *xyz);  // motor steps -> XYZ
bool segment_line(float *target, float *position, float *segment); // long line segment segmentation
```

**Line Segmentation**:
For non-linear kinematics models (CoreXY, Wall Plotter, Polar), straight lines in Cartesian space become curves in motor space. grblHAL uses the `segment_line()` function to split long line segments into small segments to ensure accuracy.

### 2.7 G-Code Support

grblHAL supports the complete rs274/ngc (G-Code) standard, and its compatibility has been verified with multiple CAM tools:

**Supported G-Code**:

| Category | Commands |
|------|------|
| Non-modal commands | G4, G10L2, G10L20, G28, G30, G53, G92, G92.1 |
| Motion modes | G0, G1, G2, G3, G5, G5.1, G38.2-G38.5, G80, G33 |
| Fixed cycles | G73, G81, G82, G83, G85, G86, G89, G98, G99 |
| Repeat cycles | G76 |
| Feed modes | G93, G94, G95, G96, G97 |
| Units | G20, G21 |
| Scaling | G50, G51 |
| Gantry mode | G7, G8 |
| Distance mode | G90, G91 |
| Plane selection | G17, G18, G19 |
| Tool length offset | G43, G43.1, G43.2, G49 |
| Coordinate systems | G54-G59, G59.1, G59.2, G59.3 |
| Control mode | G61 |

**Supported M-Code**:

| Category | Commands |
|------|------|
| Program flow | M0, M1, M2, M30, M60 |
| Coolant | M7, M8, M9 |
| Spindle | M3, M4, M5 |
| Tool change | M6, M61 |
| Switches | M48, M49, M50, M51, M53 |
| I/O control | M62, M63, M64, M65, M66, M67, M68 |
| Modal state | M70, M71, M72, M73 |

### 2.8 Tool Change System (Tool Change)

The grblHAL tool change system supports multiple modes, implemented through `tool_change.c`:

**Tool change modes**:

| Mode | Setting value | Description |
|------|-------|------|
| Disabled | 0 | does not perform tool change |
| Manual | 1 | stops at a safe Z position, waits for the user to change the tool manually |
| Manual_G59_3 | 2 | moves to the tool change position in the G59.3 coordinate system |
| SemiAutomatic | 3 | automatic probe calibration after tool change |
| FastSemiAutomatic | 4 | fast semi-automatic tool change |
| ATC (automatic) | 5 | automatic tool change (depends on plugin or driver implementation) |

**Tool change sequence**:
1. Stop the spindle and coolant
2. Retract to a safe position (Z axis)
3. Wait for user confirmation (manual mode) or perform automatic tool change (ATC mode)
4. Restore spindle and coolant state
5. Update tool length offset (TLO)

**Tool length offset (TLO) and probe**:
```
$TLR - set tool length reference
$TPW - probe workpiece (measure tool length)
```

**ATC plugin mechanism**:
Automatic tool change (ATC) is implemented through a plugin; the plugin takes over the core tool change logic by setting `hal.driver_cap.atc = true` and rewriting the `hal.tool.change` and `hal.tool.select` function pointers.

```c
void atc_init(void) {
    hal.tool.select = atc_tool_select;
    hal.tool.change = atc_tool_change;
    hal.driver_cap.atc = On;  // prevent core tool change code from registering
}
```

### 2.9 Stream Communication System (Stream I/O)

The grblHAL stream system supports multiple communication channels, abstracted through the `io_stream_t` structure:

| Stream type | Description | Typical baud rate/rate |
|--------|------|---------------|
| Serial (serial port) | UART serial communication | 115200 bps |
| USB | USB virtual serial port | high speed |
| Bluetooth | Bluetooth SPP | 115200 bps |
| Ethernet | Ethernet (WizNet W5100S/W5500) | 10/100 Mbps |
| WebSocket | WebSocket stream | depends on network |
| SD Card | SD card stream read | SPI speed |

**Realtime command handling**:
The stream system supports immediate handling of realtime commands (Real-time Command), and can respond immediately to commands such as `Feed Hold`, `Cycle Start` even while performing other operations.

### 2.10 Non-Volatile Storage (NVS)

grblHAL supports multiple forms of non-volatile storage, used to save system settings and user data:

| Storage type | Typical capacity | Write cycles | Applicable platform |
|---------|---------|---------|---------|
| Flash emulated EEPROM | 4KB-64KB | 10K-100K | STM32, ESP32, RP2040 |
| Standalone EEPROM | 1KB-32KB | 1M | TM4C1294, TM4C123 |
| FRAM (recommended) | 4KB-32KB | 10^12 | high-frequency write scenarios such as odometers |

**NVS API (`nvs_io_t`)**:
```c
typedef struct {
    bool (*init)(void);           // initialize NVS
    bool (*read)(uint32_t addr, uint8_t *data, uint32_t size);  // read data
    bool (*write)(uint32_t addr, const uint8_t *data, uint32_t size); // write data
    bool (*erase)(void);          // erase the entire NVS
} nvs_io_t;
```

---

## 3. Function Overview

### 3.1 Main Function Modules

**Core functions**:

| Module | File | Responsibility |
|------|------|------|
| G-Code parser | `gcode.c` | parses the rs274/ngc standard G-Code |
| Motion planner | `planner.c` | look-ahead acceleration management, motion queue optimization |
| Stepper motor control | `stepper.c` | precise step pulse generation |
| Protocol handling | `protocol.c` | serial line protocol, realtime command handling |
| Task management | `task.c` | delayed task scheduling |
| System settings | `settings.c` | settings management ($ commands) |
| Limit switches | `limits.c` | limit detection, hard limit triggering |
| Homing | `homing.c` | homing sequence control |
| Spindle control | `spindle.c` | spindle start/stop, speed control |
| Coolant control | `coolant.c` | coolant on/off |
| Tool change | `tool_change.c` | tool management, tool change sequence |
| Probe | `probe.c` | G38.x probing cycle |
| Kinematics | `kinematics.c` | coordinate transformation |
| Plugin framework | `plugin.h` | plugin registration and event system |

### 3.2 Key Workflows

**Workflow: firmware build and flashing (ESP32 example)**:

1. `git clone --recursive https://github.com/grblHAL/ESP32` — clone the ESP32 driver
2. Modify `grbl/config.h` and `CMakeLists.txt` to configure features and pins
3. Configure pin mapping (`*_map.h` files)
4. Add custom plugins (add `my_plugin.c` to CMakeLists.txt)
5. `idf.py build` — compile the firmware
6. `idf.py -p /dev/ttyUSB0 flash` — flash to the device

**Workflow: CNC control operation**:

1. G-Code Sender (such as `ioSender`, `Candle`, `Universal G-Code Sender`) connects to grblHAL via serial port/USB
2. Send G-Code commands (G0/G1 rapid move/linear feed)
3. grblHAL parses the G-Code → motion planner computes the velocity curve → stepper ISR outputs pulses
4. Realtime commands (such as Ctrl+C pause) are handled immediately through a separate byte stream
5. Status reporting is returned periodically through the `?` command

### 3.3 Plugin System

The grblHAL plugin system allows users to extend functionality without modifying the core source code:

**Plugin registration mechanism**:

```c
// Plugins extend by intercepting event callback function pointers
static void my_plugin_init(void) {
    // save the original callback
    on_report_options = grbl.on_report_options;
    // replace with the plugin callback
    grbl.on_report_options = my_report_options;

    // register custom settings
    nvs_alloc(sizeof(my_settings_t));
    settings_register(&my_settings_details);

    // register delayed task
    task_add_delayed(my_poll_function, NULL, 100);
}
```

**Functions implemented by plugins**:

| Plugin type | Example | Implementation method |
|---------|------|---------|
| ATC automatic tool change | `flexihal_atc` | replaces `hal.tool.change` / `hal.tool.select` |
| Spindle driver | Modbus VFD spindle | replaces `hal.spindle.set_state` |
| I/O extension | I2C GPIO expander | registers digital I/O through `io_port_t` |
| User M-Code | custom M codes | registers `user_mcode_ptrs_t` |
| Web UI | ESP3D-WEBUI | provides Web interface through Wi-Fi/Ethernet |
| Odometer | `Plugin_odometer` | records total stepper motor travel distance |
| RGB LED | NeoPixel control | registers `rgb_ptr_t` |
| SD card | SD card stream read | replaces `io_stream_t` |
| Keyboard | I2C keyboard control | registers `periph_port_t` |

### 3.4 Pin Crossbar System (Pin Crossbar)

grblHAL implements a flexible pin mapping system, defining all possible pin functions through the `pin_function_t` enum:

```c
typedef enum {
    Pin_StepX,    // X axis step
    Pin_DirX,     // X axis direction
    Pin_StepY,    // Y axis step
    Pin_DirY,     // Y axis direction
    Pin_LimitX,   // X axis limit
    Pin_LimitY,   // Y axis limit
    Pin_Probe,    // probe input
    Pin_SpindlePWM, // spindle PWM
    Pin_CoolantMist, // coolant mist
    Pin_CoolantFlood, // coolant flood
    // ... more pin functions
} pin_function_t;
```

Each pin is associated with a `pin_cap_t` capability declaration, defining the hardware functions available on that pin (PWM, ADC, interrupt, etc.).

### 3.5 Spindle Control

grblHAL supports multiple spindle control methods:

| Spindle type | Control method | Supported drivers |
|---------|---------|-----------|
| PWM spindle | controls speed through PWM signal | most drivers |
| Variable frequency spindle | 0-10V analog signal | through DAC or PWM+DAC conversion |
| Modbus VFD | Modbus RTU protocol | supports multiple VFD brands |
| RC Servo/ESC | standard PWM signal (20ms period, 1-2ms pulse) | all drivers |
| Encoder closed loop | spindle encoder feedback | iMXRT1062, STM32F7xx, etc. |

**Constant Surface Speed (CSS)**:
grblHAL supports G96/G97 constant surface speed mode, automatically adjusting the spindle speed according to the tool position.

---

## 4. Current Status and Ecosystem

### 4.1 Current Version and Activity

| Metric | Data |
|------|------|
| GitHub repositories | three main repositories: core, drivers, plugins |
| First commit of core code | 2018 |
| Supported processor families | 15+ |
| Core code language | C (optimized C) |
| License | GPL-3.0 |
| Main maintainer | Terje Io (core + multiple drivers) |
| Community contributors | multiple driver and plugin contributors |

### 4.2 Community Scale/User Base

- **GitHub ecosystem**: the grblHAL organization contains multiple repositories (core, drivers, plugins, ESP32, PLC, etc.)
- **Web Builder usage**: the online build tool provides firmware builds without installing a toolchain
- **User forum**: https://www.grbl.org community forum
- **CNC community**: widely used in DIY CNC, laser cutting, engraving and other communities
- **Academic citation**: cited by embedded systems courses for its HAL design pattern

### 4.3 Ecosystem

| Ecosystem component | Description |
|---------|------|
| **grblHAL Core** | core firmware, containing G-Code parsing, motion planning, protocol handling |
| **Hardware drivers** | 15+ processor platform driver implementations |
| **Plugin system** | extends ATC, Web UI, custom I/O, etc. |
| **Web Builder** | online firmware build tool |
| **ioSender** | compatible G-Code Sender (supports protocol extensions) |
| **ESP3D-WEBUI** | ESP32 platform Web interface |
| **CNC BoosterPack** | TI LaunchPad expansion board |
| **Trinamic driver** | TMC2130 stepper driver support |

### 4.4 Latest Development Trends

1. **Multi-platform expansion** — continuously adding new processor support (RP2350, iMXRT, etc.)
2. **ATC plugin ecosystem growth** — community-developed ATC plugins are increasing (flexihal_atc, etc.)
3. **Web UI integration** — bidirectional communication of ESP3D-WEBUI
4. **Ethernet connectivity** — WizNet W5500/W5100S SPI Ethernet support
5. **I2C peripheral expansion** — I2C GPIO expander, I2C keyboard, etc.
6. **PLC function extension** — evolving from a pure CNC controller toward a more general industrial controller

### 4.5 Security Assessment

| Dimension | Assessment |
|------|------|
| Physical safety | limit switches, emergency stop, soft limits |
| Communication safety | serial/USB protocol does not support encryption (local control scenario) |
| Firmware safety | no secure boot mechanism |
| Authentication | no authentication mechanism (local control scenario) |
| Input validation | the G-Code parser has input validation to prevent format errors |

---

## 5. Market Positioning

### 5.1 Main Application Industries and Scenarios

| Industry | Typical application | Hardware platform |
|------|---------|---------|
| DIY CNC making | milling machines, engravers, laser cutters | ESP32, STM32, RP2040 |
| 3D printing | CoreXY printers, Delta robots | iMXRT1062, STM32 |
| Small manufacturing | small production CNC milling machines | STM32H7xx, iMXRT1062 |
| Education | CNC teaching, motion control courses | RP2040, STM32F3xx |
| Robotics | wall drawing robots, polar coordinate robots | ESP32, STM32 |
| Laser processing | laser cutting, laser engraving | ESP32 (supports PPI mode) |

### 5.2 Competitor Comparison

| Dimension | grblHAL | original grbl (Arduino) | Marlin | Smoothieware | LinuxCNC |
|------|---------|-------------------|--------|-------------|---------|
| Open source | fully open source (GPL-3.0) | open source (GPL-3.0) | open source (GPL-3.0) | open source (GPL-3.0) | open source (GPL-2.0) |
| Hardware platform | 15+ kinds of 32-bit MCU | AVR (8-bit) | 32-bit MCU | LPC series | x86 PC |
| Performance | 300 kHz step pulse | ~30 kHz | ~100 kHz | ~200 kHz | extremely high |
| HAL architecture | complete HAL, function pointers | none | limited | none | yes (RT component) |
| Plugin system | event-driven plugins | none | limited | none | yes |
| Kinematics | CoreXY/Polar/Wall Plotter | Cartesian only | multiple | limited | complete |
| Automatic tool change | supported (plugin method) | not supported | limited | limited | complete |
| Main use | CNC controller | CNC controller | 3D printing | CNC controller | industrial CNC |

### 5.3 Industry Citation Cases

- **DIY CNC community**: widely used CNC controller firmware, especially on the ESP32 and STM32 platforms
- **Laser cutting**: supports pulsed laser control through PPI mode
- **3D printing**: printer control supported by CoreXY kinematics
- **Education**: used as a teaching case of the HAL design pattern in embedded systems courses

---

## 6. Product Characteristics

### 6.1 Unique Advantages Compared with Similar Products

1. **Extreme application of the HAL driver architecture**:
   - all hardware access is indirectly invoked through function pointers, with no direct hardware dependency
   - the core code can support new hardware with zero modification
   - the `driver_cap_t` bitmask declaration precisely describes driver capabilities, and the core can optimize behavior accordingly

2. **Zero-intrusion plugin extension**:
   - functions can be added without modifying the core source code
   - plugin extension is achieved through the event callback interception mechanism
   - plugins can register custom settings (saved to NVS)
   - plugins already implemented: ATC, Web UI, I2C keyboard, odometer, Modbus VFD spindle

3. **Extremely high performance density**:
   - achieves 300 kHz stable step pulses on 600 MHz iMXRT1062
   - achieves up to 6-axis control on 125 MHz RP2040
   - optimized C code + precise ISR timing

4. **Multi-kinematics model support**:
   - standard Cartesian, CoreXY, Wall Plotter, Polar Robot
   - a unified kinematics API makes custom kinematics models easy to implement
   - Line Segmentation ensures the accuracy of non-linear kinematics

5. **Flexible build methods**:
   - local build: native IDE support
   - Docker build: cross-platform CI/CD friendly
   - Web Builder: no toolchain installation required, build in the browser

### 6.2 Signature Functions or Design Philosophy

- **"function pointer decoupling"** — achieves complete decoupling between the core and drivers through function pointers in the `hal_t`, `grbl_t` structures, which is the best practice for embedded system HAL design
- **"event-driven plugins"** — the core code exposes hooks through event callbacks (`on_*` function pointers), and plugins extend functions by replacing these hooks
- **"driver capability self-description"** — the `driver_cap_t` bitmask enables a driver to precisely declare its capabilities, and the core adapts and optimizes accordingly
- **"300 kHz jitter-free"** — the precise timing of step pulses is a key metric of CNC control

### 6.3 Innovative Design Philosophy

**The evolution path "from Arduino to industrial grade"**:
grblHAL started from the original grbl (Arduino 8-bit AVR version) and elevated it to a 32-bit industrial-grade level through the HAL architecture. This evolution path proves that, through good architectural abstraction, embedded firmware can be extended from a simple prototype to industrial-grade applications.

**The "core code unchanged" principle**:
The core code of grblHAL contains no hardware-specific code. All hardware access is performed indirectly through HAL function pointers. This means the core code can be ported between different hardware platforms with zero modification.

---

## 7. Reference Value for OpenDIADS

### 7.1 Architectural Designs/Philosophies Worth Borrowing

#### 1. HAL function pointer architecture

The grblHAL HAL design is the best practice for embedded system hardware abstraction. OpenDIADS HAL can borrow the following design points:

- **function pointer driven HAL interface**: use a structure to encapsulate all function pointers; the driver fills in these pointers during initialization, and the core code invokes them indirectly through pointers
- **capability declaration mechanism**: the driver declares its capabilities through a bitmask, and the core code can enable or disable functions according to capabilities
- **optional component design**: the HAL interface is divided into required components (stepper, stream) and optional components (probe, tool, encoder), balancing flexibility and minimal implementation

**OpenDIADS reference**: OpenDIADS HAL's `HalTransport` trait can borrow the function pointer pattern of grblHAL, expressed in Rust as trait objects and dynamic dispatch.

#### 2. Event callback mechanism of the plugin system

The grblHAL plugin system implements zero-intrusion extension through event callbacks (`on_*` function pointers). OpenDIADS's modular architecture can borrow:

- **save/replace callback pattern**: the plugin saves the original callback, replaces it with a custom implementation, and in the custom implementation calls the original callback to form chained handling
- **custom settings registration**: plugins can dynamically register their own configuration items without modifying the core configuration system
- **delayed task registration**: plugins can register periodically executed tasks without additional threads

#### 3. Multi-platform HAL driver implementation

The 15+ driver implementations of grblHAL show how to implement the same HAL interface on different MCU platforms. This has direct reference value for OpenDIADS's HAL multi-platform strategy.

### 7.2 Portables/Adaptable Technical Modules

| Technical module | Description | Porting value |
|---------|------|---------|
| **HAL function pointer interface design** | `hal_t` structure design | high, directly references OpenDIADS HAL's trait design |
| **Plugin event callback mechanism** | `grbl_t` event callback system | high, OpenDIADS modular extension can borrow |
| **Motion planner** | look-ahead acceleration management | medium, if OpenDIADS needs CNC motion control |
| **Kinematics transformation** | CoreXY/Polar transformation | medium, if OpenDIADS needs multiple kinematics models |
| **Stepper motor control** | precise pulse timing | medium, if OpenDIADS needs direct stepper motor control |
| **Stream communication abstraction** | serial/USB/Bluetooth/Ethernet unified interface | low, OpenDIADS uses a higher-level communication abstraction |

### 7.3 Differences and Complementarity with OpenDIADS

| Dimension | grblHAL | OpenDIADS |
|------|---------|---------|
| Core positioning | CNC motion controller firmware | industrial control system simulation platform |
| Target hardware | embedded MCU (STM32, ESP32, RP2040) | general computing platform + simulation |
| Control type | realtime stepper motor control | diversified industrial control simulation |
| Programming style | G-Code input | multiple languages + visualization (planned) |
| HAL design | function pointer driven hardware abstraction | complete communication protocol (Signal/StreamChannel/RPC) |
| Plugin system | event callback interception | modular extension (planned) |
| Abstraction level | hardware access layer (GPIO, timer, PWM) | communication middleware layer (data exchange between nodes) |

**Complementary relationship**:
- grblHAL's HAL design is **low-level hardware abstraction** (how to access MCU peripherals), while OpenDIADS's HAL design is **high-level communication abstraction** (how to exchange data between distributed nodes); the two are complementary in abstraction level
- grblHAL's plugin event callback mechanism provides a reference pattern for OpenDIADS's modular extension
- grblHAL's 15+ platform drivers prove the multi-platform value of a good HAL design

### 7.4 Detailed Comparative Analysis: OpenDIADS HAL and grblHAL HAL

| Dimension | grblHAL HAL | OpenDIADS HAL (design) |
|------|------------|-------------------|
| Design goal | unified MCU peripheral access interface | complete realtime communication middleware |
| Primitive | function pointers: stepper, limits, spindle, etc. | Signal + StreamChannel + RPC |
| Implementation method | C structures + function pointers | Rust trait + dynamic dispatch |
| Type system | basic C types (int, float, bitmask) | 14 kinds (11 scalars + String + Blob + Array) |
| Discovery mechanism | static compile-time binding | HalDiscovery (anycast/group/unicast) |
| QoS | none (realtime depends on ISR priority) | HalQoS (deadline/liveliness/security_domain) |
| Serialization | direct memory access | FlatBuffers (multi-language interoperation) |
| Multi-language | pure C implementation | Rust + C++ + 15 languages (layered) |
| Extension mechanism | event callbacks + plugin framework | modular design (planned) |
| Configuration management | compile-time configuration + NVS settings | Config Barrier + LockLevel |

grblHAL's HAL is a typical **MCU peripheral abstraction layer** (solving "how to access GPIO, timers, PWM on different MCUs"), while OpenDIADS's HAL is **communication middleware** (solving "how to exchange data between distributed nodes"). The two are fundamentally different in abstraction level, but grblHAL's function pointer driven architecture has direct reference value for OpenDIADS's trait design.

### 7.5 Open Source Ecosystem Comparison

| Dimension | grblHAL ecosystem | OpenDIADS (current/planned) |
|------|-------------|-------------------|
| Code repositories | three repositories: core + drivers + plugins | single repository (early project) |
| Contributors | multiple driver and plugin contributors | 0 |
| Hardware support | 15+ processor platforms | simulation-oriented |
| Plugin system | dozens of community plugins | none |
| Commercial support | community self-maintained | none |
| Industrial deployment | extensive (DIY CNC community) | 0 |
| Web Builder | online build tool | none |

grblHAL proves the effectiveness of achieving multi-platform support through the HAL architecture; the development pattern of its plugin ecosystem has reference value for OpenDIADS's modular extension.

---

> **This document was written based on public information as of July 2026. Some data may change with grblHAL version iterations. Information marked "to be confirmed" means that current public material is insufficient to determine it, and verification directly from the official repository is recommended.

### 7.6 Reference for Open Source Governance Model

grblHAL adopts a loose organizational governance model: the core code is maintained by Terje Io, each driver has its own repository and maintainer, and plugins are developed entirely independently by the community. The benefits of this model are:

- **lower contribution threshold** — driver developers can contribute without understanding the entire core code
- **distributed maintenance burden** — each driver has an independent maintainer, not dependent on a single core team
- **spontaneous community growth** — plugins can be released independently of the core version

When organizing its open source community, OpenDIADS can refer to this core+driver separated repository structure to lower the threshold for external contributions.

### 7.7 Thoughts on the Migration Path from grblHAL to OpenDIADS

Although grblHAL is low-level MCU firmware and OpenDIADS is a high-level simulation platform, the two can interoperate through the following bridging methods:

1. **HAL adapter** — implement a grblHAL adapter in OpenDIADS's HAL layer, mapping grblHAL's motion control commands to OpenDIADS Signal/StreamChannel
2. **Simulation mode** — OpenDIADS Simulator can simulate the behavior of grblHAL for testing G-Code programs
3. **Plugin Bridge** — integrate grblHAL into OpenDIADS's modular architecture through a plugin

This bridging idea is applicable to integration scenarios between OpenDIADS and low-level control firmware.

---

> **This document was written based on public information as of July 2026. Some data may change with grblHAL version iterations. It is recommended to verify the latest information directly from the official repository.**
> **Note**: grblHAL's HAL design is a model for low-level MCU peripheral abstraction, and is complementary in abstraction level to OpenDIADS's communication middleware HAL; combining the two can realize a complete control stack from firmware to platform.

---

> **grblHAL reference document ends**