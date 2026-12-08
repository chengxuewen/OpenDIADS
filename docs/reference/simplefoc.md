# SimpleFOC — An Open-Source FOC Motor Control Library

> **Generated**: 2026-07-14
> **References**: GitHub (simplefoc/Arduino-FOC, MIT), docs.simplefoc.com, SimpleFOCStudio
> **Current version**: v2.4.0 (as of the research date)

## 1. Product Profile

SimpleFOC (Simple Field Oriented Control) is an open-source FOC (Field Oriented Control) motor control library, initially launched on GitHub by Saša Šilović in 2017 and now maintained and operated by SimpleFOC d.o.o. (based in Slovenia). The core code repository is `simplefoc/Arduino-FOC` (MIT license), and the companion graphical debugging tool is `simplefoc/SimpleFOCStudio` (PyQt5).

SimpleFOC's positioning is very clear: to "demystify" the complex FOC algorithm and encapsulate it as a C++ class library that is plug-and-play within the Arduino/PlatformIO ecosystem, while also providing open-source hardware (BLDC driver boards) and a desktop debugging GUI, forming a complete closed loop from algorithm to firmware to hardware to debugging. Its slogan is "Demystify FOC algorithm and make a robust but simple Arduino library".

The target user groups span three levels: (1) education and hobbyists — university robotics competitions (such as FRC, RoboCup) and open-source drone/robot projects; (2) product development engineers — who need to quickly implement high-precision FOC closed-loop control on an embedded MCU but do not want to implement the FOC mathematics from scratch; (3) industrial OEM vendors — SimpleFOC's parent company SimpleFOC d.o.o. also provides commercial hardware (BG431B-EVAL, BG341B-EVAL, etc.) aimed at consumer-grade and light industrial applications.

SimpleFOC is not a complete industrial motion controller but a software library aimed at MCU-level FOC implementation; its value lies in exposing advanced control strategies for BLDC/stepper motors to developers through a minimalist API. Compared with industrial-grade motion controllers (such as Beckhoff TwinCAT, Bosch Rexroth IndraDrive), SimpleFOC sacrifices real-time performance, safety certification, and communication protocol completeness in exchange for an extremely low entry barrier and complete hardware freedom.

## 2. Technical Characteristics

### 2.1 Core FOC Algorithm Implementation

SimpleFOC's FOC implementation is organized around three core functions: `initFOC()` (sensor-motor alignment calibration), `loopFOC()` (the real-time FOC control loop), and `setPhaseVoltage()` (PWM modulation output). This is consistent with the standard architecture of industrial-grade FOC drives, but encapsulated in an object-oriented C++ manner, where each component (motor, driver, sensor, current sensing, controller) is an independent class object.

**Real-time control loop loopFOC()** is the core of the entire library; its running frequency depends on MCU performance: about 1 ms on Arduino UNO, about 100 μs on Bluepill (STM32F103), about 50 μs on ESP32. On each call the function performs: read sensor position -> compute electrical angle -> compute voltage according to the torque control mode -> output PWM. All control modes (voltage / estimated_current / dc_current / foc_current) can be switched dynamically at runtime and apply to all motor types (BLDC, Stepper, HybridStepper).

The implementation logic of `loopFOC()` is as follows (pseudocode):

```c
void loopFOC() {
  // 1. Measure the loop time
  updateLoopFOCTime();
  // 2. Update the sensor (keep tracking even in open loop)
  if (sensor) sensor->update();
  // 3. Check the enable state
  if (!enabled || status != motor_ready) return;
  // 4. Compute the electrical angle (open-loop/closed-loop branch)
  electrical_angle = (open_loop ? from_shaft_angle : from_sensor);
  // 5. Compute the voltage according to the torque control mode
  switch (torque_controller) {
    case voltage:          // direct voltage control (no current sensing)
    case estimated_current: // model-estimated current
    case dc_current:       // total current PID feedback
    case foc_current:      // full d/q axis current FOC
  }
  // 6. Set the phase voltage (FOC core modulation)
  setPhaseVoltage(voltage.q, voltage.d, electrical_angle);
}
```

**Multiple torque control modes**:

- **Voltage Control**: set the torque directly from a voltage target, no current sensor needed, the simplest configuration. Formula: `voltage.q = constrain(current_sp, -limit, limit) + feed_forward_voltage.q`. Suitable for applications with low torque accuracy requirements.

- **Estimated Current Control**: estimate the current through a model based on motor parameters (phase_resistance, KV_rating), no current sensor needed. Formula: `V = I * R + V_bemf`, where `V_bemf = vel * (1/KV)`. Suitable for scenarios where motor parameters are available but no current sensor exists. From v2.4.0, switching between voltage and estimated_current at runtime is supported.

- **DC Current Control**: overall current feedback from a current sensor, closed-loop PID control. The total current magnitude is obtained through `getDCCurrent(electrical_angle)`, and the PID regulates the phase voltage. Suitable for applications with low d/q decoupling accuracy requirements.

- **FOC Current Control**: complete d/q axis current feedback FOC; it requires a current sensor providing the quadrature-axis current values (`getFOCCurrents(electrical_angle)`). The d-axis PID is usually set to 0 (to maximize torque), and the q-axis PID controls the torque output. Supports inductance lag compensation and cross-coupling compensation; it is the core mode of high-precision FOC.

**Multiple PWM modulation schemes**:

- Sine wave PWM (SinePWM) — the default, suitable for BLDC and stepper motors, outputs a smooth sine wave voltage
- Space vector PWM (SpaceVectorPWM) — higher voltage utilization (about 15% higher than the sine wave), suitable for BLDC and hybrid stepper motors, improved from v2.3.2
- Trapezoid 120° (Trapezoid_120) and trapezoid 150° (Trapezoid_150) — suitable for BLDC square-wave drive, simple and blunt but efficient

**Motion control types**:

- Angle Closed Loop — PID position loop, outputs a velocity target
- Velocity Closed Loop — PID velocity loop, outputs a torque target
- Torque — direct torque/voltage control, the highest response, no outer loop
- Angle/Velocity Open Loop — no sensor needed, based on time integration
- Blending — automatically switches smoothly between angle and velocity closed loop

### 2.2 Motor Models and Parameter Characterization

SimpleFOC supports three motor models:

- **BLDCMotor** (brushless DC motor): three-phase, driven by BLDCDriver, supports all PWM modulation and torque control modes
- **StepperMotor** (stepper motor): two-phase, driven by StepperDriver, supports sine wave PWM only
- **HybridStepperMotor** (hybrid stepper motor): uses a three-phase BLDC drive, with phase C as the midpoint reference, supports sine wave PWM and space vector PWM. Added to the main library from v2.3.5

Since v2.3.5, the library has added a motor characterization function (`characteriseMotor()`), which can automatically measure the phase resistance (phase_resistance) and phase inductance (phase_inductance) for lag compensation and more precise torque control. The test voltage can be specified (such as a 3.5 V test voltage), and the measurement results can be used directly as control parameters. Since v2.3.0, inductance parameters can be passed into the constructor, enabling inductance-based lag compensation to improve FOC accuracy at high speeds.

The inductance lag compensation formula: `voltage.d = -current_sp * shaft_velocity * pole_pairs * axis_inductance.q`. This is the key technique in FOC for eliminating the d-axis voltage lag error; conventional implementations require manual calculation, and SimpleFOC automates it. The cross-coupling compensation formula: `voltage.q += current.d * shaft_velocity * pole_pairs * axis_inductance.d`, used to compensate the d-axis coupling component in the q-axis voltage.

### 2.3 Multi-MCU Architecture Support

One of SimpleFOC's most central technical features is its cross-platform capability. Through an abstraction layer design, the same API can run on the following MCU architectures:

| Architecture | Supported platforms | Key capabilities |
|------|----------|----------|
| ESP32 | ESP32/ESP32-S2/S3/C3/C6 | MCPWM/LEDC driver, v3.x arduino-esp32 (ESP-IDF v5.x), ADC-Timer alignment |
| STM32 | Nucleo, Bluepill, B-G431B-ESC1, F1/F4/F7/G4/H7 | DMA low-side current sensing, center-aligned PWM, ADC calibration |
| Arduino | UNO R4/MEGA/DUE/Leonardo/Nano33/MKR | Full Arduino hardware matrix |
| RP2040/RP2350 | Raspberry Pi Pico/Pico 2 | Dual-core PWM, hardware SPI/I2C |
| Teensy | 3.x/4.x | High-frequency PWM |
| SAMD | Arduino Zero/MKR | — |
| MBED | Portenta/Nano 33 BLE | — |
| Silabs | EFR32 etc. | — |

Since v2.3.4, ESP32 transitioned to arduino-esp32 v3.x (ESP-IDF v5.x), adding MCPWM driver support and an LEDC driver with center-aligned PWM, and rewriting the ADC driver code to eliminate magic numbers, making the ADC read logic clearer. ESP32's ADC-Timer alignment feature (v2.4.0) significantly improves the stability of current sensing.

STM32's development path: G4 series support from v2.2.2, F7 architecture support from v2.3.0, ADC calibration from v2.3.1, DMA low-side current sensing and multi-timer center-aligned PWM from v2.3.3, multi-motor low-side CS (one ADC per motor) from v2.3.5, and fixing the BG341 low-side CS synchronization issue plus supporting ADC reads in parallel with low-side CS from v2.4.0.

RP2040 (Raspberry Pi Pico) support exploits the dual-core architecture, with one core running the FOC loop (loopFOC frequency up to the microsecond level) and the other core handling communication/other tasks, naturally suited to separating real-time control from communication.

### 2.4 Communication and Debugging

SimpleFOC provides a complete communication stack:

**Commander Interface**: a G-code style communication protocol based on ASCII character command IDs, implementing bidirectional communication over the serial port (Serial). Each command ID (such as M) maps to a callback function, supporting configuration of PID controllers, low-pass filters, scalar variables, motion control parameters, target value setting, motion/torque mode switching, motor enable/disable, etc. The Commander class provides built-in standardized callbacks (motor/PID/lpf/scalar/target/motion) and also supports custom callbacks.

The communication protocol is based on a simple ASCII command format, for example:

- `MV 100` — set the velocity target to 100 rad/s (set Velocity target)
- `MID` — get the current velocity (In-phase current / velocity readout)
- `MA 3.14` — set the angle target to 3.14 rad (set Angle target)
- `MR` — re-run initFOC (Reset alignment)
- `MFP 3.5` — run motor characterization with a 3.5 V test voltage (Functiom charPacterise)
- `MFC 100.0` — tune the current controller with a 100 Hz bandwidth (Functiom tuneCurrentControllers)

Commander supports two modes: VerboseMode::full (verbose text output, suited to human reading) and VerboseMode::nothing (minimal output, suited to real-time monitoring). The `@0` command switches to nothing mode and `@1` restores full mode.

**Monitoring**: real-time telemetry output, emitting motor variables over the Serial port (target/voltage/velocity/angle/current, etc.), tab-separated, with configurable output variables (bitmap control), downsampling rate, decimal places, start/end characters, and separator. It can be visualized directly in the Arduino IDE Serial Plotter or in SimpleFOCStudio.

The monitored variables are controlled through a bitmap; the predefined constants include: `_MON_TARGET`, `_MON_VEL`, `_MON_ANGLE`, `_MON_VOLT_Q`, `_MON_VOLT_D`, `_MON_CURRENT_Q`, `_MON_CURRENT_D`. `motor.monitor_downsample` controls the output frequency; for example, a downsample of 100 means outputting once every 100 loop calls, with a negligible impact on real-time performance.

**SimpleFOCStudio**: a desktop GUI application based on PyQt5 and PyQtGraph, communicating with the device over the serial port + Commander interface. Features include: real-time parameter tuning (PID/LPF parameter slider adjustment), real-time variable plotting (high-speed PyQtGraph refresh), code generation (exporting the tuned parameters as Arduino code snippets), and a built-in serial terminal. It supports two view modes: TreeView (in-depth tuning, showing all parameter levels) and FormView (quick PID tuning, form-style interface). It has a built-in `SimpleFOCConnector` standard interface that can serve as a gateway between Python and SimpleFOC devices.

### 2.5 Current Sensing Architecture

SimpleFOC supports three current sensing schemes:

- **Inline Current Sense**: series shunt, measuring each phase current directly. Suitable for BLDCDriver, can measure d/q axis quadrature currents. Requires a high-precision differential amplifier; higher cost but the highest accuracy.

- **Low-Side Current Sense**: low-side shunt, with shunts in series in the lower arms of the driver. Suitable for many kinds of hardware (BG431B, BG341B, STM32 DMA), lower cost. STM32 uses DMA for automatic sampling, reducing CPU load. From v2.3.4, low-side and inline current sensing are supported for stepper motors.

- **No current sensor (Estimated Current)**: the current is estimated through a motor model, with the formula `V = I*R + V_bemf` estimating the current from phase resistance and back EMF. No current sensor hardware is required; the simplest configuration.

Since v2.4.0, STM32 supports multi-motor low-side current sensing (one ADC per motor) and the BG341 low-side CS synchronization issue has been fixed. ESP32 gained safety optimizations (@uLipe's contribution), including ADC-Timer alignment to improve current sensing stability.

### 2.6 PID Controller and Low-Pass Filter

SimpleFOC has a built-in complete PID controller (`PIDController` class) and low-pass filter (`LowPassFilter` class); each motor object contains an angle PID and a velocity PID by default. The PID controller supports:

- Independent configuration of the Kp/Ki/Kd parameters
- Output limits (output_limits)
- Integral anti-windup (integral_anti_windup)
- Derivative filter (derivative_filter)
- Runtime parameter adjustment (through the Commander interface)

The low-pass filter (LowPassFilter) is used to filter the current signal and the velocity signal, supporting cutoff frequency configuration and runtime parameter adjustment. The cutoff frequency of the filter directly affects the stability and response speed of the control system.



### 2.7 FOC Modulation Algorithms in Detail

SimpleFOC implements four BLDC FOC modulation algorithms, each implemented in `setPhaseVoltage()`:

**Sine wave PWM (SinePWM)**: the simplest modulation scheme, generating three-phase sine wave voltages through the inverse Park transform and the inverse Clarke transform. The mathematical expressions are:
- Va = Uq * sin(θe) + Ud * cos(θe)
- Vb = Uq * sin(θe - 2π/3) + Ud * cos(θe - 2π/3)
- Vc = Uq * sin(θe + 2π/3) + Ud * cos(θe + 2π/3)

Here Uq and Ud are the d/q axis voltages respectively and θe is the electrical angle. The voltage utilization of sine wave PWM is about 86.6%, suitable for applications sensitive to harmonics.

**Space vector PWM (SpaceVectorPWM)**: by computing the position of the voltage vector in space in real time, it selects the closest combination of switching states. The voltage utilization can reach 100%, about 15% higher than sine wave PWM. The algorithm steps of SVPWM:
1. Determine the voltage vector (Vα, Vβ)
2. Compute the sector number
3. Compute the switching times within each sector
4. Load the PWM compare registers

SVPWM has been improved in SimpleFOC since v2.3.2, improving computational efficiency and stability.

**Trapezoid 120° modulation**: only two phases conduct in each conduction period, and the third phase is floating. Suitable for square-wave brushless motors; simple but with large torque ripple.

**Trapezoid 150° modulation**: an extended version of 120°, increasing the conduction angle to reduce torque ripple, but with slightly higher computational complexity.

### 2.8 Sensor Calibration and Alignment Algorithms

Sensor alignment is the key step determining whether FOC can work properly. SimpleFOC's `initFOC()` performs the following alignment flow:

**Step 1: Sensor direction detection**
- Apply a fixed d-axis voltage to the motor (positive direction)
- Read the sensor position change
- If the position increases, the sensor direction is positive; if it decreases, the direction is negative
- The direction value is stored in `sensor_direction` (1 or -1)

**Step 2: Sensor zero position calibration**
- Apply a d-axis voltage in a fixed direction to rotate the motor to a known electrical position
- Record the sensor reading at this moment and compute the zero offset (zero_electric_angle)
- The offset is subsequently used for all electrical angle computations: `electrical_angle = (sensor_angle - zero_electric_angle) * sensor_direction`

**Step 3: Current sensing phase alignment**
- Apply a current vector in a known direction
- Verify the consistency between the sampled phase currents and the expected values
- If the current sensing phase is out of sync with the PWM output, automatically adjust the sampling timing

**Step 4: Verification**
- The motor rotates at low voltage; check the consistency between the sensor and the current sensing
- If verification fails, set the error state and stop

A failure at any point in the alignment process causes initFOC() to return an error code, and the upper-layer application can perform fault diagnosis based on the error code.

### 2.9 Low-Pass Filters and Signal Processing

SimpleFOC's signal processing chain includes multiple low-pass filters to improve the stability of control signals:

**Current low-pass filter**:
- Used for the d-axis and q-axis current feedback signals
- The default cutoff frequency is configured through the `LPF_current_q` and `LPF_current_d` parameters
- The filter type is a first-order IIR low-pass: `y[n] = α * x[n] + (1-α) * y[n-1]`
- The cutoff frequency can be adjusted at runtime

**Velocity low-pass filter**:
- Used for the velocity feedback signal (obtained by differentiating the position)
- The default cutoff frequency is configured through the `LPF_velocity` parameter
- Velocity differentiation introduces noise at high frequencies, so low-pass filtering is necessary

**Filter tuning**:
- The lower the cutoff frequency, the better the noise suppression, but the larger the phase lag
- The higher the cutoff frequency, the faster the response, but the worse the noise suppression
- Typical tuning ranges: current filter 200-1000 Hz, velocity filter 5-50 Hz
- Through SimpleFOCStudio the filter parameters can be adjusted in real time with the effect observed

### 2.10 Hierarchy of Motion Control Loops

SimpleFOC's motion control loops use the classic hierarchical structure, from inner to outer:

**Level 1: Torque control loop (innermost, highest frequency)**
- Call frequency: on every call of loopFOC()
- Control quantity: d/q axis voltage (or current)
- Sampling frequency: 50-100 μs (ESP32/STM32)
- Includes: FOC modulation, current sampling, PID control

**Level 2: Velocity control loop**
- Call frequency: on every call of move() (usually at the same frequency as loopFOC() or downsampled)
- Control quantity: velocity target
- PID output: current/torque target
- Includes: velocity PID, velocity filtering

**Level 3: Position control loop (outermost, lowest frequency)**
- Call frequency: on every call of move() or downsampled
- Control quantity: angle target
- PID output: velocity target
- Includes: position PID, target planning

**Level 4: Blended control mode**
- Blending mode automatically switches between angle and velocity closed loop
- The switching threshold is configurable
- Suitable for scenarios requiring both position and velocity control (such as position tracking of robot joints)

This hierarchical structure is the standard configuration in industrial servo drives, and SimpleFOC implements it completely and exposes it to user configuration.

### 2.11 Performance Optimization and Benchmarks

SimpleFOC performance benchmarks on multiple MCU platforms:

| MCU platform | Clock frequency | loopFOC() time | Theoretical maximum FOC frequency | Memory usage (typical configuration) |
|---------|---------|---------------|----------------|-------------------|
| Arduino UNO (ATmega328P) | 16MHz | ~1000μs | 1kHz | 2KB RAM |
| STM32F103 (Bluepill) | 72MHz | ~100μs | 10kHz | 20KB RAM |
| STM32G431 (BG431B) | 170MHz | ~50μs | 20kHz | 32KB RAM |
| ESP32 | 240MHz | ~50μs | 20kHz | 320KB RAM |
| RP2040 (Pico) | 133MHz | ~80μs | 12.5kHz | 264KB RAM |
| Teensy 4.0 | 600MHz | ~25μs | 40kHz | 1024KB RAM |

Performance optimization recommendations:
- Using a faster MCU (such as Teensy 4.0) achieves the highest FOC frequency
- Enabling DMA current sensing can reduce the CPU load
- Lowering the monitoring frequency (monitor_downsample) reduces serial interrupt overhead
- Using center-aligned PWM improves the current sampling quality

## 3. Feature Overview

### 3.1 Hardware Configuration and Initialization Flow

SimpleFOC's hardware configuration follows the "object linking" pattern: each hardware component is a C++ object, and connections are established through the `link()` method. The typical initialization flow is:

```
1. Create the motor object (BLDCMotor/StepperMotor), passing parameters such as the pole pairs
2. Create the driver object (BLDCDriver/StepperDriver), configuring GPIO and supply voltage
3. Create the sensor object (Encoder/MagneticSensor/AS5600 etc.), configuring GPIO and interrupts
4. Create the current sensing object (CurrentSense/CurrentSense3Phase), configuring hardware and phases
5. Link: motor.linkDriver(&driver), motor.linkSensor(&sensor), motor.linkCurrentSense(&current_sense)
6. Configure the motion control type (MotionControlType::angle/velocity/torque etc.)
7. Configure PID parameters and limits (velocity_limit, current_limit, voltage_limit etc.)
8. Call motor.init() to initialize the hardware
9. Call motor.initFOC() to perform sensor-motor alignment calibration
10. Call motor.loopFOC() and motor.move() in the main loop
```

This design makes switching between different hardware combinations simple — only the corresponding hardware object instances need to be replaced, while the FOC core logic stays completely unchanged.

The alignment process of initFOC() includes:

- `alignSensor()`: sensor zero position calibration. By applying a fixed magnetic field (d-axis voltage) and observing the sensor readings, it determines the offset between the sensor mounting angle and the motor's electrical angle. This offset is stored in `sensor_direction` and `zero_electric_angle`.

- `alignCurrentSense()`: current sensing phase alignment. It applies a current vector in a specific direction and verifies the timing alignment between the current sensor sampling and the PWM output. It ensures that current sampling occurs at the correct point of the PWM period.

- Verification: check that all components are properly connected and responsive, and set the error state on any failure.

### 3.2 Parameter Tuning Flow

SimpleFOC provides an automated parameter tuning toolchain:

- **Motor characterization** (characteriseMotor): automatically measures phase resistance and inductance. Sending the command `MFP 3.5` (3.5 V test voltage), the library automatically applies the test voltage and measures the response, outputting the resistance and inductance values. The measured parameters can be used directly in the estimated_current control mode.

- **Current controller tuning** (tuneCurrentControllers): automatically tunes the current PID parameters. Sending the command `MFC 100.0` (100 Hz bandwidth), the library automatically computes PID parameters suitable for that bandwidth based on the motor parameters. The higher the bandwidth, the faster the response, but the more sensitive to noise.

- **PID tuning guide**: the official documentation provides a detailed PID tuning flow, including the complete steps from mechanical system identification (inertia J, damping B, stiffness K parameters) to parameter setting.

- **Real-time parameter modification**: any PID/LPF parameter can be adjusted at runtime through the Commander interface or SimpleFOCStudio without recompiling firmware. The tuned parameters can be exported as Arduino code snippets through SimpleFOCStudio's "Code Generation" feature.

### 3.3 Example Ecosystem

The SimpleFOC library ships with a rich set of example code (`examples/` directory), organized by category:

- Basic examples (angle/velocity/torque control of BLDC/Stepper, including open-loop and closed-loop versions)
- Advanced examples (multi-motor synchronization, hybrid stepper FOC, open loop + torque combination, current sensing usage)
- Communication examples (Commander, Monitoring, custom communication protocols)
- Tool examples (current sensing alignment, motor characterization, debugging tools, sensor tests)
- Utilities (`align_current_sense.ino` — current sensing phase verification, `current_sense_test` — current sensor test)

The example code covers the full spectrum from the simplest configuration (one BLDC motor + hall sensor + PWM drive) to complex configurations (multi-motor FOC + current sensing + real-time communication). Each example has detailed comments explaining the hardware connections and parameter configuration.

### 3.4 Mixing Open-Loop and Closed-Loop Modes

An important feature of v2.4.0 is that all open-loop/closed-loop motion modes can be combined with any torque control mode. For example, `foc_current` (FOC current torque control) can be used under `velocity_openloop` (open-loop velocity control, no sensor needed), achieving sensorless precise torque output. This flexibility is very valuable in dynamic systems (such as robot joints that need to switch between open loop and closed loop).

Combination examples:
- `angle_closedloop` + `voltage` — with sensor, position closed loop, simple voltage torque
- `velocity_openloop` + `foc_current` — no sensor, open-loop velocity, precise FOC current torque
- `torque` + `estimated_current` — pure torque mode, model-estimated current, no sensor

### 3.5 Safety and Protection Mechanisms

SimpleFOC's basic protection mechanisms include:

- **Current limit** (current_limit): limits the maximum current to prevent motor and driver overload
- **Voltage limit** (voltage_limit): limits the voltage corresponding to the maximum PWM duty cycle
- **Velocity limit** (velocity_limit): limits the maximum speed
- **PID integral anti-windup** (integral_anti_windup): prevents the PID integral term from accumulating excessively
- **Enable control** (enable/disable): controls the motor output through `motor.enable()` and `motor.disable()`
- **Error state**: when alignment fails or a component is not connected, the error state is set automatically and the output stops

It should be noted, however, that SimpleFOC does not have industrial-grade safety functions (such as STO — Safe Torque Off, SBC — Safe Brake Control, functional safety certification SIL/PL) and is not suitable for safety-critical applications.

## 4. Current Status and Ecosystem

### 4.1 Project Activity

SimpleFOC is a highly active project. The GitHub repository `simplefoc/Arduino-FOC` has more than 15k stars and continuously releases new versions (v2.4.0 is the latest). The commit frequency is stable (an average of 2-4 commits per month) and community contributions are active. STM32 DMA low-side current sensing was developed by community contributors @askuric, @Candas1 and others, and the ESP32 safety optimizations were contributed by @uLipe. Issues and Pull Requests receive timely responses.

The maintainer team (SimpleFOC d.o.o.) has maintained continuous investment, and for-profit operation ensures the project's long-term sustainability — unlike purely volunteer open-source projects, it is backed by commercial revenue.

### 4.2 Open-Source Hardware Ecosystem

SimpleFOC is not only a software library; it also comes with open-source hardware:

- **BG431B-EVAL**: a high-performance BLDC/Stepper evaluation board based on STM32G431 (ARM Cortex-M4, 170MHz), with a built-in three-phase driver, supporting low-side current sensing
- **BG341B-EVAL**: a cost-optimized BLDC driver board based on STM32G031 (ARM Cortex-M0+, 64MHz), aimed at low-budget applications
- **SimpleFOC Shield**: an Arduino-compatible BLDC driver shield that can be stacked on Arduino UNO and similar boards
- All hardware uses open-source designs (KiCad); schematics and PCB files can be freely downloaded and modified

The open-source hardware design means users can customize hardware for their own applications, such as modifying driver pins or adjusting current sensing parameters.

### 4.3 Community and Documentation

- Official documentation: docs.simplefoc.com provides complete API references, practical guides, parameter measurement guides, PID tuning guides, and FOC algorithm implementation details
- GitHub Wiki and Issues: active technical discussions and FAQ
- SimpleFOCStudio (separate repository): a community-maintained PyQt5 desktop application
- Tutorial videos and blogs: rich onboarding resources, including a YouTube channel and community blogs
- Educational partnerships: multiple universities and competition teams use SimpleFOC for robot project development

Documentation quality ranks among the best in open-source projects; the API reference is detailed and the practical guides include specific hardware wiring diagrams and parameter configuration examples.

### 4.4 License

The core library `Arduino-FOC` uses the MIT license (one of the most permissive open-source licenses), allowing free use, modification, and commercial distribution. SimpleFOCStudio also uses an open license. Hardware designs are open source (KiCad files, no specific license specified but free to use by default). This licensing strategy leaves no legal obstacles to integrating it into commercial products.

### 4.5 Comparison with Competitors

| Feature | SimpleFOC | 6Axis | ODrive | Grbl |
|------|-----------|-------|--------|------|
| License | MIT | Closed source | MIT | GPLv3 |
| MCU | Multi-platform | ESP32 | STM32F7 | AVR/STM32 |
| FOC | Complete implementation | Basic | Complete implementation | None (stepper only) |
| Stepper motor | Supported (incl. HybridStepper) | Not supported | Not supported | Supported |
| Current sensing | Inline/Low-side/Sensorless | None | Supported | None |
| GUI debugging | SimpleFOCStudio (PyQt5) | None | ODrive Tools (PyQt) | GrblController etc. |
| Open-loop support | Yes (open loop + torque combination) | No | No | Yes |
| Commercial hardware | Yes (BG431B/BG341B) | None | Yes (ODrive) | None |
| Real-time performance | Bare metal <100 μs | RTOS <1 ms | Bare metal <50 μs | Bare metal <100 μs |

## 5. Market Positioning

### 5.1 Target Market

SimpleFOC positions itself as "accessible FOC control"; its core user groups:

1. **Education and research**: university robotics labs and undergraduate/graduate course experiments, used to teach FOC principles and motor control
2. **DIY and makers**: open-source drone, robot, and electric vehicle projects, such as hexapod robots, articulated arms, and electric skateboards
3. **Light industrial and consumer grade**: power tools, household appliances (fans, pumps, vacuum cleaners), and light automation equipment
4. **Prototypes and MVPs**: startup teams that need to quickly validate an FOC solution and reduce initial development investment

### 5.2 Competitive Advantages

- **Extremely low learning curve**: compared with conventional FOC implementations (requiring a deep understanding of space vector modulation, Clarke/Park transforms, coordinate frame transforms, and PID tuning), SimpleFOC encapsulates the complexity into an object model, so developers only need to configure parameters to run. The entry example needs only about 30 lines of C++ code.

- **Hardware agnostic**: the same API runs on multiple MCU platforms, reducing hardware selection risk. From ESP32 to STM32 to RP2040, users can migrate seamlessly between MCUs.

- **Debug-friendly**: the trinity of SimpleFOCStudio + Commander + Monitoring forms a debugging toolchain that greatly lowers the tuning barrier. All control parameters can be adjusted at runtime without an oscilloscope or dedicated debugging equipment.

- **Community-driven**: active community contributions and rapid iteration. Responses usually come within 24 hours, and the new feature release cycle is about 3-6 months.

- **Open-source hardware support**: a complete open-source ecosystem from software to hardware, letting users go from prototype to small-batch production within the same ecosystem.

### 5.3 Limitations

- **Real-time performance**: the loopFOC() running frequency depends on the MCU clock (about 50 μs on ESP32, about 100 μs on STM32); for high-speed high-torque applications (>10000rpm), the control bandwidth is limited (about 10-20 kHz).

- **Non-real-time OS**: based on a bare-metal or Arduino runtime, with no RTOS real-time scheduling guarantee, it cannot be used in hard real-time industrial scenarios. Task priorities are not preemptive, and a medium-priority task may interrupt the FOC loop.

- **Accuracy ceiling**: the sensor (especially low-cost magnetic encoders, such as the 12-bit resolution of AS5600) and the ADC resolution (12 bits) limit the angle and current accuracy.

- **No safety functions**: no fault protection (STO/SBC), no functional safety certification (IEC 61508 SIL/ISO 13849 PL), not suitable for safety-critical applications.

- **Drive capability**: the drive capability of the companion open-source hardware is limited (usually ≤48 V/5-10 A), not suitable for high-power industrial motors (>1 kW).

- **Simple protocol stack**: the Commander interface is based on a serial ASCII protocol with no industrial fieldbus support (EtherCAT/PROFINET/CANopen), not suitable for factory-level integration.

## 6. Product Features

### 6.1 The "Demystifying" Design Philosophy

SimpleFOC's most fundamental product feature is its design philosophy — liberating the FOC algorithm from academic papers and closed-source firmware and presenting it in an understandable, debuggable, and configurable way. The library documentation not only tells users "how to use it" but also explains in detail "why it is implemented this way" (such as FOC implementation details, sensor alignment principles, and PID tuning methods), enabling both learners and engineers to understand FOC from the root. This educational design is extremely rare among competitors.

### 6.2 Object-Oriented Hardware Abstraction

Each hardware component (driver, sensor, current sensing, PID controller, low-pass filter) is an independent C++ class, composed through `link()` relationships. This design not only makes the code maintainable but, more importantly, makes hardware switching transparent — replacing a sensor or driver only requires changing the corresponding object instance, while the FOC core logic stays completely unchanged. This resembles the dependency injection pattern in modern software engineering, but oriented toward embedded C++.

### 6.3 Runtime Mode Combination

The "open loop + arbitrary torque control" combination capability introduced in v2.4.0 is a unique design feature. Conventional FOC implementations usually bind open loop/closed loop with the torque mode; SimpleFOC breaks this restriction, so FOC current control can still be used to precisely control torque in a sensorless open-loop mode — very valuable for dynamic load scenarios (such as the startup acceleration phase or sensor-failure degraded mode).

### 6.4 Automated Parameter Characterization

The two automated tools `characteriseMotor()` and `tuneCurrentControllers()` automate a parameter measurement process that would otherwise require professional test equipment and experience. Developers only need to send one command, and the system automatically measures the motor parameters and tunes the PID controller — this is crucial for lowering the FOC onboarding barrier. In industry, motor parameter measurement usually requires a dedicated test bench and professionals.

### 6.5 Hybrid Stepper Motor FOC Support

SimpleFOC is one of the few open-source libraries supporting FOC control of hybrid stepper motors (Hybrid Stepper Motor). By connecting a hybrid stepper motor to a three-phase BLDC driver (phase C as the midpoint reference) and using sine wave PWM or space vector PWM modulation, it achieves smoother and more efficient torque output than conventional stepper drives. This feature has unique value in low-cost applications requiring high-precision positioning, such as 3D printing, desktop CNC, and microscope stages.

### 6.6 A Complete GUI Debugging Toolchain

SimpleFOCStudio is the core feature distinguishing SimpleFOC from other open-source FOC libraries. It integrates real-time tuning, waveform plotting, code generation, and a serial terminal into one desktop application; users graphically adjust PID parameters and immediately observe the motor response — an experience close to commercial-grade servo debugging tools (such as Yaskawa SigmaTune, Beckhoff TwinCAT Scope).

## 7. Reference Value for OpenDIADS

### 7.1 Insights for MCU-Level Intelligent Firmware Architecture

SimpleFOC's core architecture — "object-oriented hardware abstraction + real-time control loop + communication protocol stack + graphical debugging tool" — provides a complete reference pattern for the design of OpenDIADS's MCU-level intelligent firmware (Edge Node / HAL Driver firmware).

**HAL Driver firmware architecture mapping**: SimpleFOC's `loopFOC()` is a single real-time control loop, whereas OpenDIADS's HAL protocol design (the Signal / StreamChannel / RPC trichotomy) needs a more general real-time framework. SimpleFOC's architecture can serve as a reference implementation of the **motion control channel** in OpenDIADS MCU firmware — replacing `loopFOC()` with OpenDIADS's `RT-Scheduler` scheduling mechanism, converting the Commander Interface into a HAL RPC interface, and converting Monitoring into HAL Signal output.

Specific mapping relationships:

| SimpleFOC component | OpenDIADS counterpart concept | Reference value |
|---------------|----------------|----------|
| loopFOC() real-time loop | RT-Scheduler (D13 four-system hybrid scheduling) | Demonstrates the feasibility of "single timer loop + function scheduling" on an MCU |
| Commander Interface | HAL RPC primitive | The ASCII protocol is simple and effective, but OpenDIADS should use the FlatBuffers binary protocol for better performance |
| Monitoring | HAL Signal primitive | The tab-separated telemetry output maps directly to Signal's single-writer multiple-reader mode |
| SimpleFOCStudio | OpenDIADS Studio | The PyQt5 desktop GUI + real-time serial communication pattern can serve as a reference for debugging panels in Studio |
| Object-oriented hardware abstraction | HAL device object model | The pattern of an independent C++ class per hardware component + link() composition should be incorporated into the HAL Driver SDK design reference |

### 7.2 Motion Control Strategy Reference

SimpleFOC's implementation of FOC motion control provides a direct reference for OpenDIADS Runtime's motion control module:

1. **Runtime switching of multiple torque control modes**: OpenDIADS Runtime's MCU-level firmware may need to dynamically switch control modes according to the application scenario (such as estimated_current at startup and foc_current in steady state). SimpleFOC's `torque_controller` enum + switch architecture can be reused directly.

2. **Open-loop/closed-loop blended control**: the OpenDIADS Simulator may need open-loop control for fault simulation in simulation mode; SimpleFOC's open loop + torque combination mode provides a reference for this.

3. **Automatic parameter characterization**: OpenDIADS's HAL Driver firmware should consider integrating similar automatic parameter measurement to reduce the difficulty of field installation and configuration.

4. **Inductance lag compensation and cross-coupling compensation**: these advanced FOC techniques are necessary in high-speed servo control, and OpenDIADS Runtime should incorporate them into the core algorithm library of the motion control module.

### 7.3 Cross-Platform MCU Abstraction Layer Design

The fact that SimpleFOC supports 10+ MCU architectures proves the feasibility of an "MCU-oriented hardware abstraction layer" in the embedded field. Although OpenDIADS's HAL design targets a higher system level (from RT to the control plane), SimpleFOC proves that:

- Even on an MCU without dynamic allocation support (such as Arduino UNO with only 2 KB RAM), object-oriented hardware abstraction is still feasible
- C++ templates and virtual functions can be used effectively in resource-constrained embedded systems
- A cross-platform unified API can be made completely transparent to user code

OpenDIADS's hal-core design can refer to SimpleFOC's platform abstraction strategy: provide a low-level implementation for each MCU architecture (timer, PWM, ADC, GPIO) while upper-layer applications call through a unified API without perceiving platform differences.

### 7.4 Simplicity of the Debugging Protocol

The Commander Interface's ASCII command protocol is simple but effective. This suggests that OpenDIADS can also adopt a text protocol for debugging and prototype validation in its early design phase, and later upgrade to a binary protocol. Commander's character-by-character parsing is minimal and efficient on resource-constrained MCUs, and OpenDIADS's HAL RPC implementation on the MCU side should consider a similar bufferless character-by-character parsing mode.

### 7.5 Reference for Open-Source Hardware Drivers

The BG431B-EVAL and BG341B-EVAL driver board designs of SimpleFOC provide direction for OpenDIADS's hardware reference platform selection:

- The STM32G4 series (ARM Cortex-M4F, with a floating-point unit and CORDIC coprocessor) is an ideal MCU for motion control
- The all-in-one board design with a built-in driver and current sensing reduces system complexity
- The open-source hardware design (KiCad) can be referenced directly when OpenDIADS designs its reference platform

### 7.6 Reference for the OpenDIADS Simulator

SimpleFOC's loopFOC() implementation logic (a four-step pipeline of position -> angle -> torque -> modulation) provides the algorithmic basis for the motor simulation model of the OpenDIADS Simulator. The Simulator can simulate motor behavior by calling SimpleFOC's FOC algorithms (ported to a simulation environment instead of an MCU), validating the control strategy without connecting a real motor.

### 7.7 Limitations and Warnings

SimpleFOC's limitations also indicate in which respects OpenDIADS must surpass it:

1. **Real-time performance**: SimpleFOC's bare-metal RTOS-free architecture does not meet hard real-time requirements. OpenDIADS's HAL must settle the four-system hybrid thread scheduling model starting from D13.

2. **Communication protocol**: the CommanderInterface's serial ASCII protocol is insufficient in both rate and determinism. OpenDIADS must use the FlatBuffers binary protocol (D19/D39) and use zero-copy loading on the RT path.

3. **Safety**: SimpleFOC has no functional safety features whatsoever. OpenDIADS's HAL design should consider compatibility with IEC 61508 SIL 2 (at minimum).

4. **Standardization**: SimpleFOC uses a custom communication protocol instead of industrial standards. OpenDIADS must be compatible with industrial standard protocols such as Modbus RTU/TCP (D23) and OPC UA (Phase 2).

5. **Multi-language support**: SimpleFOC lives entirely in the C++/Arduino ecosystem. OpenDIADS's HAL must support multiple languages (the 15 languages of D19), implementing cross-language communication through FlatBuffers.


### 3.6 Sensor Support Matrix

SimpleFOC supports multiple sensor types, each encapsulated in an independent C++ class:

**Magnetic sensors**:
- AS5600/AS5601: I2C interface, 12-bit resolution (0.0879°), the most common choice
- MT6701: SSI/I2C interface, 14-bit resolution (0.022°), higher accuracy
- MA730: SPI/SSI interface, 14-bit resolution
- TLE5012B: SPI interface, 16-bit resolution (0.0055°), the highest accuracy
- AS5048A/AS5047P: SPI interface, 14-bit resolution
- AS5147: SPI interface, 14-bit resolution
- All magnetic sensors share a unified interface through the `MagneticSensor` class, with communication interfaces distinguished by subclasses such as `MagneticSensorSPI`, `MagneticSensorI2C`, and `MagneticSensorPWM`

**Encoders**:
- Incremental encoder: encapsulated in the `Encoder` class, supporting A/B phases and an index signal
- Interrupt-driven pulse counting, supporting 4x decoding
- Configurable counting direction (forward/reverse)
- Supports hall sensors as simple position feedback

**Hall sensors**:
- A combination of 3 hall sensors (120° apart), used for six-step commutation of brushless motors
- Encapsulated in the `HallSensor` class, providing low-resolution position feedback
- Suitable for extremely low-cost applications, but with accuracy far below magnetic sensors

The sensor choice directly affects the accuracy and performance of FOC control. Magnetic sensors (such as AS5600) are usually used in entry-level applications, while MT6701 and TLE5012B are used in scenarios requiring higher accuracy. SimpleFOC's sensor abstraction layer lets users switch sensor types without modifying the core control code.

### 3.7 Driver Support Matrix

The driver types supported by SimpleFOC correspond to different motor types and drive schemes:

**BLDC drivers**:
- BLDCDriver3PWM: 3 PWM inputs (one high-side PWM, one low-side PWM, one enable), the simplest configuration
- BLDCDriver6PWM: 6 PWM inputs (independently controlling three high-side and three low-side switches), supporting higher frequencies
- Supported configuration: PWM frequency, voltage supply, dead time, voltage limiting

**Stepper drivers**:
- StepperDriver2PWM: 2 PWM inputs (phase A+ and phase B+), simple stepper motor drive
- StepperDriver4PWM: 4 PWM inputs (independently controlling phase A+, phase A-, phase B+, phase B-), higher control flexibility

**Supported hardware platforms**:
- Discrete MOSFET bridges: such as L298N, L293D, DRV8301, IRS20957, etc.
- Integrated drivers: such as the built-in driver of BG431B-EVAL and the SimpleFOC Shield
- General-purpose BLDC driver boards: such as the PWM signal interface of an ESC (electronic speed controller)

### 3.8 Current Sensing Configuration in Detail

The current sensing configuration directly affects the quality of FOC control:

**Low-side current sensing configuration**:
- Requires two ADC channels (corresponding to two phase currents; the third phase is computed through KCL)
- Sampling must be aligned with the PWM center, sampling while the PWM lower arm conducts
- Supports STM32 DMA automatic sampling without CPU intervention
- The shunt resistor is usually 0.01-0.05 Ω, paired with a differential amplifier

**Inline current sensing configuration**:
- Requires three ADC channels (one per phase)
- Wider sampling window, independent of the PWM state
- Higher hardware cost, but optimal accuracy
- Suitable for high-power and high-precision applications

**Current sensing calibration**:
- Automatically calibrates the ADC offset while the motor is stationary
- The calibration results are stored in `current_sense.offset_ia`, `offset_ib`, `offset_ic`
- The offset is automatically subtracted on every loopFOC call

### 3.9 Advanced Control Features

SimpleFOC's advanced control features include:

**Feed-forward control**:
- Voltage feed-forward (feed_forward_voltage): superimposes a feed-forward voltage on the PID output to improve the response speed
- Current feed-forward (feed_forward_current): superimposes a feed-forward current in current control
- The feed-forward values can be adjusted in real time and configured through the Commander interface

**Velocity computation optimization**:
- Velocity is computed from sensor position differentiation
- Supports a low-pass filtered velocity signal
- Velocity computation error is calibrated through the `velocity_calibration` parameter

**Current downsampling**:
- Current sensing can be downsampled through the `current_sense.downsample` parameter
- Reduces CPU load, suitable for high PWM frequency applications
- No downsampling by default, suitable for most applications

**Multi-motor synchronization**:
- Multiple motor objects can be configured and run independently
- Each motor has its own loopFOC() and move() calls
- Multiple motors' control loops are synchronized through an external timer
- Suitable for multi-axis robot/robotic arm scenarios

## 4. Current Status and Ecosystem

### 4.1 Project Activity

SimpleFOC is a highly active project. The GitHub repository `simplefoc/Arduino-FOC` has more than 15k stars and is one of the most popular FOC-related open-source projects on GitHub. It continuously releases new versions (v2.4.0 is the latest, released in 2025). The commit frequency is stable (an average of 2-4 commits per month) and community contributions are active.

Key contributors:
- @askuric (project founder): core algorithms and architecture
- @Candas1: STM32 DMA low-side current sensing, space vector modulation improvements
- @uLipe: ESP32 safety optimizations, ADC-Timer alignment
- @JorgeMaker: developer of SimpleFOCStudio
- @mcells: ESP32 configuration support
- @padok: I2C sensor error handling

Issues and Pull Requests receive timely responses, usually getting a maintainer response within 24-48 hours. The maintainer team (SimpleFOC d.o.o.) has maintained continuous investment, and for-profit operation ensures the project's long-term sustainability — unlike purely volunteer open-source projects, it is backed by commercial revenue.

### 4.2 Open-Source Hardware Ecosystem

SimpleFOC is not only a software library; it also comes with open-source hardware:

- **BG431B-EVAL**: a high-performance BLDC/Stepper evaluation board based on STM32G431 (ARM Cortex-M4, 170MHz, with an integrated FPU and CORDIC coprocessor). It has a built-in three-phase driver (supporting 6 PWM channels), supports low-side current sensing (DMA), and carries a USB interface and a debugging interface. Priced at about €50. Suitable as the OpenDIADS HAL hardware reference platform.

- **BG341B-EVAL**: a cost-optimized BLDC driver board based on STM32G031 (ARM Cortex-M0+, 64MHz). A streamlined feature set retaining the core FOC capability. Priced at about €30. Suitable for volume production validation.

- **SimpleFOC Shield**: an Arduino-compatible BLDC driver shield that can be stacked on Arduino UNO, MEGA and similar boards. Suitable for rapid prototype validation.

- **Third-party hardware**: the community has contributed many hardware designs compatible with SimpleFOC, including custom driver boards for specific applications (such as driver boards dedicated to robot joints).

All hardware uses open-source designs (KiCad); schematics and PCB files can be freely downloaded and modified. The open-source hardware design means users can customize hardware for their own applications, such as modifying driver pins, adjusting current sensing parameters, or adapting MOSFETs of different power ratings.

### 4.3 Community and Documentation

- Official documentation site: docs.simplefoc.com provides complete API references (detailed class/function/parameter descriptions), practical guides (hardware wiring diagrams + code examples), parameter measurement guides (measuring motor parameters from scratch), PID tuning guides (step-by-step tuning flow), and FOC algorithm implementation details (theory + code comparison)

- Documentation quality ranks among the best in open-source projects; the API reference is detailed and covers the complete knowledge system from beginner to advanced. Particularly noteworthy is the "FOC implementation" chapter, which explains in detail the mathematical principles and code implementation of the library's internal FOC algorithm — very valuable for students and engineers learning FOC technology.

- The GitHub Wiki is active, collecting a large number of FAQ entries and community-contributed technical articles
- Video tutorials (YouTube): the official channel provides a series of tutorial videos from beginner to advanced
- Community forum: a Discourse forum for technical discussions

### 4.4 License

The core library `Arduino-FOC` uses the MIT license (one of the most permissive open-source licenses), allowing free use, modification, and commercial distribution. SimpleFOCStudio also uses an open license. Hardware designs are open source (KiCad files). This licensing strategy leaves no legal obstacles to integrating it into commercial products — a key advantage of SimpleFOC in commercial applications.

### 4.5 Comparison with Competitors

| Feature | SimpleFOC | 6Axis | ODrive | Grbl | FluidNC |
|------|-----------|-------|--------|------|---------|
| License | MIT | Closed source | MIT | GPLv3 | GPLv3 |
| MCU | Multi-platform | ESP32 | STM32F7 | AVR/STM32 | ESP32 |
| FOC | Complete implementation | Basic | Complete implementation | None | None |
| Stepper motor | Supported (incl. HybridStepper) | Not supported | Not supported | Supported | Supported |
| Current sensing | Inline/Low-side/Sensorless | None | Supported | None | None |
| GUI debugging | SimpleFOCStudio (PyQt5) | None | ODrive Tools | Various third-party | WebUI |
| Open-loop support | Yes (open loop + torque combination) | No | No | Yes | Yes |
| Commercial hardware | Yes (BG431B/BG341B) | None | Yes (ODrive) | None | None |
| Real-time performance | Bare metal <100 μs | RTOS <1 ms | Bare metal <50 μs | Bare metal <100 μs | Bare metal <100 μs |
| Sensor support | Multiple (magnetic/encoder/hall) | None | Encoder | None | None |
| Multi-axis support | Software multi-axis | Single axis | Dual axis | 6 axes | 6 axes |
| Community size | 15k+ stars | Small | 10k+ stars | 15k+ stars | 5k+ stars |

### 4.6 Commercial Application Cases

SimpleFOC has been applied in multiple commercial and academic projects:

- **Robot joints**: multiple open-source robot projects use SimpleFOC as the joint motor control solution, such as ODrive-compatible lightweight robot joints
- **Electric mobility**: light transport such as electric skateboards, electric bicycles, and electric wheelchairs
- **Industrial automation**: small conveyor belts, sorting systems, packaging machinery
- **Medical equipment**: laboratory automation, pump control systems
- **Education**: multiple universities have introduced SimpleFOC into motor control courses as an FOC teaching experiment platform

## 5. Market Positioning

### 5.1 Target Market

SimpleFOC positions itself as "accessible FOC control"; its core user groups:

1. **Education and research**: university robotics labs and undergraduate/graduate course experiments, used to teach FOC principles and motor control. SimpleFOC presents the complex FOC algorithm in an interactive and debuggable way, making it an ideal motor control teaching platform.

2. **DIY and makers**: open-source drone, robot, and electric vehicle projects, such as hexapod robots, articulated arms, and electric skateboards. SimpleFOC's low barrier allows individual developers to achieve high-precision motor control as well.

3. **Light industrial and consumer grade**: power tools, household appliances (fans, pumps, vacuum cleaners), and light automation equipment. These applications are cost-sensitive, and SimpleFOC's MIT license and open-source hardware provide a low-cost solution.

4. **Prototypes and MVPs**: startup teams that need to quickly validate an FOC solution and reduce initial development investment. SimpleFOC can shorten the motor control development cycle from months to weeks.

### 5.2 Competitive Advantages

- **Extremely low learning curve**: compared with conventional FOC implementations (requiring a deep understanding of space vector modulation, Clarke/Park transforms, coordinate frame transforms, and PID tuning), SimpleFOC encapsulates the complexity into 20+ C++ classes, so developers only need to configure parameters to run. The entry example needs only about 30 lines of C++ code.

- **Hardware agnostic**: the same API runs on 10+ MCU platforms, reducing hardware selection risk. From ESP32 to STM32 to RP2040, users can migrate seamlessly between MCUs without modifying code.

- **Debug-friendly**: the trinity of SimpleFOCStudio + Commander + Monitoring forms a debugging toolchain that greatly lowers the tuning barrier. All control parameters can be adjusted at runtime without an oscilloscope or dedicated debugging equipment.

- **Community-driven**: active community contributions and rapid iteration. Responses usually come within 24 hours, and the new feature release cycle is about 3-6 months. The community has contributed multiple key features (STM32 DMA, ESP32 safety optimizations).

- **Open-source hardware support**: a complete open-source ecosystem from software to hardware, letting users go from prototype to small-batch production within the same ecosystem. Hardware design files can be freely modified to suit specific applications.

### 5.3 Limitations

- **Real-time performance**: the loopFOC() running frequency depends on the MCU clock (about 50 μs on ESP32, about 100 μs on STM32); for high-speed high-torque applications (>10000rpm), the control bandwidth is limited (about 10-20 kHz). By comparison, industrial servo drives reach control frequencies of 40-100 kHz.

- **Non-real-time OS**: based on a bare-metal or Arduino runtime, with no RTOS real-time scheduling guarantee, it cannot be used in hard real-time industrial scenarios. Task priorities are not preemptive, and a medium-priority task may interrupt the FOC loop, risking control jitter.

- **Accuracy ceiling**: the sensor (especially low-cost magnetic encoders, such as the 12-bit resolution of AS5600) and the ADC resolution (12 bits) limit the angle and current accuracy. Industrial servos usually use 17-23 bit encoders.

- **No safety functions**: no fault protection (STO/SBC), no functional safety certification (IEC 61508 SIL/ISO 13849 PL), not suitable for safety-critical applications.

- **Drive capability**: the drive capability of the companion open-source hardware is limited (usually ≤48 V/5-10 A), not suitable for high-power industrial motors (>1 kW).

- **Simple protocol stack**: the Commander interface is based on a serial ASCII protocol with no industrial fieldbus support (EtherCAT/PROFINET/CANopen), not suitable for factory-level integration.

- **Lack of standardization**: no IEC 61131-3 compatibility, no PLCopen motion control function library support, and no direct integration into existing industrial automation systems.

## 6. Product Features

### 6.1 The "Demystifying" Design Philosophy

SimpleFOC's most fundamental product feature is its design philosophy — liberating the FOC algorithm from academic papers and closed-source firmware and presenting it in an understandable, debuggable, and configurable way. The library documentation not only tells users "how to use it" but also explains in detail "why it is implemented this way" (such as FOC implementation details, sensor alignment principles, and PID tuning methods), enabling both learners and engineers to understand FOC from the root. This educational design is extremely rare among competitors and is also the biggest difference between SimpleFOC and conventional commercial FOC libraries.

### 6.2 Object-Oriented Hardware Abstraction

Each hardware component (driver, sensor, current sensing, PID controller, low-pass filter) is an independent C++ class, composed through `link()` relationships. This design not only makes the code maintainable but, more importantly, makes hardware switching transparent — replacing a sensor or driver only requires changing the corresponding object instance, while the FOC core logic stays completely unchanged. This resembles the dependency injection pattern in modern software engineering, but oriented toward embedded C++. This design has let SimpleFOC support more than a dozen MCU architectures in recent years without changing the user API.

### 6.3 Runtime Mode Combination

The "open loop + arbitrary torque control" combination capability introduced in v2.4.0 is a unique design feature. Conventional FOC implementations usually bind open loop/closed loop with the torque mode; SimpleFOC breaks this restriction, so FOC current control can still be used to precisely control torque in a sensorless open-loop mode — very valuable for dynamic load scenarios (such as the startup acceleration phase or sensor-failure degraded mode).

### 6.4 Automated Parameter Characterization

The two automated tools `characteriseMotor()` and `tuneCurrentControllers()` automate a parameter measurement process that would otherwise require professional test equipment and experience. Developers only need to send one command, and the system automatically measures the motor parameters and tunes the PID controller — this is crucial for lowering the FOC onboarding barrier. In industry, motor parameter measurement usually requires a dedicated test bench and professionals, and SimpleFOC reduces it to a single function call.

### 6.5 Hybrid Stepper Motor FOC Support

SimpleFOC is one of the few open-source libraries supporting FOC control of hybrid stepper motors (Hybrid Stepper Motor). By connecting a hybrid stepper motor to a three-phase BLDC driver (phase C as the midpoint reference) and using sine wave PWM or space vector PWM modulation, it achieves smoother and more efficient torque output than conventional stepper drives. This feature has unique value in low-cost applications requiring high-precision positioning, such as 3D printing, desktop CNC, and microscope stages.

### 6.6 A Complete GUI Debugging Toolchain

SimpleFOCStudio is the core feature distinguishing SimpleFOC from other open-source FOC libraries. It integrates real-time tuning, waveform plotting, code generation, and a serial terminal into one desktop application; users graphically adjust PID parameters and immediately observe the motor response — an experience close to commercial-grade servo debugging tools (such as Yaskawa SigmaTune, Beckhoff TwinCAT Scope). SimpleFOCStudio is implemented on PyQt5 and PyQtGraph with open-source code, so developers can build on it for secondary development.

### 6.7 Minimalist API Design

SimpleFOC's API design philosophy is "minimal but complete". Taking the simplest configuration as an example, driving a BLDC motor needs only about 30 lines of code:

```cpp
#include <SimpleFOC.h>

BLDCMotor motor = BLDCMotor(11);  // 11 pole pairs
BLDCDriver3PWM driver = BLDCDriver3PWM(9, 10, 11);  // 3 PWM pins
Encoder encoder = Encoder(2, 3, 2048);  // A/B phases, 2048 lines

void setup() {
    encoder.init(); encoder.enableInterrupts(doA, doB);
    motor.linkSensor(&encoder);
    driver.voltage_power_supply = 12; driver.init();
    motor.linkDriver(&driver);
    motor.controller = MotionControlType::angle;
    motor.init(); motor.initFOC();
}

void loop() {
    motor.loopFOC();
    motor.move(target_angle);
}
```

This minimalism gives SimpleFOC a prominent advantage in education and prototype development.

## 7. Reference Value for OpenDIADS

### 7.1 Insights for MCU-Level Intelligent Firmware Architecture

SimpleFOC's core architecture — "object-oriented hardware abstraction + real-time control loop + communication protocol stack + graphical debugging tool" — provides a complete reference pattern for the design of OpenDIADS's MCU-level intelligent firmware (Edge Node / HAL Driver firmware).

**HAL Driver firmware architecture mapping**: SimpleFOC's `loopFOC()` is a single real-time control loop, whereas OpenDIADS's HAL protocol design (the Signal / StreamChannel / RPC trichotomy) needs a more general real-time framework. SimpleFOC's architecture can serve as a reference implementation of the **motion control channel** in OpenDIADS MCU firmware — replacing `loopFOC()` with OpenDIADS's RT-Scheduler scheduling mechanism, converting the Commander Interface into a HAL RPC interface, and converting Monitoring into HAL Signal output.

Specific mapping relationships:

| SimpleFOC component | OpenDIADS counterpart concept | Reference value |
|---------------|----------------|----------|
| loopFOC() real-time loop | RT-Scheduler (D13 four-system hybrid scheduling) | Demonstrates the feasibility of "single timer loop + function scheduling" on an MCU |
| Commander Interface | HAL RPC primitive | The ASCII protocol is simple and effective, but OpenDIADS should use the FlatBuffers binary protocol |
| Monitoring | HAL Signal primitive | The tab-separated telemetry output maps directly to Signal's single-writer multiple-reader mode |
| SimpleFOCStudio | OpenDIADS Studio | The PyQt5 desktop GUI + real-time serial communication pattern can serve as a reference for the Studio debugging panel |
| Object-oriented hardware abstraction | HAL device object model | The pattern of an independent C++ class per hardware component + link() composition should be incorporated into the HAL Driver SDK design reference |

### 7.2 Motion Control Strategy Reference

SimpleFOC's implementation of FOC motion control provides a direct reference for OpenDIADS Runtime's motion control module:

1. **Runtime switching of multiple torque control modes**: OpenDIADS Runtime's MCU-level firmware may need to dynamically switch control modes according to the application scenario (such as estimated_current at startup and foc_current in steady state). SimpleFOC's `torque_controller` enum + switch architecture can be reused directly.

2. **Open-loop/closed-loop blended control**: the OpenDIADS Simulator may need open-loop control for fault simulation in simulation mode; SimpleFOC's open loop + torque combination mode provides a reference for this.

3. **Automatic parameter characterization**: OpenDIADS's HAL Driver firmware should consider integrating similar automatic parameter measurement to reduce the difficulty of field installation and configuration.

4. **Inductance lag compensation and cross-coupling compensation**: these advanced FOC techniques are necessary in high-speed servo control, and OpenDIADS Runtime should incorporate them into the core algorithm library of the motion control module.

5. **Feed-forward control**: SimpleFOC's voltage feed-forward and current feed-forward implementations provide a reference for OpenDIADS's advanced control strategies, especially in application scenarios requiring high dynamic response.

### 7.3 Cross-Platform MCU Abstraction Layer Design

The fact that SimpleFOC supports 10+ MCU architectures proves the feasibility of an "MCU-oriented hardware abstraction layer" in the embedded field. Although OpenDIADS's HAL design targets a higher system level (from RT to the control plane), SimpleFOC proves that:

- Even on an MCU without dynamic allocation support (such as Arduino UNO with only 2 KB RAM), object-oriented hardware abstraction is still feasible
- C++ templates and virtual functions can be used effectively in resource-constrained embedded systems
- A cross-platform unified API can be made completely transparent to user code

OpenDIADS's hal-core design can refer to SimpleFOC's platform abstraction strategy: provide a low-level implementation for each MCU architecture (timer, PWM, ADC, GPIO) while upper-layer applications call through a unified API without perceiving platform differences.

### 7.4 Simplicity of the Debugging Protocol

The Commander Interface's ASCII command protocol is simple but effective. This suggests that OpenDIADS can also adopt a text protocol for debugging and prototype validation in its early design phase, and later upgrade to a binary protocol. Commander's character-by-character parsing is minimal and efficient on resource-constrained MCUs, and OpenDIADS's HAL RPC implementation on the MCU side should consider a similar bufferless character-by-character parsing mode.

### 7.5 Reference for Open-Source Hardware Drivers

The BG431B-EVAL and BG341B-EVAL driver board designs of SimpleFOC provide direction for OpenDIADS's hardware reference platform selection:

- The STM32G4 series (ARM Cortex-M4F, with a floating-point unit and CORDIC coprocessor) is an ideal MCU choice for motion control
- The all-in-one board design with a built-in driver and current sensing reduces system complexity
- The open-source hardware design (KiCad) can be referenced directly when OpenDIADS designs its reference platform
- The split design (main board + driver board) suits different application scenarios

### 7.6 Reference for the OpenDIADS Simulator

SimpleFOC's loopFOC() implementation logic (a four-step pipeline of position -> angle -> torque -> modulation) provides the algorithmic basis for the motor simulation model of the OpenDIADS Simulator. The Simulator can simulate motor behavior by calling SimpleFOC's FOC algorithms (ported to a simulation environment instead of an MCU), validating the control strategy without connecting a real motor.

Specifically, the OpenDIADS Simulator can:
1. Port SimpleFOC's FOC algorithms into the simulation environment as the control algorithm of the motor model
2. Use SimpleFOC's PID parameters as the default parameters of the simulation model
3. Reuse SimpleFOC's Commander protocol as the debugging interface between the Simulator and external tools
4. Refer to SimpleFOCStudio's architecture when designing the Simulator's debugging panel

### 7.7 Reference for the OpenDIADS HAL Protocol Design

SimpleFOC's "object linking" pattern provides a reference idea for the device object model of the OpenDIADS HAL:

- Each hardware component (motor, driver, sensor) has its own object and interface
- Component reuse is achieved through composition rather than inheritance
- Configuration and initialization are separated (init()/initFOC() in two steps), which facilitates error handling and retry

The OpenDIADS HAL's Device Object model can refer to this design and define a unified interface specification for different categories of devices (sensors, actuators, communication modules).

### 7.8 Limitations and Warnings

SimpleFOC's limitations also indicate in which respects OpenDIADS must surpass it:

1. **Real-time performance**: SimpleFOC's bare-metal RTOS-free architecture does not meet hard real-time requirements. OpenDIADS's HAL must settle the four-system hybrid thread scheduling model starting from D13, and must at least support PREEMPT_RT or RTIC on the MCU side.

2. **Communication protocol**: the CommanderInterface's serial ASCII protocol is insufficient in both rate and determinism. OpenDIADS must use the FlatBuffers binary protocol (D19/D39) and use zero-copy loading on the RT path.

3. **Safety**: SimpleFOC has no functional safety features whatsoever. OpenDIADS's HAL design should consider compatibility with IEC 61508 SIL 2 and must at least implement basic safety functions such as STO and SBC.

4. **Standardization**: SimpleFOC uses a custom communication protocol instead of industrial standards. OpenDIADS must be compatible with industrial standard protocols such as Modbus RTU/TCP (D23) and OPC UA (Phase 2).

5. **Multi-language support**: SimpleFOC lives entirely in the C++/Arduino ecosystem. OpenDIADS's HAL must support multiple languages (the 15 languages of D19), implementing cross-language communication through FlatBuffers.

6. **Scalability**: SimpleFOC's architecture does not extend easily to high-power and high-precision applications. OpenDIADS's HAL should consider scalability from the very beginning, supporting deployment from tiny MCUs to high-performance MPSoCs.

7. **Test coverage**: SimpleFOC's test coverage is not high, relying mostly on community testing. OpenDIADS must establish a three-layer QA system (D30) from the start to ensure the reliability of RT code.

### 7.9 Summary: The Overall Value of SimpleFOC to OpenDIADS

SimpleFOC's core reference value to OpenDIADS lies in this: it proves that implementing high-performance FOC motion control on a resource-constrained MCU is feasible, and that it can be developed through an open-source community-driven approach. OpenDIADS's HAL and Runtime designs can draw a lot of practical experience from SimpleFOC, especially: the object-oriented design of the hardware abstraction layer, the pipeline scheduling of the real-time control loop, the simplicity of the debugging communication protocol, and the automated parameter tuning toolchain.

At the same time, SimpleFOC's limitations also clearly show OpenDIADS that an MCU-level FOC library cannot replace a complete industrial motion controller. OpenDIADS must build on SimpleFOC by adding hard real-time guarantees, industrial fieldbus support, functional safety certification, and multi-language interoperability to truly meet the requirements of industrial control systems.
